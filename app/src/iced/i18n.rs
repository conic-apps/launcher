// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The twelve `.po` catalogues behind every user-visible string.
//!
//! `ui/build.rs` compiled the same catalogues into the Slint binary and `@tr()`
//! resolved against them. This is the iced frontend's reader for them, so the
//! catalogues stay the single source: `tools/update-i18n.py` already writes and
//! merges them and now also reads the iced call sites, and neither a second
//! toolchain nor `msgfmt` enters the build.
//!
//! The text is embedded with `include_str!` rather than read at start-up because
//! the packages ship no `.po` files: an installed launcher is translated for the
//! same reason it was under Slint, where the catalogues were bundled too. The
//! cost is the ~950 KiB the twelve catalogues add to the binary, and the one
//! coupling is the path — they live under `ui/` until `ui/` is deleted.
//!
//! A `.slint` file's context survives the port: `@tr("SetupView" => "…")` is
//! [`Catalog::t`]`("SetupView", "…")`, and a bare `@tr("…")` resolves under the
//! component's name, which is the context the extractor wrote — `app.slint`'s
//! `@tr("Conic Launcher")` is under `"App"`.
//!
//! Two things a `.po` file can hold and this reader does not: plural forms, which
//! no catalogue has (`tools/update-i18n.py` writes none, and `t_args` has no
//! sibling for them), and the `#:` reference lines, which are for translators.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

/// The catalogue English is stored under, and the one every lookup falls back to.
pub const FALLBACK: &str = "en_US";

/// `msgctxt` -> `msgid` -> `msgstr`.
type Contexts = HashMap<Cow<'static, str>, HashMap<Cow<'static, str>, Cow<'static, str>>>;

/// One catalogue, under both names it is known by.
struct Localized {
    /// The code `config` stores for the language, e.g. `zh_cn`.
    code: &'static str,
    /// The catalogue's own name and directory, e.g. `zh_CN`.
    name: &'static str,
    /// The `.po` text, embedded at build time.
    source: &'static str,
}

/// The `.po` file of one catalogue, named the way `ui/build.rs` bundled it.
macro_rules! catalogue {
    ($language:literal) => {
        include_str!(concat!(
            "../../../i18n/",
            $language,
            "/LC_MESSAGES/conic-ui.po"
        ))
    };
}

/// The catalogues this build carries, in `tools/update-i18n.py`'s `LANGUAGES`
/// order.
const CATALOGUES: [Localized; 12] = [
    Localized {
        code: "zh_cn",
        name: "zh_CN",
        source: catalogue!("zh_CN"),
    },
    Localized {
        code: "zh_tw",
        name: "zh_TW",
        source: catalogue!("zh_TW"),
    },
    Localized {
        code: "ja_jp",
        name: "ja_JP",
        source: catalogue!("ja_JP"),
    },
    Localized {
        code: "ko_kr",
        name: "ko_KR",
        source: catalogue!("ko_KR"),
    },
    Localized {
        code: "de_de",
        name: "de_DE",
        source: catalogue!("de_DE"),
    },
    Localized {
        code: "fr_fr",
        name: "fr_FR",
        source: catalogue!("fr_FR"),
    },
    Localized {
        code: "es_es",
        name: "es_ES",
        source: catalogue!("es_ES"),
    },
    Localized {
        code: "pt_br",
        name: "pt_BR",
        source: catalogue!("pt_BR"),
    },
    Localized {
        code: "ru_ru",
        name: "ru_RU",
        source: catalogue!("ru_RU"),
    },
    Localized {
        code: "tr_tr",
        name: "tr_TR",
        source: catalogue!("tr_TR"),
    },
    Localized {
        code: "pl_pl",
        name: "pl_PL",
        source: catalogue!("pl_PL"),
    },
    Localized {
        code: "en_us",
        name: FALLBACK,
        source: catalogue!("en_US"),
    },
];

