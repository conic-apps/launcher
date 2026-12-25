// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The game-update reminder, the launcher-language hand-off and the
//! high-contrast switch.
//!
//! The view takes values as [`AccessibilityConfig`] and reports changes as
//! [`Message`]. Arming the palette transition is the caller's.

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{Select, SettingGroup, SettingItem, Switch};

const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

fn accessibility() -> &'static str {
    crate::i18n::settings::accessibility::accessibility()
}

fn game_update_reminder() -> &'static str {
    crate::i18n::settings::accessibility::game_update_reminder()
}
fn auto_game_lang() -> &'static str {
    crate::i18n::settings::accessibility::auto_change_game_language()
}
fn auto_game_lang_description() -> &'static str {
    crate::i18n::settings::accessibility::set_the_game_language_to_your_launcher_language_on_first_launch()
}

/// The second group's title, left untranslated.
const A11Y_GROUP: &str = "无障碍";

fn high_contrast() -> &'static str {
    crate::i18n::settings::accessibility::high_contrast_mode()
}

/// The reminder options the picker offers.
const REMINDERS: [config::VersionReminder; 3] = [
    config::VersionReminder::Off,
    config::VersionReminder::Release,
    config::VersionReminder::All,
];

#[derive(Debug, Clone, Copy, Default)]
pub struct AccessibilityConfig {
    pub version_reminder: config::VersionReminder,
    pub auto_game_lang: bool,
    pub high_contrast: bool,
}

mod tables {
    use std::sync::OnceLock;

    use super::REMINDERS;

    pub(super) fn reminders() -> &'static [String] {
        static TABLE: OnceLock<Vec<String>> = OnceLock::new();

        TABLE.get_or_init(|| {
            REMINDERS
                .iter()
                .map(|reminder| reminder.as_str().to_owned())
                .collect()
        })
    }

    pub(super) fn reminder_names() -> &'static [String] {
        static TABLES: OnceLock<[OnceLock<Vec<String>>; crate::i18n::Lang::COUNT]> =
            OnceLock::new();

        let tables = TABLES.get_or_init(|| std::array::from_fn(|_| OnceLock::new()));

        tables[crate::i18n::active().index()].get_or_init(|| {
            vec![
                crate::i18n::settings::accessibility::off().to_owned(),
                crate::i18n::settings::accessibility::release().to_owned(),
                crate::i18n::settings::accessibility::release_and_snapshots().to_owned(),
            ]
        })
    }
}

/// The accessibility section of the settings drawer.
pub struct SettingsAccessibility {
    config: AccessibilityConfig,
    /// Held as `'static` slices so a `view` borrows the tables and not the
    /// section, which lets a caller build the section per frame.
    reminders: &'static [String],
    reminder_names: &'static [String],
}

impl SettingsAccessibility {
    pub fn new(config: AccessibilityConfig) -> Self {
        Self {
            config,
            reminders: tables::reminders(),
            reminder_names: tables::reminder_names(),
        }
    }

    pub fn config(mut self, config: AccessibilityConfig) -> Self {
        self.config = config;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let reminder = SettingItem::new(tokens, game_update_reminder())
            .group_first(true)
            .trailing(
                Select::new(tokens, self.reminders)
                    .display_name(self.reminder_names)
                    .value(self.config.version_reminder.as_str())
                    .on_selected(|key| {
                        Message::VersionReminder(config::VersionReminder::from_slug(&key))
                    })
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    VersionReminder(config::VersionReminder),
    AutoGameLang(bool),
    /// Also arms the palette transition.
    HighContrast(bool),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AccessibilityConfig, Message, SettingsAccessibility};
    use crate::graphics::theme::Tokens;

    fn accessibility() -> SettingsAccessibility {
        SettingsAccessibility::new(AccessibilityConfig {
            version_reminder: config::VersionReminder::Release,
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

    /// The reminder options are the three stored values.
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
