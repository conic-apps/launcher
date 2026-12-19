// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/select.slint`: the segmented select.
//!
//! A row of options with 1px separators, the picked one filled with the lavender
//! accent. The `.slint` component draws the row inside a 1px border, so the outer
//! `container` uses that border as its padding: the 22px cells sit on the inner
//! 22px and the border makes up the rest of the 24px height.
//!
//! Three things the `.slint` component gets from its `Rectangle` and iced does
//! not. A separator needs a column of its own, because a `container` can only
//! draw a border on all four sides, which widens the row by a pixel per
//! separator. The rounded `clip` that trims the end options' fill to the border
//! radius has no counterpart, so those two corners stay square. And
//! `FocusManager.clear()` — Slint's way of dropping the focused field when a
//! select is clicked — belongs to the caller here: iced's focus is moved by an
//! operation on the widget tree, not by a widget.
//!
//! `display-name` and `option-enabled` are taken as slices parallel to
//! `options`, exactly as the `.slint` component takes them; a `display-name`
//! that does not reach an option leaves that option showing its own key, and an
//! `option-enabled` that does not reach it leaves it enabled.

use std::rc::Rc;

use iced::widget::{Row, container, mouse_area, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Theme};

use crate::graphics::theme::Tokens;

/// `width: option-label.preferred-width + 16px`.
const CELL_PADDING: f32 = 8.0;

/// `height: 22px`.
const CELL_HEIGHT: f32 = 22.0;

/// `border-width: 1px`, on the root and on every separator.
const BORDER: f32 = 1.0;

/// `border-radius: 4px`.
const RADIUS: f32 = 4.0;

/// `font-size: 12px`.
const TEXT_SIZE: f32 = 12.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const LABEL: f32 = 0.9;

/// The `opacity: … ? 0.4 : 1.0` of an option that cannot be picked. There is no
/// per-widget opacity, so its colors carry the alpha.
const OPTION_DISABLED: f32 = 0.4;

/// A segmented select.
pub struct Select<'a, Message> {
    tokens: Tokens,
    options: &'a [String],
    display_name: &'a [String],
    option_enabled: &'a [bool],
    value: &'a str,
    on_selected: Option<Rc<dyn Fn(String) -> Message + 'a>>,
}

impl<'a, Message> Select<'a, Message> {
    /// `display-name` and `option-enabled` empty, an empty `value`.
    pub fn new(tokens: Tokens, options: &'a [String]) -> Self {
        Self {
            tokens,
            options,
            display_name: &[],
            option_enabled: &[],
            value: "",
            on_selected: None,
        }
    }

    /// `display-name`, parallel to `options`.
    pub fn display_name(mut self, display_name: &'a [String]) -> Self {
        self.display_name = display_name;
        self
    }

    /// `option-enabled`, parallel to `options`; shorter means the options it
    /// does not reach are enabled. Slint arrays have no `contains`, so the
    /// `.slint` caller derives one flag per option and so does the port.
    pub fn option_enabled(mut self, option_enabled: &'a [bool]) -> Self {
        self.option_enabled = option_enabled;
        self
    }

    /// `value`: the key of the picked option.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// `selected`: the key of the option that was clicked.
    pub fn on_selected(mut self, on_selected: impl Fn(String) -> Message + 'a) -> Self {
        self.on_selected = Some(Rc::new(on_selected));
        self
    }

    /// `display-name[index]`, falling back to the option's own key.
    fn label(&self, index: usize) -> &'a str {
        match self.display_name.get(index) {
            Some(name) => name.as_str(),
            None => self.options.get(index).map_or("", String::as_str),
        }
    }

    /// `option-enabled[index]`: an array shorter than `options` leaves the
    /// options it does not reach enabled.
    fn enabled(&self, index: usize) -> bool {
        self.option_enabled.get(index).copied().unwrap_or(true)
    }

    pub fn view<Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
    {
        let tokens = self.tokens;
        let mut cells = Row::new().height(Length::Fixed(CELL_HEIGHT));

        let count = self.options.len();
        for (index, option) in self.options.iter().enumerate() {
            let enabled = self.enabled(index);
            let message = self
                .on_selected
                .as_ref()
                .filter(|_| enabled)
                .map(|on_selected| on_selected(option.clone()));
            let separated = index + 1 < count;

            cells = cells.push(cell::<Message, Renderer>(
                tokens,
                self.label(index),
                self.value == option,
                enabled,
                separated,
                message,
            ));

            if separated {
                cells = cells.push(separator::<Message, Renderer>(tokens));
            }
        }

        container(cells)
            .padding(BORDER)
            .width(Length::Shrink)
            .style(move |_| container::Style {
                text_color: None,
                background: Some(Background::Color(tokens.controllers_background)),
                border: Border {
                    color: tokens.controllers_border,
                    width: BORDER,
                    radius: RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            })
            .into()
    }
}

fn cell<'a, Message, Renderer>(
    tokens: Tokens,
    label: &'a str,
    selected: bool,
    enabled: bool,
    separated: bool,
    message: Option<Message>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    let opacity = if enabled { 1.0 } else { OPTION_DISABLED };

    let background = if selected {
        alpha(tokens.lavender, opacity)
    } else {
        Color::TRANSPARENT
    };
    let text_color = if selected {
        alpha(tokens.text_inverse, opacity)
    } else {
        alpha(tokens.default_text_color, LABEL * opacity)
    };

    let cell = container(text(label).size(Pixels(TEXT_SIZE)).font(tokens.body_font()))
        .padding(Padding {
            top: 0.0,
            right: if separated {
                CELL_PADDING - BORDER
            } else {
                CELL_PADDING
            },
            bottom: 0.0,
            left: CELL_PADDING,
        })
        .width(Length::Shrink)
        .align_y(iced::alignment::Vertical::Center)
        .height(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(text_color),
            background: Some(Background::Color(background)),
            ..container::Style::default()
        });

    match message {
        // `clicked`: the pointer was released inside the cell.
        Some(message) => mouse_area(cell).on_release(message).into(),
        None => cell.into(),
    }
}

fn separator<'a, Message, Renderer>(tokens: Tokens) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    container(iced::widget::space())
        .width(Length::Fixed(BORDER))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.controllers_border)),
            ..container::Style::default()
        })
        .into()
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{BORDER, CELL_HEIGHT, Select};
    use crate::graphics::Tokens;

    fn options() -> Vec<String> {
        ["mocha".to_owned(), "latte".to_owned()].to_vec()
    }

    #[test]
    fn the_border_and_padding_feed_the_component_height() {
        let height = CELL_HEIGHT + 2.0 * BORDER;

        assert!((height - 24.0).abs() < 0.001, "the select is {height} tall");
    }

    #[test]
    fn the_row_is_as_wide_as_its_options_ask() {
        let options = options();
        let element: Element<'_, (), Theme, iced::Renderer> =
            Select::new(Tokens::default(), &options)
                .on_selected(|_| ())
                .view();

        assert_eq!(element.as_widget().size_hint().width, Length::Shrink);
    }

    #[test]
    fn a_display_name_and_an_option_flag_fall_back_on_the_option() {
        let options = options();
        let display_name = ["Mocha".to_owned()];
        let enabled = [false];

        let select = Select::<()>::new(Tokens::default(), &options)
            .display_name(&display_name)
            .option_enabled(&enabled);

        assert_eq!(select.label(0), "Mocha");
        assert_eq!(select.label(1), "latte");
        assert!(!select.enabled(0));
        assert!(select.enabled(1));
    }
}
