// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! App configuration.
//!
//! `config.toml` lives in the launcher's data directory (see
//! [`storage::LOCATIONS`]). [`Config::extra`] catches keys this build does not
//! model, so a load/save round-trip cannot drop one a newer build wrote. Loading
//! and saving are synchronous, before the UI exists and from a debounced timer.

use std::{collections::BTreeMap, fs::File, path::Path, time::SystemTime};

use log::{debug, error, info};
use serde::{Deserialize, Serialize};
use storage::LOCATIONS;

pub mod download;
pub mod error;
pub mod launch;
pub mod music;

pub use error::{Error, Result};

/// Reads the configuration file from disk.
///
/// If the file does not exist, a default configuration is generated and saved.
pub fn load_config_file() -> Result<Config> {
    let config_file_path = &LOCATIONS.launcher.config;
    if !config_file_path.exists() {
        info!(
            "No config file at {}, using default config",
            config_file_path.display()
        );
        return reset_config();
    }
    let data = match std::fs::read_to_string(config_file_path) {
        Ok(x) => x,
        Err(error) => {
            error!(
                "Could not read {}: {error}; resetting the config",
                config_file_path.display()
            );
            return reset_config();
        }
    };
    match toml::from_str::<Config>(&data) {
        Ok(mut config) => {
            config.accessibility.migrate_version_reminder();
            // The account selection used to live here, as a second copy of a
            // record `accounts.json` owns — a refresh token that goes stale
            // between two files. Dropped rather than carried in `extra`, so the
            // write-back below does not keep rewriting it.
            config.extra.remove("current_account");
            // The write-back canonicalises the file. A failure here leaves the
            // config in memory only, and a crash loses every setting made since.
            let write_back_data = toml::to_string_pretty(&config)?;
            if let Err(error) = std::fs::write(config_file_path, write_back_data) {
                log::warn!(
                    "{} could not be rewritten after loading: {error}; settings are held in \
                     memory only until they are saved",
                    config_file_path.display()
                );
            }
            info!("Loaded config from {}", config_file_path.display());
            Ok(config)
        }
        Err(error) => {
            error!(
                "{} is not a valid config ({error}); resetting it, which discards every \
                 setting in it",
                config_file_path.display()
            );
            reset_config()
        }
    }
}

pub fn reset_config() -> Result<Config> {
    let default_config = Config::default();
    save_config(&default_config)?;
    Ok(default_config)
}

pub fn save_config(config: &Config) -> Result<()> {
    save_config_to(&LOCATIONS.launcher.config, config)
}

pub fn save_config_to(path: &Path, config: &Config) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = toml::to_string_pretty(config)?;
    std::fs::write(path, data)?;
    info!("Saved config to {}", path.display());
    Ok(())
}

/// Copies `path` to the data directory as the custom background image,
/// returning the stored file name.
pub fn set_background_image(path: &Path) -> Result<String> {
    let dest = LOCATIONS.launcher.root.join("background_image");
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(path, &dest)?;
    stamp_now(&dest);
    Ok("background_image".to_string())
}

/// `fs::copy` carries the source's timestamp over on macOS, so a replacement
/// sharing its mtime would look unchanged to the loader.
fn stamp_now(path: &Path) {
    if let Err(error) = File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(SystemTime::now()))
    {
        // Not fatal: the picture is in place, only its freshness cannot be told.
        debug!("could not stamp '{}': {error}", path.display());
    }
}

pub fn remove_background_image() -> Result<()> {
    let dest = LOCATIONS.launcher.root.join("background_image");
    if dest.exists() {
        std::fs::remove_file(&dest)?;
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    #[serde(alias = "Weekly")]
    Nightly,
    #[serde(alias = "Release")]
    Stable,
    #[serde(alias = "Snapshot")]
    Beta,
}

impl Default for UpdateChannel {
    /// The default channel follows the build: a pre-release carries its
    /// prerelease assets on the `beta` channel, so defaulting it to `stable`
    /// would strand the install on a 204 every time (see
    /// `crates/update/src/manifest.rs`). Release builds track `stable`.
    fn default() -> Self {
        let version = shared::app_version().to_ascii_lowercase();
        if ["alpha", "beta", "rc"]
            .iter()
            .any(|tag| version.contains(tag))
        {
            UpdateChannel::Beta
        } else {
            UpdateChannel::Stable
        }
    }
}

impl UpdateChannel {
    pub const fn as_str(&self) -> &'static str {
        match self {
            UpdateChannel::Nightly => "nightly",
            UpdateChannel::Stable => "stable",
            UpdateChannel::Beta => "beta",
        }
    }

    pub fn from_slug(value: &str) -> Self {
        match value {
            "nightly" => UpdateChannel::Nightly,
            "beta" => UpdateChannel::Beta,
            _ => UpdateChannel::Stable,
        }
    }
}

