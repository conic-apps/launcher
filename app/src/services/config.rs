// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/services/app_config.rs`: the persisted config, the theme and the catalogue
//! it resolves to, and the debounced write-back.
//!
//! The `.slint` translated between `config.toml` and the `AppConfig` global in
//! both directions — `apply_config` wrote every property, and `collect_config`
//! read them back, each as a string it had to parse and a previous value it kept
//! when a field would not parse. Here `Shared::config` *is* the shared state,
//! typed: the settings drawer writes a field and every surface reads it, so what
//! is left of that translation is only what `changed` did beyond copying —
//!
//! * the `Theme` global followed `appearance.theme`,
//!   `appearance.theme-follow-system` and `accessibility.high-contrast` by
//!   binding, so the tokens are recomputed here;
//! * a language change selected another catalogue and re-applied the font
//!   fallbacks;
//! * the background controller and the music player were told to re-read what
//!   they resolve from the config;
//! * and the file was written 400ms after the last edit.
//!
//! The storage roots `apply_config` also carried are not config: they live in
//! `storage::LOCATIONS`, which the drawer reads directly. The app version it wrote
//! for the drawer's footer is `shared::app_version()`, which the updater sets.
//! The rest of the `.slint` file is OS integration rather than a binding —
//! `open_external`, `reveal_in_dir`, `copy_to_clipboard`, the Minecraft wiki url
//! and `relaunch` — each owed by the surface that raises it, with `relaunch`
//! shared through `support::process`.
//!
//! What this module cannot do, recorded rather than dropped:
//!
//! * **The catalogue.** Slint selected a bundled translation on the spot, and
//!   every `@tr()` binding re-evaluated. The i18n runtime (`MIGRATION.md`,
//!   decision 2) owns that load and takes the catalogue from `Shared::locale`, so
//!   until it lands a language change moves that name and nothing else.
//! * **The font fallbacks.** `apply_font_fallbacks` appended the symbol families
//!   behind fontique's Han chain, which is Slint's own shaping collection
//!   (`support::native`, in the other binary). iced shapes through `cosmic-text`,
//!   whose fallback is the system's own: there is no collection here to patch.
//! * **The two controllers.** `changed` nudged the background controller and the
//!   music player. Both read `Shared::config` where they are ported, so that
//!   re-read is part of their port — and of the shell calling it — rather than of
//!   this module.

// The controllers land area by area and the shell that calls them is still being
// written; until then these have no caller outside the tests.
#![allow(dead_code)]

use std::sync::Mutex;
use std::time::Duration;

use iced::Task;

use crate::graphics::{Flavor, Tokens};
use crate::shared::Shared;

/// The `.slint`'s `save_timer`: a text field reports `changed` per keystroke, so
/// the write waits this long after the last one.
const SAVE_DELAY: Duration = Duration::from_millis(400);

/// The tokens the configured appearance resolves to.
pub(crate) fn tokens_for(config: &config::Config) -> Tokens {
    Tokens::new(
        Flavor::resolve(
            &config.appearance.theme,
            config.appearance.theme_follow_system,
            crate::native::dark_mode(),
        ),
        config.accessibility.high_contrast_mode,
    )
}

/// `AppConfig.changed`, as the state of the save window it arms.
pub struct ConfigBinding {
    /// The window the last edit armed. iced cannot cancel a `Task`, so a window a
    /// later edit overtook is dropped when it elapses, which is what restarting
    /// Slint's single-shot `Timer` came to.
    revision: u64,
    /// `CONIC_LOCALE` fixes the catalogue, so a language change neither selects
    /// nor reloads one.
    forced_locale: bool,
}

impl ConfigBinding {
    /// A binding with no window in flight.
    pub fn new() -> Self {
        Self {
            revision: 0,
            // Read once: the override cannot appear under a running process.
            forced_locale: std::env::var_os("CONIC_LOCALE").is_some(),
        }
    }

    /// `AppConfig.changed`: re-resolves what the config decides beyond its own
    /// fields, then arms the write-back [`SAVE_DELAY`] out.
    ///
    /// Both resolved values are recomputed from the config rather than tracked,
    /// so neither can drift from it. A surface that cached what *it* resolves
    /// from the config — the background's picture and movement, the music
    /// player's volumes — re-reads `Shared::config` itself.
    pub fn changed(&mut self, shared: &mut Shared) -> Task<Message> {
        let mut tokens = tokens_for(&shared.config);
        tokens.transitions_enabled = shared.tokens.transitions_enabled;
        if tokens != shared.tokens {
            shared.tokens = tokens;
        }

        if !self.forced_locale {
            let locale = resolve_locale(shared.config.language.as_deref().unwrap_or_default());
            if locale != shared.locale {
                log::debug!(target: "app", "selected locale '{locale}'");
                shared.locale = locale;
                shared.i18n = crate::i18n::Lang::parse(locale).unwrap_or_default();
                crate::i18n::set_active(shared.i18n);
            }
        }

        self.revision += 1;
        let revision = self.revision;

        Task::perform(
            async move {
                tokio::time::sleep(SAVE_DELAY).await;
                revision
            },
            Message::Save,
        )
    }

