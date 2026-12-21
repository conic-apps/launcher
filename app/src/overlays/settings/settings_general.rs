// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-general.slint`: language, updates and the three data
//! roots.
//!
//! The `.slint` reads `AppConfig` and `Navigation` directly; the port takes the
//! same values as [`GeneralConfig`] and reports what it changed as its own
//! [`Message`]. `AppConfig.changed()` is the caller's: every save goes through
//! one place.

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::controls::dropdown::{
    DropdownAction, DropdownOption, DropdownSelect,
};
use crate::graphics::widgets::{Select, SettingCollapse, SettingGroup, SettingItem};

/// The `Dropdown.owner` of the language picker.
pub const LANGUAGE_DROPDOWN: &str = "settings-language";

/// The section's `padding-left`/`padding-right` and its `spacing: 16px`.
const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

/// `@tr("Language")`, `@tr("Auto update")`, `@tr("Update channel")` and
/// `@tr("Open setup wizard")`.
fn language() -> &'static str {
    crate::i18n::settings::settings_general::language()
}
fn auto_update() -> &'static str {
    crate::i18n::settings::settings_general::auto_update()
}
fn update_channel() -> &'static str {
    crate::i18n::settings::settings_general::update_channel()
}
fn open_setup_wizard() -> &'static str {
    crate::i18n::settings::settings_general::open_setup_wizard()
}

/// `@tr("Updates are provided by your package manager")`.
fn package_manager() -> &'static str {
    crate::i18n::settings::settings_general::updates_are_provided_by_your_package_manager()
}

/// `@tr("Controls how frequently the launcher receives updates")`.
fn channel_description() -> &'static str {
    crate::i18n::settings::settings_general::controls_how_frequently_the_launcher_receives_updates()
}

/// `@tr("Follow system")`.
fn follow_system() -> &'static str {
    crate::i18n::settings::settings_general::follow_system()
}

/// `@tr("Data storage")`, and the three roots under it.
fn data_storage() -> &'static str {
    crate::i18n::settings::settings_general::data_storage()
}
fn launcher_data() -> &'static str {
    crate::i18n::settings::settings_general::launcher_data()
}
fn minecraft_install() -> &'static str {
    crate::i18n::settings::settings_general::minecraft_install()
}
fn instance_data() -> &'static str {
    crate::i18n::settings::settings_general::instances_and_game_data()
}

/// The language keys and their own names, in the `.slint` `options` order.
const LANGUAGE_KEYS: [(&str, &str); 12] = [
    ("en_us", "English"),
    ("zh_cn", "简体中文"),
    ("zh_tw", "繁體中文"),
    ("ja_jp", "日本語"),
    ("ko_kr", "한국어"),
    ("de_de", "Deutsch"),
    ("fr_fr", "Français"),
    ("es_es", "Español"),
    ("pt_br", "Português (Brasil)"),
    ("ru_ru", "Русский"),
    ("tr_tr", "Türkçe"),
    ("pl_pl", "Polski"),
];

/// The update channels `AppConfig.update-channel` picks between.
const CHANNELS: [&str; 2] = ["stable", "beta"];

/// The `AppConfig` keys this section reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct GeneralConfig<'a> {
    pub language: &'a str,
    /// Whether this install updates itself at all; a package-manager install
    /// does not.
    pub update_self_updating: bool,
    pub auto_update: bool,
    pub update_channel: &'a str,
    pub launcher_location: &'a str,
    pub minecraft_location: &'a str,
    pub instances_location: &'a str,
}

/// The `.slint`'s option tables, materialised once.
mod tables {
    use std::sync::OnceLock;

    use super::{CHANNELS, DropdownOption, LANGUAGE_KEYS, beta, beta_in, stable, stable_in};

    pub(super) fn languages() -> &'static [DropdownOption] {
        static TABLE: OnceLock<Vec<DropdownOption>> = OnceLock::new();

