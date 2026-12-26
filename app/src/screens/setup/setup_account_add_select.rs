// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The auth-service selector — "Microsoft | External | Offline" — and the
//! button it is made of.
//!
//! The selector is disabled while a Microsoft login runs, so its progress cannot
//! be lost by switching away. iced has no per-element opacity, so the alpha
//! multiplies into the fills and colours here and the buttons are built disabled.

use iced::widget::{row, text};
use iced::{Color, Element, Length, Padding};

use crate::graphics::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::overlays::account_add::Service;

use super::pointer_fill::{Durations, PointerFill};

const BUTTON_HEIGHT: f32 = 32.0;
const BUTTON_RADIUS: f32 = 4.0;
const BUTTON_PADDING: f32 = 12.0;
const BUTTON_SPACING: f32 = 4.0;
const ICON_SIZE: f32 = 15.0;
const LABEL_SIZE: f32 = 13.0;
const LABEL_ALPHA_ACTIVE: f32 = 1.0;
const LABEL_ALPHA: f32 = 0.7;
const DISABLED_ALPHA: f32 = 0.6;
const SELECT_SPACING: f32 = 4.0;
const DURATION: std::time::Duration = std::time::Duration::from_millis(100);

/// This selector's message.
#[derive(Debug, Clone)]
pub enum Message {
    /// Which auth service the user picked.
    Selected(Service),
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

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// The glyph's name in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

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
pub struct SetupAccountAddSelect {
    value: Service,
    select_enabled: bool,
}

impl SetupAccountAddSelect {
    pub fn new(value: Service) -> Self {
        Self {
            value,
            select_enabled: true,
        }
    }

    pub fn value(mut self, value: Service) -> Self {
        self.value = value;
        self
    }

    pub fn select_enabled(mut self, select_enabled: bool) -> Self {
        self.select_enabled = select_enabled;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let opacity = if self.select_enabled {
            1.0
        } else {
            DISABLED_ALPHA
        };

        let button = |label: &'static str, icon: &'static str, service: Service| {
            ServiceButton::new(label, icon)
                .active(self.value == service)
                .enabled(self.select_enabled)
                .on_press(Message::Selected(service))
                .view(tokens, opacity)
        };

        row![
            button(
                crate::localization::account::account_add_select::microsoft(),
                "logo-microsoft",
                Service::Microsoft,
            ),
            button(
                crate::localization::account::account_add_select::external(),
                "extension-puzzle-outline",
                Service::Yggdrasil,
            ),
            button(
                crate::localization::account::account_add_select::offline(),
                "cloud-offline-outline",
                Service::Offline,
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
