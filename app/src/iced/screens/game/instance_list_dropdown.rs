// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/instance-list-dropdown.slint`: the sort and group selectors of
//! the instance list's toolbar.
//!
//! The head is the `.slint` component's: a surface-1 label chip, the selected
//! option's label and a 14px chevron, in one surface-0 box with a 4px radius.
//! The menu is iced's `pick_list`: it owns opening, closing, the pointer, the
//! keyboard and the panel, so the port has no `Dropdown` global to route a
//! `choose-serial` through and no anchor to compute.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `pick_list` draws its own field, which is a text and a handle in one row,
//!   so the chip and the 13px selection cannot be its content. The head is the
//!   layer under a `pick_list` whose field is transparent and `Length::Fill`,
//!   which keeps the clicks, the menu and the keyboard in iced's widget while
//!   the pixels are the `.slint`'s. Its padding makes that invisible field
//!   exactly [`HEIGHT`] tall, so the whole head is live.
//! * `animate chevron-flip { 200ms; ease-in-out }` and the opacity dip that
//!   goes with it need per-widget state that a `view` does not have, so the
//!   chevron swaps `chevron-down` for `chevron-up`, which is the flip's end
//!   without the 200ms in between — and is what the icon set has instead of a
//!   vertical scale iced cannot express.
//! * `overflow: elide` on the selected label: iced shapes no ellipsis, so the
//!   label is one unwrapped line that the box clips.
//! * `dropdown-id` names the dropdown to the `Dropdown` global so the global's
//!   chosen key finds its way back. `pick_list` hands the choice to its own
//!   closure, so the id is kept for the caller's bookkeeping and nothing else.
//! * `out property <bool> opened` is read by nobody in `.slint` but the
//!   viewport's collapse lock; iced's `pick_list` reports open and close as
//!   [`Message::Opened`], which is where a screen keeps that.

use crate::iced_frontend::i18n::tr;

use iced::advanced::text::{LineHeight, Shaping};
use iced::widget::overlay::menu;
use iced::widget::pick_list::{self, Handle, Icon, PickList};
use iced::widget::{Stack, container, row, text};
use iced::{Background, Border, Color, Element, Font, Length, Padding, Pixels, Shadow, Vector};

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::{AppIcon, DropdownOption};

/// `height: 25px`.
const HEIGHT: f32 = 25.0;

/// `border-radius: 4px`, on the root and on the label chip.
const RADIUS: f32 = 4.0;

/// `font-size: 13px` on the chip's label and on the selection.
const TEXT_SIZE: f32 = 13.0;

/// The line height iced's `pick_list` defaults to, taken as the text's height so
/// that [`FIELD_PADDING_Y`] can produce [`HEIGHT`].
const LINE_HEIGHT: f32 = 1.3;

/// The label chip's `padding-left` and `padding-right`.
const LABEL_PADDING_X: f32 = 12.0;

/// The selected box's `padding-left` and `padding-right`.
const SELECTED_PADDING_X: f32 = 12.0;

/// `AppIcon { size: 14px }`, the chevron.
const CHEVRON_SIZE: f32 = 14.0;

/// `Theme.default-text-color.transparentize(0.1)` on the chip, the selection and
/// the chevron.
const LABEL_ALPHA: f32 = 0.9;

/// The padding that makes iced's field [`HEIGHT`] tall with its text centred.
const FIELD_PADDING_Y: f32 = (HEIGHT - TEXT_SIZE * LINE_HEIGHT) / 2.0;

/// `option-touch.has-hover ? #ffffff1f`, from
/// `overlays/dropdown-overlay.slint`: the same panel `DropdownSelect` draws.
const MENU_HOVERED: u8 = 0x1f;

/// `drop-shadow-blur: 10px` on that panel.
const MENU_SHADOW_BLUR: f32 = 10.0;

/// This dropdown's messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `select(string)`: the key of the option that was picked.
    Select(String),
    /// The `opened` out property: the menu was opened or closed.
    Opened(bool),
}

/// A sort or group selector.
pub struct InstanceListDropdown<'a> {
    label: &'a str,
    selected: &'a str,
    options: &'a [DropdownOption],
    selected_key: &'a str,
    dropdown_id: &'a str,
    opened: bool,
}

impl<'a> InstanceListDropdown<'a> {
    /// The `.slint` component's defaults: an empty label and selection, no
    /// options, no key and the `instance-list` id.
    pub fn new(options: &'a [DropdownOption]) -> Self {
        Self {
            label: "",
            selected: "",
            options,
            selected_key: "",
            dropdown_id: "instance-list",
            opened: false,
        }
    }

    /// `label`: the chip's text, `@tr("Sort")` or `@tr("Group")`.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// `selected`: the display text of the current choice.
    pub fn selected(mut self, selected: &'a str) -> Self {
        self.selected = selected;
        self
    }

