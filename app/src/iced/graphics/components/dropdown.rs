// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/dropdown-select.slint`: the dropdown the language picker uses.
//!
//! The field is iced's `pick_list`: its style carries the background, the border
//! and the radius, and its menu style the panel that
//! `overlays/dropdown-overlay.slint` draws for the `.slint` component. Its height
//! is the line height plus the padding, so the vertical padding is derived from
//! the component's 28px.
//!
//! iced's menu and that overlay disagree about what a menu can be made of, and
//! the panel below is where that shows. `pick_list` hands its own padding to the
//! menu and derives a row's height from it, which pins a row to the field's
//! height: the overlay's 26px rows with 4px gaps, its 10px inset and its 8px of
//! panel padding cannot be reproduced, so a row is a row of the field's height
//! and every label starts at the field's 8px. A row is also filled with one
//! colour for the option under the pointer and with nothing for the current one,
//! where the overlay paints the current row at 9% white and the hovered one at
//! 12%; the port keeps the stronger hover, so the row the pointer is on reads as
//! the choice about to be made. Neither the row's own radius nor its 30ms fade
//! has a style to sit in either: the menu rounds a filled row with the panel's
//! radius.
//!
//! Four more things the `.slint` component only has because the overlay is
//! global have no counterpart. `dropdown-id` routes `DropdownSelect.choose-serial` back
//! to the component that asked, the anchor properties place the overlay, and
//! `is-open` with the `chevron-flip` animation turn the chevron over. `pick_list`
//! owns, places and draws its own menu, so the component reports and receives
//! keys through `value` and `selected` alone, and the chevron's `Handle` only
//! switches between the animation's two ends.
//!
//! The label of an option is its `Display`, so `icon` — which the overlay draws
//! beside the label — reaches nothing: iced's menu draws text and no per-option
//! content.

use std::rc::Rc;

use iced::advanced::text::{LineHeight, Shaping};
use iced::widget::{overlay::menu, pick_list};
use iced::{Background, Border, Color, Element, Length, Pixels, Shadow, Theme, Vector};

use crate::iced_frontend::graphics::theme::Tokens;

/// `height: 28px`.
const HEIGHT: f32 = 28.0;

/// `font-size: 12px`, on the field and in the menu.
const TEXT_SIZE: f32 = 12.0;

/// The line height iced's `pick_list` defaults to, taken as the text's height so
/// that [`PADDING_Y`] can produce [`HEIGHT`].
const LINE_HEIGHT: f32 = 1.3;

/// `padding-left: 8px`, the field's inset from `HorizontalLayout`.
const TEXT_INSET: f32 = 8.0;

/// `select-width: 240px`.
const SELECT_WIDTH: f32 = 240.0;

/// `AppIcon { size: 14px }`, the chevron.
const CHEVRON_SIZE: f32 = 14.0;

/// `Theme.default-text-color.transparentize(0.1)`, the label and the chevron.
const LABEL: f32 = 0.9;

/// `drop-shadow-blur: 10px` on the panel.
const MENU_SHADOW_BLUR: f32 = 10.0;

/// `option-touch.has-hover ? #ffffff1f`: the panel's two whites have no token.
const MENU_HOVERED: u8 = 0x1f;

/// The padding that makes iced's `pick_list` [`HEIGHT`] tall.
const PADDING_Y: f32 = (HEIGHT - TEXT_SIZE * LINE_HEIGHT) / 2.0;

/// An option of the dropdown: the key a selection reports, the label it shows
/// and the icon the `.slint` overlay would draw beside the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropdownOption {
    pub key: String,
    pub label: String,
    pub icon: String,
}

impl std::fmt::Display for DropdownOption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.label)
    }
}