    /// This binding's messages.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        if let Message::Save(revision) = message
            && self.current(revision)
        {
            save(shared);
        }

        Task::none()
    }

    /// Whether `revision` is still the window in flight, i.e. whether the save it
    /// would write is the one the last edit asked for.
    fn current(&self, revision: u64) -> bool {
        revision == self.revision
    }
}

impl Default for ConfigBinding {
    fn default() -> Self {
        Self::new()
    }
}

/// This binding's messages.
#[derive(Debug, Clone, Copy)]
pub enum Message {
    /// The save window armed for `revision` has elapsed.
    Save(u64),
}

/// Writes the config to disk now, for the paths the `.slint` saved without the
/// debounce: the wizard finishing or being skipped, the Java toggles, the
/// background picture.
///
/// A window [`ConfigBinding::changed`] armed still elapses afterwards and writes
/// the same bytes again, which is cheaper than the cancellation every such caller
/// would otherwise need.
pub fn save(shared: &Shared) {
    if let Err(error) = config::save_config(&shared.config) {
        log::error!("failed to save config: {error}");
    }
}

/// The catalogue a stored language key names, if the launcher bundles one.
pub fn bundled_locale(code: &str) -> Option<&'static str> {
    match code {
        "en_us" => Some("en_US"),
        "zh_cn" => Some("zh_CN"),
        "zh_tw" => Some("zh_TW"),
        "ja_jp" => Some("ja_JP"),
        "ko_kr" => Some("ko_KR"),
        "de_de" => Some("de_DE"),
        "fr_fr" => Some("fr_FR"),
        "es_es" => Some("es_ES"),
        "pt_br" => Some("pt_BR"),
        "ru_ru" => Some("ru_RU"),
        "tr_tr" => Some("tr_TR"),
        "pl_pl" => Some("pl_PL"),
        _ => None,
    }
}

/// The catalogue a configured language resolves to: an unset one follows the
/// system locale, and a key the launcher does not bundle is English rather than a
/// guess.
pub fn resolve_locale(language: &str) -> &'static str {
    if language.is_empty() {
        bundled_locale(config::get_system_language())
    } else {
        bundled_locale(language)
    }
    .unwrap_or("en_US")
}

/// `select_locale`: the catalogue a start-up resolves to.
///
/// `CONIC_LOCALE` overrides both the config and the system locale; a value the
/// launcher does not bundle selects nothing, which leaves the system's.
pub fn select_locale(language: Option<&str>) -> &'static str {
    match std::env::var("CONIC_LOCALE") {
        Ok(forced) => bundled_locale(&forced).unwrap_or_else(|| resolve_locale("")),
        Err(_) => resolve_locale(language.unwrap_or_default()),
    }
}

/// The BCP 47 form of a catalogue name, for markup outside the interface: the
/// OAuth callback page's `<html lang>`.
pub fn language_tag(locale: &str) -> String {
    locale.replace('_', "-")
}

/// `active_language_code`: the language the Minecraft wiki is read in —
/// `CONIC_LOCALE`, else the configured key, else the system's.
pub fn active_language_code(configured: Option<&str>) -> String {
    std::env::var("CONIC_LOCALE")
        .ok()
        .map(|locale| locale.to_lowercase().replace('-', "_"))
        .or_else(|| {
            configured
                .map(str::to_string)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| config::get_system_language().to_string())
}

/// `minecraft_version_wiki_url`: the wiki page for a Java Edition version, in
/// Chinese for the `zh_cn`/`zh_tw` interface and English otherwise.
pub fn minecraft_version_wiki_url(language: &str, version: &str) -> String {
    if language.starts_with("zh") {
        format!("https://zh.minecraft.wiki/w/Java%E7%89%88{version}")
    } else {
        format!("https://minecraft.wiki/w/Java_Edition_{version}")
    }
}

/// `AppConfig.gc`, as the label the drawer's dropdown and the instance form carry.
pub fn gc_to_str(gc: &config::launch::GC) -> &'static str {
    match gc {
        config::launch::GC::Z => "Z",
        config::launch::GC::Parallel => "Parallel",
        config::launch::GC::Serial => "Serial",
        config::launch::GC::G1 => "G1",
    }
}

/// …and back from a label; one the launcher does not know is the default.
pub fn gc_from_str(value: &str) -> config::launch::GC {
    match value {
        "Z" => config::launch::GC::Z,
        "Parallel" => config::launch::GC::Parallel,
        "Serial" => config::launch::GC::Serial,
        _ => config::launch::GC::G1,
    }
}

