// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The segmented select.
//!
//! A row of options with 1px separators, the picked one filled with the lavender
//! accent. The row sits inside a 1px border, so the outer `container` uses that
//! border as its padding: the 22px cells sit on the inner 22px and the border
//! makes up the rest of the 24px height.
//!
//! iced limitations: a separator needs a column of its own because a `container`
//! can only draw a border on all four sides; the rounded clip that trims end
//! option fills to the border radius has no counterpart; and clearing focus when
//! a select is clicked belongs to the caller because iced moves focus by an
//! operation on the widget tree.
//!
//! `display_name` and `option_enabled` are taken as slices parallel to `options`;
//! a missing `display_name` falls back to the option's own key, and a missing
//! `option_enabled` leaves the option enabled.

use std::rc::Rc;

use iced::widget::{Row, container, mouse_area, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Theme};

use crate::graphics::theme::Tokens;

/// The horizontal padding added to the label width.
const CELL_PADDING: f32 = 8.0;

/// The cell height.
const CELL_HEIGHT: f32 = 22.0;

/// The border width on the root and on every separator.
const BORDER: f32 = 1.0;

/// The outer corner radius.
const RADIUS: f32 = 4.0;

/// The label font size.
const TEXT_SIZE: f32 = 12.0;

/// The label alpha.
const LABEL: f32 = 0.9;

/// The alpha of an option that cannot be picked; iced has no per-widget opacity,
/// so its colors carry the alpha.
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
    /// A select with no display names, all options enabled, and an empty value.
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

    /// Display names parallel to `options`.
    pub fn display_name(mut self, display_name: &'a [String]) -> Self {
        self.display_name = display_name;
        self
    }

    /// Enabled flags parallel to `options`; shorter leaves the remaining
    /// options enabled.
    pub fn option_enabled(mut self, option_enabled: &'a [bool]) -> Self {
        self.option_enabled = option_enabled;
        self
    }

    /// The key of the picked option.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// Reports the key of the option that was clicked.
    pub fn on_selected(mut self, on_selected: impl Fn(String) -> Message + 'a) -> Self {
        self.on_selected = Some(Rc::new(on_selected));
        self
    }

    /// The display name at `index`, falling back to the option's own key.
    fn label(&self, index: usize) -> &'a str {
        match self.display_name.get(index) {
            Some(name) => name.as_str(),
            None => self.options.get(index).map_or("", String::as_str),
        }
    }

    /// Whether the option at `index` accepts input; defaults to enabled.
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