/// The catalogue `language` names, whether it is given as the config's code
/// (`zh_cn`) or as the catalogue's own name (`zh_CN`).
fn lookup(language: &str) -> Option<&'static Localized> {
    let normalized = language.replace('-', "_").to_ascii_lowercase();

    CATALOGUES
        .iter()
        .find(|catalogue| catalogue.code == normalized)
}

/// The catalogue to load for the language `config` stores, which is the system's
/// when the setting is empty and [`FALLBACK`] when nothing matches.
///
/// `CONIC_LOCALE` wins over both, as it did for the Slint frontend; a value that
/// names no catalogue is ignored instead of leaving the app in an unknown
/// language, which is also where the Slint frontend ended up — English.
pub fn resolve(language: &str) -> &'static str {
    choose(
        language,
        std::env::var("CONIC_LOCALE").ok().as_deref(),
        config::get_system_language(),
    )
}

/// [`resolve`] with the environment and the system's locale handed in, so which
/// of the three wins is checkable without touching either.
fn choose(language: &str, override_locale: Option<&str>, system: &str) -> &'static str {
    if let Some(catalogue) = override_locale.and_then(lookup) {
        return catalogue.name;
    }

    let preferred = if language.is_empty() {
        system
    } else {
        language
    };

    lookup(preferred).map_or(FALLBACK, |catalogue| catalogue.name)
}

/// One language's sentences.
///
/// A catalogue with no entries answers every lookup with the `msgid`, which is
/// its English source. That is what the shell holds before a language is
/// resolved, and what a lookup of a sentence nobody has catalogued gets.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    contexts: Contexts,
}

impl Catalog {
    /// Loads the catalogue `language` names, or [`FALLBACK`]'s when it names none.
    pub fn load(language: &str) -> Self {
        let source = lookup(language)
            .or_else(|| lookup(FALLBACK))
            .map_or("", |catalogue| catalogue.source);

        Self {
            contexts: parse(source),
        }
    }

    /// The sentence the catalogue holds for `msgid` under `ctxt`, or `msgid`
    /// itself when it holds none — a missing translation reads as the English
    /// source rather than as a blank.
    pub fn t<'a>(&'a self, ctxt: &str, msgid: &'a str) -> &'a str {
        self.contexts
            .get(ctxt)
            .and_then(|entries| entries.get(msgid))
            .map_or(msgid, |sentence| sentence.as_ref())
    }

    /// [`t`](Self::t) with the sentence's placeholders filled.
    ///
    /// `{}` takes the arguments in order, and `{0}` the one at that index, which
    /// is how a catalogue reorders a date's parts (`{2}年{0}月{1}日`). A
    /// placeholder with no argument behind it is left as it was written: the
    /// sentence is data, and a missing argument is not a reason to lose the rest
    /// of it.
    // No ported surface fills a placeholder yet — the launch progress and the
    // task centre's sentences are the first that will. `shared.rs` carries the
    // same allow for the same reason.
    #[allow(dead_code)]
    pub fn t_args(&self, ctxt: &str, msgid: &str, args: &[&dyn fmt::Display]) -> String {
        fill(self.t(ctxt, msgid), args)
    }
}

/// The catalogue the interface is drawn in, for the components that cannot be
/// handed one.
///
/// A `view` returns an [`iced::Element`], and the design system's components are
/// built from tokens and plain data; threading a catalogue through all of them
/// would change every signature for one lookup per sentence. The catalogue is
/// resolved once at startup and lives as long as the process, so it sits in a
/// `OnceLock` and [`tr`] borrows it from there — a sentence reached this way is
/// `'static`, which is what a widget needs.
static ACTIVE: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();

/// Makes `catalog` the one [`tr`] reads. Called once, when the shell resolves the
/// language.
pub fn set_active(catalog: Catalog) {
    let _ = ACTIVE.set(catalog);
}

