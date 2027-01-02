// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The instance settings overlay: the instance card and the groups of rows under
//! it.
//!
//! The overlay takes values as [`InstanceSettingsConfig`] and reports edits as
//! [`Message`]; the caller saves them. The panel's size comes from the caller,
//! because a `view` cannot measure the window.

pub mod controller;

use iced::widget::{Column, Row, Space, container, text};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{
    AppIcon, Button, Input, InstanceCard, ModLoaderKind, ScrollView, Select, SettingCollapse,
    SettingGroup, SettingItem, SliderBar, Switch,
};
use crate::localization::instance_settings::instance_settings;
use crate::services::config::{gc_from_str, gc_to_str};
use instance::GC;

use std::sync::OnceLock;

const TITLE_BAR_HEIGHT: f32 = 52.0;
const TITLE_BAR_PADDING: f32 = 32.0;
const TITLE_BAR_GAP: f32 = 8.0;
const TITLE_ICON: f32 = 20.0;
const TITLE_SIZE: f32 = 16.0;

const INK_ALPHA: f32 = 0.9;
const INLINE_LABEL_SIZE: f32 = 12.0;

const GAP_BELOW_TITLE: f32 = 16.0;
const GAP_BODY_TOP: f32 = 4.0;
const GAP_BELOW_CARD: f32 = 12.0;
const GAP_BODY_BOTTOM: f32 = 16.0;

const BODY_INSET: f32 = 16.0;
const GROUP_INSET: f32 = 8.0;
const GROUP_SPACING: f32 = 16.0;

const CARD_HEIGHT: f32 = 60.0;
const CARD_INSET: f32 = 8.0;

const SMALL_INPUT: f32 = 100.0;
const WIDE_INPUT: f32 = 300.0;
const WIDE_GAP: f32 = 16.0;
const NARROW_GAP: f32 = 8.0;

const DARKNESS_MAX: i32 = 100;
const DARKNESS_STEP: i32 = 5;

/// The garbage-collector select's option keys.
const GC_OPTIONS: [&str; 4] = ["G1", "Z", "Parallel", "Serial"];

/// Numbers are text because the inputs edit text and the caller parses it back.
#[derive(Debug, Clone, Default)]
pub struct InstanceSettingsConfig<'a> {
    pub name: &'a str,
    pub name_editing: bool,
    pub loader: ModLoaderKind,
    pub minecraft_version: &'a str,
    pub has_background: bool,
    /// The instance's background picture, which `has_background` says whether to
    /// draw. The caller decodes it: iced reads a path, not a decoded image.
    pub background: Option<iced::advanced::image::Handle>,
    pub background_darkness: i32,
    pub use_as_launcher_background: bool,
    pub enable_specific: bool,
    pub width: &'a str,
    pub height: &'a str,
    pub fullscreen: bool,
    pub quit_after_launch: bool,
    pub skip_file_check: bool,
    pub auto_memory: bool,
    pub max_memory: &'a str,
    /// `None` when the instance never set its collector.
    pub gc: Option<GC>,
    pub extra_jvm_args: &'a str,
    pub extra_mc_args: &'a str,
    pub extra_class_paths: &'a str,
    pub before_launch: &'a str,
    pub wrap_command: &'a str,
    pub after_launch: &'a str,
    pub ignore_invalid_certs: bool,
    pub ignore_patch_discrepancies: bool,
    pub disable_auto_lwjgl_patch: bool,
    pub use_system_glfw: bool,
    pub use_system_openal: bool,
    pub custom_native_library_dir: &'a str,
    /// The launcher's own setting disables the two window-size inputs, not the
    /// instance's.
    pub launch_fullscreen: bool,
}

impl InstanceSettingsConfig<'_> {
    fn specific_enabled(&self) -> bool {
        self.enable_specific
    }

    /// A never-set collector reads as changed, since the default is `G1`.
    fn advanced_changed(&self) -> bool {
        self.gc != Some(GC::G1)
            || !self.extra_jvm_args.is_empty()
            || !self.extra_mc_args.is_empty()
            || !self.extra_class_paths.is_empty()
            || !self.before_launch.is_empty()
            || !self.wrap_command.is_empty()
            || !self.after_launch.is_empty()
            || self.ignore_invalid_certs
            || self.ignore_patch_discrepancies
            || self.disable_auto_lwjgl_patch
            || self.use_system_glfw
            || self.use_system_openal
            || !self.custom_native_library_dir.is_empty()
    }
}

