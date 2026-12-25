// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The title, message and warning box every wizard step opens with.
//!
//! Nothing here raises a message, so the components are generic over the step's
//! own message type.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{container, text};
use iced::{Color, Element, Length, Padding};

use crate::graphics::Tokens;

const TITLE_SIZE: f32 = 22.0;
const TITLE_PADDING_BOTTOM: f32 = 8.0;
const MESSAGE_SIZE: f32 = 13.0;
const MESSAGE_LINE_FACTOR: f32 = 1.5;
const MESSAGE_ALPHA: f32 = 0.9;
const WARNING_RADIUS: f32 = 4.0;
const WARNING_BACKGROUND_ALPHA: f32 = 0.1;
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
    /// The width when a caller asks for less than the column.
    width: Length,
}

impl<'a> WizardMessage<'a> {
    pub fn new(message: &'a str) -> Self {
        Self {
            message,
            width: Length::Fill,
        }
    }

    pub fn message(mut self, message: &'a str) -> Self {
        self.message = message;
        self
    }

    /// Full width by default, as a wrapping paragraph is given.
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

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
