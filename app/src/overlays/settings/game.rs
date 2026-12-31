// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Window size, memory and the advanced launch options.
//!
//! The view takes values as [`GameConfig`] and reports changes as [`Message`];
//! the caller writes them back and owns the save.

use iced::widget::{Column, container, row, text};
use iced::{Element, Length, Padding, Pixels};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{Input, Select, SettingCollapse, SettingGroup, SettingItem, Switch};
use crate::localization::settings::game;
use crate::services::config::{gc_from_str, gc_to_str};
use instance::GC;

const SECTION_SPACING: f32 = 16.0;
const GROUP_INSET: f32 = 8.0;

const SPACER_16: f32 = 16.0;
const SPACER_8: f32 = 8.0;

const FIELD_WIDTH: f32 = 100.0;

const ADVANCED_FIELD_WIDTH: f32 = 260.0;

const SIDE_LABEL_SIZE: f32 = 12.0;
const LABEL_ALPHA: f32 = 0.9;

/// The four garbage collectors, whose labels are the keys themselves.
const COLLECTORS: [&str; 4] = ["G1", "Z", "Parallel", "Serial"];

#[derive(Debug, Clone, Copy)]
pub struct GameConfig<'a> {
    pub launch_width: &'a str,
    pub launch_height: &'a str,
    pub launch_fullscreen: bool,
    pub quit_after_launch: bool,
    pub auto_memory: bool,
    pub max_memory: &'a str,
    pub gc: GC,
    pub extra_jvm_args: &'a str,
    pub extra_mc_args: &'a str,
    pub extra_class_paths: &'a str,
    pub before_launch: &'a str,
    pub wrap_command: &'a str,
    pub after_launch: &'a str,
    pub ignore_invalid_certs: bool,
    pub ignore_patch_discrepancies: bool,
    pub skip_file_check: bool,
    pub disable_auto_lwjgl_patch: bool,
    pub use_system_glfw: bool,
    pub use_system_openal: bool,
    pub custom_native_library_dir: &'a str,
}