/// The sentence `msgid` names under `context`, in the active language.
///
/// `msgid` itself when no catalogue carries it, which is what a missing
/// translation should read as.
#[allow(dead_code)]
pub fn tr(context: &str, msgid: &'static str) -> &'static str {
    ACTIVE
        .get()
        .map_or(msgid, |catalog| catalog.t(context, msgid))
}

/// [`tr`] with the sentence's placeholders filled.
#[allow(dead_code)]
pub fn tr_args(context: &str, msgid: &str, args: &[&dyn std::fmt::Display]) -> String {
    ACTIVE.get().map_or_else(
        || msgid.to_owned(),
        |catalog| catalog.t_args(context, msgid, args),
    )
}

/// Substitutes the placeholders of `template`, in [`Catalog::t_args`]'s grammar.
fn fill(template: &str, args: &[&dyn fmt::Display]) -> String {
    use std::fmt::Write as _;

    let mut filled = String::with_capacity(template.len());
    let mut rest = template;
    // The argument a bare `{}` takes next; `{n}` names its own and leaves this
    // one where it is.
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
        // A bare `{}` that follows an indexed one counts from the argument after
        // it, so `{0} and {}` is "a and b" rather than "a and a".
        next = next.max(index + 1);

        match args.get(index) {
            // Writing into a `String` cannot fail; the `Result` is `fmt::Write`'s
            // shape, not an error this can see.
            Some(argument) => {
                let _ = write!(filled, "{argument}");
            }
            None => {
                filled.push('{');
                filled.push_str(&tail[..length]);
                filled.push('}');
            }
        }

        // Past the closing brace, which `placeholder` counted from the text
        // between the two.
        rest = &tail[length + 1..];
    }

    filled.push_str(rest);
    filled
}

/// The placeholder `{…}` at the start of `tail`, as the index it names (or
/// `None` for a bare `{}`) and the length of the text between the braces.
///
/// An index too large to be a `usize` is not a placeholder either: it is left as
/// it was written rather than reported.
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

/// Reads a `.po` catalogue into `msgctxt` -> `msgid` -> `msgstr`.
///
/// Only what the catalogues use is read: a context, an id and a string, with the
/// `"…"` continuations GNU gettext wraps long lines into. The `msgid ""` entry is
/// the header and an entry with an empty `msgstr` is one nobody has translated
/// yet; both are dropped, so a lookup on either answers with the English source,
/// as gettext's own readers do. An entry that is none of those — a plural form —
/// is dropped whole rather than half-read.
fn parse(source: &'static str) -> Contexts {
    let mut contexts = Contexts::new();
    let mut entry = Entry::default();
    let mut field = Field::None;

    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some(rest) = line.strip_prefix("msgctxt") {
            entry.finish(&mut contexts);
            field = Field::Context;
            entry.context = quoted(rest).map(unescape);
        } else if let Some(rest) = line.strip_prefix("msgid") {
            // A `msgid` completes its `msgctxt`; only one that follows a whole
            // entry begins the next.
            if entry.msgid.is_some() {
                entry.finish(&mut contexts);
            }

            field = Field::Id;
            entry.msgid = quoted(rest).map(unescape);
        } else if let Some(rest) = line.strip_prefix("msgstr") {
            field = Field::Str;
            entry.msgstr = quoted(rest).map(unescape);
        } else if let Some(text) = quoted(line)
            && let Some(current) = entry.field_mut(field)
        {
            append(current, unescape(text));
        }
    }

    entry.finish(&mut contexts);

    contexts
}

/// Which of an entry's three strings the next `"…"` line continues.
#[derive(Clone, Copy)]
enum Field {
    None,
    Context,
    Id,
    Str,
}

/// The `.po` entry being read.
#[derive(Default)]
struct Entry {
    context: Option<Cow<'static, str>>,
    msgid: Option<Cow<'static, str>>,
    msgstr: Option<Cow<'static, str>>,
}

