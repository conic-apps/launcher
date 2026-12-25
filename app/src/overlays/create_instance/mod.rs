// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The new-instance dialog, its settings step and the chooser screens.
//!
//! The dialog is the dialog shell's content: the title row, the scroll frame and
//! the mounted screen; the panel and its dismissal belong to the caller. iced has
//! no timers in a view, so the caller drives the step machine and passes the
//! measurements in; it also cannot blur a field, size a button to its parent or
//! scale one glyph, so the caller ends edits and the name is clipped.

pub mod controller;
pub mod minecraft_choose;

pub mod mod_loader_choose;

mod search_box;
mod version_list;
mod version_row;

pub use version_row::Icon;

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

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase, ZoomTransition};
use crate::graphics::widgets::display::instance_card::tag_color;
use crate::graphics::widgets::{
    AppIcon, Button, ModLoaderKind, ScrollView, Select, SettingGroup, SettingItem, Switch,
};
use iced::widget::Faded;
use instance::ModLoaderType;

use minecraft_choose::{MinecraftChoose, MinecraftChooseMessage};
use mod_loader_choose::{ModLoaderChoose, ModLoaderChooseMessage};

const PADDING_HORIZONTAL: f32 = 8.0;
const TOP_GAP: f32 = 4.0;
const CARD_GAP: f32 = 12.0;
const GROUP_GAP: f32 = 16.0;
const CARD_HEIGHT: f32 = 60.0;
const CARD_RADIUS: f32 = 8.0;
const CARD_ALPHA: f32 = 0.4;
const CARD_BORDER_ALPHA: f32 = 0.8;
/// iced's container borders cover all four edges, so a bar stands in for the top
/// hairline.
const BAR_WIDTH: f32 = 16.0;
const BAR_ALPHA: f32 = 0.8;
const IMAGE_INSET: f32 = 100.0;
const GRADIENT_MIX: f32 = 0.4;
const NAME_SIZE: f32 = 16.0;
const NAME_HEIGHT: f32 = 16.0;
const EDIT_SPACING: f32 = 4.0;
const EDIT_ICON: &str = "create-outline";
const NAME_GAP: f32 = 6.0;
const DETAILS_HEIGHT: f32 = 13.0;
const DETAILS_SPACING: f32 = 8.0;
const DETAILS_SIZE: f32 = 11.0;
const TAG_HEIGHT: f32 = 13.0;
const TAG_PADDING: f32 = 6.0;
const TAG_RADIUS: f32 = 100.0;
const LABEL_ALPHA: f32 = 0.9;
const VERSION_KEY_ALPHA: f32 = 0.72;
/// iced's `text_input::Style` carries one selection colour, so the selection's
/// foreground is iced's own.
const SELECTION_ALPHA: f32 = 0.3;
const PLACEHOLDER_ALPHA: f32 = 0.8;
const TITLE_HEIGHT: f32 = 40.0;
const TITLE_SIZE: f32 = 16.0;
const VERSION_SCREEN_INSET: f32 = 42.0;
const FRAME_INSET: f32 = 4.0;
const CONTENT_INSET: f32 = 32.0;
const DIALOG_WIDTH: f32 = 480.0;
const DIALOG_HEIGHT: f32 = 480.0;

fn pick_label() -> &'static str {
    crate::i18n::create_instance::create_instance::set_background_image()
}
fn use_label() -> &'static str {
    crate::i18n::create_instance::create_instance::use_instance_background_as_launcher_background()
}
fn remove_label() -> &'static str {
    crate::i18n::create_instance::create_instance::remove_image()
}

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

fn selected_label() -> &'static str {
    crate::i18n::create_instance::create_instance::selected()
}
fn select_loader_version() -> &'static str {
    crate::i18n::create_instance::create_instance::click_to_select_a_mod_loader_version()
}
fn select_minecraft_first() -> &'static str {
    crate::i18n::create_instance::create_instance::select_a_minecraft_version_first()
}

fn create_label() -> &'static str {
    crate::i18n::create_instance::create_instance::create_instance()
}
fn creating_label() -> &'static str {
    crate::i18n::create_instance::create_instance::creating()
}

fn title_minecraft() -> &'static str {
    crate::i18n::create_instance::create_instance::select_minecraft_version()
}
fn title_loader() -> &'static str {
    crate::i18n::create_instance::create_instance::select_mod_loader()
}
fn title_create() -> &'static str {
    crate::i18n::create_instance::create_instance::create_new_instance()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Step {
    /// Nothing mounted, which is what a closed dialog leaves behind.
    #[default]
    None,
    Settings,
    MinecraftChoose,
    ModLoaderChoose,
}

/// The mod loader a new instance can pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ModLoader {
    #[default]
    None,
    Fabric,
    Quilt,
    Forge,
    Neoforge,
}

impl ModLoader {
    /// The four loaders in the order the controller fetches them.
    pub const ALL: [ModLoader; 4] = [
        ModLoader::Fabric,
        ModLoader::Quilt,
        ModLoader::Forge,
        ModLoader::Neoforge,
    ];