        TABLE.get_or_init(|| {
            LANGUAGE_KEYS
                .iter()
                .map(|(key, label)| DropdownOption {
                    key: (*key).to_owned(),
                    label: (*label).to_owned(),
                    icon: String::new(),
                })
                .collect()
        })
    }

    pub(super) fn language_keys() -> &'static [String] {
        static TABLE: OnceLock<Vec<String>> = OnceLock::new();

        TABLE.get_or_init(|| {
            LANGUAGE_KEYS
                .iter()
                .map(|(key, _)| (*key).to_owned())
                .collect()
        })
    }

    pub(super) fn channels() -> &'static [String] {
        static TABLE: OnceLock<Vec<String>> = OnceLock::new();

        TABLE.get_or_init(|| CHANNELS.iter().map(|name| (*name).to_owned()).collect())
    }

    pub(super) fn channel_names() -> &'static [String] {
        use crate::i18n::Lang;

        static TABLES: OnceLock<[Vec<String>; Lang::COUNT]> = OnceLock::new();

        let tables = TABLES.get_or_init(|| {
            std::array::from_fn(|index| {
                let lang = Lang::ALL[index];

                CHANNELS
                    .iter()
                    .map(|name| match *name {
                        "beta" => beta_in(lang).to_owned(),
                        _ => stable_in(lang).to_owned(),
                    })
                    .collect()
            })
        });

        &tables[crate::i18n::active().index()]
    }
}

/// The language options, shared with the controller that fills the dropdown
/// global when its field opens.
pub fn language_options() -> &'static [DropdownOption] {
    tables::languages()
}

/// The general section of the settings drawer.
pub struct SettingsGeneral<'a> {
    config: GeneralConfig<'a>,
    /// The four tables, materialised once and held as `'static` slices: a `view`
    /// must borrow the tables and not the section, or a caller that builds a
    /// section per frame cannot mount what it returns.
    languages: &'static [DropdownOption],
    #[allow(dead_code)] // the language step owns the tiles; this is the drawer's copy
    language_keys: &'static [String],
    channels: &'static [String],
    channel_names: &'static [String],
    language_open: bool,
}

impl<'a> SettingsGeneral<'a> {
    pub fn new(config: GeneralConfig<'a>) -> Self {
        Self {
            config,
            languages: tables::languages(),
            language_keys: tables::language_keys(),
            channels: tables::channels(),
            channel_names: tables::channel_names(),
            language_open: false,
        }
    }

    /// `AppConfig`.
    pub fn config(mut self, config: GeneralConfig<'a>) -> Self {
        self.config = config;
        self
    }

    /// `is-open`: the app-root dropdown currently belongs to the language
    /// field, which turns its chevron over.
    pub fn language_open(mut self, language_open: bool) -> Self {
        self.language_open = language_open;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let language = SettingItem::new(tokens, language())
            .icon("language")
            .group_first(true)
            .trailing(
                DropdownSelect::new(tokens, self.languages, Message::LanguageDropdown)
                    .placeholder(follow_system())
                    .value(self.config.language)
                    .opened(self.language_open)
                    .view(),
            );

        let auto_update = SettingItem::new(tokens, auto_update())
            .description(if self.config.update_self_updating {
                ""
            } else {
                package_manager()
            })
            .item_disabled(!self.config.update_self_updating)
            .trailing(
                crate::graphics::widgets::Switch::new(tokens)
                    .checked(self.config.auto_update)
                    .on_toggle(Message::AutoUpdate(!self.config.auto_update)),
            );

        let channel = SettingItem::new(tokens, update_channel())
            .description(channel_description())
            .item_disabled(!self.config.auto_update || !self.config.update_self_updating)
            .trailing(
                Select::new(tokens, self.channels)
                    .display_name(self.channel_names)
                    .value(self.config.update_channel)
                    .on_selected(Message::UpdateChannel)
                    .view(),
            );

        let wizard = SettingItem::new(tokens, open_setup_wizard())
            .group_last(true)
            .navigable(true)
            .on_press(Message::OpenSetupWizard);

        let basics = SettingGroup::new(tokens, [language, auto_update, channel, wizard]);

        // These roots live outside `config.toml`, so changing one writes the
        // bootstrap file and asks for a restart.
        let storage = SettingCollapse::new(tokens, data_storage())
            .push(
                SettingItem::new(tokens, launcher_data())
                    .description(self.config.launcher_location)
                    .description_lines(1)
                    .navigable(true)
                    .on_press(Message::PickDataLocation(DataRoot::Launcher)),
            )
            .push(
                SettingItem::new(tokens, minecraft_install())
                    .description(self.config.minecraft_location)
                    .description_lines(1)
                    .navigable(true)
                    .on_press(Message::PickDataLocation(DataRoot::Minecraft)),
            )
            .push(
                SettingItem::new(tokens, instance_data())
                    .description(self.config.instances_location)
                    .description_lines(1)
                    .group_last(true)
                    .navigable(true)
                    .on_press(Message::PickDataLocation(DataRoot::Instances)),
            );

        let section: Element<'_, Message> = basics.into();
        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(section)
            .push(Element::from(storage));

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

/// Which root a "pick a folder" row asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataRoot {
    Launcher,
    Minecraft,
    Instances,
}

impl DataRoot {
    /// The name `AppConfig.pick-data-location` takes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Launcher => "launcher",
            Self::Minecraft => "minecraft",
            Self::Instances => "instances",
        }
    }
}

