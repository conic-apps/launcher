// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The add-account overlay's full-width action button.
//!
//! The design system's `Button` is the compact dialog button; this account
//! overlay uses osu-style full-width actions with a primary and a secondary
//! emphasis, built on the same hover/press fade.

use std::time::Duration;

use iced::widget::{row, text};
use iced::{Alignment, Border, Color, Element, Length, Padding, Pixels};

use crate::graphics::slint_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::overlays::pressable_fill::PressableFill;

const HEIGHT: f32 = 38.0;
const RADIUS: f32 = 8.0;
const PADDING_H: f32 = 14.0;
const GAP: f32 = 8.0;
const ICON_SIZE: f32 = 16.0;
const LABEL_SIZE: f32 = 12.5;
const FADE: Duration = Duration::from_millis(100);
const DISABLED_ALPHA: f32 = 0.45;

/// Which emphasis an action carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The cream-lavender primary action.
    Primary,
    /// The surface-filled secondary action.
    Secondary,
    /// The red warning action.
    Danger,
}

/// A full-width action button.
pub fn action_button<'a, Message: Clone + 'a>(
    tokens: Tokens,
    label: &'a str,
    kind: Action,
    icon: Option<&'static str>,
    enabled: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let alpha = if enabled { 1.0 } else { DISABLED_ALPHA };

    let (rest, hover, press, text_color) = match kind {
        Action::Primary => (
            fade(tokens.latte_lavender, alpha),
            fade(slint_mix(tokens.latte_lavender, Color::WHITE, 0.86), alpha),
            fade(slint_mix(tokens.latte_lavender, Color::BLACK, 0.88), alpha),
            fade(Color::BLACK, alpha),
        ),
        Action::Secondary => (
            fade(tokens.controllers_background, alpha),
            fade(tokens.controllers_background_hover, alpha),
            fade(tokens.controllers_background_focus, alpha),
            fade(tokens.default_text_color, 0.92 * alpha),
        ),
        Action::Danger => (
            fade(tokens.red, alpha),
            fade(slint_mix(tokens.red, Color::WHITE, 0.86), alpha),
            fade(slint_mix(tokens.red, Color::BLACK, 0.88), alpha),
            fade(tokens.text_inverse, alpha),
        ),
    };

    let mut content = row![]
        .spacing(GAP)
        .align_y(Alignment::Center)
        .width(Length::Shrink);

    if let Some(icon) = icon {
        content = content.push(AppIcon::new(tokens, icon).size(ICON_SIZE).color(text_color));
    }

    content = content.push(
        text(label)
            .size(Pixels(LABEL_SIZE))
            .font(tokens.body_font())
            .color(text_color),
    );

    PressableFill::new(content)
        .rest(rest)
        .hover(hover)
        .press(press)
        .border(Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: RADIUS.into(),
        })
        .size(Length::Fill, Length::Fixed(HEIGHT))
        .padding(Padding::ZERO.horizontal(PADDING_H))
        .duration(FADE)
        .enabled(enabled)
        .on_press(on_press)
        .into()
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
