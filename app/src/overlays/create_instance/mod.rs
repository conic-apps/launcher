// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/dialogs/create-instance/`: the new-instance dialog, its
//! settings step, and the swap between the three screens. The two choosers and
//! the list they share sit beside this module.
//!
//! `SettingsStep` is a component of its own for the reason the `.slint` gives:
//! the step swap mounts it fresh, so the zoom starts from the right place.
//!
//! `CreateInstance` hosts the 480×480 panel. `ui/overlays/shell/dialog.slint` is
//! the shell's, so this port is the dialog's *content*: the title row, the
//! 40px-tall scroll frame and the mounted screen. The panel, its dimming and
//! its dismissal belong to whatever hosts it.
//!
//! Six things the `.slint` gets from its own machinery, and what stands in:
//!
//! * `changed step` and the two timers (80ms leave, then mount, then 16ms to
//!   `shown`) — iced has no `changed` handlers, and a `view` cannot run a timer.
//!   The caller runs the machine: it sets [`CreateInstance::shown`] once the
//!   leave has played, and hands each screen its `phase` and `direction` as it
//!   builds it. The `.slint` binds those two in its own markup, which a ported
//!   `view` cannot do — the element a child returns borrows the child, so a
//!   parent cannot rewrite it. The values are the dialog's, and
//!   [`CreateInstance::frame_height`], [`CreateInstance::content_width`] and the
//!   two screen heights are the measurements the markup sizes the screens from.
//! * `changed open` resetting the form — the caller resets its own state.
//! * `changed has-focus` ending the name edit — iced reports no blur, so the
//!   field ends the edit on submit and the caller ends it on anything else,
//!   running [`SettingsStep::focus_name`] as the edit starts.
//! * `width: 100%` on the create button — iced's [`Button`] takes a fixed
//!   `button-width`, so the step needs the width it is being given
//!   ([`SettingsStep::content_width`]).
//! * `transform-scale` on the edit glyph, and `overflow: elide` on the name — no
//!   per-element scale, and no ellipsis: the name is clipped, and one long
//!   enough to fill the row pushes the glyph past the row's clip.
//! * `background-image.width > 0` — the `.slint` uses a failed load as its test
//!   because it loads the file itself; iced takes the picture as an
//!   `Option<Handle>`, which is empty for both cases.

pub mod controller;
pub mod minecraft_choose;

pub mod mod_loader_choose;

mod search_box;
mod version_list;
mod version_row;

pub use version_row::Icon;

pub(super) const NO_LOADER: &str = "None";
const SETTINGS_SCREEN_KEY: u64 = 1;
const MINECRAFT_SCREEN_KEY: u64 = 2;
const MOD_LOADER_SCREEN_KEY: u64 = 3;

use iced::advanced::text::Wrapping;
use iced::font::{Font, Weight};
use iced::gradient::{Gradient, Linear};
use iced::widget::{self, image, text_input};
use iced::{
    Background, Border, Color, ContentFit, Element, Length, Padding, Pixels, Radians, Task,
    alignment,
};

use crate::graphics::slint_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase, ZoomTransition};
use crate::graphics::widgets::display::instance_card::tag_color;
use crate::graphics::widgets::{
    AppIcon, Button, ScrollView, Select, SettingGroup, SettingItem, Switch,
};
use iced::widget::Faded;

use minecraft_choose::{MinecraftChoose, MinecraftChooseMessage};
use mod_loader_choose::{ModLoaderChoose, ModLoaderChooseMessage};

/// `SettingsStep.padding-left` and `padding-right`.
const PADDING_HORIZONTAL: f32 = 8.0;

/// The 4px gap the step opens with.
const TOP_GAP: f32 = 4.0;

/// The 12px gap between the card and the first group.
const CARD_GAP: f32 = 12.0;

/// The 16px gaps between the groups and the create button.
const GROUP_GAP: f32 = 16.0;

/// `card.height`, `card.border-radius` and the two alphas of its fill and its
/// hairline.
const CARD_HEIGHT: f32 = 60.0;
const CARD_RADIUS: f32 = 8.0;
const CARD_ALPHA: f32 = 0.4;
const CARD_BORDER_ALPHA: f32 = 0.8;