    /// `selected-key`: the key the menu marks as current.
    pub fn selected_key(mut self, selected_key: &'a str) -> Self {
        self.selected_key = selected_key;
        self
    }

    /// `dropdown-id`, kept for the caller: the port's menu does not route
    /// through a global.
    pub fn dropdown_id(mut self, dropdown_id: &'a str) -> Self {
        self.dropdown_id = dropdown_id;
        self
    }

    /// `opened`: the chevron turns over while the menu is down.
    pub fn opened(mut self, opened: bool) -> Self {
        self.opened = opened;
        self
    }

    /// The id this dropdown was given; the `.slint` property is what the
    /// `Dropdown` global keyed on.
    pub fn id(&self) -> &'a str {
        self.dropdown_id
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let field = self.field(tokens);

        Stack::new()
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .push(self.head(tokens))
            .push(field)
            .into()
    }

    /// The chip, the selection and the chevron: the pixels of the head.
    fn head(&self, tokens: Tokens) -> Element<'a, Message> {
        let label = alpha(tokens.default_text_color, LABEL_ALPHA);

        // `label-box`'s `padding-top`/`padding-bottom` centre a 13px text in a
        // 25px row, which is also what `vertical-stretch: 0` leaves it at.
        let chip = container(
            text(self.label)
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .color(label),
        )
        .height(Length::Fixed(HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: LABEL_PADDING_X,
            bottom: 0.0,
            left: LABEL_PADDING_X,
        })
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| filled(tokens.surface_1, RADIUS));

        let chevron = AppIcon::new(
            tokens,
            if self.opened {
                "chevron-up"
            } else {
                "chevron-down"
            },
        )
        .size(CHEVRON_SIZE)
        .color(label)
        .view();

        let selection = container(
            row![
                text(self.selected)
                    .size(Pixels(TEXT_SIZE))
                    .font(tokens.body_font())
                    .color(label)
                    .wrapping(iced::widget::text::Wrapping::None)
                    .width(Length::Fill),
                chevron,
            ]
            .align_y(iced::Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: SELECTED_PADDING_X,
            bottom: 0.0,
            left: SELECTED_PADDING_X,
        })
        .align_y(iced::alignment::Vertical::Center)
        .clip(true);

        container(row![chip, selection].height(Length::Fixed(HEIGHT)))
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .style(move |_| filled(tokens.surface_0, RADIUS))
            .into()
    }

    /// iced's `pick_list`, drawn transparent and laid over the head so the
    /// clicks, the menu and the keyboard stay iced's.
    fn field(&self, tokens: Tokens) -> Element<'a, Message> {
        let selected = self
            .options
            .iter()
            .find(|option| option.key == self.selected_key);

        PickList::new(self.options, selected, |option: DropdownOption| {
            Message::Select(option.key)
        })
        .width(Length::Fill)
        .padding(Padding {
            top: FIELD_PADDING_Y,
            right: 0.0,
            bottom: FIELD_PADDING_Y,
            left: 0.0,
        })
        .text_size(Pixels(TEXT_SIZE))
        .font(tokens.body_font())
        .handle(handle())
        .style(|_, _| pick_list::Style {
            text_color: Color::TRANSPARENT,
            placeholder_color: Color::TRANSPARENT,
            handle_color: Color::TRANSPARENT,
            background: Background::Color(Color::TRANSPARENT),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
        })
        .menu_style(move |_| menu_style(tokens))
        .on_open(Message::Opened(true))
        .on_close(Message::Opened(false))
        .into()
    }
}

/// The head draws the chevron, so the field's own handle is the one iced insists
/// on and nobody sees.
fn handle() -> Handle<Font> {
    Handle::Static(Icon {
        font: Font::DEFAULT,
        code_point: ' ',
        size: Some(Pixels(CHEVRON_SIZE)),
        line_height: LineHeight::default(),
        shaping: Shaping::Basic,
    })
}

/// `overlays/dropdown-overlay.slint`, the panel both dropdowns open: the values
/// are `DropdownSelect`'s port, repeated here because a menu style belongs to
/// the widget that opens it.
fn menu_style(tokens: Tokens) -> menu::Style {
    menu::Style {
        background: Background::Color(tokens.base),
        border: Border {
            color: tokens.controllers_border,
            width: 1.0,
            radius: tokens.dialog_border_radius.into(),
        },
        text_color: alpha(tokens.default_text_color, LABEL_ALPHA),
        selected_text_color: alpha(tokens.default_text_color, LABEL_ALPHA),
        selected_background: Background::Color(alpha(
            Color::WHITE,
            f32::from(MENU_HOVERED) / 255.0,
        )),
        shadow: Shadow {
            color: Color::from_rgba8(0x45, 0x00, 0x61, f32::from(0x1d_u8) / 255.0),
            offset: Vector::ZERO,
            blur_radius: MENU_SHADOW_BLUR,
        },
    }
}

fn filled(color: Color, radius: f32) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..iced::widget::container::Style::default()
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
