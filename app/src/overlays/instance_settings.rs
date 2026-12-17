// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/instance-settings.slint`: the instance settings overlay, the card
//! that renames the instance and the ten groups of rows under it.
//!
//! The `.slint` reads `InstanceSettingsState` and `AppConfig` directly; the port
//! takes the same values as [`InstanceSettingsConfig`] and reports every edit as
//! a [`Message`] carrying the new value, because a iced property is one-way.
//! `changed()` is therefore not one callback but the save the caller performs on
//! whichever field a message names, and `set-specific(…)` arrives as
//! [`Message::SpecificToggled`].
//!
//! [`InstanceSettingsRoot`] is the exported layer: `OverlayPanel`'s container
//! around [`InstanceSettings`], with the scrim's press as [`RootMessage::Closed`].
//! `panel-visible` is `InstanceSettingsState.visible`, which the caller owns, and
//! the panel's size comes from the window it is measured against — the `.slint`
//! read `root.width`/`root.height`, which a `view` cannot measure.
//!
//! What the `.slint` does and a `view` cannot is in `overlay_panel.rs`'s own
//! module docs: the entrance, its four wave sheets and `disappeared`. The overlay
//! holds no other animation.

pub mod controller;

use iced::widget::{Column, Row, Space, container, text};
use iced::{Element, Length, Padding};

use crate::graphics::components::{
    AppIcon, Button, Input, InstanceCard, ScrollView, Select, SettingCollapse, SettingGroup,
    SettingItem, SliderBar, Switch,
};
use crate::graphics::theme::Tokens;

use super::overlay_panel::OverlayPanel;
use std::sync::OnceLock;

/// The title bar: `height: 52px`, its 32px padding, its `8px` gap, the 20px icon
/// and the 16px label.
const TITLE_BAR_HEIGHT: f32 = 52.0;
const TITLE_BAR_PADDING: f32 = 32.0;
const TITLE_BAR_GAP: f32 = 8.0;
const TITLE_ICON: f32 = 20.0;
const TITLE_SIZE: f32 = 16.0;

/// `transparentize(0.1)` on the title, and on the two inline labels ("Fullscreen:"
/// and "MB") that are 12px at the normal weight.
const INK_ALPHA: f32 = 0.9;
const INLINE_LABEL_SIZE: f32 = 12.0;

/// The spacers the `.slint` writes as rectangles: 16px under the title bar, 4px
/// at the top of the body, 12px under the card and 16px at its foot.
const GAP_BELOW_TITLE: f32 = 16.0;
const GAP_BODY_TOP: f32 = 4.0;
const GAP_BELOW_CARD: f32 = 12.0;
const GAP_BODY_BOTTOM: f32 = 16.0;

/// The body's 16px inset, the groups' own 8px one, and their `spacing: 16px`.
const BODY_INSET: f32 = 16.0;
const GROUP_INSET: f32 = 8.0;
const GROUP_SPACING: f32 = 16.0;

/// The card: a 60px box with the card inset 8px on each side.
const CARD_HEIGHT: f32 = 60.0;
const CARD_INSET: f32 = 8.0;

/// The window-size row: two 100px inputs, a 16px gap, an 8px gap before the
/// "Fullscreen:" label. The memory row reuses the 100px input and the 8px gap.
const SMALL_INPUT: f32 = 100.0;
const WIDE_INPUT: f32 = 300.0;
const WIDE_GAP: f32 = 16.0;
const NARROW_GAP: f32 = 8.0;

/// The memory slider: `min: 0`, `max: 100`, `step: 5`.
const DARKNESS_MAX: i32 = 100;
const DARKNESS_STEP: i32 = 5;

