// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The connection failure cover a remote panel draws over itself.

use std::time::Duration;

use iced::animation::{Easing, cubic_bezier};
use iced::widget::{Animate, column, container, mouse_area, opaque, stack, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;

const COVER: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.45);

const DEFAULT_BAR_HEIGHT: f32 = 52.0;

const BODY_WIDTH: f32 = 380.0;
const BODY_SPACING: f32 = 12.0;
const ICON_WRAPPER: f32 = 64.0;

const ICON: &str = "cloud-offline-outline";
const ICON_SIZE: f32 = 64.0;
const HEADLINE_SIZE: f32 = 16.0;
const HINT_SIZE: f32 = 12.0;

const HINT_ALPHA: f32 = 0.9;

fn headline() -> &'static str {
    crate::i18n::content::panel_failure::connection_failed()
}

fn hint() -> &'static str {
    crate::i18n::content::panel_failure::check_your_connection_then_click_here_to_retry()
}

/// The panel's "nothing came back" cover.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelFailure {
    show: bool,
    bar_height: f32,
    on_retry: Option<Message>,
}

impl PanelFailure {
    /// The default: closed, over a 52px header.
    pub fn new() -> Self {
        Self {
            show: false,
            bar_height: DEFAULT_BAR_HEIGHT,
            on_retry: None,
        }
    }

    /// `show`, and with it whether the element is drawn at all.
    pub fn show(mut self, show: bool) -> Self {
        self.show = show;
        self
    }

    pub fn bar_height(mut self, bar_height: f32) -> Self {
        self.bar_height = bar_height;
        self
    }

    /// The `retry` callback: the whole cover reports it, as the failure
    /// placeholder's body does.
    pub fn on_retry(mut self, on_retry: Message) -> Self {
        self.on_retry = Some(on_retry);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let target = f32::from(self.show);
        let body = column![
            container(AppIcon::new(tokens, ICON).size(ICON_SIZE).color(tokens.red))
                .height(Length::Fixed(ICON_WRAPPER))
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Top),
            text(headline())
                .size(Pixels(HEADLINE_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(tokens.red)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center),
            text(hint())
                .size(Pixels(HINT_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HINT_ALPHA))
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center),
        ]
        .spacing(BODY_SPACING)
        .width(Length::Fixed(BODY_WIDTH));

        let dim = container(Element::<Message>::from(iced::widget::Space::new()))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(COVER)),
                border: Border::default(),
                ..container::Style::default()
            });
        let dim: Element<'static, Message> = if let Some(message) = &self.on_retry {
            opaque(mouse_area(dim).on_press(*message))
        } else {
            opaque(mouse_area(dim))
        };
        let dim: Element<'static, Message> = Animate::new(dim, target)
            .opacity(0.0, 1.0)
            .enter_duration(Duration::from_millis(300))
            .leave_duration(Duration::from_millis(180))
            .enter_easing(Easing::Custom(spring))
            .leave_easing(Easing::EaseOutQuad)
            .gate(true)
            .into();

        let body_layer = container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center);
        let body_layer: Element<'static, Message> = Animate::new(body_layer, target)
            .opacity(0.0, 1.0)
            .scale(0.9, 1.0)
            .enter_duration(Duration::from_millis(300))
            .leave_duration(Duration::from_millis(180))
            .enter_easing(Easing::Custom(spring))
            .leave_easing(Easing::EaseOutQuad)
            .gate(true)
            .into();

        let below_bar = container(
            stack![dim, body_layer]
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: self.bar_height,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        });

        stack![below_bar]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for PanelFailure {
    fn default() -> Self {
        Self::new()
    }
}

/// The failed panel's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Retry,
}

fn spring(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{Message, PanelFailure};
    use crate::graphics::Tokens;

    #[test]
    fn the_cover_starts_below_the_header_and_a_closed_one_draws_nothing() {
        let open_panel = PanelFailure::new()
            .show(true)
            .bar_height(52.0)
            .on_retry(Message::Retry);
        let open: Element<'_, Message, Theme> = open_panel.view(Tokens::default());
        let size = open.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);

        let closed_panel = PanelFailure::new();
        let closed: Element<'_, Message, Theme> = closed_panel.view(Tokens::default());
        let size = closed.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }
}