impl Entry {
    fn field_mut(&mut self, field: Field) -> Option<&mut Cow<'static, str>> {
        match field {
            Field::Context => self.context.as_mut(),
            Field::Id => self.msgid.as_mut(),
            Field::Str => self.msgstr.as_mut(),
            Field::None => None,
        }
    }

    /// Stores the entry if a lookup could answer with it, and empties it for the
    /// one after.
    fn finish(&mut self, contexts: &mut Contexts) {
        let msgid = self.msgid.take();
        let msgstr = self.msgstr.take();
        let context = self.context.take().unwrap_or_default();

        if let (Some(msgid), Some(msgstr)) = (msgid, msgstr)
            && !msgid.is_empty()
            && !msgstr.is_empty()
        {
            contexts.entry(context).or_default().insert(msgid, msgstr);
        }
    }
}

/// The text between a `.po` line's quotes, if the line carries a quoted string at
/// all.
fn quoted(rest: &'static str) -> Option<&'static str> {
    rest.trim_start().strip_prefix('"')?.strip_suffix('"')
}

/// A `.po` string with its escapes resolved.
///
/// The catalogues' own text is borrowed from the embedded file; only a string
/// that actually carries an escape is copied.
fn unescape(raw: &'static str) -> Cow<'static, str> {
    if !raw.contains('\\') {
        return Cow::Borrowed(raw);
    }

    let mut text = String::with_capacity(raw.len());
    let mut characters = raw.chars();

    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }

        match characters.next() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            // `\"` and `\\`, and the escapes gettext leaves alone, which it
            // reads as the character itself.
            Some(escaped) => text.push(escaped),
            None => text.push('\\'),
        }
    }

    Cow::Owned(text)
}