fn title() -> &'static str {
    crate::i18n::instance_settings::instance_settings::instance_settings()
}
fn set_background() -> &'static str {
    crate::i18n::instance_settings::instance_settings::set_background_image()
}
fn remove_background() -> &'static str {
    crate::i18n::instance_settings::instance_settings::remove_image()
}
fn background_dim() -> &'static str {
    crate::i18n::instance_settings::instance_settings::background_dim()
}
fn use_as_launcher_background() -> &'static str {
    crate::i18n::instance_settings::instance_settings::use_instance_background_as_launcher_background()
}
fn minecraft() -> &'static str {
    crate::i18n::notifications::notification_text::minecraft()
}
fn selected() -> &'static str {
    crate::i18n::instance_settings::instance_settings::selected()
}
fn enable_specific() -> &'static str {
    crate::i18n::instance_settings::instance_settings::enable_instance_specific_settings()
}
fn launch_options() -> &'static str {
    crate::i18n::instance_settings::instance_settings::launch_options()
}
fn window_size() -> &'static str {
    crate::i18n::instance_settings::instance_settings::window_size()
}
fn window_size_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::initial_game_window_size()
}
fn width_placeholder() -> &'static str {
    crate::i18n::instance_settings::instance_settings::w()
}
fn height_placeholder() -> &'static str {
    crate::i18n::instance_settings::instance_settings::h()
}
fn fullscreen() -> &'static str {
    crate::i18n::instance_settings::instance_settings::fullscreen()
}
fn quit_after_launch() -> &'static str {
    crate::i18n::instance_settings::instance_settings::quit_launcher_after_launching_game()
}
fn skip_file_check() -> &'static str {
    crate::i18n::instance_settings::instance_settings::skip_game_file_check()
}
fn memory() -> &'static str {
    crate::i18n::instance_settings::instance_settings::memory()
}
fn auto_memory() -> &'static str {
    crate::i18n::instance_settings::instance_settings::auto_allocate_memory()
}
fn max_memory() -> &'static str {
    crate::i18n::instance_settings::instance_settings::manual_memory_allocation()
}
fn max_memory_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::manually_set_the_maximum_java_heap_size()
}
const MEGABYTES: &str = "MB";
fn advanced() -> &'static str {
    crate::i18n::instance_settings::instance_settings::advanced_launch_options()
}
fn gc() -> &'static str {
    crate::i18n::instance_settings::instance_settings::java_garbage_collector()
}
fn extra_jvm_args() -> &'static str {
    crate::i18n::instance_settings::instance_settings::extra_jvm_arguments()
}
fn extra_jvm_args_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::appended_after_default_jvm_arguments()
}
fn extra_mc_args() -> &'static str {
    crate::i18n::instance_settings::instance_settings::extra_game_arguments()
}
fn extra_mc_args_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::additional_arguments_for_the_game()
}
fn extra_class_paths() -> &'static str {
    crate::i18n::instance_settings::instance_settings::extra_class_paths()
}
fn extra_class_paths_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::separated_by_semicolons_on_windows_colons_on_other_systems()
}
fn before_launch() -> &'static str {
    crate::i18n::instance_settings::instance_settings::execute_before_launch()
}
fn before_launch_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::added_before_the_launch_command()
}
fn wrap_command() -> &'static str {
    crate::i18n::instance_settings::instance_settings::wrap_command()
}
fn wrap_command_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::added_at_the_beginning_of_the_launch_command(
    )
}
fn after_launch() -> &'static str {
    crate::i18n::instance_settings::instance_settings::execute_after_launch()
}
fn after_launch_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::added_at_the_end_of_the_launch_script()
}
fn ignore_certs() -> &'static str {
    crate::i18n::instance_settings::instance_settings::ignore_invalid_minecraft_certificates()
}
fn ignore_certs_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments()
}
fn ignore_patches() -> &'static str {
    crate::i18n::instance_settings::instance_settings::ignore_patch_discrepancies()
}
fn ignore_patches_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments()
}
fn maintenance() -> &'static str {
    crate::i18n::instance_settings::instance_settings::maintenance()
}
fn game_logs() -> &'static str {
    crate::i18n::instance_settings::instance_settings::view_game_logs()
}
fn game_logs_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::opens_the_instance_s_logs_folder()
}
fn repair() -> &'static str {
    crate::i18n::instance_settings::instance_settings::repair_install()
}
fn repair_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::verifies_and_re_downloads_the_game_files_it_does_not_start_the_game()
}
fn delete() -> &'static str {
    crate::i18n::instance_settings::instance_settings::delete_instance()
}
fn delete_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::deleting_this_instance_will_permanently_lose_all_saves_resource_packs_and_other_game_data()
}
fn reset() -> &'static str {
    crate::i18n::instance_settings::instance_settings::reset_instance()
}
fn reset_description() -> &'static str {
    crate::i18n::instance_settings::instance_settings::resetting_this_instance_will_lose_all_saves_resource_packs_and_other_game_data_only_instance_configuration_will_be_preserved()
}

