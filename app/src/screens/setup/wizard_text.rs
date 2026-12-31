// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The title and message header every wizard step opens with.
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

/// The 22px lavender title.
pub struct WizardTitle<'a> {
    title: &'a str,
}

impl<'a> WizardTitle<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title }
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
}

impl<'a> WizardMessage<'a> {
    pub fn new(message: &'a str) -> Self {
        Self { message }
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
            .width(Length::Fill)
            .into()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