/// Which published Minecraft versions earn a notification.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum VersionReminder {
    #[default]
    Off,
    Release,
    All,
}

impl VersionReminder {
    pub const fn as_str(&self) -> &'static str {
        match self {
            VersionReminder::Off => "off",
            VersionReminder::Release => "release",
            VersionReminder::All => "all",
        }
    }

    pub fn from_slug(value: &str) -> Self {
        match value {
            "release" => VersionReminder::Release,
            "all" => VersionReminder::All,
            _ => VersionReminder::Off,
        }
    }

    /// Whether a new release is worth a notice.
    pub const fn reminds_release(&self) -> bool {
        !matches!(self, VersionReminder::Off)
    }

    /// Whether a new snapshot is worth a notice.
    pub const fn reminds_snapshot(&self) -> bool {
        matches!(self, VersionReminder::All)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessibilityConfig {
    pub version_reminder: VersionReminder,
    pub change_game_language: bool,
    pub disable_animations: bool,
    pub high_contrast_mode: bool,
    /// The two switches `version_reminder` replaced. [`load_config_file`] folds
    /// them into it, and the write-back then drops them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_reminder: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_reminder: Option<bool>,
}

impl AccessibilityConfig {
    /// Reads the retired switches of an older `config.toml` into
    /// `version_reminder`. A snapshot reminder implied nothing about releases,
    /// so `snapshot_reminder` alone becomes the one choice that still covers it.
    pub fn migrate_version_reminder(&mut self) {
        let release = self.release_reminder.take();
        let snapshot = self.snapshot_reminder.take();
        if release.is_none() && snapshot.is_none() {
            return;
        }
        self.version_reminder = match (release.unwrap_or(false), snapshot.unwrap_or(false)) {
            (_, true) => VersionReminder::All,
            (true, false) => VersionReminder::Release,
            (false, false) => VersionReminder::Off,
        };
    }
}

impl Default for AccessibilityConfig {
    fn default() -> Self {
        Self {
            version_reminder: VersionReminder::Off,
            change_game_language: true,
            disable_animations: false,
            high_contrast_mode: false,
            release_reminder: None,
            snapshot_reminder: None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    /// `palette_follow_system` and `palette` are the names these fields shipped
    /// under; the aliases keep an existing `config.toml` readable.
    #[serde(alias = "palette_follow_system")]
    pub theme_follow_system: bool,
    #[serde(alias = "palette")]
    pub theme: String,
    pub background_camera_move: bool,
    pub background_parallax: bool,
    pub background_image: Option<String>,
    pub background_darkness: u8,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme_follow_system: true,
            theme: "Mocha".to_string(),
            background_camera_move: true,
            background_parallax: true,
            background_image: None,
            background_darkness: 0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub auto_update: bool,
    /// Whether the first-run setup wizard has been finished or skipped.
    pub setup_completed: bool,
    pub appearance: AppearanceConfig,
    pub accessibility: AccessibilityConfig,
    pub language: Option<String>,
    pub update_channel: UpdateChannel,
    pub disabled_java_runtime: Vec<String>,
    pub prefer_mojang_java: bool,
    pub launch: launch::LaunchConfig,
    pub download: download::DownloadConfig,
    pub music: music::MusicConfig,

    #[serde(flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_update: true,
            setup_completed: false,
            appearance: AppearanceConfig::default(),
            accessibility: AccessibilityConfig::default(),
            language: None,
            update_channel: UpdateChannel::default(),
            disabled_java_runtime: Vec::new(),
            prefer_mojang_java: true,
            launch: launch::LaunchConfig::default(),
            download: download::DownloadConfig::default(),
            music: music::MusicConfig::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// Best-effort mapping from the system locale to a bundled launcher language.
pub fn get_system_language() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_else(|| {
        log::debug!("the system locale could not be read; falling back to en-US");
        "en-US".to_string()
    });
    language_from_locale(&locale)
}

/// [`get_system_language`] for a locale tag, e.g. `zh-Hant-TW`.
fn language_from_locale(locale: &str) -> &'static str {
    let locale = locale.replace('_', "-");
    let parts: Vec<&str> = locale.split('-').collect();

    let language = parts
        .first()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    // The language code is the first part, so every subtag is looked for after it:
    // matching the whole list finds the language code itself, which is also two
    // letters long, and every region would then read as "the language".
    let script = parts
        .iter()
        .skip(1)
        .find(|p| p.len() == 4)
        .map(|s| s.to_ascii_lowercase());
    let region = parts
        .iter()
        .skip(1)
        .find(|p| p.len() == 2 || p.len() == 3)
        .map(|s| s.to_ascii_lowercase());

    match language.as_str() {
        "zh" => match script.as_deref() {
            Some("hant") => "zh_tw",
            Some("hans") => "zh_cn",
            _ => match region.as_deref() {
                Some("tw") | Some("hk") | Some("mo") => "zh_tw",
                _ => "zh_cn",
            },
        },
        "en" => "en_us",
        "ja" => "ja_jp",
        "ko" => "ko_kr",
        "de" => "de_de",
        "fr" => "fr_fr",
        "es" => "es_es",
        "pt" => "pt_br",
        "ru" => "ru_ru",
        "tr" => "tr_tr",
        "pl" => "pl_pl",
        _ => "en_us",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_config_is_the_documented_one() {
        let config = Config::default();
        assert!(config.auto_update);
        assert!(config.prefer_mojang_java);
        assert_eq!(config.update_channel, UpdateChannel::Stable);
        assert_eq!(config.appearance.theme, "Mocha");
        assert!(config.accessibility.change_game_language);
        assert_eq!(config.launch.launcher_name, "Conic_Launcher");
        assert_eq!(config.launch.width, 854);
        assert!(config.download.concurrent_downloads);
        assert_eq!(config.download.max_download_speed, 0);
        assert!(config.download.use_system_proxy);
        assert_eq!(config.music.main_volumn, 100);
        assert_eq!(config.music.main_volumn_background, 25);
        assert!(!config.setup_completed);
    }

    #[test]
    fn a_config_without_the_setup_flag_is_not_set_up() {
        let config: Config = toml::from_str("auto_update = false\n").expect("valid toml");
        assert!(!config.setup_completed);

        let done: Config = toml::from_str("setup_completed = true\n").expect("valid toml");
        assert!(done.setup_completed);
    }

    #[test]
    fn update_channel_maps_its_slug_and_back() {
        assert_eq!(UpdateChannel::from_slug("nightly"), UpdateChannel::Nightly);
        assert_eq!(UpdateChannel::from_slug("beta"), UpdateChannel::Beta);
        assert_eq!(UpdateChannel::from_slug("stable"), UpdateChannel::Stable);
        assert_eq!(UpdateChannel::from_slug("nonsense"), UpdateChannel::Stable);
        assert_eq!(UpdateChannel::Nightly.as_str(), "nightly");
        assert_eq!(UpdateChannel::Stable.as_str(), "stable");
        assert_eq!(UpdateChannel::Beta.as_str(), "beta");
    }

    #[test]
    fn update_channel_reads_its_legacy_aliases() {
        #[derive(Deserialize)]
        struct Wrapper {
            update_channel: UpdateChannel,
        }

        let parse = |value: &str| -> UpdateChannel {
            let wrapper: Wrapper =
                toml::from_str(&format!("update_channel = \"{value}\"")).expect("valid channel");
            wrapper.update_channel
        };
        assert_eq!(parse("Weekly"), UpdateChannel::Nightly);
        assert_eq!(parse("Release"), UpdateChannel::Stable);
        assert_eq!(parse("Snapshot"), UpdateChannel::Beta);
    }

    #[test]
    fn stamp_now_makes_a_replaced_file_look_new() {
        let dir = std::env::temp_dir().join(format!("conic-stamp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let file = dir.join("background_image");
        std::fs::write(&file, b"one").expect("a file");
        File::options()
            .write(true)
            .open(&file)
            .expect("open")
            .set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000))
            .expect("an old mtime");
        let before = std::fs::metadata(&file)
            .expect("metadata")
            .modified()
            .expect("mtime");
        stamp_now(&file);
        let after = std::fs::metadata(&file)
            .expect("metadata")
            .modified()
            .expect("mtime");
        assert!(
            after > before,
            "the replacement was not given a new revision"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_partial_config_is_filled_in_with_defaults() {
        let config: Config = toml::from_str("auto_update = false\n").expect("valid toml");
        assert!(!config.auto_update);
        // Every unmentioned section keeps its default.
        assert_eq!(config.launch.width, 854);
        assert_eq!(config.appearance.theme, "Mocha");
    }

    #[test]
    fn a_system_locale_maps_to_a_bundled_language() {
        for (tag, expected) in [
            // A region is all a POSIX locale keeps, so `zh` has to be decided on it.
            ("zh-TW", "zh_tw"),
            ("zh-HK", "zh_tw"),
            ("zh-MO", "zh_tw"),
            ("zh-CN", "zh_cn"),
            ("zh-SG", "zh_cn"),
            ("zh", "zh_cn"),
            // A script subtag settles it on its own.
            ("zh-Hant-TW", "zh_tw"),
            ("zh-Hant", "zh_tw"),
            ("zh-Hans-CN", "zh_cn"),
            ("en-US", "en_us"),
            ("en", "en_us"),
            ("ja-JP", "ja_jp"),
            ("ko-KR", "ko_kr"),
            ("de-DE", "de_de"),
            ("fr-FR", "fr_fr"),
            ("es-ES", "es_es"),
            ("pt-BR", "pt_br"),
            ("ru-RU", "ru_ru"),
            ("tr-TR", "tr_tr"),
            ("pl-PL", "pl_pl"),
            // Anything else is English rather than a guess.
            ("nl-NL", "en_us"),
        ] {
            assert_eq!(language_from_locale(tag), expected, "for {tag}");
        }
    }

    #[test]
    fn the_retired_palette_keys_still_set_the_theme() {
        let config: Config =
            toml::from_str("[appearance]\npalette = \"Latte\"\npalette_follow_system = false\n")
                .expect("valid toml");
        assert_eq!(config.appearance.theme, "Latte");
        assert!(!config.appearance.theme_follow_system);
    }

    #[test]
    fn unknown_keys_survive_a_load_save_round_trip() {
        let config: Config = toml::from_str("a_key_from_a_newer_build = 42\n").expect("valid toml");
        assert_eq!(
            config.extra.get("a_key_from_a_newer_build"),
            Some(&toml::Value::Integer(42))
        );

        let written = toml::to_string_pretty(&config).expect("serialisable");
        assert!(written.contains("a_key_from_a_newer_build = 42"));
    }

    #[test]
    fn version_reminder_maps_its_slug_and_back() {
        assert_eq!(VersionReminder::from_slug("off"), VersionReminder::Off);
        assert_eq!(
            VersionReminder::from_slug("release"),
            VersionReminder::Release
        );
        assert_eq!(VersionReminder::from_slug("all"), VersionReminder::All);
        assert_eq!(VersionReminder::from_slug("nonsense"), VersionReminder::Off);
        assert_eq!(VersionReminder::Off.as_str(), "off");
        assert_eq!(VersionReminder::Release.as_str(), "release");
        assert_eq!(VersionReminder::All.as_str(), "all");
    }

    #[test]
    fn version_reminder_covers_what_each_choice_announces() {
        let covers =
            |reminder: VersionReminder| (reminder.reminds_release(), reminder.reminds_snapshot());

        assert_eq!(covers(VersionReminder::Off), (false, false));
        assert_eq!(covers(VersionReminder::Release), (true, false));
        assert_eq!(covers(VersionReminder::All), (true, true));
    }

    #[test]
    fn the_retired_reminder_switches_set_the_version_reminder() {
        let migrated = |toml: &str| -> VersionReminder {
            let mut config: Config = toml::from_str(toml).expect("valid toml");
            config.accessibility.migrate_version_reminder();
            assert!(config.accessibility.release_reminder.is_none());
            assert!(config.accessibility.snapshot_reminder.is_none());
            config.accessibility.version_reminder
        };

        assert_eq!(migrated("[accessibility]\n"), VersionReminder::Off);
        assert_eq!(
            migrated("[accessibility]\nrelease_reminder = true\n"),
            VersionReminder::Release
        );
        assert_eq!(
            migrated("[accessibility]\nrelease_reminder = true\nsnapshot_reminder = true\n"),
            VersionReminder::All
        );
        // A snapshot reminder always shows releases too, so the only choice that
        // still keeps snapshots is the one that covers both.
        assert_eq!(
            migrated("[accessibility]\nsnapshot_reminder = true\n"),
            VersionReminder::All
        );
        assert_eq!(
            migrated("[accessibility]\nrelease_reminder = false\nsnapshot_reminder = false\n"),
            VersionReminder::Off
        );
        // The choice itself is not overwritten by the retired keys.
        assert_eq!(
            migrated("[accessibility]\nversion_reminder = \"release\"\n"),
            VersionReminder::Release
        );
    }

    #[test]
    fn the_retired_reminder_keys_are_not_written_back() {
        let config = Config::default();
        let written = toml::to_string_pretty(&config).expect("serialisable");
        assert!(!written.contains("release_reminder"));
        assert!(!written.contains("snapshot_reminder"));
        assert!(written.contains("version_reminder = \"off\""));
    }
}
