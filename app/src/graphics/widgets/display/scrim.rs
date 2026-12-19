// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `display/scrim.slint`: the dimming layer the overlays draw over the window.
//!
//! The dim is a flat translucent black fill, not a blur, so iced draws it as one
//! quad. The alpha carries the fade for the reason the `.slint` file gives: a
//! colour alpha costs a blend of one primitive, while anything that dimmed a
//! subtree would need the subtree in its own layer.
//!
//! One instance per band of the window, and only when no other band already
//! holds the dim: a second open overlay replaces the dim instead of stacking a
//! darker one on it.

use std::time::Duration;

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::animation::Easing;
use iced::time::Instant;
use iced::{
    Background, Border, Color, Element, Event, Length, Rectangle, Shadow, Size, Theme, window,
};

/// Takes half the screen's light; in sRGB that is 0.26 of black.
const DIM: f32 = 0.26;

/// The dim `level` rests at once an overlay has taken it.
const SHOWN: f32 = 1.0;

/// The `level` of a band no overlay is holding.
const HIDDEN: f32 = 0.0;

const SHOW_DURATION: Duration = Duration::from_millis(150);
const HIDE_DURATION: Duration = Duration::from_millis(200);
const HIDE_DELAY: Duration = Duration::from_millis(100);

/// The dim behind one band of the window's overlays.
#[derive(Debug, Clone, Copy)]
pub struct Scrim {
    wanted: bool,
    dim: f32,
    show_duration: Duration,
    hide_duration: Duration,
    hide_delay: Duration,
    easing: Easing,
}

impl Default for Scrim {
    fn default() -> Self {
        Self::new()
    }
}

impl Scrim {
    pub fn new() -> Self {
        Self {
            wanted: false,
            dim: DIM,
            show_duration: SHOW_DURATION,
            hide_duration: HIDE_DURATION,
            hide_delay: HIDE_DELAY,
            easing: Easing::EaseOutQuad,
        }
    }

    /// `wanted`: whether the overlay this band carries is asking for the dim.
    pub fn wanted(mut self, wanted: bool) -> Self {
        self.wanted = wanted;
        self
    }

    /// The resting alpha, for a shell with its own dim strength.
    pub fn dim(mut self, dim: f32) -> Self {
        self.dim = dim;
        self
    }

    /// How long the dim takes to arrive.
    pub fn show_duration(mut self, duration: Duration) -> Self {
        self.show_duration = duration;
        self
    }

    /// How long the dim takes to leave, after [`Self::hide_delay`].
    pub fn hide_duration(mut self, duration: Duration) -> Self {
        self.hide_duration = duration;
        self
    }

    /// The delay before the leave starts.
    pub fn hide_delay(mut self, delay: Duration) -> Self {
        self.hide_delay = delay;
        self
    }

    /// The curve both directions of the fade follow.
    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }
}

/// `animate level`: 150ms to take the dim, 200ms with a 100ms delay to give it
/// back, both `ease-out-quad`.
///
/// Slint reads the duration *and* the delay off the direction of the fade, and
/// [`iced::animation::Animation`] carries one duration and one delay for both
/// directions, so a transition keeps its own origin, start and timing instead.
#[derive(Debug)]
struct Fade {
    origin: f32,
    target: f32,
    started: Option<Instant>,
    duration: Duration,
    delay: Duration,
    easing: Easing,
}

impl Fade {
    fn rest(level: f32, easing: Easing) -> Self {
        Self {
            origin: level,
            target: level,
            started: None,
            duration: SHOW_DURATION,
            delay: Duration::ZERO,
            easing,
        }
    }

    fn value(&self, now: Instant) -> f32 {
        let Some(started) = self.started else {
            return self.target;
        };

        let elapsed = now
            .saturating_duration_since(started)
            .saturating_sub(self.delay)
            .as_secs_f32();
        let progress = (elapsed / self.duration.as_secs_f32()).clamp(0.0, 1.0);

        self.origin + (self.target - self.origin) * self.easing.value(progress)
    }

    fn go(
        &mut self,
        target: f32,
        duration: Duration,
        delay: Duration,
        easing: Easing,
        now: Instant,
    ) {
        self.origin = self.value(now);
        self.target = target;
        self.started = Some(now);
        self.duration = duration;
        self.delay = delay;
        self.easing = easing;
    }

    fn in_progress(&self, now: Instant) -> bool {
        self.started.is_some_and(|started| {
            now.saturating_duration_since(started) < self.delay + self.duration
        })
    }
}

#[derive(Debug)]
struct State {
    fade: Fade,
    /// The last interpolated `level`, kept because `draw` has no `Instant`.
    level: f32,
    last_wanted: bool,
}

impl State {
    fn new(easing: Easing) -> Self {
        // Always start dark-free so a scrim mounted already wanted (a dialog
        // kept outside the app root's always-mounted one) plays its entrance.
        Self {
            fade: Fade::rest(HIDDEN, easing),
            level: HIDDEN,
            last_wanted: false,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Scrim
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, Length::Fill, Size::ZERO))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.easing))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let redraw_now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };

        {
            let state = tree.state.downcast_mut::<State>();

            if state.last_wanted != self.wanted {
                let now = redraw_now.unwrap_or_else(Instant::now);
                state.last_wanted = self.wanted;

                if self.wanted {
                    state
                        .fade
                        .go(SHOWN, self.show_duration, Duration::ZERO, self.easing, now);
                } else {
                    state.fade.go(
                        HIDDEN,
                        self.hide_duration,
                        self.hide_delay,
                        self.easing,
                        now,
                    );
                }

                shell.request_redraw();
            }

            if let Some(now) = redraw_now {
                state.level = state.fade.value(now);

                if state.fade.in_progress(now) {
                    shell.request_redraw();
                }
            }
        }

        // While the dim is up, the surface behind it is inert: take presses and
        // the wheel so the screen underneath neither clicks nor scrolls.
        let state = tree.state.downcast_ref::<State>();
        if state.level > 0.0 && cursor.is_over(layout.bounds()) {
            match event {
                Event::Mouse(
                    iced::mouse::Event::ButtonPressed(_) | iced::mouse::Event::WheelScrolled { .. },
                )
                | Event::Touch(iced::touch::Event::FingerPressed { .. }) => {
                    shell.capture_event();
                }
                _ => {}
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> iced::mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();

        if state.level > 0.0 && cursor.is_over(layout.bounds()) && !cursor.is_levitating() {
            iced::mouse::Interaction::Idle
        } else {
            iced::mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: iced::mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();

        if state.level <= 0.0 {
            return;
        }

        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(Color {
                a: self.dim * state.level,
                ..Color::BLACK
            }),
        );
    }
}

impl<'a, Message, Renderer> From<Scrim> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(scrim: Scrim) -> Self {
        Self::new(scrim)
    }
}
