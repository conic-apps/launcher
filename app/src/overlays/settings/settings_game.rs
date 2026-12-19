// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-game.slint`: window size, memory and the advanced launch
//! options.
//!
//! The `.slint` reads `AppConfig` directly; the port takes the same values as
//! [`GameConfig`] and reports each change as its own [`Message`]. The two
//! `edited` callbacks that call `AppConfig.changed()` are the caller's save, as
//! is writing the value back.
//!
//! `reset` writes nine keys and saves once: the caller owns that, because it
//! owns the configuration.

use iced::widget::{Column, container, row, text};
use iced::{Element, Length, Padding, Pixels};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{Input, Select, SettingCollapse, SettingGroup, SettingItem, Switch};

/// The rows' `spacing: 16px`, and their default `padding-left/right: 8px`.
const SECTION_SPACING: f32 = 16.0;
const GROUP_INSET: f32 = 8.0;

/// `spacer-16`, `spacer-8` and `spacer-mb`: the gaps inside a row.
const SPACER_16: f32 = 16.0;
const SPACER_8: f32 = 8.0;

/// The `input-width: 100px` of the two size fields and of the heap field.
const FIELD_WIDTH: f32 = 100.0;

/// The `input-width: 260px` of every advanced field.
const ADVANCED_FIELD_WIDTH: f32 = 260.0;

/// The labels beside a field: `font-size: 12px`, at `transparentize(0.1)`.
const SIDE_LABEL_SIZE: f32 = 12.0;
const LABEL_ALPHA: f32 = 0.9;

/// `@tr("Basic settings")`.
fn group_basic() -> &'static str {
    crate::i18n::settings::settings_game::basic_settings()
}

/// `@tr("Game window size")`, `@tr("Quit launcher after launching game")`.
fn window_size() -> &'static str {
    crate::i18n::settings::settings_game::game_window_size()
}
fn quit_after_launch() -> &'static str {
    crate::i18n::settings::settings_game::quit_launcher_after_launching_game()
}

/// `@tr("Fullscreen")`.
fn fullscreen() -> &'static str {
    crate::i18n::settings::settings_game::fullscreen()
}

/// `@tr("W")` and `@tr("H")`, the two size fields' placeholders.
fn width_placeholder() -> &'static str {
    crate::i18n::settings::settings_game::w()
}
fn height_placeholder() -> &'static str {
    crate::i18n::settings::settings_game::h()
}

/// `@tr("Memory")`, `@tr("Auto-allocate memory")`,
/// `@tr("Manual memory allocation")` and its description.
fn memory() -> &'static str {
    crate::i18n::settings::settings_game::memory()
}
fn auto_memory() -> &'static str {
    crate::i18n::settings::settings_game::auto_allocate_memory()
}
fn manual_memory() -> &'static str {
    crate::i18n::settings::settings_game::manual_memory_allocation()
}
fn manual_memory_description() -> &'static str {
    crate::i18n::settings::settings_game::manually_set_the_maximum_java_heap_size()
}

/// `MB`, the unit label after the heap field.
const MEGABYTES: &str = "MB";

/// `@tr("Advanced launch options")`.
fn advanced() -> &'static str {
    crate::i18n::settings::settings_game::advanced_launch_options()
}