/// A dropdown select.
pub struct DropdownSelect<'a, Message> {
    tokens: Tokens,
    options: &'a [DropdownOption],
    placeholder: &'a str,
    select_width: f32,
    value: &'a str,
    on_selected: Rc<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message> DropdownSelect<'a, Message> {
    /// The `.slint` component's defaults: no placeholder, 240px wide and no
    /// value. The selection callback is not optional, unlike the other
    /// controls': iced's `pick_list` has no form without a selection message.
    pub fn new(
        tokens: Tokens,
        options: &'a [DropdownOption],
        on_selected: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            tokens,
            options,
            placeholder: "",
            select_width: SELECT_WIDTH,
            value: "",
            on_selected: Rc::new(on_selected),
        }
    }

    /// `placeholder`, shown while `value` names no option — an empty value, the
    /// "follow system" one, shows it too.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// `select-width`.
    pub fn select_width(mut self, width: f32) -> Self {
        self.select_width = width;
        self
    }

    /// `value`: the key of the picked option.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    pub fn view<Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
    {
        let tokens = self.tokens;
        let on_selected = Rc::clone(&self.on_selected);
        let selected = self.options.iter().find(|option| option.key == self.value);

        pick_list(self.options, selected, move |option: DropdownOption| {
            on_selected(option.key)
        })
        .placeholder(self.placeholder)
        .width(Length::Fixed(self.select_width))
        .padding([PADDING_Y, TEXT_INSET])
        .text_size(Pixels(TEXT_SIZE))
        .font(tokens.body_font())
        .handle(handle::<Renderer>())
        .style(move |_, status| field_style(tokens, status))
        .menu_style(move |_| menu_style(tokens))
        .into()
    }
}

fn handle<Renderer>() -> pick_list::Handle<iced::Font>
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
{
    let icon = |code_point| pick_list::Icon {
        font: Renderer::ICON_FONT,
        code_point,
        size: Some(Pixels(CHEVRON_SIZE)),
        line_height: LineHeight::default(),
        shaping: Shaping::Basic,
    };

    pick_list::Handle::Dynamic {
        open: icon(Renderer::SCROLL_UP_ICON),
        closed: icon(Renderer::SCROLL_DOWN_ICON),
    }
}

fn field_style(tokens: Tokens, status: pick_list::Status) -> pick_list::Style {
    let hovered = matches!(
        status,
        pick_list::Status::Hovered | pick_list::Status::Opened { is_hovered: true }
    );

    let label = alpha(tokens.default_text_color, LABEL);

    pick_list::Style {
        text_color: label,
        // The `.slint` component draws the placeholder as the same `Text` with
        // the same colour, so the two agree rather than dimming.
        placeholder_color: label,
        handle_color: label,
        background: Background::Color(if hovered {
            tokens.controllers_background_hover
        } else {
            tokens.controllers_background
        }),
        border: Border {
            color: tokens.controllers_border,
            width: 1.0,
            radius: tokens.controllers_border_radius.into(),
        },
    }
}

fn menu_style(tokens: Tokens) -> menu::Style {
    menu::Style {
        background: Background::Color(tokens.base),
        border: Border {
            color: tokens.controllers_border,
            width: 1.0,
            radius: tokens.dialog_border_radius.into(),
        },
        text_color: alpha(tokens.default_text_color, LABEL),
        selected_text_color: alpha(tokens.default_text_color, LABEL),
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

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{DropdownOption, DropdownSelect, HEIGHT, LINE_HEIGHT, PADDING_Y, TEXT_SIZE};
    use crate::iced_frontend::graphics::Tokens;

    /// iced reports no height for a `pick_list`: it is the line height plus the
    /// padding, so the padding is what keeps the field the `.slint` height.
    #[test]
    fn the_padding_feeds_the_fields_height() {
        let height = TEXT_SIZE * LINE_HEIGHT + PADDING_Y * 2.0;

        assert!(
            (height - HEIGHT).abs() < 0.001,
            "the field is {height} tall"
        );
    }

    #[test]
    fn the_field_is_as_wide_as_its_property_asks() {
        let element: Element<'_, (), Theme, iced::Renderer> =
            DropdownSelect::new(Tokens::default(), &[], |_| ()).view();

        assert_eq!(element.as_widget().size_hint().width, Length::Fixed(240.0));
    }

    #[test]
    fn an_option_shows_its_label_not_its_key() {
        let option = DropdownOption {
            key: "zh_TW".to_owned(),
            label: "繁體中文".to_owned(),
            icon: String::new(),
        };

        assert_eq!(option.to_string(), "繁體中文");
    }
}
