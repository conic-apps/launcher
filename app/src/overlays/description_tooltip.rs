// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/description-tooltip.slint`: the full text behind a pinned setting
//! description, on hover.
//!
//! Mounted at the app root because the settings collapse and scroll area would
//! clip it. It is anchored to the description's window position, not the pointer,
//! and grows upwards when there is no room below.
//!
//! What the `.slint` does that this port cannot:
//!
//! * The 200ms `cubic-bezier(0.215, 0.61, 0.355, 1)` growth between one line and
//!   the wrapped height, and the fade that comes with it. iced applies no
//!   per-element opacity and a `view` owns no animation, so the panel appears at
//!   its full height; the caller keeps it mounted and drives the reveal with
//!   [`DescriptionTooltipOverlay::shown`].
//! * The `closed`/`starting`/`shown`/`leaving` phase machine with its 16ms start
//!   frame and 240ms leave timer, and the `dismiss()` a screen swap triggers.
//!   Keeping `over-description` from going stale with the anchor row is the
//!   caller's, as is resetting it when the row is gone.
//! * `natural-height`, which reads the label's measured wrapped height. iced lays
//!   the panel out from its padding, so the caller passes the measurement in and
//!   the same number decides the upward flip.
//!
//! The panel's own hover is not a gap: the `TouchArea`'s `has-hover` is this
//! component's [`Message::PanelHovered`], so the caller can keep the description
//! hovered while the pointer is on the panel.

use iced::widget::{container, mouse_area, text};
use iced::{
    Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Vector, alignment,
};

use crate::graphics::theme::Tokens;

/// `description-line-height: 18px`, which matches `SettingItem`'s line.
const DESCRIPTION_LINE_HEIGHT: f32 = 18.0;

/// `panel.border-radius: 8px`.
const PANEL_RADIUS: f32 = 8.0;

/// `label.font-size: 12px`, `line-height-factor: 1.1`.
const LABEL_SIZE: f32 = 12.0;
const LABEL_LINE_HEIGHT: f32 = 1.1;

/// `label.color: Theme.default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;

/// `panel.drop-shadow-color: #00000071`, `drop-shadow-blur: 16px`.
const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 113.0 / 255.0);
const SHADOW_BLUR: f32 = 16.0;

/// The `8px` room the panel leaves at the window's top before flipping down.
const EDGE_MARGIN: f32 = 8.0;

/// The full-text panel of a pinned description.
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptionTooltipOverlay {
    text: String,
    shown: bool,
    anchor_x: f32,
    anchor_y: f32,
    anchor_width: f32,
    window_height: f32,
    natural_height: f32,
    description_line_height: f32,
    padding_h: f32,
    padding_v: f32,
    frame_width: f32,
}

impl DescriptionTooltipOverlay {
    /// The `.slint` defaults: closed, anchored at the origin, a 2px frame,
    /// 10px/8px padding and an 18px description line.
    pub fn new() -> Self {
        Self {
            text: String::new(),
            shown: false,
            anchor_x: 0.0,
            anchor_y: 0.0,
            anchor_width: 0.0,
            window_height: 0.0,
            natural_height: 0.0,
            description_line_height: DESCRIPTION_LINE_HEIGHT,
            padding_h: 10.0,
            padding_v: 8.0,
            frame_width: 2.0,
        }
    }

    /// `DescriptionTooltip.text`.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// Whether the panel is up. The `.slint` phase machine, its timers and the
    /// height reveal are the caller's.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// `DescriptionTooltip.anchor-x`, `anchor-y` and `anchor-width`: the
    /// description row's own box, in window coordinates.
    pub fn anchor(mut self, x: f32, y: f32, width: f32) -> Self {
        self.anchor_x = x;
        self.anchor_y = y;
        self.anchor_width = width;
        self
    }

    /// The window height the panel flips against.
    pub fn window_height(mut self, window_height: f32) -> Self {
        self.window_height = window_height;
        self
    }

    /// `natural-height`: the wrapped label's measured height plus the insets.
    pub fn natural_height(mut self, natural_height: f32) -> Self {
        self.natural_height = natural_height;
        self
    }

    /// `description-line-height`, which must match `SettingItem`'s line.
    pub fn description_line_height(mut self, description_line_height: f32) -> Self {
        self.description_line_height = description_line_height;
        self
    }