    /// The five options in the picker's order: "None" first.
    pub const OPTIONS: [ModLoader; 5] = [
        ModLoader::None,
        ModLoader::Fabric,
        ModLoader::Quilt,
        ModLoader::Neoforge,
        ModLoader::Forge,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Fabric => "Fabric",
            Self::Quilt => "Quilt",
            Self::Forge => "Forge",
            Self::Neoforge => "Neoforge",
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Fabric => "fabric",
            Self::Quilt => "quilt",
            Self::Forge => "forge",
            Self::Neoforge => "neoforge",
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "fabric" => Self::Fabric,
            "quilt" => Self::Quilt,
            "forge" => Self::Forge,
            "neoforge" | "neo-forge" => Self::Neoforge,
            _ => Self::None,
        }
    }

    /// The tag the card and loader chooser draw.
    pub const fn kind(self) -> ModLoaderKind {
        match self {
            Self::None => ModLoaderKind::Vanilla,
            Self::Fabric => ModLoaderKind::Fabric,
            Self::Quilt => ModLoaderKind::Quilt,
            Self::Forge => ModLoaderKind::Forge,
            Self::Neoforge => ModLoaderKind::Neoforge,
        }
    }

    /// The instance runtime's loader, absent for "None".
    pub fn to_instance(self) -> Option<ModLoaderType> {
        match self {
            Self::None => None,
            Self::Fabric => Some(ModLoaderType::Fabric),
            Self::Quilt => Some(ModLoaderType::Quilt),
            Self::Forge => Some(ModLoaderType::Forge),
            Self::Neoforge => Some(ModLoaderType::Neoforge),
        }
    }
}

/// `SettingsStep`'s callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsStepMessage {
    /// The edit glyph sets it true and the field's submit sets it false.
    NameEditing(bool),
    CustomName(String),
    PickBackground,
    RemoveBackground,
    Step(Step),
    /// Selecting a loader also clears the loader version.
    ModLoaderType(ModLoader),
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
    mod_loader_type: ModLoader,
    mod_loader_loading: bool,
    mod_loader_version: &'a str,
    loader_option_enabled: &'a [bool],
    content_width: f32,
    name_id: widget::Id,
    options: &'a [String],
    display_name: &'a [String],
}

/// Built once because the select borrows the table for the element's lifetime.
fn loader_options() -> &'static [String] {
    static OPTIONS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

    OPTIONS.get_or_init(|| {
        ModLoader::OPTIONS
            .iter()
            .map(|loader| loader.name().to_owned())
            .collect()
    })
}

fn loader_display_name() -> &'static [String] {
    static NAMES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

    NAMES.get_or_init(|| {
        ModLoader::OPTIONS
            .iter()
            .map(|loader| match loader {
                ModLoader::None => crate::i18n::create_instance::create_instance::none().to_owned(),
                _ => loader.name().to_owned(),
            })
            .collect()
    })
}