/// The 16px lavender bar over the hairline, since iced's container borders cover
/// all four edges too.
const BAR_WIDTH: f32 = 16.0;
const BAR_ALPHA: f32 = 0.8;

/// `x: 116px`: the picture starts there, which is [`BAR_WIDTH`] plus this gap.
const IMAGE_INSET: f32 = 100.0;

/// `Theme.dialog-background.slint_mix(Theme.surface-0, 0.4)`, the gradient's opaque
/// end.
const GRADIENT_MIX: f32 = 0.4;

/// The name row: `font-size: 16px`, `height: 16px`, and the 4px before the edit
/// glyph.
const NAME_SIZE: f32 = 16.0;
const NAME_HEIGHT: f32 = 16.0;
const EDIT_SPACING: f32 = 4.0;
const EDIT_ICON: &str = "create-outline";

/// `y: 9px + 16px + 6px`: the details row under the name.
const NAME_GAP: f32 = 6.0;

/// The details row: `height: 13px`, `spacing: 8px`, an 11px label and a tag chip
/// that is the label's width plus 12px.
const DETAILS_HEIGHT: f32 = 13.0;
const DETAILS_SPACING: f32 = 8.0;
const DETAILS_SIZE: f32 = 11.0;
const TAG_HEIGHT: f32 = 13.0;
const TAG_PADDING: f32 = 6.0;
const TAG_RADIUS: f32 = 100.0;

/// `transparentize(0.1)`, the alpha of every label.
const LABEL_ALPHA: f32 = 0.9;

/// `default-text-color.transparentize(0.1).with-alpha(0.72)`, the "Minecraft: "
/// key.
const VERSION_KEY_ALPHA: f32 = 0.72;

/// `default-text-color.with-alpha(0.3)`, the field's selection. iced's
/// `text_input::Style` carries one selection colour, so the selection's
/// *foreground* — `default-text-color` in the `.slint` — is iced's own.
const SELECTION_ALPHA: f32 = 0.3;

/// `default-text-color.transparentize(0.2)`, the placeholder the `.slint` draws
/// over the field itself.
const PLACEHOLDER_ALPHA: f32 = 0.8;

/// `CreateInstance.title-height`.
const TITLE_HEIGHT: f32 = 40.0;
const TITLE_SIZE: f32 = 16.0;

/// The version chooser is the inner area minus 42px.
const VERSION_SCREEN_INSET: f32 = 42.0;

/// `scroll`: x 4px, y 4px, the content minus 8px.
const FRAME_INSET: f32 = 4.0;

/// `Dialog.content-width`/`content-height`: the panel less its 16px padding and
/// 1px border on both sides.
const CONTENT_INSET: f32 = 32.0;

/// `dialog-width: 480px`, `dialog-height: 480px`.
const DIALOG_WIDTH: f32 = 480.0;
const DIALOG_HEIGHT: f32 = 480.0;

/// `@tr("Set background image")`, `@tr("Use instance background as launcher
/// background")`, `@tr("Remove image")`.
fn pick_label() -> &'static str {
    crate::i18n::create_instance::create_instance::set_background_image()
}
fn use_label() -> &'static str {
    crate::i18n::create_instance::create_instance::use_instance_background_as_launcher_background()
}
fn remove_label() -> &'static str {
    crate::i18n::create_instance::create_instance::remove_image()
}

/// `@tr("Version settings")`, `"Minecraft"`, `@tr("Mod loader")` and
/// `@tr("Loader version")`.
fn version_group_title() -> &'static str {
    crate::i18n::create_instance::create_instance::version_settings()
}
fn minecraft_label() -> &'static str {
    crate::i18n::notifications::notification_text::minecraft()
}
fn loader_label() -> &'static str {
    crate::i18n::create_instance::create_instance::mod_loader()
}
fn loader_version_label() -> &'static str {
    crate::i18n::create_instance::create_instance::loader_version()
}

/// `@tr("Selected {}")`, `@tr("Click to select a mod loader version")` and
/// `@tr("Select a Minecraft version first")`.
fn selected_label() -> &'static str {
    crate::i18n::create_instance::create_instance::selected()
}
fn select_loader_version() -> &'static str {
    crate::i18n::create_instance::create_instance::click_to_select_a_mod_loader_version()
}
fn select_minecraft_first() -> &'static str {
    crate::i18n::create_instance::create_instance::select_a_minecraft_version_first()
}