/// The instance settings overlay's scrolling body.
#[derive(Debug, Clone, Default)]
pub struct InstanceSettings<'a> {
    config: InstanceSettingsConfig<'a>,
}

/// Built once because the select borrows the options for the element's lifetime.
fn gc_options() -> &'static [String] {
    static OPTIONS: OnceLock<Vec<String>> = OnceLock::new();

    OPTIONS.get_or_init(|| {
        GC_OPTIONS
            .iter()
            .map(|option| (*option).to_owned())
            .collect()
    })
}

impl<'a> InstanceSettings<'a> {
    /// Fills its host panel.
    pub fn new(config: InstanceSettingsConfig<'a>) -> Self {
        Self { config }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let mut ink = tokens.default_text_color;
        ink.a = INK_ALPHA;

        let title_bar = container(
            Row::new()
                .align_y(iced::Alignment::Center)
                .spacing(TITLE_BAR_GAP)
                .push(AppIcon::new(tokens, "settings").size(TITLE_ICON).view())
                .push(
                    text(instance_settings::instance_settings())
                        .size(TITLE_SIZE)
                        .font(tokens.body_font())
                        .color(ink),
                ),
        )
        .width(Length::Fill)
        .height(Length::Fixed(TITLE_BAR_HEIGHT))
        .padding(Padding::from([0.0, TITLE_BAR_PADDING]))
        .style(move |_| container::Style {
            background: Some(tokens.mantle.into()),
            ..container::Style::default()
        });

        // The card keeps its own box: a layout child carries an inset, and the
        // fixed height is what keeps the column measured.
        let card = InstanceCard::new(tokens)
            .name(self.config.name)
            .name_editable(true)
            .name_editing(self.config.name_editing)
            .loader(self.config.loader)
            .minecraft_version(self.config.minecraft_version)
            .has_background(self.config.has_background)
            .on_name_input(Message::NameChanged)
            .on_name_clicked(Message::NameEditStarted)
            .on_name_edited(Message::NameEdited);

        let card = match &self.config.background {
            Some(background) => card.card_background(background.clone()),
            None => card,
        };

        let card: Element<'a, Message> = card.view();

        let card_box = container(card)
            .width(Length::Fill)
            .height(Length::Fixed(CARD_HEIGHT))
            .padding(Padding::from([0.0, CARD_INSET]));

        let groups = Column::new()
            .width(Length::Fill)
            .spacing(GROUP_SPACING)
            .padding(Padding::from([0.0, GROUP_INSET]))
            .push(self.background_group(tokens))
            .push(self.minecraft_group(tokens))
            .push(self.specific_group(tokens))
            .push(self.launch_group(tokens))
            .push(self.memory_group(tokens))
            .push(self.advanced_group(tokens))
            .push(self.maintenance_group(tokens))
            .push(self.danger_group(tokens));

        let body = Column::new()
            .width(Length::Fill)
            .push(Space::new().height(Length::Fixed(GAP_BODY_TOP)))
            .push(card_box)
            .push(Space::new().height(Length::Fixed(GAP_BELOW_CARD)))
            .push(groups)
            .push(Space::new().height(Length::Fixed(GAP_BODY_BOTTOM)))
            .padding(Padding::from([0.0, BODY_INSET]));

        let content = Column::new()
            .width(Length::Fill)
            .push(title_bar)
            .push(Space::new().height(Length::Fixed(GAP_BELOW_TITLE)))
            .push(body);

        container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// The background group: the picker row, the dim slider and the launcher
    /// background switch, all inert until the instance has a picture.
    fn background_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;

        let mut pick = SettingItem::new(tokens, instance_settings::set_background_image())
            .icon("image")
            .group_first(true)
            // The chevron replaces the row's contents, so the button shows
            // exactly when the row is not navigable.
            .navigable(!config.has_background)
            .on_press(Message::PickBackground);

        if config.has_background {
            pick = pick.trailing(
                Button::new(tokens, instance_settings::remove_image())
                    .text_color(tokens.red)
                    .on_press(Message::RemoveBackground),
            );
        }

        let dim = SettingItem::new(tokens, instance_settings::background_dim())
            .description(format!("{}%", config.background_darkness))
            .item_disabled(!config.has_background)
            .trailing(
                SliderBar::new(tokens, Message::BackgroundDarknessChanged)
                    .max(DARKNESS_MAX)
                    .min(0)
                    .step(DARKNESS_STEP)
                    .slider_enabled(config.has_background)
                    .value(config.background_darkness),
            );

        let as_background = SettingItem::new(
            tokens,
            instance_settings::use_instance_background_as_launcher_background(),
        )
        .group_last(true)
        .item_disabled(!config.has_background)
        .trailing(
            Switch::new(tokens)
                .checked(config.use_as_launcher_background)
                .on_toggle(Message::UseAsLauncherBackgroundToggled(
                    !config.use_as_launcher_background,
                )),
        );

        SettingGroup::new(tokens, [pick, dim, as_background]).into()
    }