/// The advanced rows' titles and descriptions, in the `.slint` order.
fn gc() -> &'static str {
    crate::i18n::settings::settings_game::java_garbage_collector()
}
fn extra_jvm() -> &'static str {
    crate::i18n::settings::settings_game::extra_jvm_arguments()
}
fn extra_jvm_description() -> &'static str {
    crate::i18n::settings::settings_game::appended_after_default_jvm_arguments()
}
fn extra_mc() -> &'static str {
    crate::i18n::settings::settings_game::extra_game_arguments()
}
fn extra_mc_description() -> &'static str {
    crate::i18n::settings::settings_game::additional_arguments_for_the_game()
}
fn extra_class_paths() -> &'static str {
    crate::i18n::settings::settings_game::extra_class_paths()
}
fn extra_class_paths_description() -> &'static str {
    crate::i18n::settings::settings_game::separated_by_semicolons_on_windows_colons_on_other_systems(
    )
}
fn before_launch() -> &'static str {
    crate::i18n::settings::settings_game::execute_before_launch()
}
fn before_launch_description() -> &'static str {
    crate::i18n::settings::settings_game::added_before_the_launch_command()
}
fn wrap_command() -> &'static str {
    crate::i18n::settings::settings_game::wrap_command()
}
fn wrap_command_description() -> &'static str {
    crate::i18n::settings::settings_game::added_at_the_beginning_of_the_launch_command()
}
fn after_launch() -> &'static str {
    crate::i18n::settings::settings_game::execute_after_launch()
}
fn after_launch_description() -> &'static str {
    crate::i18n::settings::settings_game::added_at_the_end_of_the_launch_script()
}
fn ignore_certs() -> &'static str {
    crate::i18n::settings::settings_game::ignore_invalid_minecraft_certificates()
}
fn ignore_certs_description() -> &'static str {
    crate::i18n::settings::settings_game::adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments()
}
fn ignore_patches() -> &'static str {
    crate::i18n::settings::settings_game::ignore_patch_discrepancies()
}
fn ignore_patches_description() -> &'static str {
    crate::i18n::settings::settings_game::adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments()
}
fn skip_file_check() -> &'static str {
    crate::i18n::settings::settings_game::skip_game_file_check()
}

/// The four garbage collectors `AppConfig.gc` picks between; the labels are the
/// keys themselves.
const COLLECTORS: [&str; 4] = ["G1", "Z", "Parallel", "Serial"];

/// The `AppConfig` keys this section reads.
#[derive(Debug, Clone, Copy)]
pub struct GameConfig<'a> {
    pub launch_width: &'a str,
    pub launch_height: &'a str,
    pub launch_fullscreen: bool,
    pub quit_after_launch: bool,
    pub auto_memory: bool,
    pub max_memory: &'a str,
    pub gc: &'a str,
    pub extra_jvm_args: &'a str,
    pub extra_mc_args: &'a str,
    pub extra_class_paths: &'a str,
    pub before_launch: &'a str,
    pub wrap_command: &'a str,
    pub after_launch: &'a str,
    pub ignore_invalid_certs: bool,
    pub ignore_patch_discrepancies: bool,
    pub skip_file_check: bool,
}

impl Default for GameConfig<'_> {
    /// `LaunchConfig::default`, which is what the `.slint` compares against: the
    /// memory booleans on, 854x480, and `G1` as the collector — a section that
    /// matches it offers no reset.
    fn default() -> Self {
        Self {
            launch_width: "854",
            launch_height: "480",
            launch_fullscreen: false,
            quit_after_launch: false,
            auto_memory: true,
            max_memory: "2048",
            gc: "G1",
            extra_jvm_args: "",
            extra_mc_args: "",
            extra_class_paths: "",
            before_launch: "",
            wrap_command: "",
            after_launch: "",
            ignore_invalid_certs: false,
            ignore_patch_discrepancies: false,
            skip_file_check: false,
        }
    }
}

/// `COLLECTORS`, materialised once so a section borrows the table and not itself.
mod tables {
    use std::sync::OnceLock;

    use super::COLLECTORS;

    pub(super) fn collectors() -> &'static [String] {
        static TABLE: OnceLock<Vec<String>> = OnceLock::new();

        TABLE.get_or_init(|| COLLECTORS.iter().map(|name| (*name).to_owned()).collect())
    }
}

/// The launch section of the settings drawer.
pub struct SettingsGame<'a> {
    config: GameConfig<'a>,
    group_inset: f32,
    /// `COLLECTORS`, materialised once; see the note in `settings_accessibility`.
    collectors: &'static [String],
}

impl<'a> SettingsGame<'a> {
    pub fn new(config: GameConfig<'a>) -> Self {
        Self {
            config,
            group_inset: GROUP_INSET,
            collectors: tables::collectors(),
        }
    }

    /// `AppConfig`.
    pub fn config(mut self, config: GameConfig<'a>) -> Self {
        self.config = config;
        self
    }

    /// `group-inset`: the 8px each group carries, which the setup wizard drops
    /// by passing `0px`.
    pub fn group_inset(mut self, group_inset: f32) -> Self {
        self.group_inset = group_inset;
        self
    }

