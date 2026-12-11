// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/tooltip-area.slint`: the trigger for the generic pointer tooltip.
//!
//! Wrap any control in this and give it a label; the panel is drawn by iced's
//! `tooltip` overlay at the window level, the way the `.slint` panel is mounted
//! at the application root, because the containers between a control and the
//! window all clip.
//!
//! Two ways to drive it, because "hover" is not one signal:
//!
//! - `wrap: true` (the default) covers the content with a hidden area, which is
//!   what iced's `tooltip` already does with its own content. Use it for content
//!   that does not itself take input.
//!
//! - Bind `hovered`/`pressed` from the control's own area for the rest and set
//!   `wrap: false`. iced's `tooltip` tests the pointer against its content
//!   instead of reacting to event capture, so a child that takes input does not
//!   hide the hover from it; `wrap: false` is therefore what a caller sets when
//!   the control owns its hover, and the panel is only attached while that hover
//!   is there — nothing invisible is left over the control to swallow a press.
//!
//! `show_on_press` shows the panel on a press, before the hover delay has run
//! out: iced's `tooltip` has only its `delay` to go by, so a press drops the
//! delay to zero while the pointer is down.
//!
//! The panel itself — its padding, radius, fill, shadow and label — is
//! `overlays/tooltip.slint`'s, since iced renders the panel from the element this
//! trigger hands it. The reveal is not: the `.slint` panel eases in over 160ms and
//! out over 120ms, and iced's tooltip appears and disappears on the frame the
//! pointer arrives or leaves.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::text::Wrapping;
use iced::widget::{container, text, tooltip};
use iced::{Background, Border, Color, Element, Padding, Shadow, Theme, Vector};

use crate::iced_frontend::graphics::theme::Tokens;

/// `hover-delay`.
const HOVER_DELAY: Duration = Duration::from_millis(400);

/// The overlay's `padding-h` and `padding-v`.
const PANEL_PADDING: Padding = Padding {
    top: 7.0,
    right: 10.0,
    bottom: 7.0,
    left: 10.0,
};

/// `panel.border-radius`.
const PANEL_RADIUS: f32 = 8.0;

/// `panel.background: Theme.surface-2.with-alpha(0.8)`.
const PANEL_ALPHA: f32 = 0.8;

/// `panel.drop-shadow-color: #00000059`.
const PANEL_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x59 as f32 / 255.0);

/// `panel.drop-shadow-blur: 12px`.
const PANEL_SHADOW_BLUR: f32 = 12.0;

/// `label.font-size`.
const PANEL_FONT_SIZE: f32 = 12.0;

/// The overlay's `offset-y`, which is the pointer-to-panel distance iced uses as
/// the tooltip's `gap`. Its `offset-x` has no counterpart: `gap` is one number,
/// and a panel that follows the pointer ignores it in favour of iced's own
/// placement.
const GAP: f32 = 20.0;

/// A tooltip trigger.
pub struct TooltipArea<'a> {
    tokens: Tokens,
    text: Cow<'a, str>,
    hovered: bool,
    pressed: bool,
    show_on_press: bool,
    hover_delay: Duration,
    wrap: bool,
    position: tooltip::Position,
    max_width: Option<f32>,
}

impl<'a> TooltipArea<'a> {
    /// A trigger for `text`, with the `.slint` component's defaults.
    pub fn new(tokens: Tokens, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            tokens,
            text: text.into(),
            hovered: false,
            pressed: false,
            show_on_press: true,
            hover_delay: HOVER_DELAY,
            wrap: true,
            position: tooltip::Position::FollowCursor,
            max_width: None,
        }
    }

    /// `hovered`: the pointer is on a control that owns its own hover.
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// `pressed`: a button is down on that control.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// `show-on-press`: show at once while pressed, instead of after
    /// [`TooltipArea::hover_delay`].
    pub fn show_on_press(mut self, show_on_press: bool) -> Self {
        self.show_on_press = show_on_press;
        self
    }

    /// `hover-delay`: how long the pointer must rest on the control before the
    /// panel appears.
    pub fn hover_delay(mut self, hover_delay: Duration) -> Self {
        self.hover_delay = hover_delay;
        self
    }

    /// `wrap`: the content is plain enough for the tooltip to track the pointer
    /// itself. Turn it off when [`TooltipArea::hovered`] is bound instead.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Where the panel sits. The `.slint` panel follows the pointer.
    pub fn position(mut self, position: tooltip::Position) -> Self {
        self.position = position;
        self
    }

    /// The widest the panel may get. Unset is what the `.slint` panel does: it
    /// shrink-wraps its label, however wide that turns out.
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// The tooltip and its trigger, or `content` alone while no label or no
    /// hover wants a panel.
    pub fn view<Message, Renderer>(
        self,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
    {
        let content = content.into();

        // `immediate: show-on-press && down` and `active: over || immediate`:
        // an empty label claims nothing, and nothing raised means nothing shown.
        let immediate = self.show_on_press && self.pressed;
        let over = self.wrap || self.hovered;

        if self.text.is_empty() || (!over && !immediate) {
            return content;
        }

        let label = text(self.text)
            .size(PANEL_FONT_SIZE)
            .font(self.tokens.body_font())
            .color(self.tokens.default_text_color)
            // The `.slint` label does not wrap; it wraps here only to honour a
            // `max_width` the caller asked for.
            .wrapping(match self.max_width {
                Some(_) => Wrapping::Word,
                None => Wrapping::None,
            });

        let mut panel = container(label).padding(PANEL_PADDING);

        if let Some(max_width) = self.max_width {
            panel = panel.max_width(max_width);
        }

        let tokens = self.tokens;

        tooltip::Tooltip::new(content, panel, self.position)
            .delay(if immediate {
                Duration::ZERO
            } else {
                self.hover_delay
            })
            .gap(GAP)
            // The panel's padding is the `.slint` one; iced's uniform `padding`
            // would be a second one around it.
            .padding(0.0)
            // The `.slint` panel flips sides and stops at the window edge.
            .snap_within_viewport(true)
            .style(move |_theme| container::Style {
                text_color: Some(tokens.default_text_color),
                background: Some(Background::Color(with_alpha(tokens.surface_2, PANEL_ALPHA))),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: PANEL_RADIUS.into(),
                },
                shadow: Shadow {
                    color: PANEL_SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: PANEL_SHADOW_BLUR,
                },
                snap: true,
            })
            .into()
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