/// `@tr("Images")`: the label `pick-background` passes to the native picker, so
/// the caller hands its picker the same word.
pub fn pick_background_label() -> &'static str {
    crate::i18n::instance_settings::instance_settings::images()
}

/// The `.slint`'s `options` and `display-name` of the garbage-collector select.
const GC_OPTIONS: [&str; 4] = ["G1", "Z", "Parallel", "Serial"];

/// What the overlay reads out of `InstanceSettingsState`, plus the one
/// `AppConfig` field it touches.
///
/// Numbers are strings, as in the global: the inputs edit text and the caller
/// parses it back.
#[derive(Debug, Clone, Default)]
pub struct InstanceSettingsConfig<'a> {
    pub name: &'a str,
    pub name_editing: bool,
    pub loader: &'a str,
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
    /// Empty for an instance whose `launch_config.gc` was never set.
    pub gc: &'a str,
    pub extra_jvm_args: &'a str,
    pub extra_mc_args: &'a str,
    pub extra_class_paths: &'a str,
    pub before_launch: &'a str,
    pub wrap_command: &'a str,
    pub after_launch: &'a str,
    pub ignore_invalid_certs: bool,
    pub ignore_patch_discrepancies: bool,
    /// `AppConfig.launch-fullscreen`: the launcher's own setting disables the two
    /// window-size inputs, not the instance's.
    pub launch_fullscreen: bool,
}

impl InstanceSettingsConfig<'_> {
    /// `specific-enabled`: the launch, memory and advanced groups are inert
    /// until the instance overrides the launcher's own launch settings.
    fn specific_enabled(&self) -> bool {
        self.enable_specific
    }

    /// `advanced-changed`: whether any of the nine advanced options is off its
    /// default, which is what puts the reset button on the collapse's header. A
    /// `gc` that was never set reads as changed, since the default is `G1`.
    fn advanced_changed(&self) -> bool {
        self.gc != "G1"
            || !self.extra_jvm_args.is_empty()
            || !self.extra_mc_args.is_empty()
            || !self.extra_class_paths.is_empty()
            || !self.before_launch.is_empty()
            || !self.wrap_command.is_empty()
            || !self.after_launch.is_empty()
            || self.ignore_invalid_certs
            || self.ignore_patch_discrepancies
    }
}

/// The instance settings overlay's scrolling body.
#[derive(Debug, Clone, Default)]
pub struct InstanceSettings<'a> {
    config: InstanceSettingsConfig<'a>,
    panel_width: f32,
    panel_height: f32,
}