/// What a launch width or height field becomes. `AppConfig` kept the previous
/// number when the field did not parse, so a half-typed value left the launch
/// size where it was rather than resetting it.
pub fn parse_usize_keep(value: &str, previous: usize) -> usize {
    value.trim().parse().unwrap_or(previous)
}

/// [`parse_usize_keep`], for the download speed limit.
pub fn parse_u64_keep(value: &str, previous: u64) -> u64 {
    value.trim().parse().unwrap_or(previous)
}

/// [`parse_usize_keep`], for a volume: the slider reports an `i32` and the config
/// stores a percentage.
pub fn parse_u8_keep(value: i32, previous: u8) -> u8 {
    u8::try_from(value).unwrap_or(previous)
}

/// On Linux the process that last copied owns the selection until another app
/// takes over, so the handle must outlive the call: dropping it would end the
/// selection before the user could paste.
static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

/// Copies `text` to the system clipboard.
pub fn copy_to_clipboard(text: &str) -> std::io::Result<()> {
    let mut clipboard = CLIPBOARD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if clipboard.is_none() {
        // Retry on the next call rather than caching a failure that may be
        // transient (no display or clipboard manager yet).
        *clipboard = arboard::Clipboard::new().ok();
    }
    clipboard
        .as_mut()
        .ok_or_else(|| std::io::Error::other("could not open the system clipboard"))?
        .set_text(text)
        .map_err(|error| std::io::Error::other(error.to_string()))
}

/// Releases the clipboard handle on exit, so `arboard`'s background thread can be
/// joined before the process ends.
pub fn drop_clipboard() {
    if let Ok(mut clipboard) = CLIPBOARD.lock() {
        clipboard.take();
    }
}

#[cfg(test)]
mod tests {
    use crate::graphics::Flavor;

    use super::{
        ConfigBinding, gc_from_str, gc_to_str, parse_u8_keep, parse_usize_keep, resolve_locale,
    };
    use crate::shared::Shared;

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    #[test]
    fn a_language_the_launcher_does_not_bundle_is_english() {
        assert_eq!(resolve_locale("zh_tw"), "zh_TW");
        assert_eq!(resolve_locale("kl_gl"), "en_US");
    }

    #[test]
    fn a_theme_change_recomputes_the_shared_tokens() {
        let mut binding = ConfigBinding::new();
        let mut shared = shared();
        shared.config.appearance.theme_follow_system = false;
        shared.config.appearance.theme = "Latte".to_owned();
        shared.config.accessibility.high_contrast_mode = true;

        let _pending = binding.changed(&mut shared);

        assert_eq!(shared.tokens.flavor, Flavor::Latte);
        assert!(shared.tokens.high_contrast);
    }

    #[test]
    fn following_the_system_takes_the_platform_scheme() {
        let mut binding = ConfigBinding::new();
        let mut shared = shared();
        shared.config.appearance.theme_follow_system = true;
        shared.config.appearance.theme = "Latte".to_owned();

        let _pending = binding.changed(&mut shared);

        assert_eq!(shared.tokens.flavor.is_dark(), crate::native::dark_mode());
    }

    #[test]
    fn a_language_change_moves_the_catalogue() {
        let mut binding = ConfigBinding::new();
        let mut shared = shared();
        let before = shared.locale;
        shared.config.language = Some("ja_jp".to_owned());

        let _pending = binding.changed(&mut shared);

        if binding.forced_locale {
            // An override exists precisely so an edit cannot move it.
            assert_eq!(shared.locale, before);
        } else {
            assert_eq!(shared.locale, "ja_JP");
        }
    }

    #[test]
    fn a_save_window_a_later_edit_overtook_is_dropped() {
        let mut binding = ConfigBinding::new();
        let mut shared = shared();

        let _first = binding.changed(&mut shared);
        let _second = binding.changed(&mut shared);

        assert!(!binding.current(1));
        assert!(binding.current(2));
    }

    #[test]
    fn an_unparseable_field_keeps_the_value_it_had() {
        assert_eq!(parse_usize_keep(" 2048 ", 854), 2048);
        assert_eq!(parse_usize_keep("", 854), 854);
        assert_eq!(parse_usize_keep("-", 854), 854);
        assert_eq!(parse_u8_keep(65, 100), 65);
        assert_eq!(parse_u8_keep(300, 100), 100);
    }

    #[test]
    fn every_collector_round_trips_and_an_unknown_label_is_the_default() {
        for gc in [
            config::launch::GC::Z,
            config::launch::GC::Parallel,
            config::launch::GC::Serial,
            config::launch::GC::G1,
        ] {
            let label = gc_to_str(&gc);
            assert_eq!(gc_to_str(&gc_from_str(label)), label);
        }

        assert!(matches!(gc_from_str("nonsense"), config::launch::GC::G1));
    }
}
