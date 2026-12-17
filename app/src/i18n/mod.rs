// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The interface's text: one module per interface area, each holding a
//! static translation table per sentence.
//
//! Every sentence has two accessors: `foo()` reads the active language and
//! `foo_in(lang)` takes an explicit one. Each table has one column per language
//! in `Lang::ALL` order, so a missing language column is a compile error rather
//! than an English fallback at runtime.

// The table keeps every string the catalogue ever carried, including the ones
// no surface asks for yet.
#![allow(dead_code)]
// Some UI areas share their only component's name; the nesting is intentional.
#![allow(clippy::module_inception)]

pub mod account;
pub mod app;
pub mod command_palette;
pub mod common;
pub mod content;
pub mod crash;
pub mod create_instance;
pub mod dialogs;
pub mod game;
pub mod instance_settings;
pub mod launch;
pub mod multiplayer;
pub mod music;
pub mod news;
pub mod notifications;
pub mod settings;
pub mod setup;
pub mod tasks;
pub mod title_bar;

use std::fmt;
#[cfg(not(test))]
use std::sync::atomic::{AtomicU8, Ordering};

/// One of the twelve bundled interface languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum Lang {
    ZhCn, // zh_cn
    ZhTw, // zh_tw
    JaJp, // ja_jp
    KoKr, // ko_kr
    DeDe, // de_de
    FrFr, // fr_fr
    EsEs, // es_es
    PtBr, // pt_br
    RuRu, // ru_ru
    TrTr, // tr_tr
    PlPl, // pl_pl
    #[default]
    EnUs, // en_us
}

impl Lang {
    /// How many languages the launcher bundles.
    pub const COUNT: usize = 12;

    /// Every language, in the order the tables are written.
    pub const ALL: [Lang; Self::COUNT] = [
        Lang::ZhCn,
        Lang::ZhTw,
        Lang::JaJp,
        Lang::KoKr,
        Lang::DeDe,
        Lang::FrFr,
        Lang::EsEs,
        Lang::PtBr,
        Lang::RuRu,
        Lang::TrTr,
        Lang::PlPl,
        Lang::EnUs,
    ];

    /// The position in the tables and the config code.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The key `config.language` stores, e.g. `zh_cn`.
    pub const fn code(self) -> &'static str {
        match self {
            Lang::ZhCn => "zh_cn",
            Lang::ZhTw => "zh_tw",
            Lang::JaJp => "ja_jp",
            Lang::KoKr => "ko_kr",
            Lang::DeDe => "de_de",
            Lang::FrFr => "fr_fr",
            Lang::EsEs => "es_es",
            Lang::PtBr => "pt_br",
            Lang::RuRu => "ru_ru",
            Lang::TrTr => "tr_tr",
            Lang::PlPl => "pl_pl",
            Lang::EnUs => "en_us",
        }
    }

    /// The locale name the settings picker and the platform see, e.g. `zh_CN`.
    pub const fn locale(self) -> &'static str {
        match self {
            Lang::ZhCn => "zh_CN",
            Lang::ZhTw => "zh_TW",
            Lang::JaJp => "ja_JP",
            Lang::KoKr => "ko_KR",
            Lang::DeDe => "de_DE",
            Lang::FrFr => "fr_FR",
            Lang::EsEs => "es_ES",
            Lang::PtBr => "pt_BR",
            Lang::RuRu => "ru_RU",
            Lang::TrTr => "tr_TR",
            Lang::PlPl => "pl_PL",
            Lang::EnUs => "en_US",
        }
    }

    /// The language a config key or locale name names, if it is bundled.
    pub fn parse(code: &str) -> Option<Lang> {
        let normalized = code.replace('-', "_").to_ascii_lowercase();

        Self::ALL
            .iter()
            .copied()
            .find(|lang| lang.code() == normalized)
    }
}

/// The active language, shared by the components that cannot be handed one.
///
/// Tests run in parallel on separate threads; a process-wide slot would let one
/// test's language change reach another's assertions, so under `test` the slot
/// is per thread.
#[cfg(not(test))]
static ACTIVE: AtomicU8 = AtomicU8::new(Lang::EnUs as u8);

#[cfg(test)]
std::thread_local! {
    static ACTIVE: std::cell::Cell<Lang> = const { std::cell::Cell::new(Lang::EnUs) };
}

/// The language the interface is drawn in.
pub fn active() -> Lang {
    #[cfg(not(test))]
    {
        Lang::ALL
            .get(ACTIVE.load(Ordering::Relaxed) as usize)
            .copied()
            .unwrap_or(Lang::EnUs)
    }
    #[cfg(test)]
    {
        ACTIVE.get()
    }
}