/// The garbage collectors the advanced row offers, built once: the select borrows
/// them for the element's own lifetime, so they cannot live in the struct that
/// builds it.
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
    /// The overlay as `config` describes it, sized 0 until [`Self::panel_width`]
    /// and [`Self::panel_height`] are set.
    pub fn new(config: InstanceSettingsConfig<'a>) -> Self {
        Self {
            config,
            panel_width: 0.0,
            panel_height: 0.0,
        }
    }

    /// `panel-width`: passed in because the container is inset from the game
    /// screen.
    pub fn panel_width(mut self, panel_width: f32) -> Self {
        self.panel_width = panel_width;
        self
    }

    /// `panel-height`.
    pub fn panel_height(mut self, panel_height: f32) -> Self {
        self.panel_height = panel_height;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let mut ink = tokens.default_text_color;
        ink.a = INK_ALPHA;

        let title_bar = container(
            Row::new()
                .align_y(iced::Alignment::Center)
                .spacing(TITLE_BAR_GAP)
                .push(AppIcon::new(tokens, "settings").size(TITLE_ICON).view())
                .push(text(title()).size(TITLE_SIZE).color(ink)),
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
            .width(Length::Fixed(self.panel_width))
            .height(Length::Fixed(self.panel_height))
            .into()
    }

    /// The background group: the picker row, the dim slider and the launcher
    /// background switch, all inert until the instance has a picture.
    fn background_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;

        let mut pick = SettingItem::new(tokens, set_background())
            .icon("image")
            .group_first(true)
            // The chevron replaces the row's contents, so the button shows
            // exactly when the row is not navigable.
            .navigable(!config.has_background)
            .on_press(Message::PickBackground);

        if config.has_background {
            pick = pick.trailing(
                Button::new(tokens, remove_background())
                    .text_color(tokens.red)
                    .on_press(Message::RemoveBackground),
            );
        }

        let dim = SettingItem::new(tokens, background_dim())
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

        let as_background = SettingItem::new(tokens, use_as_launcher_background())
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
        let row = SettingItem::new(tokens, minecraft())
            .group_first(true)
            .group_last(true)
            .icon("minecraft")
            .description(selected().replace(
                crate::i18n::notifications::notification_text::value(),
                self.config.minecraft_version,
            ))
            .navigable(true);

        SettingGroup::new(tokens, [row]).into()
    }

    fn specific_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let enable = self.config.enable_specific;

        let row = SettingItem::new(tokens, enable_specific())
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
                    .placeholder(width_placeholder())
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
                    .placeholder(height_placeholder())
                    .number_only(true)
                    .input_enabled(!config.launch_fullscreen)
                    .value(config.height)
                    .on_input(Message::HeightChanged)
                    .view(),
            )
            .push(Space::new().width(Length::Fixed(NARROW_GAP)))
            .push(
                text(format!("{}:", fullscreen()))
                    .size(INLINE_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(ink),
            )
            .push(
                Switch::new(tokens)
                    .checked(config.fullscreen)
                    .on_toggle(Message::FullscreenToggled(!config.fullscreen)),
            );

        let window = SettingItem::new(tokens, window_size())
            .group_first(true)
            .description(window_size_description())
            .trailing(sizes);

        let quit = SettingItem::new(tokens, quit_after_launch()).trailing(
            Switch::new(tokens)
                .checked(config.quit_after_launch)
                .on_toggle(Message::QuitAfterLaunchToggled(!config.quit_after_launch)),
        );

        let skip = SettingItem::new(tokens, skip_file_check())
            .group_last(true)
            .trailing(
                Switch::new(tokens)
                    .checked(config.skip_file_check)
                    .on_toggle(Message::SkipFileCheckToggled(!config.skip_file_check)),
            );

        SettingGroup::new(tokens, [window, quit, skip])
            .title(launch_options())
            .group_disabled(!config.specific_enabled())
            .into()
    }

    /// The memory group: the auto switch and the manual cap it disables.
    fn memory_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;
        let mut ink = tokens.default_text_color;
        ink.a = INK_ALPHA;

        let auto = SettingItem::new(tokens, auto_memory())
            .group_first(true)
            .trailing(
                Switch::new(tokens)
                    .checked(config.auto_memory)
                    .on_toggle(Message::AutoMemoryToggled(!config.auto_memory)),
            );

        let manual = SettingItem::new(tokens, max_memory())
            .group_last(true)
            .description(max_memory_description())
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
                        text(MEGABYTES)
                            .size(INLINE_LABEL_SIZE)
                            .font(tokens.body_font())
                            .color(ink),
                    ),
            );

        SettingGroup::new(tokens, [auto, manual])
            .title(memory())
            .group_disabled(!config.specific_enabled())
            .into()
    }

    /// The advanced options, folded behind their header.
    fn advanced_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let config = &self.config;

        let gc = SettingItem::new(tokens, gc()).trailing(
            Select::new(tokens, gc_options())
                .value(config.gc)
                .on_selected(Message::GcSelected)
                .view(),
        );

        let mut collapse = SettingCollapse::new(tokens, advanced())
            .collapse_disabled(!config.specific_enabled())
            .resetable(config.advanced_changed())
            .on_reset(|| Message::AdvancedReset)
            .push(gc)
            .push(text_row(
                tokens,
                extra_jvm_args(),
                extra_jvm_args_description(),
                config.extra_jvm_args,
                Message::ExtraJvmArgsChanged,
            ))
            .push(text_row(
                tokens,
                extra_mc_args(),
                extra_mc_args_description(),
                config.extra_mc_args,
                Message::ExtraMcArgsChanged,
            ))
            .push(text_row(
                tokens,
                extra_class_paths(),
                extra_class_paths_description(),
                config.extra_class_paths,
                Message::ExtraClassPathsChanged,
            ))
            .push(text_row(
                tokens,
                before_launch(),
                before_launch_description(),
                config.before_launch,
                Message::BeforeLaunchChanged,
            ))
            .push(text_row(
                tokens,
                wrap_command(),
                wrap_command_description(),
                config.wrap_command,
                Message::WrapCommandChanged,
            ))
            .push(text_row(
                tokens,
                after_launch(),
                after_launch_description(),
                config.after_launch,
                Message::AfterLaunchChanged,
            ))
            .push(
                SettingItem::new(tokens, ignore_certs())
                    .description(ignore_certs_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.ignore_invalid_certs)
                            .on_toggle(Message::IgnoreInvalidCertsToggled(
                                !config.ignore_invalid_certs,
                            )),
                    ),
            )
            .push(
                SettingItem::new(tokens, ignore_patches())
                    .group_last(true)
                    .description(ignore_patches_description())
                    .trailing(
                        Switch::new(tokens)
                            .checked(config.ignore_patch_discrepancies)
                            .on_toggle(Message::IgnorePatchDiscrepanciesToggled(
                                !config.ignore_patch_discrepancies,
                            )),
                    ),
            );

        // `resetable` and `collapse-disabled` are drawn from the header, which
        // the builder rebuilt on every setter already.
        collapse = collapse.resetable(config.advanced_changed());

        collapse.into()
    }

    /// The two maintenance rows.
    fn maintenance_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let logs = SettingItem::new(tokens, game_logs())
            .group_first(true)
            .description(game_logs_description())
            .icon("folder-outline")
            .navigable(true)
            .on_press(Message::OpenGameLogFolder);

        let repair = SettingItem::new(tokens, repair())
            .group_last(true)
            .description(repair_description())
            .icon("build")
            .navigable(true)
            .on_press(Message::RepairInstall);

        SettingGroup::new(tokens, [logs, repair])
            .title(maintenance())
            .into()
    }

    /// The danger group: deleting the instance, and a reset row that is
    /// navigable and inert — no handler is bound to it.
    fn danger_group(&self, tokens: Tokens) -> Element<'a, Message> {
        let delete = SettingItem::new(tokens, delete())
            .group_first(true)
            .description(delete_description())
            .icon("trash")
            .navigable(true)
            .on_press(Message::OpenDelete);

        let reset = SettingItem::new(tokens, reset())
            .group_last(true)
            .description(reset_description())
            .icon("refresh")
            .navigable(true);

        SettingGroup::new(tokens, [delete, reset])
            .danger(true)
            .into()
    }
}

