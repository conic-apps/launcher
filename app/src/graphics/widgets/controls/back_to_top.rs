// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Floating "back to top" button anchored at the bottom-right of a scrollable list,
//! modelled after osu!'s `OverlayScrollContainer.ScrollBackButton`.

use std::time::Duration;

use iced::animation::Easing;
use iced::widget::{Animate, button, canvas, container, stack, svg};
use iced::{
    Background, Border, Color, ContentFit, Element, Length, Padding, Point, Rectangle, Renderer,
    Shadow, Theme, Vector, alignment,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;

/// Scroll distance (in logical pixels) past which the button appears.
pub const THRESHOLD: f32 = 200.0;

const SIZE: f32 = 50.0;
const ICON_SIZE: f32 = 15.0;
const MARGIN: f32 = 20.0;
const RING_STROKE: f32 = 3.0;

const ENTER_DURATION: Duration = Duration::from_millis(250);
const LEAVE_DURATION: Duration = Duration::from_millis(200);

/// Shared scroll-back state for a scrollable list (tracks scroll progress and
/// the saved return position after jumping to the top).
#[derive(Debug, Default, Clone, Copy)]
pub struct ScrollBackState {
    offset: f32,
    viewport: f32,
    content: f32,
    last_target: Option<f32>,
    gliding_to_top: bool,
}

impl ScrollBackState {
    /// Updates scroll metrics from a viewport event.
    pub fn update(&mut self, offset: f32, viewport: f32, content: f32) {
        self.offset = offset.max(0.0);
        if viewport > 0.0 {
            self.viewport = viewport;
        }
        if content > 0.0 {
            self.content = content;
        }

        if self.gliding_to_top {
            if self.offset <= 2.0 {
                self.gliding_to_top = false;
            }
        } else if self.last_target.is_some() && self.offset > 20.0 {
            self.last_target = None;
        }
    }

    /// Resets scroll tracking (e.g., when switching tabs or running a new search).
    pub fn reset(&mut self) {
        self.offset = 0.0;
        self.last_target = None;
        self.gliding_to_top = false;
    }

    /// Handles a button press and returns the target `y` offset to scroll to.
    pub fn toggle(&mut self) -> f32 {
        if let Some(target) = self.last_target.take() {
            self.gliding_to_top = false;
            target
        } else {
            self.last_target = Some(self.offset);
            self.gliding_to_top = true;
            0.0
        }
    }

    /// Current vertical scroll offset.
    pub fn offset(&self) -> f32 {
        self.offset
    }

    /// Whether the button should be visible.
    pub fn shown(&self) -> bool {
        if self.content > 0.0 && self.viewport > 0.0 && self.content <= self.viewport + THRESHOLD {
            return false;
        }
        self.offset > THRESHOLD || self.last_target.is_some()
    }

    /// Normalized scroll progress in `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        let scrollable = (self.content - self.viewport).max(0.0);
        if scrollable <= 0.0 {
            1.0
        } else {
            (self.offset / scrollable).clamp(0.0, 1.0)
        }
    }

    /// Whether clicking the button will return to the saved position rather than
    /// scrolling to the top.
    pub fn flipped(&self) -> bool {
        self.last_target.is_some()
    }

    /// Whether a new scroll viewport changes button state, hits an edge, or
    /// advances far enough to warrant rebuilding the list's scroll state.
    pub fn should_notify(&self, offset: f32, viewport: f32, content: f32) -> bool {
        let offset = offset.max(0.0);
        if (viewport - self.viewport).abs() > 1.0 || (content - self.content).abs() > 1.0 {
            return true;
        }
        let mut next = *self;
        next.update(offset, viewport, content);
        if next.shown() != self.shown() || next.flipped() != self.flipped() {
            return true;
        }
        if (offset <= 1.0 && self.offset > 1.0)
            || (content > viewport
                && offset + viewport >= content - 4.0
                && self.offset + self.viewport < content - 4.0)
        {
            return true;
        }
        (offset - self.offset).abs() >= 36.0
    }
}

/// A floating circular button that scrolls a list back to the top (or back to
/// the previous scroll position).
pub struct BackToTop<Message> {
    tokens: Tokens,
    shown: bool,
    progress: f32,
    flipped: bool,
    on_press: Option<Message>,
}