    /// `padding-h` and `padding-v`.
    pub fn padding(mut self, horizontal: f32, vertical: f32) -> Self {
        self.padding_h = horizontal;
        self.padding_v = vertical;
        self
    }

    /// `frame-width`: the blue hairline around the panel.
    pub fn frame_width(mut self, frame_width: f32) -> Self {
        self.frame_width = frame_width;
        self
    }

    /// `collapsed-height`: one description line plus the insets, which is where
    /// the `.slint` starts the reveal from.
    pub fn collapsed_height(&self) -> f32 {
        let inset = self.frame_width + self.padding_v;
        self.description_line_height + 2.0 * inset
    }

    /// `expand-upwards`: no room below, so the panel grows up from the
    /// description's line instead.
    pub fn expand_upwards(&self) -> bool {
        self.anchor_y + self.natural_height > self.window_height - EDGE_MARGIN
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        if !self.shown {
            return iced::widget::Space::new().into();
        }

        let label = text(self.text.clone())
            .size(Pixels(LABEL_SIZE))
            .line_height(LABEL_LINE_HEIGHT)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA))
            .wrapping(iced::advanced::text::Wrapping::WordOrGlyph);

        let frame_width = self.frame_width;

        let panel = container(label)
            .width(Length::Fixed(self.anchor_width))
            .height(Length::Fixed(self.natural_height))
            .padding(Padding {
                top: frame_width + self.padding_v,
                right: frame_width + self.padding_h,
                bottom: frame_width + self.padding_v,
                left: frame_width + self.padding_h,
            })
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                text_color: None,
                border: Border {
                    color: tokens.blue,
                    width: frame_width,
                    radius: PANEL_RADIUS.into(),
                },
                shadow: Shadow {
                    color: SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: SHADOW_BLUR,
                },
                snap: true,
            });

        // The panel reports its own hover, which keeps the description hovered
        // while the pointer is on it.
        let panel = mouse_area(panel)
            .on_enter(Message::PanelHovered(true))
            .on_exit(Message::PanelHovered(false));

        let y = if self.expand_upwards() {
            self.anchor_y + self.description_line_height - self.natural_height
        } else {
            self.anchor_y
        };

        // The `.slint` places the panel at an absolute `x`/`y`; iced pads it in
        // from the top-left corner of the window instead.
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Left)
            .align_y(alignment::Vertical::Top)
            .padding(Padding {
                top: y.max(0.0),
                right: 0.0,
                bottom: 0.0,
                left: self.anchor_x.max(0.0),
            })
            .into()
    }
}

impl Default for DescriptionTooltipOverlay {
    fn default() -> Self {
        Self::new()
    }
}

/// `DescriptionTooltip`'s own state the panel reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The pointer entered (`true`) or left (`false`) the panel.
    PanelHovered(bool),
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

/// The description tooltip layer from its shared state.
pub fn overlay(
    tooltip: &crate::shared::DescriptionTooltip,
    tokens: Tokens,
) -> Element<'static, Message> {
    DescriptionTooltipOverlay::new()
        .text(tooltip.text.clone())
        .shown(true)
        .view(tokens)
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{DescriptionTooltipOverlay, Message};
    use crate::graphics::Tokens;

    #[test]
    fn the_panel_flips_up_only_when_the_window_has_no_room_below() {
        let roomy = DescriptionTooltipOverlay::new()
            .anchor(40.0, 100.0, 300.0)
            .natural_height(36.0)
            .window_height(700.0);
        assert!(!roomy.expand_upwards());

        let cramped = DescriptionTooltipOverlay::new()
            .anchor(40.0, 660.0, 300.0)
            .natural_height(36.0)
            .window_height(700.0);
        assert!(cramped.expand_upwards());
    }

    #[test]
    fn the_collapsed_height_is_one_description_line_plus_the_insets() {
        let panel = DescriptionTooltipOverlay::new();
        assert_eq!(panel.collapsed_height(), 18.0 + 2.0 * (2.0 + 8.0));
    }

    #[test]
    fn a_hidden_panel_draws_nothing() {
        let hidden = DescriptionTooltipOverlay::new();
        let view: Element<'_, Message, Theme> = hidden.view(Tokens::default());
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Shrink);
    }
}
