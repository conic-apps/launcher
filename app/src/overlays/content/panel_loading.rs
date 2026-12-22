// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/panel-loading.slint`: the cover a remote panel draws over
//! itself while its filter form is being built.
//!
//! One spinner for the whole panel, because the rows cannot be shown one request
//! at a time and the list underneath would be a second spinner saying the same
//! thing.
//!
//! The dim and the spinner's mark stay mounted behind [`Animate`]: the dim
//! fades over 300ms in and 180ms out, and the mark fades while scaling from 0.9
//! to 1 over the same edges. While closed the gated wrappers draw nothing and
//! take no input.

use std::time::Duration;

use iced::animation::{Easing, cubic_bezier};
use iced::widget::{Animate, container, mouse_area, opaque, stack};
use iced::{Background, Border, Color, Element, Length};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Loading;

/// The cover's `#000000.with-alpha(0.45 * fade)`. Black rather than a palette
/// color, which would brighten Latte's light `base`.
const COVER: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.45);

/// The box the spinner sits in: `64px`, an 8px radius, `Theme.mantle`.
const BOX: f32 = 64.0;
const BOX_RADIUS: f32 = 8.0;

/// `Loading { size: 32px; stroke-width: 4; gap: 8 }`.
const SPINNER: f32 = 32.0;
const SPINNER_STROKE: f32 = 4.0;
const SPINNER_GAP: f32 = 8.0;

/// The panel's "still building the filter form" cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PanelLoading {
    show: bool,
}

impl PanelLoading {
    /// The `.slint` default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `show`, and with it whether the element is drawn at all: the `.slint`
    /// keeps it mounted from `starting` to `closed`, so a caller that wants both
    /// edges keeps handing `true` until its leave finishes.
    pub fn show(mut self, show: bool) -> Self {
        self.show = show;
        self
    }

    /// `PanelLoading` has no callback, so the message type is the caller's.
    pub fn view<'a, Message: Clone + 'a>(&self, tokens: Tokens) -> Element<'a, Message> {
        let target = f32::from(self.show);
        let box_ = container(
            Loading::new(tokens)
                .size(SPINNER)
                .stroke_width(SPINNER_STROKE)
                .gap(SPINNER_GAP),
        )
        .width(Length::Fixed(BOX))
        .height(Length::Fixed(BOX))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.mantle)),
            border: Border {
                radius: BOX_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

        // The `.slint`'s `TouchArea` swallows presses so nothing under the cover
        // can be typed into; iced's `mouse_area` takes them the same way.
        let dim = opaque(mouse_area(
            container(Element::<Message>::from(iced::widget::Space::new()))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_| container::Style {
                    background: Some(Background::Color(COVER)),
                    ..container::Style::default()
                }),
        ));
        let dim: Element<'a, Message> = Animate::new(dim, target)
            .opacity(0.0, 1.0)
            .enter_duration(Duration::from_millis(300))
            .leave_duration(Duration::from_millis(180))
            .enter_easing(Easing::Custom(spring))
            .leave_easing(Easing::EaseOutQuad)
            .gate(true)
            .into();

        let mark = container(box_)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);
        let mark: Element<'a, Message> = Animate::new(mark, target)
            .opacity(0.0, 1.0)
            .scale(0.9, 1.0)
            .enter_duration(Duration::from_millis(300))
            .leave_duration(Duration::from_millis(180))
            .enter_easing(Easing::Custom(spring))
            .leave_easing(Easing::EaseOutQuad)
            .gate(true)
            .into();

        stack![dim, mark]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn spring(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::PanelLoading;
    use crate::graphics::Tokens;

    #[test]
    fn the_cover_fills_its_panel_and_a_closed_one_draws_nothing() {
        let shown: Element<'_, (), Theme> = PanelLoading::new().show(true).view(Tokens::default());
        let size = shown.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);

        let closed_panel = PanelLoading::new();
        let closed: Element<'_, (), Theme> = closed_panel.view(Tokens::default());
        let size = closed.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }
}