/// One advanced row: a 300px input under a title and its description.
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

/// The overlay layer: `OverlayPanel` around [`InstanceSettings`].
#[derive(Debug, Clone, Default)]
pub struct InstanceSettingsRoot<'a> {
    settings: InstanceSettings<'a>,
    visible: bool,
    window_size: iced::Size,
}

impl<'a> InstanceSettingsRoot<'a> {
    /// The layer, closed until [`Self::visible`] says otherwise.
    pub fn new(settings: InstanceSettings<'a>) -> Self {
        Self {
            settings,
            visible: false,
            window_size: iced::Size::ZERO,
        }
    }

    /// The window the container is measured against: `panel-width` is that much
    /// less 150px, `panel-height` is its height.
    pub fn window_size(mut self, window_size: iced::Size) -> Self {
        // The container measures itself from the window, so its size is known
        // here rather than at draw time: the body is sized to it and a `view`
        // cannot hand a temporary to the element it returns. The probe is the
        // container; nothing in it is drawn.
        let probe: OverlayPanel<'_, RootMessage> =
            OverlayPanel::new(Tokens::default(), Space::new()).window_size(window_size);

        self.window_size = window_size;
        self.settings = self
            .settings
            .panel_width(probe.panel_width())
            .panel_height(probe.panel_height());
        self
    }

