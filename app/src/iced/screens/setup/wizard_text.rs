// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/wizard-text.slint`: the paragraphs every wizard step opens
//! with — a lavender 22px title, the 13px message, and the yellow warning box.
//!
//! `WizardMessage` inherits `Text` in the `.slint` so a step can put it straight
//! into its own column: Slint measures a word-wrapping `Text` correctly only
//! while the layout chain above it is short, and the wizard's `ScrollView`
//! measures its content height. iced's `Text` is measured by whatever lays it
//! out, so the inheritance becomes a `view` that returns the `Text` itself
//! rather than a wrapper — a step composes it as an element, and the width it is
//! given is the width it wraps at.
//!
//! The reason `WizardTitle` adds a level survives as the container it returns:
//! the title keeps its own height instead of being handed the column's, so a
//! step's `start`-aligned column does not stretch it.
//!
//! Nothing here raises a message, so the three components are generic over one
//! rather than owning an empty enum: a step's own `Message` reaches them without
//! a mapping in between.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{container, text};
use iced::{Color, Element, Length, Padding};

use crate::iced_frontend::graphics::Tokens;

/// The title's `font-size`.
const TITLE_SIZE: f32 = 22.0;
/// Its `padding-bottom`, which a layout has no margin for.
const TITLE_PADDING_BOTTOM: f32 = 8.0;

/// The message's `font-size`.
const MESSAGE_SIZE: f32 = 13.0;
/// `line-height-factor: 1.5`, which multiplies the font's natural line box
/// (~1.115em) rather than the font size, so it comes out a shade taller than the
/// 19.5px it was meant to be.
const MESSAGE_LINE_FACTOR: f32 = 1.5;
/// `default-text-color.transparentize(0.1)`.
const MESSAGE_ALPHA: f32 = 0.9;

/// The warning box's `border-radius`.
const WARNING_RADIUS: f32 = 4.0;
/// `with-alpha(0.1)`, the yellow behind the text.
const WARNING_BACKGROUND_ALPHA: f32 = 0.1;
/// The `.slint`'s `x: 9px` and `y: 5px`, and the box being `preferred-height +
/// 10px`: the border is drawn inside the box and does not inset the children, so
/// the padding is one pixel larger on every side than the text needs.
const WARNING_PADDING_X: f32 = 9.0;
const WARNING_PADDING_Y: f32 = 5.0;

/// The 22px lavender title.
pub struct WizardTitle<'a> {
    title: &'a str,
}

impl<'a> WizardTitle<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title }
    }

    /// `title`.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    pub fn view<Message>(&self, tokens: Tokens) -> Element<'a, Message>
    where
        Message: 'a,
    {
        container(
            text(self.title)
                .size(TITLE_SIZE)
                .font(tokens.body_font())
                .color(tokens.lavender)
                .wrapping(Wrapping::Word),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: TITLE_PADDING_BOTTOM,
            left: 0.0,
        })
        .align_y(iced::alignment::Vertical::Top)
        .into()
    }
}

/// The 13px, 1.5-line-height paragraph the steps share.
pub struct WizardMessage<'a> {
    message: &'a str,
    /// The `.slint`'s `width` when a caller asks for less than the column.
    width: Length,
}

impl<'a> WizardMessage<'a> {
    pub fn new(message: &'a str) -> Self {
        Self {
            message,
            width: Length::Fill,
        }
    }

    /// `message`.
    pub fn message(mut self, message: &'a str) -> Self {
        self.message = message;
        self
    }

    /// `width`: full by default, as the `.slint` gives a wrapping paragraph.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn view<Message>(&self, tokens: Tokens) -> Element<'a, Message>
    where
        Message: 'a,
    {
        text(self.message)
            .size(MESSAGE_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, MESSAGE_ALPHA))
            .wrapping(Wrapping::Word)
            .line_height(LineHeight::Relative(MESSAGE_LINE_FACTOR))
            .width(self.width)
            .into()
    }
}

/// The same paragraph inside a yellow hairline box.
pub struct WizardWarning<'a> {
    message: &'a str,
}

impl<'a> WizardWarning<'a> {
    pub fn new(message: &'a str) -> Self {
        Self { message }
    }

    /// `message`.
    pub fn message(mut self, message: &'a str) -> Self {
        self.message = message;
        self
    }

    pub fn view<Message>(&self, tokens: Tokens) -> Element<'a, Message>
    where
        Message: 'a,
    {
        container(
            text(self.message)
                .size(MESSAGE_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, MESSAGE_ALPHA))
                .wrapping(Wrapping::Word)
                .line_height(LineHeight::Relative(MESSAGE_LINE_FACTOR))
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: WARNING_PADDING_Y,
            right: WARNING_PADDING_X,
            bottom: WARNING_PADDING_Y,
            left: WARNING_PADDING_X,
        })
        .style(move |_| iced::widget::container::Style {
            background: Some(fade(tokens.yellow, WARNING_BACKGROUND_ALPHA).into()),
            border: iced::Border {
                color: tokens.yellow,
                width: 1.0,
                radius: WARNING_RADIUS.into(),
            },
            ..iced::widget::container::Style::default()
        })
        .into()
    }
}

/// `with-alpha` / `transparentize`, as the alpha the `.slint` would leave.
fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
