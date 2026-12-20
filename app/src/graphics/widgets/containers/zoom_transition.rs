// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `containers/zoom-transition.slint`: the zoom the create-instance dialog and
//! the multiplayer manager play while swapping one screen for another.
//!
//! ```text
//!   phase   direction   scale     duration   easing
//!   enter   in          1.03→1     250ms     cubic-bezier(0, 0.65, 0.26, 1)
//!   enter   out         0.9→1      250ms     cubic-bezier(0, 0.65, 0.26, 1)
//!   leave   in          1→0.9       80ms     cubic-bezier(0.65, 0, 1, 0.42)
//!   leave   out         1→1.03      80ms     cubic-bezier(0.65, 0, 1, 0.42)
//!   shown   either      1          250ms     cubic-bezier(0, 0.65, 0.26, 1)
//! ```
//!
//! The duration and the curve are read when the zoom starts, with the phase the
//! element is entering. The scale is taken about the element's own centre, which
//! is Slint's default `transform-origin`, and it composes exactly as
//! [`Scaled`](iced::widget::Scaled) composes a control's: a translation to the centre, a
//! scale, and the translation back.
//!
//! iced scales what it paints, not the layout, so the pointer still reaches the
//! content at its unscaled position — a 1.03 that a leave half reaches is three
//! percent of displacement, where Slint maps input through the transform.
//!
//! The `.slint` fades `opacity` to 0 over the same time as well. iced has no
//! per-widget opacity — a layer clips, it does not blend — and a screen draws
//! colours of its own, so the fade is the one part of the component the port
//! cannot carry: it belongs to the surface that knows what is behind the screen.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::Easing;
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Theme, Transformation, Vector, mouse, window};

/// The `.slint`'s resting `zoom`, and the scale both halves of a zoom-in end on.
const RESTING: f32 = 1.0;

/// `zoom-in`'s waiting scale: an incoming screen starts slightly larger, an
/// outgoing one shrinks.
const LARGER: f32 = 1.03;

/// `zoom-in`'s leaving scale, and `zoom-out`'s waiting one.
const SMALLER: f32 = 0.9;

/// The leave half's `80ms`.
const LEAVE_DURATION: Duration = Duration::from_millis(80);

/// The enter half's `250ms`, which is also the time a screen takes to settle.
const ENTER_DURATION: Duration = Duration::from_millis(250);

/// `cubic-bezier(0.65, 0, 1, 0.42)`, the leave half's curve.
const LEAVE_EASING: Easing = Easing::Custom(leave_curve);

/// `cubic-bezier(0, 0.65, 0.26, 1)`, the enter half's curve.
const ENTER_EASING: Easing = Easing::Custom(enter_curve);

/// The `.slint`'s `phase`: which half of the zoom an element is in, so a screen
/// plays one by handing the value down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Phase {
    /// `"enter"`: waiting at the start of the enter half.
    Enter,
    /// `"shown"`: at rest.
    #[default]
    Shown,
    /// `"leave"`: playing the leave half.
    Leave,
}

/// The `.slint`'s `direction`: whether the screen zooms in as it arrives or out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    /// `"in"`: the incoming screen starts larger and settles.
    #[default]
    In,
    /// `"out"`: the incoming screen starts smaller and settles.
    Out,
}

/// The zoom between an outgoing and an incoming screen.
pub struct ZoomTransition<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    phase: Phase,
    direction: Direction,
    key: u64,
}