    /// `advanced-changed`: whether any advanced key differs from its default, so
    /// the reset button is worth showing.
    pub fn advanced_changed(&self) -> bool {
        self.config.gc != "G1"
            || !self.config.extra_jvm_args.is_empty()
            || !self.config.extra_mc_args.is_empty()
            || !self.config.extra_class_paths.is_empty()
            || !self.config.before_launch.is_empty()
            || !self.config.wrap_command.is_empty()
            || !self.config.after_launch.is_empty()
            || self.config.ignore_invalid_certs
            || self.config.ignore_patch_discrepancies
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let size_row = row![
            Input::new(tokens)
                .input_width(FIELD_WIDTH)
                .placeholder(width_placeholder())
                .number_only(true)
                .input_enabled(!self.config.launch_fullscreen)
                .value(self.config.launch_width)
                .on_input(Message::LaunchWidth)
                .view(),
            iced::widget::Space::new().width(Length::Fixed(SPACER_16)),
            Input::new(tokens)
                .input_width(FIELD_WIDTH)
                .placeholder(height_placeholder())
                .number_only(true)
                .input_enabled(!self.config.launch_fullscreen)
                .value(self.config.launch_height)
                .on_input(Message::LaunchHeight)
                .view(),
            iced::widget::Space::new().width(Length::Fixed(SPACER_8)),
            side_label(tokens, format!("{}: ", fullscreen())),
            Switch::new(tokens)
                .checked(self.config.launch_fullscreen)
                .on_toggle(Message::LaunchFullscreen(!self.config.launch_fullscreen)),
        ]
        .align_y(iced::Alignment::Center);

        let basics = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, window_size())
                    .group_first(true)
                    .trailing(size_row),
                SettingItem::new(tokens, quit_after_launch())
                    .group_last(true)
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.quit_after_launch)
                            .on_toggle(Message::QuitAfterLaunch(!self.config.quit_after_launch)),
                    ),
            ],
        )
        .title(group_basic());

        let heap_row = row![
            Input::new(tokens)
                .input_width(FIELD_WIDTH)
                .number_only(true)
                .input_enabled(!self.config.auto_memory)
                .value(self.config.max_memory)
                .on_input(Message::MaxMemory)
                .view(),
            iced::widget::Space::new().width(Length::Fixed(SPACER_8)),
            side_label(tokens, MEGABYTES),
        ]
        .align_y(iced::Alignment::Center);

        let memory = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, auto_memory())
                    .group_first(true)
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.auto_memory)
                            .on_toggle(Message::AutoMemory(!self.config.auto_memory)),
                    ),
                SettingItem::new(tokens, manual_memory())
                    .description(manual_memory_description())
                    .group_last(true)
                    .item_disabled(self.config.auto_memory)
                    .trailing(heap_row),
            ],
        )
        .title(memory());

        let advanced = SettingCollapse::new(tokens, advanced())
            .resetable(self.advanced_changed())
            .on_reset(|| Message::ResetAdvanced)
            .push(
                SettingItem::new(tokens, gc()).trailing(
                    Select::new(tokens, self.collectors)
                        .display_name(self.collectors)
                        .value(self.config.gc)
                        .on_selected(Message::Gc)
                        .view(),
                ),
            )
            .push(advanced_text_row(
                tokens,
                extra_jvm(),
                extra_jvm_description(),
                self.config.extra_jvm_args,
                Message::ExtraJvmArgs,
            ))
            .push(advanced_text_row(
                tokens,
                extra_mc(),
                extra_mc_description(),
                self.config.extra_mc_args,
                Message::ExtraMcArgs,
            ))
            .push(advanced_text_row(
                tokens,
                extra_class_paths(),
                extra_class_paths_description(),
                self.config.extra_class_paths,
                Message::ExtraClassPaths,
            ))
            .push(advanced_text_row(
                tokens,
                before_launch(),
                before_launch_description(),
                self.config.before_launch,
                Message::BeforeLaunch,
            ))
            .push(advanced_text_row(
                tokens,
                wrap_command(),
                wrap_command_description(),
                self.config.wrap_command,
                Message::WrapCommand,
            ))
            .push(advanced_text_row(
                tokens,
                after_launch(),
                after_launch_description(),
                self.config.after_launch,
                Message::AfterLaunch,
            ))
            .push(
                SettingItem::new(tokens, ignore_certs())
                    .description(ignore_certs_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.ignore_invalid_certs)
                            .on_toggle(Message::IgnoreInvalidCerts(
                                !self.config.ignore_invalid_certs,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, ignore_patches())
                    .description(ignore_patches_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.ignore_patch_discrepancies)
                            .on_toggle(Message::IgnorePatchDiscrepancies(
                                !self.config.ignore_patch_discrepancies,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, skip_file_check())
                    .group_last(true)
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.skip_file_check)
                            .on_toggle(Message::SkipFileCheck(!self.config.skip_file_check)),
                    ),
            );

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(basics))
            .push(Element::from(memory))
            .push(Element::from(advanced));

        container(rows)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: self.group_inset,
                bottom: 0.0,
                left: self.group_inset,
            })
            .into()
    }
}

