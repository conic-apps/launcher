// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/progress.slint`: a 1px track with a 3px bar over it, clipped to the
//! component's 2px box.
//!
//! `loading` sweeps a half-width bar from left to right; otherwise the bar's
//! width is `value / max` and eases over 300ms. Neither behaviour fits
//! `iced::widget::progress_bar` — it draws neither this geometry nor a sweep —
//! and both need the time at draw time, which only a widget owning its own state
//! has.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, mouse, window,
};

use crate::iced_frontend::graphics::theme::Tokens;

/// `height: 2px`, the box the track and the bar are clipped to.
const HEIGHT: f32 = 2.0;

/// The `.slint` component binds no width, so the bar takes the width it is laid
/// out with, and is 2px tall.
const SIZE: Size<Length> = Size::new(Length::Fill, Length::Fixed(HEIGHT));

/// The track's `height: 1px`.
const TRACK_HEIGHT: f32 = 1.0;

/// The bar's `height: 3px`; the box's `clip: true` cuts it to [`HEIGHT`].
const BAR_HEIGHT: f32 = 3.0;

/// The indeterminate bar's `width: root.width * 0.5`.
const LOADING_WIDTH: f32 = 0.5;

/// `sweep-x: root.width * (-0.60 + sweep * 1.70)`: the sweep starts a bar's
/// width and a bit off the left edge and leaves past the right one, so half its
/// travel is off-screen at either end.
const SWEEP_START: f32 = -0.60;
const SWEEP_DISTANCE: f32 = 1.70;

/// `mod(animation-tick(), 1.25s) / 1.25s`: one left-to-right sweep per 1.25s.
const SWEEP_PERIOD: f64 = 1.25;

/// The determinate bar's `animate width { duration: 300ms; easing: ease }`.
const WIDTH_DURATION: Duration = Duration::from_millis(300);

/// CSS `ease`, which is what Slint's `easing: ease` means.
const CSS_EASE: Easing = Easing::Custom(css_ease);

/// The bar's `background: #f0f0f0`, a literal in the `.slint` component.
const BAR_COLOR: Color = Color::from_rgb8(0xf0, 0xf0, 0xf0);

/// A linear progress bar.
pub struct Progress {
    tokens: Tokens,
    loading: bool,
    value: f32,
    max: f32,
}

impl Progress {
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            loading: false,
            value: 0.0,
            max: 0.0,
        }
    }

    /// `loading`: sweeps the indeterminate bar instead of filling one.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `value`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// `max`: zero or less leaves the determinate bar empty.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// `max > 0.0 ? min(value / max, 1.0) : 0.0`, the bar's share of the width.
    fn fill(&self) -> f32 {
        if self.max > 0.0 {
            (self.value / self.max).min(1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug)]
struct State {
    /// `mod(animation-tick(), 1.25s) / 1.25s`. iced has no process-wide
    /// animation tick, so the phase is measured from this widget's first frame.
    phase: f32,
    tick: Option<Instant>,
    /// The determinate bar's animated width in px. `None` while `loading`, where
    /// the `.slint` `if` block has not created the bar at all.
    bar: Option<Animation<f32>>,
    /// The last projected bar width, kept because `draw` has no `Instant`.
    bar_width: f32,
}

impl State {
    fn new() -> Self {
        Self {
            phase: 0.0,
            tick: None,
            bar: None,
            bar_width: 0.0,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Progress
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        SIZE
    }

    fn size_hint(&self) -> Size<Length> {
        SIZE
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, SIZE.width, SIZE.height)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };

        let state = tree.state.downcast_mut::<State>();

        let tick = *state.tick.get_or_insert(*now);
        state.phase = ((*now - tick).as_secs_f64() / SWEEP_PERIOD).fract() as f32;

        if self.loading {
            state.bar = None;
            shell.request_redraw();

            return;
        }

        let width = self.fill() * layout.bounds().width;

        match &mut state.bar {
            Some(bar) => bar.go_mut(width, *now),
            // Slint does not animate the first evaluation of a binding, so a bar
            // that `loading` has just brought back appears at its width.
            None => {
                state.bar = Some(
                    Animation::new(width)
                        .duration(WIDTH_DURATION)
                        .easing(CSS_EASE),
                );
            }
        }

        if let Some(bar) = &state.bar {
            state.bar_width = bar.interpolate_with(|width| width, *now);

            if bar.is_animating(*now) {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();

        // `clip: true`: the sweep runs off both edges and the bar overflows the box.
        renderer.with_layer(bounds, |renderer| {
            renderer.fill_quad(
                quad(bounds.x, bounds.y, bounds.width, TRACK_HEIGHT),
                self.tokens.surface_2,
            );

            if self.loading {
                let x = bounds.x
                    + bounds.width * (SWEEP_START + smoothstep(state.phase) * SWEEP_DISTANCE);

                renderer.fill_quad(
                    quad(x, bounds.y, bounds.width * LOADING_WIDTH, BAR_HEIGHT),
                    BAR_COLOR,
                );
            } else if state.bar_width > 0.0 {
                renderer.fill_quad(
                    quad(bounds.x, bounds.y, state.bar_width, BAR_HEIGHT),
                    BAR_COLOR,
                );
            }
        });
    }
}

impl<'a, Message, Renderer> From<Progress> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(progress: Progress) -> Self {
        Self::new(progress)
    }
}

fn quad(x: f32, y: f32, width: f32, height: f32) -> renderer::Quad {
    renderer::Quad {
        bounds: Rectangle::new(Point::new(x, y), Size::new(width, height)),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

/// `sweep: phase * phase * (3.0 - 2.0 * phase)`, the ease of the sweep.
fn smoothstep(phase: f32) -> f32 {
    phase * phase * (3.0 - 2.0 * phase)
}

/// CSS `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`, solved for a given time
/// fraction the way a browser does.
///
/// `components/button.rs` carries the same curve for its 150ms fill; it is
/// private there, so the two ports keep a copy each until a shared home exists.
fn css_ease(x: f32) -> f32 {
    const X1: f32 = 0.25;
    const Y1: f32 = 0.1;
    const X2: f32 = 0.25;
    const Y2: f32 = 1.0;

    // The curve is parametric: `(x(t), y(t))` with `t` in `[0, 1]`. Invert
    // `x(t) = x` by bisection, then read `y(t)`.
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        let value = bezier(mid, X1, X2);

        if value < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, Y1, Y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}