/// `SettingsGeneral`'s callbacks, plus the two the `.slint` read off
/// `Navigation` and `AppConfig`.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `DropdownSelect.selected`: the new `AppConfig.language`, reported by the
    /// app-root list the field opened.
    Language(String),
    /// The language field's open/close press and its anchor.
    LanguageDropdown(DropdownAction),
    /// `Switch.toggled`, carrying the value the switch is being moved to.
    AutoUpdate(bool),
    /// `Select.selected`: `"stable"` or `"beta"`.
    UpdateChannel(String),
    /// `Navigation.navigate("setup")`.
    OpenSetupWizard,
    /// `AppConfig.pick-data-location(…)`.
    PickDataLocation(DataRoot),
}

/// `@tr("Stable")` and `@tr("Beta")`, the channel labels.
fn stable() -> &'static str {
    crate::i18n::settings::settings_general::stable()
}
fn beta() -> &'static str {
    crate::i18n::settings::settings_general::beta()
}
fn stable_in(lang: crate::i18n::Lang) -> &'static str {
    crate::i18n::settings::settings_general::stable_in(lang)
}
fn beta_in(lang: crate::i18n::Lang) -> &'static str {
    crate::i18n::settings::settings_general::beta_in(lang)
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{DataRoot, GeneralConfig, Message, SettingsGeneral};
    use crate::graphics::theme::Tokens;

    fn general() -> SettingsGeneral<'static> {
        SettingsGeneral::new(GeneralConfig {
            language: "zh_cn",
            update_self_updating: true,
            auto_update: true,
            update_channel: "beta",
            launcher_location: "/tmp/launcher",
            minecraft_location: "/tmp/minecraft",
            instances_location: "/tmp/instances",
        })
    }

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let general = general();
        let section: Element<'_, Message> = general.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The language keys are the ones `AppConfig.language` stores.
    #[test]
    fn the_language_options_are_the_config_keys() {
        let section = general();
        let keys: Vec<&str> = section
            .languages
            .iter()
            .map(|option| option.key.as_str())
            .collect();

        assert_eq!(keys[0], "en_us");
        assert_eq!(keys[11], "pl_pl");
        assert_eq!(section.languages.len(), 12);
    }

    /// A data root reports the name `pick-data-location` takes.
    #[test]
    fn a_data_root_names_itself() {
        assert_eq!(DataRoot::Launcher.as_str(), "launcher");
        assert_eq!(DataRoot::Minecraft.as_str(), "minecraft");
        assert_eq!(DataRoot::Instances.as_str(), "instances");
    }
}