impl Default for GameConfig<'_> {
    /// The memory booleans on, 854x480, and `G1` as the collector.
    fn default() -> Self {
        Self {
            launch_width: "854",
            launch_height: "480",
            launch_fullscreen: false,
            quit_after_launch: false,
            auto_memory: true,
            max_memory: "2048",
            gc: GC::G1,
            extra_jvm_args: "",
            extra_mc_args: "",
            extra_class_paths: "",
            before_launch: "",
            wrap_command: "",
            after_launch: "",
            ignore_invalid_certs: false,
            ignore_patch_discrepancies: false,
            skip_file_check: false,
            disable_auto_lwjgl_patch: false,
            use_system_glfw: false,
            use_system_openal: false,
            custom_native_library_dir: "",
        }
    }
}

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

    /// The inset each group carries; the setup wizard drops it by passing `0.0`.
    pub fn group_inset(mut self, group_inset: f32) -> Self {
        self.group_inset = group_inset;
        self
    }

    /// Whether any advanced key differs from its default, so the reset button
    /// is worth showing.
    pub fn advanced_changed(&self) -> bool {
        self.config.gc != GC::G1
            || !self.config.extra_jvm_args.is_empty()
            || !self.config.extra_mc_args.is_empty()
            || !self.config.extra_class_paths.is_empty()
            || !self.config.before_launch.is_empty()
            || !self.config.wrap_command.is_empty()
            || !self.config.after_launch.is_empty()
            || self.config.ignore_invalid_certs
            || self.config.ignore_patch_discrepancies
            || self.config.disable_auto_lwjgl_patch
            || self.config.use_system_glfw
            || self.config.use_system_openal
            || !self.config.custom_native_library_dir.is_empty()
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let size_row = row![
            Input::new(tokens)
                .input_width(FIELD_WIDTH)
                .placeholder(game::w())
                .number_only(true)
                .input_enabled(!self.config.launch_fullscreen)
                .value(self.config.launch_width)
                .on_input(Message::LaunchWidth)
                .view(),
            iced::widget::Space::new().width(Length::Fixed(SPACER_16)),
            Input::new(tokens)
                .input_width(FIELD_WIDTH)
                .placeholder(game::h())
                .number_only(true)
                .input_enabled(!self.config.launch_fullscreen)
                .value(self.config.launch_height)
                .on_input(Message::LaunchHeight)
                .view(),
            iced::widget::Space::new().width(Length::Fixed(SPACER_8)),
            side_label(tokens, format!("{}: ", game::fullscreen())),
            Switch::new(tokens)
                .checked(self.config.launch_fullscreen)
                .on_toggle(Message::LaunchFullscreen(!self.config.launch_fullscreen)),
        ]
        .align_y(iced::Alignment::Center);

        let basics = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, game::game_window_size())
                    .group_first(true)
                    .trailing(size_row),
                SettingItem::new(tokens, game::quit_launcher_after_launching_game())
                    .group_last(true)
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.quit_after_launch)
                            .on_toggle(Message::QuitAfterLaunch(!self.config.quit_after_launch)),
                    ),
            ],
        )
        .title(game::basic_settings());

        let heap_row = row![
            Input::new(tokens)
                .input_width(FIELD_WIDTH)
                .number_only(true)
                .input_enabled(!self.config.auto_memory)
                .value(self.config.max_memory)
                .on_input(Message::MaxMemory)
                .view(),
            iced::widget::Space::new().width(Length::Fixed(SPACER_8)),
            side_label(tokens, "MB"),
        ]
        .align_y(iced::Alignment::Center);

        let memory = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, game::auto_allocate_memory())
                    .group_first(true)
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.auto_memory)
                            .on_toggle(Message::AutoMemory(!self.config.auto_memory)),
                    ),
                SettingItem::new(tokens, game::manual_memory_allocation())
                    .description(game::manually_set_the_maximum_java_heap_size())
                    .group_last(true)
                    .item_disabled(self.config.auto_memory)
                    .trailing(heap_row),
            ],
        )
        .title(game::memory());

        let advanced = SettingCollapse::new(tokens, game::advanced_launch_options())
            .resetable(self.advanced_changed())
            .on_reset(|| Message::ResetAdvanced)
            .push(
                SettingItem::new(tokens, game::java_garbage_collector()).trailing(
                    Select::new(tokens, self.collectors)
                        .display_name(self.collectors)
                        .value(gc_to_str(&self.config.gc))
                        .on_selected(|name| Message::Gc(gc_from_str(&name)))
                        .view(),
                ),
            )
            .push(advanced_text_row(
                tokens,
                game::extra_jvm_arguments(),
                game::appended_after_default_jvm_arguments(),
                self.config.extra_jvm_args,
                Message::ExtraJvmArgs,
            ))
            .push(advanced_text_row(
                tokens,
                game::extra_game_arguments(),
                game::additional_arguments_for_the_game(),
                self.config.extra_mc_args,
                Message::ExtraMcArgs,
            ))
            .push(advanced_text_row(
                tokens,
                game::extra_class_paths(),
                game::separated_by_semicolons_on_windows_colons_on_other_systems(),
                self.config.extra_class_paths,
                Message::ExtraClassPaths,
            ))
            .push(advanced_text_row(
                tokens,
                game::execute_before_launch(),
                game::added_before_the_launch_command(),
                self.config.before_launch,
                Message::BeforeLaunch,
            ))
            .push(advanced_text_row(
                tokens,
                game::wrap_command(),
                game::added_at_the_beginning_of_the_launch_command(),
                self.config.wrap_command,
                Message::WrapCommand,
            ))
            .push(advanced_text_row(
                tokens,
                game::execute_after_launch(),
                game::added_at_the_end_of_the_launch_script(),
                self.config.after_launch,
                Message::AfterLaunch,
            ))
            .push(
                SettingItem::new(tokens, game::ignore_invalid_minecraft_certificates())
                    .description(
                        game::adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments(),
                    )
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.ignore_invalid_certs)
                            .on_toggle(Message::IgnoreInvalidCerts(
                                !self.config.ignore_invalid_certs,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, game::ignore_patch_discrepancies())
                    .description(game::adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments())
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.ignore_patch_discrepancies)
                            .on_toggle(Message::IgnorePatchDiscrepancies(
                                !self.config.ignore_patch_discrepancies,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, game::use_system_glfw())
                    .description(game::use_system_glfw_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.use_system_glfw)
                            .on_toggle(Message::UseSystemGlfw(!self.config.use_system_glfw)),
                    ),
            )
            .push(
                SettingItem::new(tokens, game::use_system_openal())
                    .description(game::use_system_openal_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.use_system_openal)
                            .on_toggle(Message::UseSystemOpenal(!self.config.use_system_openal)),
                    ),
            )
            .push(advanced_text_row(
                tokens,
                game::custom_native_library_dir(),
                game::custom_native_library_dir_description(),
                self.config.custom_native_library_dir,
                Message::CustomNativeLibraryDir,
            ))
            .push(
                SettingItem::new(tokens, game::disable_auto_lwjgl_patch())
                    .description(game::disable_auto_lwjgl_patch_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(self.config.disable_auto_lwjgl_patch)
                            .on_toggle(Message::DisableAutoLwjglPatch(
                                !self.config.disable_auto_lwjgl_patch,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, game::skip_game_file_check())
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

/// One advanced row: a title, its description and a field.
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

/// The section's callbacks; each field reports the value it is moving to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    LaunchWidth(String),
    LaunchHeight(String),
    LaunchFullscreen(bool),
    QuitAfterLaunch(bool),
    AutoMemory(bool),
    MaxMemory(String),
    Gc(GC),
    ExtraJvmArgs(String),
    ExtraMcArgs(String),
    ExtraClassPaths(String),
    BeforeLaunch(String),
    WrapCommand(String),
    AfterLaunch(String),
    IgnoreInvalidCerts(bool),
    IgnorePatchDiscrepancies(bool),
    SkipFileCheck(bool),
    DisableAutoLwjglPatch(bool),
    UseSystemGlfw(bool),
    UseSystemOpenal(bool),
    CustomNativeLibraryDir(String),
    /// Resets every advanced launch key back to its default in one save.
    ResetAdvanced,
}

#[cfg(test)]
mod tests {
    use super::{GameConfig, SettingsGame};
    use instance::GC;

    fn game() -> SettingsGame<'static> {
        SettingsGame::new(GameConfig {
            launch_width: "854",
            launch_height: "480",
            gc: GC::G1,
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
            gc: GC::Z,
            ..GameConfig::default()
        });
        assert!(collector.advanced_changed());
    }
}
