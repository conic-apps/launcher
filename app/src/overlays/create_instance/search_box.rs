// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The search field at the top of both version choosers.

use iced::widget::text_input::{self, TextInput};
use iced::widget::{container, row};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;

pub(super) const HEIGHT: f32 = 40.0;
const RADIUS: f32 = 10.0;
const SURFACE_ALPHA: f32 = 0.55;
const BORDER_ALPHA: f32 = 0.5;
const TEXT_SIZE: f32 = 14.0;
const TEXT_ALPHA: f32 = 0.9;
const PLACEHOLDER_ALPHA: f32 = 0.6;
const SELECTION_ALPHA: f32 = 0.3;
const ICON_SIZE: f32 = 18.0;
const ICON_ALPHA: f32 = 0.6;

pub(super) fn view<'a, Message: Clone + 'a>(
    tokens: Tokens,
    query: &'a str,
    placeholder: &'a str,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let field = TextInput::new(placeholder, query)
        .padding(Padding::ZERO)
        .size(Pixels(TEXT_SIZE))
        .font(tokens.body_font())
        .width(Length::Fill)
        .on_input(on_input)
        .style(move |_, _| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: tokens.default_text_color,
            placeholder: with_alpha(tokens.default_text_color, PLACEHOLDER_ALPHA),
            value: with_alpha(tokens.default_text_color, TEXT_ALPHA),
            selection: with_alpha(tokens.default_text_color, SELECTION_ALPHA),
        });

    let icon = AppIcon::new(tokens, "search")
        .size(ICON_SIZE)
        .color(with_alpha(tokens.default_text_color, ICON_ALPHA))
        .view();

    container(
        row![field, icon]
            .spacing(8.0)
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
    )
    .padding([0.0, 14.0])
    .width(Length::Fill)
    .height(Length::Fixed(HEIGHT))
    .align_y(alignment::Vertical::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(
            tokens.surface_0,
            SURFACE_ALPHA,
        ))),
        border: Border {
            color: with_alpha(tokens.surface_1, BORDER_ALPHA),
            width: 1.0,
            radius: RADIUS.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