/// `@tr("Create instance")` and `@tr("Creating...")`.
fn create_label() -> &'static str {
    crate::i18n::create_instance::create_instance::create_instance()
}
fn creating_label() -> &'static str {
    crate::i18n::create_instance::create_instance::creating()
}

/// The dialog's three titles.
fn title_minecraft() -> &'static str {
    crate::i18n::create_instance::create_instance::select_minecraft_version()
}
fn title_loader() -> &'static str {
    crate::i18n::create_instance::create_instance::select_mod_loader()
}
fn title_create() -> &'static str {
    crate::i18n::create_instance::create_instance::create_new_instance()
}

/// `CreateInstanceState.step`: which of the dialog's screens is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Step {
    /// `""`: nothing mounted, which is what a closed dialog leaves behind.
    #[default]
    None,
    /// `"settings"`.
    Settings,
    /// `"minecraft-choose"`.
    MinecraftChoose,
    /// `"mod-loader-choose"`.
    ModLoaderChoose,
}

/// `SettingsStep`'s callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsStepMessage {
    /// `name-editing`, set to `true` by the edit glyph and to `false` by the
    /// field's submit — the stand-in for the blur the `.slint` ends the edit on.
    NameEditing(bool),
    /// `custom-name` changed.
    CustomName(String),
    /// `pick-background(@tr("Images"))`: the caller opens its picker and writes
    /// `background-path` back.
    PickBackground,
    /// `background-path = ""`.
    RemoveBackground,
    /// `step = …`: the screen the step wants next.
    Step(Step),
    /// `Select`'s `value` binding plus `selected(value)`: the loader type, whose
    /// selection also clears `mod-loader-version`.
    ModLoaderType(String),
    /// `create()`.
    Create,
}

/// The dialog's settings step.
#[derive(Debug, Clone)]
pub struct SettingsStep<'a> {
    phase: Phase,
    direction: Direction,
    custom_name: &'a str,
    default_name: &'a str,
    name_editing: bool,
    background_path: &'a str,
    background_image: Option<image::Handle>,
    creating: bool,
    minecraft_version: &'a str,
    mod_loader_type: &'a str,
    mod_loader_loading: bool,
    mod_loader_version: &'a str,
    loader_option_enabled: &'a [bool],
    content_width: f32,
    name_id: widget::Id,
    options: &'a [String],
    display_name: &'a [String],
}

/// The loader select's five options: "None" first, then the four loaders.
///
/// Built once and borrowed for the element's lifetime, so the select can hold a
/// slice of them.
fn loader_options() -> &'static [String] {
    static OPTIONS: std::sync::OnceLock<[String; 5]> = std::sync::OnceLock::new();

    OPTIONS.get_or_init(|| {
        [
            NO_LOADER.to_owned(),
            "Fabric".to_owned(),
            "Quilt".to_owned(),
            "Neoforge".to_owned(),
            "Forge".to_owned(),
        ]
    })
}

/// The same options' display names.
fn loader_display_name() -> &'static [String] {
    static NAMES: std::sync::OnceLock<[String; 5]> = std::sync::OnceLock::new();

    NAMES.get_or_init(|| {
        [
            crate::i18n::create_instance::create_instance::none().to_owned(),
            "Fabric".to_owned(),
            "Quilt".to_owned(),
            "Neoforge".to_owned(),
            "Forge".to_owned(),
        ]
    })
}

impl<'a> SettingsStep<'a> {
    /// The `.slint` component's defaults: an empty form, at rest.
    pub fn new() -> Self {
        Self {
            phase: Phase::default(),
            direction: Direction::default(),
            custom_name: "",
            default_name: "",
            name_editing: false,
            background_path: "",
            background_image: None,
            creating: false,
            minecraft_version: "",
            mod_loader_type: NO_LOADER,
            mod_loader_loading: false,
            mod_loader_version: "",
            loader_option_enabled: &[true; 5],
            content_width: 0.0,
            name_id: widget::Id::unique(),
            options: loader_options(),
            display_name: loader_display_name(),
        }
    }

