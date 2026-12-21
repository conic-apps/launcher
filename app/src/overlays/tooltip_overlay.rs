// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/tooltip.slint`: the generic pointer tooltip, mounted at the app root
//! so no clipping container cuts it off.
//!
//! It follows the pointer and flips sides when the window runs out of room; the
//! pointer, the window size and the text are the caller's, because a `view` reads
//! no global and cannot measure the window.
//!
//! [`crate::graphics::widgets::TooltipArea`] is the trigger and draws the panel through
//! iced's own `tooltip` at a control's edge. This is the window-level panel the
//! `.slint` mounts at the root, for a caller that drives the pointer itself.
//!
//! What the `.slint` does that this port cannot:
//!
//! * The `closed`/`starting`/`shown`/`leaving` phase machine with its 16ms start
//!   frame and 160ms leave timer. A `view` owns no timer, so the caller keeps the
//!   element mounted and says whether the panel is up with
//!   [`TooltipOverlay::shown`].
//! * The 160ms enter and 120ms leave on `panel-alpha`. iced applies no opacity to
//!   an element, so the panel's fill carries the alpha it rests at and the fade
//!   itself is the caller's.
//! * `panel-width`/`panel-height` read the label's preferred size. iced lays the
//!   panel out from its padding, so the caller passes the same measurement in —
//!   the flip can only be decided once the panel's size is known.

use iced::widget::{container, text};
use iced::{
    Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Vector, alignment,
};

use crate::graphics::theme::Tokens;

/// The panel's `border-radius: 8px`.
const PANEL_RADIUS: f32 = 8.0;

/// `label.font-size: 12px`.
const LABEL_SIZE: f32 = 12.0;

/// `panel.background: Theme.surface-2.with-alpha(0.8)`.
const PANEL_ALPHA: f32 = 0.8;

/// `panel.drop-shadow-color: #00000059`, `drop-shadow-blur: 12px`.
const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 89.0 / 255.0);
const SHADOW_BLUR: f32 = 12.0;

/// The floating tooltip panel.
#[derive(Debug, Clone, PartialEq)]
pub struct TooltipOverlay {
    text: String,
    shown: bool,
    pointer_x: f32,
    pointer_y: f32,
    window_width: f32,
    window_height: f32,
    panel_width: f32,
    panel_height: f32,
    offset_x: f32,
    offset_y: f32,
    edge_margin: f32,
    padding_h: f32,
    padding_v: f32,
}

impl TooltipOverlay {
    /// The `.slint` defaults: closed, no text, the pointer at the origin, a
    /// 14px/20px offset from it and an 8px edge margin.
    pub fn new() -> Self {
        Self {
            text: String::new(),
            shown: false,
            pointer_x: 0.0,
            pointer_y: 0.0,
            window_width: 0.0,
            window_height: 0.0,
            panel_width: 0.0,
            panel_height: 0.0,
            offset_x: 14.0,
            offset_y: 20.0,
            edge_margin: 8.0,
            padding_h: 10.0,
            padding_v: 7.0,
        }
    }

    /// `TooltipState.text`, the label the panel draws.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// Whether the panel is up: the `shown` end of the `.slint` phase machine,
    /// with the fade and the timers it takes the caller.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// `TooltipState.pointer-x` and `TooltipState.pointer-y`, the anchor.
    pub fn pointer(mut self, x: f32, y: f32) -> Self {
        self.pointer_x = x;
        self.pointer_y = y;
        self
    }

    /// The window the panel is drawn in, which decides when it flips.
    pub fn window(mut self, width: f32, height: f32) -> Self {
        self.window_width = width;
        self.window_height = height;
        self
    }

    /// `panel-width` and `panel-height`: the label's own size plus the padding.
    pub fn panel_size(mut self, width: f32, height: f32) -> Self {
        self.panel_width = width;
        self.panel_height = height;
        self
    }

