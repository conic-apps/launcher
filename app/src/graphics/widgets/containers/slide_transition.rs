// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `containers/slide-transition.slint`: the slide the account dialogs and the
//! multiplayer manager play while swapping one screen for another.
//!
//! ```text
//!   phase   direction   offset   duration   easing
//!   enter   left         +80px     250ms    cubic-bezier(0, 0.65, 0.26, 1)
//!   enter   right        -80px     250ms    cubic-bezier(0, 0.65, 0.26, 1)
//!   leave   left         -80px      80ms    cubic-bezier(0.65, 0, 1, 0.42)
//!   leave   right        +80px      80ms    cubic-bezier(0.65, 0, 1, 0.42)
//!   shown   either          0px     250ms    cubic-bezier(0, 0.65, 0.26, 1)
//! ```
//!
//! The duration and the curve are read when the movement starts, with the phase
//! the element is entering — the `.slint` says so, and it is why a leave half is
//! five times faster than the enter half that answers it.
//!
//! Slint has no translation transform, so the `.slint` animates the content's
//! `x`; the port does the same rather than moving the content at draw time,
//! because a laid-out offset takes hit-testing with it. The root stays unclipped
//! for the reason the `.slint` gives: the sliding screen overruns its own box and
//! the dialog clips it, 8px further out on each side, where clipping at the
//! transition would cut the slide and any control that grows past a screen's
//! edge.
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
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, window};

/// The `.slint`'s `80px`: how far off its resting place each half of the slide
/// puts the content.
const OFFSET: f32 = 80.0;

/// The leave half's `80ms`.
const LEAVE_DURATION: Duration = Duration::from_millis(80);

/// The enter half's `250ms`, which is also the time a screen takes to settle.
const ENTER_DURATION: Duration = Duration::from_millis(250);

/// `cubic-bezier(0.65, 0, 1, 0.42)`, the leave half's curve.
const LEAVE_EASING: Easing = Easing::Custom(leave_curve);

/// `cubic-bezier(0, 0.65, 0.26, 1)`, the enter half's curve.
const ENTER_EASING: Easing = Easing::Custom(enter_curve);

/// The `.slint`'s `phase`: which half of the slide an element is in, so a screen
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

/// The `.slint`'s `direction`: which way the two screens swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    /// `"left"`: the outgoing screen travels left, the incoming one waits on the
    /// right.
    #[default]
    Left,
    /// `"right"`: the mirror of [`Direction::Left`].
    Right,
}

/// The slide between an outgoing and an incoming screen.
pub struct SlideTransition<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    phase: Phase,
    direction: Direction,
    /// Identifies the content on show. A change resets the slide to the new
    /// phase's edge instead of carrying the outgoing screen's offset into it.
    key: u64,
}

impl<'a, Message, Renderer> SlideTransition<'a, Message, Renderer>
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

    /// `phase`: which half of the slide this screen is playing.
    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`: which way the swap travels. Set by the outgoing screen, which
    /// is why a call site fixes it for both halves.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// A stable identity for the content being shown. Changing it points the
    /// slide at a new screen and drops the previous screen's offset.
    pub fn key(mut self, key: u64) -> Self {
        self.key = key;
        self
    }
}

/// The `.slint`'s private `offset`, derived from `phase` and `direction`.
fn offset(phase: Phase, direction: Direction) -> f32 {
    match (phase, direction) {
        (Phase::Enter, Direction::Left) => OFFSET,
        (Phase::Enter, Direction::Right) => -OFFSET,
        (Phase::Leave, Direction::Left) => -OFFSET,
        (Phase::Leave, Direction::Right) => OFFSET,
        (Phase::Shown, _) => 0.0,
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

/// The `.slint`'s `easing`, read off the phase the movement is entering.
fn easing(phase: Phase) -> Easing {
    if phase == Phase::Leave {
        LEAVE_EASING
    } else {
        ENTER_EASING
    }
}

/// One animated length: what the `.slint`'s `animate offset` does.
///
/// Slint reads a duration and a curve off the phase that starts the movement, and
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
    fn rest(offset: f32) -> Self {
        Self {
            origin: offset,
            target: offset,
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
    key: u64,
    offset: Tween,
    /// The last interpolated offset, kept because `layout` has no `Instant`.
    current: f32,
}

impl State {
    fn new(key: u64, phase: Phase, direction: Direction) -> Self {
        let current = offset(phase, direction);

        Self {
            key,
            offset: Tween::rest(current),
            current,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for SlideTransition<'_, Message, Renderer>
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
        let state = tree.state.downcast_mut::<State>();
        if state.key != self.key {
            *state = State::new(self.key, self.phase, self.direction);
        }
        let offset = state.current;

        // `width: root.width` for the content, and `min-height:
        // content.preferred-height` for the root: a rectangle has no preferred
        // size of its own, so the content dictates the height.
        let content_limits = layout::Limits::new(
            Size::new(limits.max().width, limits.min().height),
            limits.max(),
        );

        let content =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &content_limits);
        let size = limits.resolve(Length::Fill, Length::Shrink, content.size());

        let content = content.move_to(Point::new(offset, 0.0));

        layout::Node::with_children(size, vec![content])
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.key, self.phase, self.direction))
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<State>();
            if state.key != self.key {
                *state = State::new(self.key, self.phase, self.direction);
            }

            let target = offset(self.phase, self.direction);
            let previous = state.current;

            // Only a moving target animates: a phase the offset already satisfies
            // — "shown" either way, or a direction change while resting — leaves
            // it where it is, exactly as Slint's animated binding does.
            let retargeted = state.offset.target != target;
            if retargeted {
                state
                    .offset
                    .go(target, duration(self.phase), easing(self.phase), *now);
            }

            state.current = state.offset.value(*now);

            if (state.current - previous).abs() > 0.001 || retargeted {
                shell.invalidate_layout();
            }

            if state.offset.in_progress(*now) {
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
        if let Some(content) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content,
                cursor,
                viewport,
            );
        }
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

impl<'a, Message, Renderer> From<SlideTransition<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(transition: SlideTransition<'a, Message, Renderer>) -> Self {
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