    /// The one row naming the Minecraft version. It is navigable but binds no
    /// handler: the row is a dead end.
    fn minecraft_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let row = SettingItem::new(tokens, "Minecraft")
            .group_first(true)
            .group_last(true)
            .icon("minecraft")
            .description(crate::localization::fill(
                instance_settings::selected(),
                &[&self.config.minecraft_version],
            ))
            .navigable(true);

        SettingGroup::new(tokens, [row]).into()
    }

    fn specific_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let enable = self.config.enable_specific;

        let row = SettingItem::new(
            tokens,
            instance_settings::enable_instance_specific_settings(),
        )
        .group_first(true)
        .group_last(true)
        .icon("settings")
        .trailing(
            Switch::new(tokens)
                .checked(enable)
                .on_toggle(Message::SpecificToggled(!enable)),
        );

        SettingGroup::new(tokens, [row]).into()
    }

    /// The launch options: window size, quit after launch, the file check.
    fn launch_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;
        let mut ink = tokens.default_text_color;
        ink.a = INK_ALPHA;

        let sizes = Row::new()
            .align_y(iced::Alignment::Center)
            .push(
                Input::new(tokens)
                    .input_width(SMALL_INPUT)
                    .placeholder(instance_settings::w())
                    .number_only(true)
                    // Disabled by the launcher's fullscreen setting, not the
                    // instance's.
                    .input_enabled(!config.launch_fullscreen)
                    .value(config.width)
                    .on_input(Message::WidthChanged)
                    .view(),
            )
            .push(Space::new().width(Length::Fixed(WIDE_GAP)))
            .push(
                Input::new(tokens)
                    .input_width(SMALL_INPUT)
                    .placeholder(instance_settings::h())
                    .number_only(true)
                    .input_enabled(!config.launch_fullscreen)
                    .value(config.height)
                    .on_input(Message::HeightChanged)
                    .view(),
            )
            .push(Space::new().width(Length::Fixed(NARROW_GAP)))
            .push(
                text(format!("{}:", instance_settings::fullscreen()))
                    .size(INLINE_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(ink),
            )
            .push(
                Switch::new(tokens)
                    .checked(config.fullscreen)
                    .on_toggle(Message::FullscreenToggled(!config.fullscreen)),
            );

        let window = SettingItem::new(tokens, instance_settings::window_size())
            .group_first(true)
            .description(instance_settings::initial_game_window_size())
            .trailing(sizes);

        let quit = SettingItem::new(
            tokens,
            instance_settings::quit_launcher_after_launching_game(),
        )
        .trailing(
            Switch::new(tokens)
                .checked(config.quit_after_launch)
                .on_toggle(Message::QuitAfterLaunchToggled(!config.quit_after_launch)),
        );

        let skip = SettingItem::new(tokens, instance_settings::skip_game_file_check())
            .group_last(true)
            .trailing(
                Switch::new(tokens)
                    .checked(config.skip_file_check)
                    .on_toggle(Message::SkipFileCheckToggled(!config.skip_file_check)),
            );

        SettingGroup::new(tokens, [window, quit, skip])
            .title(instance_settings::launch_options())
            .group_disabled(!config.specific_enabled())
            .into()
    }

    /// The memory group: the auto switch and the manual cap it disables.
    fn memory_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;
        let mut ink = tokens.default_text_color;
        ink.a = INK_ALPHA;

        let auto = SettingItem::new(tokens, instance_settings::auto_allocate_memory())
            .group_first(true)
            .trailing(
                Switch::new(tokens)
                    .checked(config.auto_memory)
                    .on_toggle(Message::AutoMemoryToggled(!config.auto_memory)),
            );

        let manual = SettingItem::new(tokens, instance_settings::manual_memory_allocation())
            .group_last(true)
            .description(instance_settings::manually_set_the_maximum_java_heap_size())
            .item_disabled(config.auto_memory)
            .trailing(
                Row::new()
                    .align_y(iced::Alignment::Center)
                    .push(
                        Input::new(tokens)
                            .input_width(SMALL_INPUT)
                            .number_only(true)
                            .input_enabled(!config.auto_memory)
                            .value(config.max_memory)
                            .on_input(Message::MaxMemoryChanged)
                            .view(),
                    )
                    .push(Space::new().width(Length::Fixed(NARROW_GAP)))
                    .push(
                        text("MB")
                            .size(INLINE_LABEL_SIZE)
                            .font(tokens.body_font())
                            .color(ink),
                    ),
            );

        SettingGroup::new(tokens, [auto, manual])
            .title(instance_settings::memory())
            .group_disabled(!config.specific_enabled())
            .into()
    }

    /// The advanced options, folded behind their header.
    fn advanced_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;

        let gc = SettingItem::new(tokens, instance_settings::java_garbage_collector()).trailing(
            Select::new(tokens, gc_options())
                .value(config.gc.as_ref().map(gc_to_str).unwrap_or(""))
                .on_selected(|name| Message::GcSelected(gc_from_str(&name)))
                .view(),
        );

        let mut collapse = SettingCollapse::new(tokens, instance_settings::advanced_launch_options())
            .collapse_disabled(!config.specific_enabled())
            .resetable(config.advanced_changed())
            .on_reset(|| Message::AdvancedReset)
            .push(gc)
            .push(text_row(
                tokens,
                instance_settings::extra_jvm_arguments(),
                instance_settings::appended_after_default_jvm_arguments(),
                config.extra_jvm_args,
                Message::ExtraJvmArgsChanged,
            ))
            .push(text_row(
                tokens,
                instance_settings::extra_game_arguments(),
                instance_settings::additional_arguments_for_the_game(),
                config.extra_mc_args,
                Message::ExtraMcArgsChanged,
            ))
            .push(text_row(
                tokens,
                instance_settings::extra_class_paths(),
                instance_settings::separated_by_semicolons_on_windows_colons_on_other_systems(),
                config.extra_class_paths,
                Message::ExtraClassPathsChanged,
            ))
            .push(text_row(
                tokens,
                instance_settings::execute_before_launch(),
                instance_settings::added_before_the_launch_command(),
                config.before_launch,
                Message::BeforeLaunchChanged,
            ))
            .push(text_row(
                tokens,
                instance_settings::wrap_command(),
                instance_settings::added_at_the_beginning_of_the_launch_command(),
                config.wrap_command,
                Message::WrapCommandChanged,
            ))
            .push(text_row(
                tokens,
                instance_settings::execute_after_launch(),
                instance_settings::added_at_the_end_of_the_launch_script(),
                config.after_launch,
                Message::AfterLaunchChanged,
            ))
            .push(
                SettingItem::new(tokens, instance_settings::ignore_invalid_minecraft_certificates())
                    .description(
                        instance_settings::adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments(),
                    )
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.ignore_invalid_certs)
                            .on_toggle(Message::IgnoreInvalidCertsToggled(
                                !config.ignore_invalid_certs,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, instance_settings::ignore_patch_discrepancies())
                    .description(instance_settings::adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments())
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.ignore_patch_discrepancies)
                            .on_toggle(Message::IgnorePatchDiscrepanciesToggled(
                                !config.ignore_patch_discrepancies,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, instance_settings::use_system_glfw())
                    .description(instance_settings::use_system_glfw_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.use_system_glfw)
                            .on_toggle(Message::UseSystemGlfwToggled(!config.use_system_glfw)),
                    ),
            )
            .push(
                SettingItem::new(tokens, instance_settings::use_system_openal())
                    .description(instance_settings::use_system_openal_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.use_system_openal)
                            .on_toggle(Message::UseSystemOpenalToggled(!config.use_system_openal)),
                    ),
            )
            .push(text_row(
                tokens,
                instance_settings::custom_native_library_dir(),
                instance_settings::custom_native_library_dir_description(),
                config.custom_native_library_dir,
                Message::CustomNativeLibraryDirChanged,
            ))
            .push(
                SettingItem::new(tokens, instance_settings::disable_auto_lwjgl_patch())
                    .group_last(true)
                    .description(instance_settings::disable_auto_lwjgl_patch_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.disable_auto_lwjgl_patch)
                            .on_toggle(Message::DisableAutoLwjglPatchToggled(
                                !config.disable_auto_lwjgl_patch,
                            )),
                    ),
            );

        collapse = collapse.resetable(config.advanced_changed());

        collapse.into()
    }

    /// The two maintenance rows.
    fn maintenance_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let logs = SettingItem::new(tokens, instance_settings::view_game_logs())
            .group_first(true)
            .description(instance_settings::opens_the_instance_s_logs_folder())
            .icon("folder-outline")
            .navigable(true)
            .on_press(Message::OpenGameLogFolder);

        let repair = SettingItem::new(tokens, instance_settings::repair_install())
            .group_last(true)
            .description(
                instance_settings::verifies_and_re_downloads_the_game_files_it_does_not_start_the_game(),
            )
            .icon("build")
            .navigable(true)
            .on_press(Message::RepairInstall);

        SettingGroup::new(tokens, [logs, repair])
            .title(instance_settings::maintenance())
            .into()
    }

    /// The danger group: deleting the instance, and a reset row that is
    /// navigable and inert — no handler is bound to it.
    fn danger_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let delete = SettingItem::new(tokens, instance_settings::delete_instance())
            .group_first(true)
            .description(instance_settings::deleting_this_instance_will_permanently_lose_all_saves_resource_packs_and_other_game_data())
            .icon("trash")
            .navigable(true)
            .on_press(Message::OpenDelete);

        let reset = SettingItem::new(tokens, instance_settings::reset_instance())
            .group_last(true)
            .description(instance_settings::resetting_this_instance_will_lose_all_saves_resource_packs_and_other_game_data_only_instance_configuration_will_be_preserved())
            .icon("refresh")
            .navigable(true);

        SettingGroup::new(tokens, [delete, reset])
            .danger(true)
            .into()
    }
}