impl<'a> SettingsStep<'a> {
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
            mod_loader_type: ModLoader::None,
            mod_loader_loading: false,
            mod_loader_version: "",
            loader_option_enabled: &[true; 5],
            content_width: 0.0,
            name_id: widget::Id::unique(),
            options: loader_options(),
            display_name: loader_display_name(),
        }
    }

    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    pub fn custom_name(mut self, custom_name: &'a str) -> Self {
        self.custom_name = custom_name;
        self
    }

    /// The name the instance gets when the field is empty, and its placeholder.
    pub fn default_name(mut self, default_name: &'a str) -> Self {
        self.default_name = default_name;
        self
    }

    pub fn name_editing(mut self, name_editing: bool) -> Self {
        self.name_editing = name_editing;
        self
    }

    /// Whether a picture was picked, and what "Remove image" clears.
    pub fn background_path(mut self, background_path: &'a str) -> Self {
        self.background_path = background_path;
        self
    }

    /// The picture the card fades out from the inset.
    pub fn background_image(mut self, background_image: image::Handle) -> Self {
        self.background_image = Some(background_image);
        self
    }

    /// The button reads "Creating..." and is disabled.
    pub fn creating(mut self, creating: bool) -> Self {
        self.creating = creating;
        self
    }

    pub fn minecraft_version(mut self, minecraft_version: &'a str) -> Self {
        self.minecraft_version = minecraft_version;
        self
    }

    pub fn mod_loader_type(mut self, mod_loader_type: ModLoader) -> Self {
        self.mod_loader_type = mod_loader_type;
        self
    }

    /// The spinner beside "Mod loader".
    pub fn mod_loader_loading(mut self, mod_loader_loading: bool) -> Self {
        self.mod_loader_loading = mod_loader_loading;
        self
    }

    pub fn mod_loader_version(mut self, mod_loader_version: &'a str) -> Self {
        self.mod_loader_version = mod_loader_version;
        self
    }

    /// One flag per option, in the select's order.
    pub fn loader_option_enabled(mut self, loader_option_enabled: &'a [bool]) -> Self {
        self.loader_option_enabled = loader_option_enabled;
        self
    }

    /// iced's [`Button`] takes a fixed width, so the caller gives the step the
    /// dialog's inner width.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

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

    /// The card: the name, the loader tag and the picked picture. iced's gradient
    /// stop lays the card colour over the image and fades right.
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
                                color_mix(tokens.dialog_background, tokens.surface_0, GRADIENT_MIX),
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

    /// The name, or the field that edits it, whose placeholder is the default
    /// name.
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

    /// The loader tag and, once a version is picked, the Minecraft line.
    fn details(&self, tokens: Tokens) -> Element<'a, SettingsStepMessage> {
        let kind = self.mod_loader_type.kind();
        let loader = kind.name();
        let color = tag_color(tokens, kind);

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

        // The switch is inert: the choice is not persisted.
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
                    .value(self.mod_loader_type.name())
                    .on_selected(|name| {
                        SettingsStepMessage::ModLoaderType(ModLoader::from_name(&name))
                    })
                    .view(),
            );

        // Selecting a loader clears the version, which the message reports.
        let loader_version = SettingItem::new(tokens, loader_version_label())
            .icon("extension-puzzle-outline")
            .description(self.loader_version_description())
            .navigable(true)
            .item_disabled(
                self.minecraft_version.is_empty() || self.mod_loader_type == ModLoader::None,
            )
            .group_last(true)
            .on_press(SettingsStepMessage::Step(Step::ModLoaderChoose));

        SettingGroup::new(tokens, [minecraft, loader, loader_version])
            .title(version_group_title())
            .into()
    }

    /// The loader version's description, from three nested sentences.
    fn loader_version_description(&self) -> String {
        if self.minecraft_version.is_empty() {
            return select_minecraft_first().to_owned();
        }

        if self.mod_loader_version.is_empty() {
            return select_loader_version().to_owned();
        }

        selected(&format!(
            "{} {}",
            self.mod_loader_type.name(),
            self.mod_loader_version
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
            && (self.mod_loader_type == ModLoader::None || !self.mod_loader_version.is_empty());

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

    /// The screen the user asked for; the title follows it at once.
    pub fn step(mut self, step: Step) -> Self {
        self.step = step;
        self
    }

    /// The screen actually mounted, following `step` only after the leave.
    pub fn shown(mut self, shown: Step) -> Self {
        self.shown = shown;
        self
    }

    pub fn dialog_width(mut self, dialog_width: f32) -> Self {
        self.dialog_width = dialog_width;
        self
    }

    pub fn dialog_height(mut self, dialog_height: f32) -> Self {
        self.dialog_height = dialog_height;
        self
    }

    /// The `settings` screen, with the phase, direction and
    /// [`CreateInstance::content_width`] it is sized from.
    pub fn settings(mut self, settings: SettingsStep<'a>) -> Self {
        self.settings = Some(settings);
        self
    }

    /// The Minecraft chooser, sized to [`CreateInstance::version_screen_height`].
    pub fn minecraft(mut self, minecraft: MinecraftChoose<'a>) -> Self {
        self.minecraft = Some(minecraft);
        self
    }

    /// The loader chooser, sized to [`CreateInstance::loader_screen_height`].
    pub fn mod_loader(mut self, mod_loader: ModLoaderChoose<'a>) -> Self {
        self.mod_loader = Some(mod_loader);
        self
    }

    /// The panel's inner width less its chrome, scroll frame and the step's
    /// padding; what [`SettingsStep`] needs for its full-width button.
    pub fn content_width(&self) -> f32 {
        (self.dialog_width - CONTENT_INSET - 2.0 * FRAME_INSET - 2.0 * PADDING_HORIZONTAL).max(0.0)
    }

    /// The content slot before the scroll frame's own inset.
    pub fn content_height(&self) -> f32 {
        (self.dialog_height - CONTENT_INSET).max(0.0)
    }

    /// The scroll frame each screen's height is derived from.
    pub fn frame_height(&self) -> f32 {
        (self.content_height() - 2.0 * FRAME_INSET).max(0.0)
    }

    /// The inner area less the title.
    pub fn version_screen_height(&self) -> f32 {
        self.frame_height() - VERSION_SCREEN_INSET
    }

    /// It fills what the title leaves and scrolls its own list.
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

        // The dialog's scroll area; its scrollbar is hidden.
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
        CreateInstance, CreateInstanceMessage, MinecraftChoose, ModLoader, SettingsStep,
        SettingsStepMessage, Step,
    };
    use crate::graphics::Tokens;

    #[test]
    fn the_settings_step_builds() {
        let settings = SettingsStep::new()
            .default_name("1.20.1")
            .minecraft_version("1.20.1")
            .mod_loader_type(ModLoader::Fabric)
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
