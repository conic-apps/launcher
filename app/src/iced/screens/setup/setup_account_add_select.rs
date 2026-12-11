// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-account-add-select.slint`: the auth-service selector —
//! "Microsoft | External | Offline" — and the button it is made of.
//!
//! A selected button ignores the pointer: the `.slint` checks `active` before
//! `pressed` and `has-hover`, so hovering the selected service changes nothing.
//! [`ServiceButton`] passes the same three fills, and the icon and label take
//! their alpha from `active` rather than from the pointer.
//!
//! `select-enabled` is frozen while a Microsoft login runs, so its progress
//! cannot be lost by switching away. The `.slint` freezes it with a covering
//! `TouchArea` and 60% `opacity`; iced has no per-element opacity, so the 0.6
//! multiplies into the fills and into the colours this file paints — which is
//! exact here, since every colour in this file is one of them — and the buttons
//! are built disabled, which is the pointer half of the cover.

use crate::iced_frontend::i18n::tr;

use iced::widget::{row, text};
use iced::{Color, Element, Length, Padding};

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::AppIcon;

use super::pointer_fill::{Durations, PointerFill};

/// The button's box, radius and inner padding: `width: content.preferred-width`.
const BUTTON_HEIGHT: f32 = 32.0;
const BUTTON_RADIUS: f32 = 4.0;
const BUTTON_PADDING: f32 = 12.0;
/// The `HorizontalLayout`'s `spacing`.
const BUTTON_SPACING: f32 = 4.0;
/// The `AppIcon`'s `size`.
const ICON_SIZE: f32 = 15.0;
/// The label's `font-size`.
const LABEL_SIZE: f32 = 13.0;
/// `text.with-alpha(active ? 1.0 : 0.7)`.
const LABEL_ALPHA_ACTIVE: f32 = 1.0;
const LABEL_ALPHA: f32 = 0.7;
/// `opacity: select-enabled ? 1.0 : 0.6`.
const DISABLED_ALPHA: f32 = 0.6;
/// The selector's `spacing` between two buttons.
const SELECT_SPACING: f32 = 4.0;
/// `animate background { duration: 100ms }`.
const DURATION: std::time::Duration = std::time::Duration::from_millis(100);

/// This selector's message.
#[derive(Debug, Clone)]
pub enum Message {
    /// `selected`: which auth service the user picked.
    Selected(&'static str),
}

/// One service button.
pub struct ServiceButton<'a> {
    label: &'a str,
    icon: &'a str,
    active: bool,
    enabled: bool,
    on_press: Option<Message>,
}

impl<'a> ServiceButton<'a> {
    pub fn new(label: &'a str, icon: &'a str) -> Self {
        Self {
            label,
            icon,
            active: false,
            enabled: true,
            on_press: None,
        }
    }

    /// `label`.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// `icon`: the name of the glyph in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `active`: the selected service.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The `select-enabled` half of the selector's freeze.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view(&self, tokens: Tokens, opacity: f32) -> Element<'a, Message> {
        let label_alpha = if self.active {
            LABEL_ALPHA_ACTIVE
        } else {
            LABEL_ALPHA
        };
        let color = fade(fade(tokens.text, label_alpha), opacity);

        let content = row![
            AppIcon::new(tokens, self.icon)
                .size(ICON_SIZE)
                .color(color)
                .view(),
            text(self.label)
                .size(LABEL_SIZE)
                .font(tokens.body_font())
                .color(color),
        ]
        .spacing(BUTTON_SPACING)
        .align_y(iced::alignment::Vertical::Center)
        .width(Length::Shrink);

        let mut button = PointerFill::new(content)
            // Selected is checked first, so a selected button ignores the pointer.
            .rest(if self.active {
                tokens.surface_2
            } else {
                Color::TRANSPARENT
            })
            .hover(if self.active {
                tokens.surface_2
            } else {
                tokens.surface_0
            })
            .press(if self.active {
                tokens.surface_2
            } else {
                tokens.surface_1
            })
            .border(iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: BUTTON_RADIUS.into(),
            })
            .size(Length::Shrink, BUTTON_HEIGHT)
            .padding(Padding::ZERO.horizontal(BUTTON_PADDING))
            .opacity(opacity)
            .enabled(self.enabled)
            .durations(Durations::uniform(DURATION));

        if let Some(message) = &self.on_press {
            button = button.on_press(message.clone());
        }

        button.into()
    }
}

/// The auth-service selector.
pub struct SetupAccountAddSelect<'a> {
    value: &'a str,
    select_enabled: bool,
}

impl<'a> SetupAccountAddSelect<'a> {
    pub fn new(value: &'a str) -> Self {
        Self {
            value,
            select_enabled: true,
        }
    }

    /// `value`: `"microsoft"`, `"yggdrasil"` or `"offline"`.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// `select-enabled`.
    pub fn select_enabled(mut self, select_enabled: bool) -> Self {
        self.select_enabled = select_enabled;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let opacity = if self.select_enabled {
            1.0
        } else {
            DISABLED_ALPHA
        };

        let button = |label: &'static str, icon: &'static str, service: &'static str| {
            ServiceButton::new(label, icon)
                .active(self.value == service)
                .enabled(self.select_enabled)
                .on_press(Message::Selected(service))
                .view(tokens, opacity)
        };

        row![
            button(
                tr("SetupAddAccount", "Microsoft"),
                "logo-microsoft",
                "microsoft",
            ),
            button(
                tr("SetupAddAccount", "External"),
                "extension-puzzle-outline",
                "yggdrasil",
            ),
            button(
                tr("SetupAddAccount", "Offline"),
                "cloud-offline-outline",
                "offline",
            ),
        ]
        .spacing(SELECT_SPACING)
        .align_y(iced::alignment::Vertical::Center)
        .height(Length::Fixed(BUTTON_HEIGHT))
        .into()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