/// One advanced row: an input under a title and its description.
fn text_row<'a>(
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
                .input_width(WIDE_INPUT)
                .value(value)
                .on_input(on_input)
                .view(),
        )
}

/// What the overlay's rows report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    NameChanged(String),
    /// The title row was clicked, so the field shows.
    NameEditStarted,
    /// The field was committed.
    NameEdited,
    PickBackground,
    RemoveBackground,
    BackgroundDarknessChanged(i32),
    UseAsLauncherBackgroundToggled(bool),
    SpecificToggled(bool),
    WidthChanged(String),
    HeightChanged(String),
    FullscreenToggled(bool),
    QuitAfterLaunchToggled(bool),
    SkipFileCheckToggled(bool),
    AutoMemoryToggled(bool),
    MaxMemoryChanged(String),
    GcSelected(GC),
    ExtraJvmArgsChanged(String),
    ExtraMcArgsChanged(String),
    ExtraClassPathsChanged(String),
    BeforeLaunchChanged(String),
    WrapCommandChanged(String),
    AfterLaunchChanged(String),
    IgnoreInvalidCertsToggled(bool),
    IgnorePatchDiscrepanciesToggled(bool),
    DisableAutoLwjglPatchToggled(bool),
    UseSystemGlfwToggled(bool),
    UseSystemOpenalToggled(bool),
    CustomNativeLibraryDirChanged(String),
    AdvancedReset,
    OpenGameLogFolder,
    RepairInstall,
    OpenDelete,
}

#[cfg(test)]
mod tests {
    use super::InstanceSettingsConfig;
    use instance::GC;

    /// A never-set collector reads as changed, since the default is `G1`.
    #[test]
    fn an_unset_gc_counts_as_an_advanced_change() {
        let unset = InstanceSettingsConfig::default();
        assert!(unset.advanced_changed());

        let default = InstanceSettingsConfig {
            gc: Some(GC::G1),
            ..InstanceSettingsConfig::default()
        };
        assert!(!default.advanced_changed());
    }
}
