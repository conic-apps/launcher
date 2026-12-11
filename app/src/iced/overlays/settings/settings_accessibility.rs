// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-accessibility.slint`: the game-update reminder, the
//! launcher-language hand-off and the high-contrast switch.
//!
//! The `.slint` reads `AppConfig` and toggles `Theme.transitions-enabled` before
//! `AppConfig.changed()`; the port takes the values as [`AccessibilityConfig`]
//! and reports what changed. Arming the palette transition is the caller's,
//! because the tokens are read from the event loop that owns the theme.
//!
//! `@tr()` strings are the catalogue's source text, which is what the iced
//! frontend draws until an i18n runtime is chosen (`MIGRATION.md`, open
//! decisions).

use crate::iced_frontend::i18n::tr;

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::iced_frontend::graphics::components::{Select, SettingGroup, SettingItem, Switch};
use crate::iced_frontend::graphics::theme::Tokens;

/// The section's `padding-left`/`padding-right` and its `spacing: 16px`.
const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

fn accessibility() -> &'static str {
    tr("SettingsAccessibility", "Accessibility")
}

/// `@tr("Game update reminder")`, `@tr("Auto-change game language")` and its
/// description.
fn game_update_reminder() -> &'static str {
    tr("SettingsAccessibility", "Game update reminder")
}
fn auto_game_lang() -> &'static str {
    tr("SettingsAccessibility", "Auto-change game language")
}
fn auto_game_lang_description() -> &'static str {
    tr(
        "SettingsAccessibility",
        "Set the game language to your launcher language on first launch",
    )
}

/// The second group's title, untranslated in the `.slint`.
const A11Y_GROUP: &str = "无障碍";

/// `@tr("High contrast mode")`.
fn high_contrast() -> &'static str {
    tr("SettingsAccessibility", "High contrast mode")
}

/// The `version-reminder` options, which are the values `AppConfig` stores.
const REMINDERS: [&str; 3] = ["off", "release", "all"];

/// The same three, as the select reads them.
fn reminder_names() -> [&'static str; 3] {
    [
        tr("SettingsAccessibility", "Off"),
        tr("SettingsAccessibility", "Release"),
        tr("SettingsAccessibility", "Release and snapshots"),
    ]
}

/// The `AppConfig` keys this section reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccessibilityConfig<'a> {
    /// `"off"`, `"release"` or `"all"`.
    pub version_reminder: &'a str,
    pub auto_game_lang: bool,
    pub high_contrast: bool,
}

/// The `.slint`'s option tables, materialised once: `Select` and the dropdowns
/// take slices, and a slice owned by a per-frame struct would tie every element to
/// it.
mod tables {
    use std::sync::OnceLock;

    use super::REMINDERS;

    pub(super) fn reminders() -> &'static [String] {
        static TABLE: OnceLock<Vec<String>> = OnceLock::new();

        TABLE.get_or_init(|| REMINDERS.iter().map(|name| (*name).to_owned()).collect())
    }

    pub(super) fn reminder_names() -> &'static [String] {
        static TABLE: OnceLock<Vec<String>> = OnceLock::new();

        TABLE.get_or_init(|| {
            super::reminder_names()
                .iter()
                .map(|name| (*name).to_owned())
                .collect()
        })
    }
}

/// The accessibility section of the settings drawer.
pub struct SettingsAccessibility<'a> {
    config: AccessibilityConfig<'a>,
    /// `REMINDERS` and `reminder_names()`, materialised once. Held as `'static`
    /// slices rather than owned vectors so a `view` borrows the tables and not the
    /// section: a caller that builds a section per frame can then mount the
    /// element it returns.
    reminders: &'static [String],
    reminder_names: &'static [String],
}

impl<'a> SettingsAccessibility<'a> {
    pub fn new(config: AccessibilityConfig<'a>) -> Self {
        Self {
            config,
            reminders: tables::reminders(),
            reminder_names: tables::reminder_names(),
        }
    }

    /// `AppConfig`.
    pub fn config(mut self, config: AccessibilityConfig<'a>) -> Self {
        self.config = config;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let reminder = SettingItem::new(tokens, game_update_reminder())
            .group_first(true)
            .trailing(
                Select::new(tokens, self.reminders)
                    .display_name(self.reminder_names)
                    .value(self.config.version_reminder)
                    .on_selected(Message::VersionReminder)
                    .view(),
            );

        let auto_game_lang = SettingItem::new(tokens, auto_game_lang())
            .description(auto_game_lang_description())
            .group_last(true)
            .trailing(
                Switch::new(tokens)
                    .checked(self.config.auto_game_lang)
                    .on_toggle(Message::AutoGameLang(!self.config.auto_game_lang)),
            );

        let language = SettingGroup::new(tokens, [reminder, auto_game_lang]).title(accessibility());

        let contrast = SettingGroup::new(
            tokens,
            [SettingItem::new(tokens, high_contrast())
                .icon("contrast")
                .group_first(true)
                .group_last(true)
                .trailing(
                    Switch::new(tokens)
                        .checked(self.config.high_contrast)
                        .on_toggle(Message::HighContrast(!self.config.high_contrast)),
                )],
        )
        .title(A11Y_GROUP);

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(language))
            .push(Element::from(contrast));

        container(rows)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: SECTION_INSET,
                bottom: 0.0,
                left: SECTION_INSET,
            })
            .into()
    }
}

/// `SettingsAccessibility`'s callbacks, each carrying the value the control is
/// being moved to. Every one of them is followed by `AppConfig.changed()`, which
/// is the caller's save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `Select.selected`: the new `AppConfig.version-reminder`.
    VersionReminder(String),
    /// `Switch.toggled`: `AppConfig.auto-game-lang`.
    AutoGameLang(bool),
    /// `Switch.toggled`: `AppConfig.high-contrast`, which also arms the palette
    /// transition.
    HighContrast(bool),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AccessibilityConfig, Message, SettingsAccessibility};
    use crate::iced_frontend::graphics::theme::Tokens;

    fn accessibility() -> SettingsAccessibility<'static> {
        SettingsAccessibility::new(AccessibilityConfig {
            version_reminder: "release",
            auto_game_lang: true,
            high_contrast: false,
        })
    }

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let accessibility = accessibility();
        let section: Element<'_, Message> = accessibility.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The reminder options are the three `AppConfig` stores.
    #[test]
    fn the_reminder_options_are_the_config_values() {
        let section = accessibility();

        assert_eq!(section.reminders, ["off", "release", "all"]);
        assert_eq!(
            section.reminder_names,
            ["Off", "Release", "Release and snapshots"]
        );
    }
}