    /// `phase`: which half of the zoom this step is playing.
    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`: which way the swap zooms.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// `CreateInstanceState.custom-name`: what the field holds.
    pub fn custom_name(mut self, custom_name: &'a str) -> Self {
        self.custom_name = custom_name;
        self
    }

    /// `CreateInstanceState.default-name`: the name the instance gets when the
    /// field is empty, and the field's placeholder.
    pub fn default_name(mut self, default_name: &'a str) -> Self {
        self.default_name = default_name;
        self
    }

    /// `CreateInstanceState.name-editing`.
    pub fn name_editing(mut self, name_editing: bool) -> Self {
        self.name_editing = name_editing;
        self
    }

    /// `CreateInstanceState.background-path`: whether a picture was picked, and
    /// what "Remove image" clears.
    pub fn background_path(mut self, background_path: &'a str) -> Self {
        self.background_path = background_path;
        self
    }

    /// `CreateInstanceState.background-image`: the picture the card fades out
    /// from x 116px. Slint cannot read a runtime path, so its Rust side loads
    /// the file; the iced side does the same and hands the handle over.
    pub fn background_image(mut self, background_image: image::Handle) -> Self {
        self.background_image = Some(background_image);
        self
    }

    /// `CreateInstanceState.creating`: the button reads "Creating..." and is
    /// disabled.
    pub fn creating(mut self, creating: bool) -> Self {
        self.creating = creating;
        self
    }

    /// `CreateInstanceState.minecraft-version`.
    pub fn minecraft_version(mut self, minecraft_version: &'a str) -> Self {
        self.minecraft_version = minecraft_version;
        self
    }

    /// `CreateInstanceState.mod-loader-type`, the select's key.
    pub fn mod_loader_type(mut self, mod_loader_type: &'a str) -> Self {
        self.mod_loader_type = mod_loader_type;
        self
    }

    /// `CreateInstanceState.mod-loader-loading`: the spinner beside "Mod
    /// loader".
    pub fn mod_loader_loading(mut self, mod_loader_loading: bool) -> Self {
        self.mod_loader_loading = mod_loader_loading;
        self
    }

    /// `CreateInstanceState.mod-loader-version`.
    pub fn mod_loader_version(mut self, mod_loader_version: &'a str) -> Self {
        self.mod_loader_version = mod_loader_version;
        self
    }

    /// `CreateInstanceState.loader-option-enabled()`: one flag per option, in
    /// the select's order. Slint arrays have no `contains`, so the `.slint`
    /// derives one flag per option and so does the caller here.
    pub fn loader_option_enabled(mut self, loader_option_enabled: &'a [bool]) -> Self {
        self.loader_option_enabled = loader_option_enabled;
        self
    }

    /// `width: 100%` on the create button: iced's [`Button`] takes a fixed
    /// `button-width`, so the step needs the width the caller gives it — the
    /// dialog's inner width, less its frame and this step's own padding.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// The field's focus, which the `.slint` gets from `init => self.focus()`.
    /// Run it when a [`SettingsStepMessage::NameEditing`] of `true` arrives.
    pub fn focus_name(&self) -> Task<SettingsStepMessage> {
        widget::operation::focus(self.name_id.clone())
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let content = widget::column![
            widget::space().height(Length::Fixed(TOP_GAP)),
            self.card(tokens),
            widget::space().height(Length::Fixed(CARD_GAP)),
            self.background_group(tokens),
            widget::space().height(Length::Fixed(GROUP_GAP)),
            self.version_group(tokens),
            widget::space().height(Length::Fixed(GROUP_GAP)),
            self.create_button(tokens),
        ]
        .width(Length::Fill);

        let content = widget::container(content)
            .padding([0.0, PADDING_HORIZONTAL])
            .width(Length::Fill);

        ZoomTransition::new(content)
            .phase(self.phase)
            .direction(self.direction)
            .key(SETTINGS_SCREEN_KEY)
            .into()
    }

    /// `card`: the name, the loader tag and the picked picture. Slint has no
    /// masks, so its file lays the card colour over the image and fades right;
    /// iced's gradient stop does the same over the picture.
    fn card(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let bar = widget::container(widget::space())
            .width(Length::Fixed(BAR_WIDTH))
            .height(Length::Fill)
            .style(move |_| widget::container::Style {
                background: Some(Background::Color(with_alpha(tokens.lavender, BAR_ALPHA))),
                ..widget::container::Style::default()
            });

        let mut base = widget::row![bar].height(Length::Fill);

        if let Some(handle) = &self.background_image {
            let picture = widget::image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover);

            let fade = widget::container(widget::space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| widget::container::Style {
                    background: Some(Background::Gradient(Gradient::Linear(
                        Linear::new(Radians(std::f32::consts::FRAC_PI_2))
                            .add_stop(
                                0.0,
                                slint_mix(tokens.dialog_background, tokens.surface_0, GRADIENT_MIX),
                            )
                            .add_stop(1.0, Color::TRANSPARENT),
                    ))),
                    ..widget::container::Style::default()
                });

            base = base
                .push(widget::space().width(Length::Fixed(IMAGE_INSET)))
                .push(
                    widget::container(widget::stack![picture, fade])
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .padding(Padding {
                            top: 1.0,
                            right: 1.0,
                            bottom: 1.0,
                            left: 0.0,
                        }),
                );
        }

        let shell = widget::container(base)
            .width(Length::Fill)
            .height(Length::Fixed(CARD_HEIGHT))
            .clip(true)
            .style(move |_| widget::container::Style {
                background: Some(Background::Color(with_alpha(tokens.surface_0, CARD_ALPHA))),
                border: Border {
                    color: with_alpha(tokens.surface_1, CARD_BORDER_ALPHA),
                    width: 1.0,
                    radius: CARD_RADIUS.into(),
                },
                ..widget::container::Style::default()
            });

        let body = widget::container(
            widget::column![
                self.name_row(tokens),
                widget::space().height(Length::Fixed(NAME_GAP)),
                self.details(tokens),
            ]
            .width(Length::Fill),
        )
        .padding(Padding {
            top: 9.0,
            right: 17.0,
            bottom: 0.0,
            left: 32.0,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(alignment::Vertical::Top);

        Faded::new(
            widget::stack![shell, body]
                .width(Length::Fill)
                .height(Length::Fixed(CARD_HEIGHT)),
            1.0,
        )
        .radius(CARD_RADIUS)
        .into()
    }

    /// The name, or the field that edits it. Slint's `TextInput` has no
    /// placeholder, so its file draws the default name over the field; iced's
    /// field has one, which is the same picture.
    fn name_row(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        if self.name_editing {
            let field = text_input(self.default_name, self.custom_name)
                .id(self.name_id.clone())
                .padding(Padding::ZERO)
                .size(Pixels(NAME_SIZE))
                .font(tokens.body_font())
                .width(Length::Fill)
                .on_input(SettingsStepMessage::CustomName)
                .on_submit(SettingsStepMessage::NameEditing(false))
                .style(move |_theme, _status| text_input::Style {
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border::default(),
                    icon: Color::TRANSPARENT,
                    placeholder: with_alpha(tokens.default_text_color, PLACEHOLDER_ALPHA),
                    value: with_alpha(tokens.default_text_color, LABEL_ALPHA),
                    selection: with_alpha(tokens.default_text_color, SELECTION_ALPHA),
                });

            return widget::container(field)
                .width(Length::Fill)
                .height(Length::Fixed(NAME_HEIGHT))
                .into();
        }

        let name = if self.custom_name.is_empty() {
            self.default_name
        } else {
            self.custom_name
        };

        let label = widget::text(name)
            .size(Pixels(NAME_SIZE))
            .font(tokens.body_font())
            .color(with_alpha(tokens.default_text_color, LABEL_ALPHA))
            .wrapping(Wrapping::None)
            .align_y(alignment::Vertical::Center);

        let glyph = AppIcon::new(tokens, EDIT_ICON)
            .size(NAME_HEIGHT)
            .color(with_alpha(tokens.default_text_color, LABEL_ALPHA));

        let row = widget::row![label, glyph]
            .spacing(EDIT_SPACING)
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill);

        widget::mouse_area(
            widget::container(row)
                .width(Length::Fill)
                .height(Length::Fixed(NAME_HEIGHT))
                .clip(true),
        )
        .on_release(SettingsStepMessage::NameEditing(true))
        .into()
    }

    /// `details`: the loader tag and, once a version is picked, the Minecraft
    /// line.
    fn details(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let loader = if self.mod_loader_type == NO_LOADER {
            "Vanilla"
        } else {
            self.mod_loader_type
        };
        let color = tag_color(tokens, self.mod_loader_type);

        let tag = widget::container(
            widget::text(loader)
                .size(Pixels(DETAILS_SIZE))
                .font(Font {
                    weight: Weight::Medium,
                    ..tokens.body_font()
                })
                .color(tokens.text_inverse)
                .align_y(alignment::Vertical::Center),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: TAG_PADDING,
            bottom: 0.0,
            left: TAG_PADDING,
        })
        .align_y(alignment::Vertical::Center)
        .style(move |_| widget::container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                radius: TAG_RADIUS.into(),
                ..Border::default()
            },
            ..widget::container::Style::default()
        });

        let mut details = widget::row![tag]
            .spacing(DETAILS_SPACING)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fixed(DETAILS_HEIGHT));

        if !self.minecraft_version.is_empty() {
            details = details.push(
                widget::row![
                    widget::text("Minecraft: ")
                        .size(Pixels(DETAILS_SIZE))
                        .font(Font {
                            weight: Weight::Light,
                            ..tokens.body_font()
                        })
                        .color(with_alpha(tokens.default_text_color, VERSION_KEY_ALPHA)),
                    widget::text(self.minecraft_version)
                        .size(Pixels(DETAILS_SIZE))
                        .font(Font {
                            weight: Weight::Medium,
                            ..tokens.body_font()
                        })
                        .color(with_alpha(tokens.default_text_color, LABEL_ALPHA)),
                ]
                .align_y(alignment::Vertical::Center),
            );
        }

        details.into()
    }

    fn background_group(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let mut pick = SettingItem::new(tokens, pick_label())
            .icon("image")
            .navigable(self.background_path.is_empty())
            .group_first(true)
            .on_press(SettingsStepMessage::PickBackground);

        // Once a file is picked, a "Remove image" button replaces the chevron.
        if !self.background_path.is_empty() {
            pick = pick.trailing(
                Button::new(tokens, remove_label())
                    .text_color(tokens.red)
                    .on_press(SettingsStepMessage::RemoveBackground),
            );
        }

        // The switch is inert, as in the `.slint`: the choice is not persisted.
        let use_as_launcher = SettingItem::new(tokens, use_label())
            .group_last(true)
            .item_disabled(self.background_path.is_empty())
            .trailing(Switch::new(tokens));

        SettingGroup::new(tokens, [pick, use_as_launcher]).into()
    }

    fn version_group(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let minecraft = SettingItem::new(tokens, minecraft_label())
            .icon("minecraft")
            .description(if self.minecraft_version.is_empty() {
                String::new()
            } else {
                selected(self.minecraft_version)
            })
            .navigable(true)
            .group_first(true)
            .on_press(SettingsStepMessage::Step(Step::MinecraftChoose));

        let loader = SettingItem::new(tokens, loader_label())
            .loading(self.mod_loader_loading)
            .trailing(
                Select::new(tokens, self.options)
                    .display_name(self.display_name)
                    .option_enabled(self.loader_option_enabled)
                    .value(self.mod_loader_type)
                    .on_selected(SettingsStepMessage::ModLoaderType)
                    .view(),
            );

        // Selecting a loader clears the version, which the message reports.
        let loader_version = SettingItem::new(tokens, loader_version_label())
            .icon("extension-puzzle-outline")
            .description(self.loader_version_description())
            .navigable(true)
            .item_disabled(self.minecraft_version.is_empty() || self.mod_loader_type == NO_LOADER)
            .group_last(true)
            .on_press(SettingsStepMessage::Step(Step::ModLoaderChoose));

        SettingGroup::new(tokens, [minecraft, loader, loader_version])
            .title(version_group_title())
            .into()
    }

    /// The loader version's description, from the three sentences the `.slint`
    /// nests.
    fn loader_version_description(&self) -> String {
        if self.minecraft_version.is_empty() {
            return select_minecraft_first().to_owned();
        }

        if self.mod_loader_version.is_empty() {
            return select_loader_version().to_owned();
        }

        selected(&format!(
            "{} {}",
            self.mod_loader_type, self.mod_loader_version
        ))
    }

    fn create_button(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let label = if self.creating {
            creating_label()
        } else {
            create_label()
        };

        // Needs a version, and a loader version when modded.
        let enabled = !self.creating
            && !self.minecraft_version.is_empty()
            && (self.mod_loader_type == NO_LOADER || !self.mod_loader_version.is_empty());

        let button = Button::new(tokens, label)
            .enabled(enabled)
            .on_press(SettingsStepMessage::Create);

        let button = if self.content_width > 0.0 {
            button.width(Some(self.content_width))
        } else {
            button
        };

        button.into()
    }
}

impl Default for SettingsStep<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `CreateInstance`'s callbacks: one variant per screen.
#[derive(Debug, Clone, PartialEq)]
pub enum CreateInstanceMessage {
    Settings(SettingsStepMessage),
    Minecraft(MinecraftChooseMessage),
    ModLoader(ModLoaderChooseMessage),
}

/// The create-instance dialog's content.
#[derive(Debug, Clone)]
pub struct CreateInstance<'a> {
    step: Step,
    shown: Step,
    dialog_width: f32,
    dialog_height: f32,
    settings: Option<SettingsStep<'a>>,
    minecraft: Option<MinecraftChoose<'a>>,
    mod_loader: Option<ModLoaderChoose<'a>>,
}

impl<'a> CreateInstance<'a> {
    /// The `.slint` component's defaults: 480×480, nothing mounted.
    pub fn new() -> Self {
        Self {
            step: Step::default(),
            shown: Step::default(),
            dialog_width: DIALOG_WIDTH,
            dialog_height: DIALOG_HEIGHT,
            settings: None,
            minecraft: None,
            mod_loader: None,
        }
    }

    /// `CreateInstanceState.step`: the screen the user asked for; the title
    /// follows it at once.
    pub fn step(mut self, step: Step) -> Self {
        self.step = step;
        self
    }

    /// `shown`: the screen actually mounted, following `step` only after the
    /// leave. Driving the leave from the mounted screen is what makes it play.
    pub fn shown(mut self, shown: Step) -> Self {
        self.shown = shown;
        self
    }

    /// `Dialog.dialog-width`.
    pub fn dialog_width(mut self, dialog_width: f32) -> Self {
        self.dialog_width = dialog_width;
        self
    }

    /// `Dialog.dialog-height`.
    pub fn dialog_height(mut self, dialog_height: f32) -> Self {
        self.dialog_height = dialog_height;
        self
    }

    /// The `settings` screen, with the phase, direction and
    /// [`CreateInstance::content_width`] the `.slint`'s markup would give it.
    pub fn settings(mut self, settings: SettingsStep<'a>) -> Self {
        self.settings = Some(settings);
        self
    }

    /// The `minecraft-choose` screen, sized to
    /// [`CreateInstance::version_screen_height`].
    pub fn minecraft(mut self, minecraft: MinecraftChoose<'a>) -> Self {
        self.minecraft = Some(minecraft);
        self
    }

    /// The `mod-loader-choose` screen, sized to
    /// [`CreateInstance::loader_screen_height`].
    pub fn mod_loader(mut self, mod_loader: ModLoaderChoose<'a>) -> Self {
        self.mod_loader = Some(mod_loader);
        self
    }

    /// `dialog.content-width - 8px - 2 * 8px`: the panel's inner width less its
    /// chrome, the scroll frame and the step's own padding. What [`SettingsStep`]
    /// needs for its full-width button.
    pub fn content_width(&self) -> f32 {
        (self.dialog_width - CONTENT_INSET - 2.0 * FRAME_INSET - 2.0 * PADDING_HORIZONTAL).max(0.0)
    }

    /// The content slot inside the dialog shell, before the scroll frame's own
    /// 4px inset.
    pub fn content_height(&self) -> f32 {
        (self.dialog_height - CONTENT_INSET).max(0.0)
    }

    /// `flick.height`: the scroll frame the mounted screen fills, which the
    /// `.slint` derives each screen's `screen-height` from.
    pub fn frame_height(&self) -> f32 {
        (self.content_height() - 2.0 * FRAME_INSET).max(0.0)
    }

    /// The version chooser's `screen-height`: the inner area less the title.
    pub fn version_screen_height(&self) -> f32 {
        self.frame_height() - VERSION_SCREEN_INSET
    }

    /// The loader chooser's `screen-height`: it fills what the title leaves and
    /// scrolls its own list.
    pub fn loader_screen_height(&self) -> f32 {
        self.frame_height() - TITLE_HEIGHT
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, CreateInstanceMessage> {
        let mut column = widget::column![self.title(tokens)].width(Length::Fill);

        match self.shown {
            Step::Settings => {
                if let Some(settings) = &self.settings {
                    column =
                        column.push(settings.view(tokens).map(CreateInstanceMessage::Settings));
                }
            }
            Step::MinecraftChoose => {
                if let Some(minecraft) = &self.minecraft {
                    column =
                        column.push(minecraft.view(tokens).map(CreateInstanceMessage::Minecraft));
                }
            }
            Step::ModLoaderChoose => {
                if let Some(mod_loader) = &self.mod_loader {
                    column = column.push(
                        mod_loader
                            .view(tokens)
                            .map(CreateInstanceMessage::ModLoader),
                    );
                }
            }
            Step::None => {}
        }

        // The dialog's scroll area; its scrollbar is hidden, as the `.slint`'s
        // `Flickable` has none.
        let frame: Element<'a, CreateInstanceMessage> = ScrollView::new(tokens, column)
            .scrollbar_disabled(true)
            .view();

        widget::container(frame)
            .padding(FRAME_INSET)
            .width(Length::Fill)
            .height(Length::Fixed(self.content_height()))
            .clip(true)
            .into()
    }

    /// The title follows [`CreateInstance::step`], not the mounted screen.
    fn title(&self, tokens: Tokens) -> Element<'a, CreateInstanceMessage> {
        let label = match self.step {
            Step::MinecraftChoose => title_minecraft(),
            Step::ModLoaderChoose => title_loader(),
            _ => title_create(),
        };

        widget::container(
            widget::text(label)
                .size(Pixels(TITLE_SIZE))
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill)
                .height(Length::Fixed(TITLE_SIZE))
                .align_y(alignment::Vertical::Center),
        )
        .padding(Padding {
            top: 8.0,
            right: 0.0,
            bottom: 0.0,
            left: 8.0,
        })
        .width(Length::Fill)
        .height(Length::Fixed(TITLE_HEIGHT))
        .align_y(alignment::Vertical::Top)
        .into()
    }
}

impl Default for CreateInstance<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `@tr("Selected {}", value)`.
fn selected(value: &str) -> String {
    selected_label().replace("{}", value)
}

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{
        CreateInstance, CreateInstanceMessage, MinecraftChoose, SettingsStep, SettingsStepMessage,
        Step,
    };
    use crate::graphics::Tokens;

    #[test]
    fn the_settings_step_builds() {
        let settings = SettingsStep::new()
            .default_name("1.20.1")
            .minecraft_version("1.20.1")
            .mod_loader_type("Fabric")
            .content_width(424.0);

        let element: Element<'_, SettingsStepMessage, Theme> = settings.view(Tokens::default());

        let _ = element;
    }

    #[test]
    fn the_dialog_builds_whichever_screen_is_mounted() {
        let settings = SettingsStep::new().default_name("1.20.1");
        let minecraft = MinecraftChoose::new().screen_height(438.0);

        for shown in [Step::None, Step::Settings, Step::MinecraftChoose] {
            let dialog = CreateInstance::new()
                .step(Step::Settings)
                .shown(shown)
                .settings(settings.clone())
                .minecraft(minecraft.clone());

            let element: Element<'_, CreateInstanceMessage, Theme> = dialog.view(Tokens::default());

            let _ = element;
        }
    }

    #[test]
    fn the_screens_are_sized_from_the_dialog_frame() {
        let dialog = CreateInstance::new()
            .dialog_width(600.0)
            .dialog_height(480.0);

        assert_eq!(dialog.frame_height(), 440.0);
        assert_eq!(dialog.content_width(), 600.0 - 32.0 - 8.0 - 16.0);
        assert_eq!(dialog.version_screen_height(), 440.0 - 42.0);
        assert_eq!(dialog.loader_screen_height(), 440.0 - 40.0);
    }
}