impl<'a, Message, Renderer> ZoomTransition<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            phase: Phase::default(),
            direction: Direction::default(),
            key: 0,
        }
    }

    /// `phase`: which half of the zoom this screen is playing.
    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`: which way the swap zooms.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// `key`: identifies the mounted screen. A new key resets the zoom state,
    /// as a fresh `.slint` branch does when a dialog swaps screens.
    pub fn key(mut self, key: u64) -> Self {
        self.key = key;
        self
    }
}

/// The `.slint`'s private `zoom`, derived from `phase` and `direction`.
fn zoom(phase: Phase, direction: Direction) -> f32 {
    match (phase, direction) {
        (Phase::Enter, Direction::In) => LARGER,
        (Phase::Enter, Direction::Out) => SMALLER,
        (Phase::Leave, Direction::In) => SMALLER,
        (Phase::Leave, Direction::Out) => LARGER,
        (Phase::Shown, _) => RESTING,
    }
}

/// The `.slint`'s `duration: root.phase == "leave" ? 80ms : 250ms`.
fn duration(phase: Phase) -> Duration {
    if phase == Phase::Leave {
        LEAVE_DURATION
    } else {
        ENTER_DURATION
    }
}

/// The `.slint`'s `easing`, read off the phase the zoom is entering.
fn easing(phase: Phase) -> Easing {
    if phase == Phase::Leave {
        LEAVE_EASING
    } else {
        ENTER_EASING
    }
}

/// One animated scale: what the `.slint`'s `animate zoom` does.
///
/// Slint reads a duration and a curve off the phase that starts the zoom, and
/// [`iced::animation::Animation`] carries one of each, so the origin, the start
/// and the timing live here instead.
#[derive(Debug)]
struct Tween {
    origin: f32,
    target: f32,
    started: Option<Instant>,
    duration: Duration,
    easing: Easing,
}

impl Tween {
    fn rest(zoom: f32) -> Self {
        Self {
            origin: zoom,
            target: zoom,
            started: None,
            duration: ENTER_DURATION,
            easing: ENTER_EASING,
        }
    }

    fn value(&self, now: Instant) -> f32 {
        let Some(started) = self.started else {
            return self.target;
        };

        let elapsed = now.saturating_duration_since(started).as_secs_f32();
        let progress = (elapsed / self.duration.as_secs_f32()).clamp(0.0, 1.0);

        self.origin + (self.target - self.origin) * self.easing.value(progress)
    }

    fn go(&mut self, target: f32, duration: Duration, easing: Easing, now: Instant) {
        self.origin = self.value(now);
        self.target = target;
        self.started = Some(now);
        self.duration = duration;
        self.easing = easing;
    }

    fn in_progress(&self, now: Instant) -> bool {
        self.started
            .is_some_and(|started| now.saturating_duration_since(started) < self.duration)
    }
}

#[derive(Debug)]
struct State {
    zoom: Tween,
    /// The last interpolated scale, kept because `draw` has no `Instant`.
    current: f32,
    key: u64,
}

impl State {
    fn new(phase: Phase, direction: Direction, key: u64) -> Self {
        let current = zoom(phase, direction);

        Self {
            zoom: Tween::rest(current),
            current,
            key,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for ZoomTransition<'_, Message, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // `width: 100%` over a `VerticalLayout`: the content takes the full
        // width and dictates the height, so the dialog's scroll area follows the
        // mounted screen without measuring it.
        let content_limits = layout::Limits::new(
            Size::new(limits.max().width, limits.min().height),
            limits.max(),
        );

        let content =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &content_limits);
        let size = limits.resolve(Length::Fill, Length::Shrink, content.size());

        layout::Node::with_children(size, vec![content])
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.phase, self.direction, self.key))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.content.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.content.as_widget()]);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            if let Some(content) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    content,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();

        if state.key != self.key {
            *state = State::new(self.phase, self.direction, self.key);
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let target = zoom(self.phase, self.direction);

            // Only a moving target animates: a phase the scale already satisfies
            // leaves it where it is, exactly as Slint's animated binding does.
            if state.zoom.target != target {
                state
                    .zoom
                    .go(target, duration(self.phase), easing(self.phase), *now);
            }

            state.current = state.zoom.value(*now);

            if state.zoom.in_progress(*now) {
                shell.request_redraw();
            }
        }

        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match layout.children().next() {
            Some(content) => self.content.as_widget().mouse_interaction(
                &tree.children[0],
                content,
                cursor,
                viewport,
                renderer,
            ),
            None => mouse::Interaction::default(),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(content) = layout.children().next() else {
            return;
        };

        let state = tree.state.downcast_ref::<State>();

        if state.current == RESTING {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content,
                cursor,
                viewport,
            );

            return;
        }

        // `transform-scale: root.zoom * 100%`, about the element's own centre.
        let center = layout.bounds().center();
        let transformation = Transformation::translate(center.x, center.y)
            * Transformation::scale(state.current)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content,
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Renderer> From<ZoomTransition<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(transition: ZoomTransition<'a, Message, Renderer>) -> Self {
        Self::new(transition)
    }
}

/// A `cubic-bezier(x1, y1, x2, y2)` timing function, solved for a time fraction
/// the way a browser does.
fn cubic_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    // The curve is parametric: `(x(t), y(t))` with `t` in `[0, 1]`. Invert
    // `x(t) = x` by bisection, then read `y(t)`.
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier(mid, x1, x2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, y1, y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

fn leave_curve(x: f32) -> f32 {
    cubic_bezier(x, 0.65, 0.0, 1.0, 0.42)
}

fn enter_curve(x: f32) -> f32 {
    cubic_bezier(x, 0.0, 0.65, 0.26, 1.0)
}