impl<Message> BackToTop<Message> {
    /// Creates a hidden back-to-top button.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            shown: false,
            progress: 0.0,
            flipped: false,
            on_press: None,
        }
    }

    /// Configures `shown`, `progress`, and `flipped` from a [`ScrollBackState`].
    pub fn state(mut self, state: ScrollBackState) -> Self {
        self.shown = state.shown();
        self.progress = state.progress();
        self.flipped = state.flipped();
        self
    }

    /// Whether the button is revealed and interactive.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// Normalized scroll progress (`0.0..=1.0`) drawn along the ring.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    /// Flips the chevron downward when returning to the previous position.
    pub fn flipped(mut self, flipped: bool) -> Self {
        self.flipped = flipped;
        self
    }

    /// The message emitted when clicked.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view(self) -> Element<'static, Message>
    where
        Message: Clone + 'static,
    {
        let tokens = self.tokens;
        let icon_color = fade(tokens.default_text_color, 0.9);
        let handle = if self.flipped {
            icons::scaled_handle("chevron-up", -1.0)
        } else {
            icons::svg_handle("chevron-up")
        };
        let glyph: Element<'static, Message> = match handle {
            Some(handle) => svg::Svg::new(handle)
                .width(Length::Fixed(ICON_SIZE))
                .height(Length::Fixed(ICON_SIZE))
                .content_fit(ContentFit::Contain)
                .style(move |_: &Theme, _| svg::Style {
                    color: Some(icon_color),
                })
                .into(),
            None => iced::widget::Space::new()
                .width(Length::Fixed(ICON_SIZE))
                .height(Length::Fixed(ICON_SIZE))
                .into(),
        };

        let ring: Element<'static, Message> = canvas(ProgressRing {
            progress: self.progress,
            color: tokens.lavender,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        let inner = stack![
            ring,
            container(glyph)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        let btn = button(inner)
            .width(Length::Fixed(SIZE))
            .height(Length::Fixed(SIZE))
            .padding(Padding::ZERO)
            .style(move |_, status| {
                let background = match status {
                    button::Status::Pressed => tokens.surface_2,
                    button::Status::Hovered => tokens.surface_1,
                    _ => tokens.surface_0,
                };
                button::Style {
                    background: Some(Background::Color(background)),
                    text_color: tokens.default_text_color,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: (SIZE / 2.0).into(),
                    },
                    shadow: Shadow {
                        color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                        offset: Vector::new(0.0, 1.0),
                        blur_radius: 4.0,
                    },
                    snap: true,
                }
            });

        let btn: Element<'static, Message> = match self.on_press {
            Some(message) => btn.on_press(message).into(),
            None => btn.into(),
        };

        let animated: Element<'static, Message> = Animate::new(btn, f32::from(self.shown))
            .opacity(0.0, 1.0)
            .scale(0.85, 1.0)
            .enter_duration(ENTER_DURATION)
            .leave_duration(LEAVE_DURATION)
            .easing(Easing::EaseOutQuad)
            .gate(true)
            .into();

        container(animated)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Bottom)
            .padding(Padding {
                top: 0.0,
                right: MARGIN,
                bottom: MARGIN,
                left: 0.0,
            })
            .into()
    }
}

struct ProgressRing {
    progress: f32,
    color: Color,
}

impl<Message> canvas::Program<Message> for ProgressRing {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let progress = self.progress.clamp(0.0, 1.0);
        if progress <= 0.001 {
            return Vec::new();
        }

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let radius = (bounds.width.min(bounds.height) - RING_STROKE) / 2.0;
        if radius <= 0.0 {
            return Vec::new();
        }

        let start = iced::Radians(-std::f32::consts::FRAC_PI_2);
        let end = iced::Radians(-std::f32::consts::FRAC_PI_2 + progress * std::f32::consts::TAU);
        let path = canvas::Path::new(|builder| {
            builder.arc(canvas::path::Arc {
                center,
                radius,
                start_angle: start,
                end_angle: end,
            });
        });
        frame.stroke(
            &path,
            canvas::Stroke::default()
                .with_width(RING_STROKE)
                .with_color(self.color),
        );

        vec![frame.into_geometry()]
    }
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{BackToTop, ScrollBackState, THRESHOLD};
    use crate::graphics::Tokens;

    #[test]
    fn back_to_top_fills_overlay_for_corner_anchoring() {
        let hidden: Element<'_, ()> = BackToTop::new(Tokens::default()).shown(false).view();
        assert_eq!(hidden.as_widget().size_hint().width, Length::Fill);
        assert_eq!(hidden.as_widget().size_hint().height, Length::Fill);

        let shown: Element<'_, ()> = BackToTop::new(Tokens::default())
            .shown(true)
            .progress(0.5)
            .flipped(true)
            .on_press(())
            .view();
        assert_eq!(shown.as_widget().size_hint().width, Length::Fill);
        assert_eq!(shown.as_widget().size_hint().height, Length::Fill);
    }

    #[test]
    fn scroll_back_state_saves_and_restores_previous_position() {
        let mut state = ScrollBackState::default();
        state.update(0.0, 600.0, 2000.0);
        assert!(!state.shown());

        state.update(THRESHOLD + 120.0, 600.0, 2000.0);
        assert!(state.shown());
        assert!(!state.flipped());

        assert_eq!(state.toggle(), 0.0);
        assert!(state.flipped());
        assert!(state.shown());

        // Reaching top keeps the saved target for returning.
        state.update(0.0, 600.0, 2000.0);
        assert!(state.flipped());
        assert!(state.shown());

        // Pressing again restores the saved target.
        assert_eq!(state.toggle(), THRESHOLD + 120.0);
        assert!(!state.flipped());
    }

    #[test]
    fn manual_scroll_clears_saved_target() {
        let mut state = ScrollBackState::default();
        state.update(400.0, 600.0, 2000.0);
        let _ = state.toggle();
        state.update(0.0, 600.0, 2000.0);
        assert!(state.flipped());

        state.update(80.0, 600.0, 2000.0);
        assert!(!state.flipped());
    }
}