/// Appends a continuation line's text to the string it continues.
fn append(field: &mut Cow<'static, str>, addition: Cow<'static, str>) {
    match field {
        Cow::Owned(text) => text.push_str(&addition),
        Cow::Borrowed(text) => {
            let mut joined = String::with_capacity(text.len() + addition.len());
            joined.push_str(text);
            joined.push_str(&addition);
            *field = Cow::Owned(joined);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CATALOGUES, Catalog, FALLBACK, choose, fill, parse};

    /// The forms GNU gettext writes and the twelve catalogues do not happen to
    /// exercise: a continuation line, an escape, an untranslated entry and the
    /// header.
    const FIXTURE: &str = r#"# Conic Launcher
msgid ""
msgstr ""
"Language: de_DE\n"
"Content-Type: text/plain; charset=UTF-8\n"

#: ui
msgctxt "Ctx"
msgid "short"
msgstr "kurz"

msgctxt "Ctx"
msgid "wrapped over "
"two lines"
msgstr "über zwei "
"Zeilen umbrochen"

msgctxt "Ctx"
msgid "quote \" and backslash \\"
msgstr "Anführungszeichen \" und Backslash \\"

msgctxt "Ctx"
msgid "untranslated"
msgstr ""
"#;

    #[test]
    fn parsing_reads_continuations_escapes_and_drops_what_a_lookup_cannot_answer() {
        let contexts = parse(FIXTURE);
        let ctx = &contexts["Ctx"];

        assert_eq!(ctx["short"], "kurz");
        assert_eq!(ctx["wrapped over two lines"], "über zwei Zeilen umbrochen");
        assert_eq!(
            ctx["quote \" and backslash \\"],
            "Anführungszeichen \" und Backslash \\"
        );
        assert!(!ctx.contains_key("untranslated"));
        // The header is a `msgid ""`, which is no sentence.
        assert!(!contexts.contains_key(""));
    }

    #[test]
    fn a_catalogue_answers_in_its_own_language() {
        assert_eq!(Catalog::load("zh_CN").t("TitleBar", "Settings"), "设置");
        assert_eq!(Catalog::load("ja_JP").t("TitleBar", "Settings"), "設定");
        assert_eq!(
            Catalog::load("de_DE").t("TitleBar", "Settings"),
            "Einstellungen"
        );
        assert_eq!(
            Catalog::load(FALLBACK).t("TitleBar", "Settings"),
            "Settings"
        );
    }

    #[test]
    fn a_catalogue_loads_from_the_code_config_stores_as_well_as_from_its_name() {
        assert_eq!(Catalog::load("zh_cn").t("TitleBar", "Settings"), "设置");
        assert_eq!(Catalog::load("zh-CN").t("TitleBar", "Settings"), "设置");
    }

    #[test]
    fn a_missing_sentence_falls_back_to_its_own_text() {
        let catalog = Catalog::load("zh_CN");

        assert_eq!(
            catalog.t("TitleBar", "No such sentence"),
            "No such sentence"
        );
        assert_eq!(catalog.t("NoSuchContext", "Settings"), "Settings");
    }

    #[test]
    fn an_unknown_language_loads_english() {
        assert_eq!(Catalog::load("tlh").t("TitleBar", "Settings"), "Settings");
        assert_eq!(Catalog::default().t("TitleBar", "Settings"), "Settings");
    }

    #[test]
    fn placeholders_take_the_arguments_in_order() {
        let zh = Catalog::load("zh_CN");
        let en = Catalog::load(FALLBACK);

        assert_eq!(
            zh.t_args("TaskText", "Importing {}", &[&"mymod"]),
            "正在导入 mymod"
        );
        assert_eq!(
            en.t_args("TaskText", "Importing {}", &[&"mymod"]),
            "Importing mymod"
        );
    }

    #[test]
    fn indexed_placeholders_let_a_catalogue_reorder_its_arguments() {
        let zh = Catalog::load("zh_CN");

        // `ui/globals/game.slint` passes a date as month, day, year; the German
        // and Chinese catalogues write the year first or last.
        assert_eq!(
            zh.t_args("GameTime", "{}/{}/{}", &[&5, &17, &2026]),
            "2026年5月17日"
        );
        assert_eq!(
            Catalog::load("de_DE").t_args("GameTime", "{}/{}/{}", &[&5, &17, &2026]),
            "17.5.2026"
        );
        assert_eq!(
            Catalog::load(FALLBACK).t_args("GameTime", "{}/{}/{}", &[&5, &17, &2026]),
            "5/17/2026"
        );
    }

    #[test]
    fn a_placeholder_with_no_argument_behind_it_is_left_as_written() {
        let zh = Catalog::load("zh_CN");

        assert_eq!(zh.t_args("TaskText", "Importing {}", &[]), "正在导入 {}");
        assert_eq!(zh.t_args("GameTime", "{}/{}", &[&5]), "5月{1}日");
    }

    #[test]
    fn a_brace_that_is_not_a_placeholder_is_kept() {
        assert_eq!(fill("50% {not one} of it", &[&"x"]), "50% {not one} of it");
        assert_eq!(fill("a } b {", &[]), "a } b {");
        assert_eq!(fill("{0} and {}", &[&"a", &"b"]), "a and b");
    }

    #[test]
    fn every_catalogue_is_reachable_under_both_of_its_names() {
        for catalogue in &CATALOGUES {
            assert_eq!(choose(catalogue.code, None, ""), catalogue.name);
            assert_eq!(
                choose(&catalogue.name.to_ascii_lowercase(), None, ""),
                catalogue.name
            );
        }
    }

    #[test]
    fn the_override_wins_then_the_setting_then_the_system() {
        assert_eq!(choose("de_de", Some("ja_JP"), "zh_cn"), "ja_JP");
        assert_eq!(choose("de_de", None, "zh_cn"), "de_DE");
        // An empty setting follows the system's locale.
        assert_eq!(choose("", None, "zh_cn"), "zh_CN");
        // …and neither an unknown override nor an unknown setting has a catalogue.
        assert_eq!(choose("tlh", Some("tlh"), "zh_cn"), FALLBACK);
        assert_eq!(choose("tlh", None, "tlh"), FALLBACK);
    }
}