    /// `offset-x` and `offset-y`: the pointer-to-panel distance.
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// `edge-margin`: the room kept at the window's edges before flipping.
    pub fn edge_margin(mut self, edge_margin: f32) -> Self {
        self.edge_margin = edge_margin;
        self
    }

    /// `padding-h` and `padding-v`: the label's inset inside the panel.
    pub fn padding(mut self, horizontal: f32, vertical: f32) -> Self {
        self.padding_h = horizontal;
        self.padding_v = vertical;
        self
    }

    /// `flip-x`: the panel would break the right edge, so it grows left of the
    /// pointer instead.
    pub fn flip_x(&self) -> bool {
        self.pointer_x + self.offset_x + self.panel_width > self.window_width - self.edge_margin
    }

    /// `flip-y`: the same upwards.
    pub fn flip_y(&self) -> bool {
        self.pointer_y + self.offset_y + self.panel_height > self.window_height - self.edge_margin
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        if !self.shown {
            return iced::widget::Space::new().into();
        }

        let x = clamp(
            if self.flip_x() {
                self.pointer_x - self.offset_x - self.panel_width
            } else {
                self.pointer_x + self.offset_x
            },
            self.edge_margin,
            (self.window_width - self.panel_width - self.edge_margin).max(self.edge_margin),
        );
        let y = clamp(
            if self.flip_y() {
                self.pointer_y - self.offset_y - self.panel_height
            } else {
                self.pointer_y + self.offset_y
            },
            self.edge_margin,
            (self.window_height - self.panel_height - self.edge_margin).max(self.edge_margin),
        );

        let panel = container(
            text(self.text.clone())
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .color(tokens.default_text_color),
        )
        .padding(Padding {
            top: self.padding_v,
            right: self.padding_h,
            bottom: self.padding_v,
            left: self.padding_h,
        })
        .width(Length::Fixed(self.panel_width))
        .height(Length::Fixed(self.panel_height))
        .style(move |_| container::Style {
            background: Some(Background::Color(fade(tokens.surface_2, PANEL_ALPHA))),
            border: Border {
                radius: PANEL_RADIUS.into(),
                ..Border::default()
            },
            shadow: Shadow {
                color: SHADOW,
                offset: Vector::ZERO,
                blur_radius: SHADOW_BLUR,
            },
            ..container::Style::default()
        });

        // The `.slint` places the panel at an absolute `x`/`y`; iced pads the
        // panel in from the top-left corner instead, which is the same box for
        // the non-negative offsets the clamp leaves.
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Left)
            .align_y(alignment::Vertical::Top)
            .padding(Padding {
                top: y,
                right: 0.0,
                bottom: 0.0,
                left: x,
            })
            .into()
    }
}

impl Default for TooltipOverlay {
    fn default() -> Self {
        Self::new()
    }
}

/// The panel reports nothing, so it has no variant: the type exists for the
/// `Element` it is built into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {}

fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

/// The generic tooltip layer from its shared state.
pub fn overlay(tooltip: &crate::shared::Tooltip, tokens: Tokens) -> Element<'static, Message> {
    TooltipOverlay::new()
        .text(tooltip.text.clone())
        .shown(true)
        .view(tokens)
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{Message, TooltipOverlay};
    use crate::graphics::Tokens;

    #[test]
    fn the_panel_flips_left_and_up_when_the_window_runs_out_of_room() {
        let panel = TooltipOverlay::new()
            .text("Play")
            .shown(true)
            .pointer(100.0, 100.0)
            .window(400.0, 300.0)
            .panel_size(60.0, 26.0);
        assert!(!panel.flip_x());
        assert!(!panel.flip_y());

        let near_edge = TooltipOverlay::new()
            .pointer(370.0, 290.0)
            .window(400.0, 300.0)
            .panel_size(60.0, 26.0);
        assert!(near_edge.flip_x());
        assert!(near_edge.flip_y());
    }

    #[test]
    fn a_closed_tooltip_draws_nothing() {
        let hidden = TooltipOverlay::new();
        let view: Element<'_, Message, Theme> = hidden.view(Tokens::default());
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Shrink);
    }
}