/// One advanced row: a title, its description and a 260px field.
fn advanced_text_row<'a, Message: Clone + 'a>(
    tokens: Tokens,
    title: &'a str,
    description: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
) -> SettingItem<'a, Message, iced::Renderer> {
    SettingItem::new(tokens, title)
        .description(description)
        .trailing(
            Input::new(tokens)
                .input_width(ADVANCED_FIELD_WIDTH)
                .value(value)
                .on_input(on_input)
                .view(),
        )
}

/// The small label beside a field: `font-size: 12px`, `transparentize(0.1)`.
fn side_label<'a, Message: 'a>(
    tokens: Tokens,
    label: impl Into<std::borrow::Cow<'a, str>>,
) -> Element<'a, Message> {
    text(label.into())
        .size(Pixels(SIDE_LABEL_SIZE))
        .line_height(1.0)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, LABEL_ALPHA))
        .into()
}

fn fade(mut color: iced::Color, alpha: f32) -> iced::Color {
    color.a = alpha;
    color
}

/// `SettingsGame`'s callbacks: every `changed()` the `.slint` fires is the
/// caller's, and each field reports the value it is moving to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    LaunchWidth(String),
    LaunchHeight(String),
    LaunchFullscreen(bool),
    QuitAfterLaunch(bool),
    AutoMemory(bool),
    MaxMemory(String),
    Gc(String),
    ExtraJvmArgs(String),
    ExtraMcArgs(String),
    ExtraClassPaths(String),
    BeforeLaunch(String),
    WrapCommand(String),
    AfterLaunch(String),
    IgnoreInvalidCerts(bool),
    IgnorePatchDiscrepancies(bool),
    SkipFileCheck(bool),
    /// `reset`: nine keys go back to their defaults in one save.
    ResetAdvanced,
}

#[cfg(test)]
mod tests {
    use super::{GameConfig, Message, SettingsGame};
    use crate::graphics::theme::Tokens;

    fn game() -> SettingsGame<'static> {
        SettingsGame::new(GameConfig {
            launch_width: "854",
            launch_height: "480",
            gc: "G1",
            skip_file_check: true,
            ..GameConfig::default()
        })
    }

    /// Every advanced key at its default draws no reset button.
    #[test]
    fn the_reset_button_shows_only_when_an_advanced_key_has_moved() {
        assert!(!game().advanced_changed());

        let edited = SettingsGame::new(GameConfig {
            extra_jvm_args: "-Xss4M",
            ..GameConfig::default()
        });
        assert!(edited.advanced_changed());

        let collector = SettingsGame::new(GameConfig {
            gc: "Z",
            ..GameConfig::default()
        });
        assert!(collector.advanced_changed());
    }

    /// The setup wizard drops the drawer's 8px inset; passing `0px` closes the
    /// section up to its group.
    #[test]
    fn the_group_inset_can_be_dropped() {
        let section = game().group_inset(0.0);
        assert!((section.group_inset - 0.0).abs() < f32::EPSILON);

        let section: iced::Element<'_, Message> = section.view(Tokens::default());
        assert_eq!(section.as_widget().size_hint().width, iced::Length::Fill);
    }

    /// `skip-file-check` is not part of `advanced-changed`, so a section that
    /// only moved it still offers no reset.
    #[test]
    fn skipping_the_file_check_is_not_an_advanced_change() {
        let section = SettingsGame::new(GameConfig {
            skip_file_check: false,
            ..GameConfig::default()
        });

        assert!(!section.advanced_changed());
    }
}