/// Makes `lang` the one the no-argument accessors read.
pub fn set_active(lang: Lang) {
    #[cfg(not(test))]
    ACTIVE.store(lang as u8, Ordering::Relaxed);
    #[cfg(test)]
    ACTIVE.set(lang);
}

/// The entry of `table` for `lang`.
pub fn pick(table: &'static [&'static str; Lang::COUNT], lang: Lang) -> &'static str {
    table[lang.index()]
}

/// The language `language` resolves to: `CONIC_LOCALE` wins, then the setting,
/// then the system locale, and an unknown value falls back to English.
pub fn resolve(language: &str) -> Lang {
    choose(
        language,
        std::env::var("CONIC_LOCALE").ok().as_deref(),
        config::get_system_language(),
    )
}

fn choose(language: &str, override_locale: Option<&str>, system: &str) -> Lang {
    if let Some(lang) = override_locale.and_then(Lang::parse) {
        return lang;
    }

    let preferred = if language.is_empty() {
        system
    } else {
        language
    };

    Lang::parse(preferred).unwrap_or(Lang::EnUs)
}

/// Substitutes the `{}` and `{n}` placeholders of `template` with `args`.
///
/// A placeholder with no argument behind it is left as written; the sentence is
/// data, and a missing argument is not a reason to lose the rest of it.
pub fn fill(template: &str, args: &[&dyn fmt::Display]) -> String {
    use std::fmt::Write as _;

    let mut filled = String::with_capacity(template.len());
    let mut rest = template;
    let mut next = 0;

    while let Some(open) = rest.find('{') {
        filled.push_str(&rest[..open]);
        let tail = &rest[open + 1..];

        let Some((explicit, length)) = placeholder(tail) else {
            filled.push('{');
            rest = tail;
            continue;
        };

        let index = match explicit {
            Some(index) => index,
            None => next,
        };
        next = next.max(index + 1);

        match args.get(index) {
            Some(argument) => {
                let _ = write!(filled, "{argument}");
            }
            None => {
                filled.push('{');
                filled.push_str(&tail[..length]);
                filled.push('}');
            }
        }

        rest = &tail[length + 1..];
    }

    filled.push_str(rest);
    filled
}

fn placeholder(tail: &str) -> Option<(Option<usize>, usize)> {
    if tail.starts_with('}') {
        return Some((None, 0));
    }

    let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || tail.as_bytes().get(digits) != Some(&b'}') {
        return None;
    }

    Some((Some(tail[..digits].parse().ok()?), digits))
}

#[cfg(test)]
mod tests {
    use super::game::game_time::month_day_year_in;
    use super::title_bar::title_bar::settings_in;
    use super::{Lang, choose, fill};

    #[test]
    fn a_table_answers_in_its_own_language() {
        assert_eq!(settings_in(Lang::ZhCn), "设置");
        assert_eq!(settings_in(Lang::JaJp), "設定");
        assert_eq!(settings_in(Lang::DeDe), "Einstellungen");
        assert_eq!(settings_in(Lang::EnUs), "Settings");
    }

    #[test]
    fn a_language_parses_from_both_its_code_and_its_locale() {
        assert_eq!(Lang::parse("zh_cn"), Some(Lang::ZhCn));
        assert_eq!(Lang::parse("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::parse("zh_CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::parse("tlh"), None);
    }

    #[test]
    fn placeholders_take_the_arguments_in_order() {
        assert_eq!(fill("Importing {}", &[&"mymod"]), "Importing mymod");
        assert_eq!(fill("Importing {}", &[]), "Importing {}");
    }

    #[test]
    fn indexed_placeholders_let_a_table_reorder_its_arguments() {
        assert_eq!(month_day_year_in(Lang::ZhCn), "{2}年{0}月{1}日");
        assert_eq!(month_day_year_in(Lang::DeDe), "{1}.{0}.{2}");
        assert_eq!(month_day_year_in(Lang::EnUs), "{}/{}/{}");
    }

    #[test]
    fn a_brace_that_is_not_a_placeholder_is_kept() {
        assert_eq!(fill("50% {not one} of it", &[&"x"]), "50% {not one} of it");
        assert_eq!(fill("a } b {", &[]), "a } b {");
        assert_eq!(fill("{0} and {}", &[&"a", &"b"]), "a and b");
    }

    #[test]
    fn the_override_wins_then_the_setting_then_the_system() {
        assert_eq!(choose("de_de", Some("ja_JP"), "zh_cn"), Lang::JaJp);
        assert_eq!(choose("de_de", None, "zh_cn"), Lang::DeDe);
        assert_eq!(choose("", None, "zh_cn"), Lang::ZhCn);
        assert_eq!(choose("tlh", Some("tlh"), "zh_cn"), Lang::EnUs);
        assert_eq!(choose("tlh", None, "tlh"), Lang::EnUs);
    }
}