    /// `panel-visible`, which is `InstanceSettingsState.visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, RootMessage> {
        let body = self.settings.view(tokens).map(RootMessage::Settings);

        OverlayPanel::new(tokens, body)
            .window_size(self.window_size)
            .panel_visible(self.visible)
            .on_closed(RootMessage::Closed)
            .view()
    }
}

/// What the overlay's rows report. Every `changed()` the `.slint` raised is the
/// caller's save, so each field that raises one names itself here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The card's in-place field.
    NameChanged(String),
    /// `name-clicked`: the title row was clicked, so the field shows.
    NameEditStarted,
    /// `name-edited`: the field was committed, which is `changed()`.
    NameEdited,
    /// `pick-background(@tr("Images"))`; see [`pick_background_label()`].
    PickBackground,
    RemoveBackground,
    BackgroundDarknessChanged(i32),
    UseAsLauncherBackgroundToggled(bool),
    /// `set-specific(…)`, with the value the switch moved to.
    SpecificToggled(bool),
    WidthChanged(String),
    HeightChanged(String),
    FullscreenToggled(bool),
    QuitAfterLaunchToggled(bool),
    SkipFileCheckToggled(bool),
    AutoMemoryToggled(bool),
    MaxMemoryChanged(String),
    GcSelected(String),
    ExtraJvmArgsChanged(String),
    ExtraMcArgsChanged(String),
    ExtraClassPathsChanged(String),
    BeforeLaunchChanged(String),
    WrapCommandChanged(String),
    AfterLaunchChanged(String),
    IgnoreInvalidCertsToggled(bool),
    IgnorePatchDiscrepanciesToggled(bool),
    AdvancedReset,
    OpenGameLogFolder,
    RepairInstall,
    OpenDelete,
}

/// The layer's own messages: the scrim's press and the rows' edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootMessage {
    /// `closed`: a press landed beside the container.
    Closed,
    /// One of the overlay's own rows.
    Settings(Message),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{InstanceSettings, InstanceSettingsConfig, InstanceSettingsRoot};
    use crate::graphics::theme::Tokens;

    /// The overlay fills the box the container gives it, and a config with every
    /// row at its default still draws.
    #[test]
    fn the_overlay_fills_the_panel_it_is_given() {
        let settings = InstanceSettings::new(InstanceSettingsConfig::default())
            .panel_width(980.0)
            .panel_height(720.0);
        let view: Element<'_, _> = settings.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fixed(980.0));
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(720.0));
    }

    /// A closed layer draws nothing, and an open one fills the window.
    #[test]
    fn the_layer_follows_its_visibility() {
        let root =
            InstanceSettingsRoot::new(InstanceSettings::new(InstanceSettingsConfig::default()))
                .window_size(iced::Size::new(1280.0, 720.0));

        let closed_root = root.clone();
        let closed: Element<'_, _> = closed_root.view(Tokens::default());
        assert_eq!(closed.as_widget().size_hint().width, Length::Shrink);

        let open_root = root.visible(true);
        let open: Element<'_, _> = open_root.view(Tokens::default());
        assert_eq!(open.as_widget().size_hint().width, Length::Fill);
    }

    /// `advanced-changed` reads a never-set `gc` as changed, since the default is
    /// `G1`.
    #[test]
    fn an_unset_gc_counts_as_an_advanced_change() {
        let unset = InstanceSettingsConfig::default();
        assert!(unset.advanced_changed());

        let default = InstanceSettingsConfig {
            gc: "G1",
            ..InstanceSettingsConfig::default()
        };
        assert!(!default.advanced_changed());
    }
}
