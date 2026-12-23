// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The full-width action button of a [`PopupDialog`](super::super::containers::popup_dialog::PopupDialog).
//!
//! It follows osu's `DialogButton` roles — an affirmative button, a cancel
//! button and a dangerous button that must be held — while keeping the
//! launcher's own fill animation, scale and tokens. The hold progress is drawn
//! as a lightening sweep across the dangerous button and publishes its action
//! once the hold completes; releasing or leaving the button cancels it.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::Animation;
use iced::border::Radius;
use iced::time::Instant;
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Shadow,
    Size, Theme, Transformation, mouse, window,
};

use crate::graphics::motion::EASE as CSS_EASE;
use crate::graphics::theme::Tokens;

const HEIGHT: f32 = 38.0;
const LABEL_SIZE: f32 = 12.0;
const BUTTON_DURATION: Duration = Duration::from_millis(150);
const HOVER_SCALE: f32 = 1.02;
const PRESSED_SCALE: f32 = 0.97;

const HOLD_DURATION: Duration = Duration::from_millis(500);
const CANCEL_DELAY: Duration = Duration::from_millis(200);
const CANCEL_FADE: Duration = Duration::from_millis(200);

/// What pressing a dialog button commits to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogButtonKind {
    /// The affirmative action: clicking once confirms.
    Ok,
    /// The way out: clicking once dismisses.
    Cancel,
    /// A destructive action: the button must be held until its sweep fills.
    Dangerous,
}

/// One full-width action button of a popup dialog.
pub struct DialogButton<'a, Message, Renderer = iced::Renderer>
where
    Renderer: iced::advanced::Renderer + text::Renderer<Font = Font>,
{
    label: Element<'a, Message, Theme, Renderer>,
    tokens: Tokens,
    kind: DialogButtonKind,
    enabled: bool,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> DialogButton<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + text::Renderer<Font = Font> + 'a,
{
    pub fn new(tokens: Tokens, label: impl Into<Cow<'a, str>>) -> Self {
        let label = label.into();

        Self {
            label: iced::widget::text(label)
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .wrapping(text::Wrapping::None)
                .into(),
            tokens,
            kind: DialogButtonKind::Ok,
            enabled: true,
            on_press: None,
        }
    }

    /// The button's role.
    pub fn kind(mut self, kind: DialogButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Cleared while an action is in flight, which greys the button and stops it
    /// reporting.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The action the button reports.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    progress: (f32, f32),
    pressed: bool,
    last: Option<(bool, bool)>,
    holding: bool,
    hold_value: f32,
    hold_from: f32,
    hold_started: Option<Instant>,
    hold_duration: Duration,
    cancel_at: Option<Instant>,
    cancel_started: Option<Instant>,
    cancel_from: f32,
    fired: bool,
    was_enabled: bool,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0)
                .duration(BUTTON_DURATION)
                .easing(CSS_EASE),
            press: Animation::new(0.0)
                .duration(BUTTON_DURATION)
                .easing(CSS_EASE),
            progress: (0.0, 0.0),
            pressed: false,
            last: None,
            holding: false,
            hold_value: 0.0,
            hold_from: 0.0,
            hold_started: None,
            hold_duration: HOLD_DURATION,
            cancel_at: None,
            cancel_started: None,
            cancel_from: 0.0,
            fired: false,
            was_enabled: true,
        }
    }

    fn begin_hold(&mut self, now: Instant) {
        if self.fired {
            return;
        }

        self.holding = true;
        self.cancel_at = None;
        self.cancel_started = None;
        self.hold_from = self.hold_value;
        self.hold_started = Some(now);
        let remaining = (1.0 - self.hold_value).max(0.001);
        self.hold_duration = HOLD_DURATION.mul_f32(remaining);
    }

    fn abort_hold(&mut self, now: Instant) {
        self.holding = false;
        self.hold_started = None;

        if !self.fired && self.hold_value > 0.0 {
            self.cancel_at = Some(now + CANCEL_DELAY);
            self.cancel_started = None;
            self.cancel_from = self.hold_value;
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for DialogButton<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced::advanced::Renderer + text::Renderer<Font = Font>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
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
        let max = limits.max();
        let width = if max.width.is_finite() {
            max.width
        } else {
            limits.min().width
        };
        let size = Size::new(width, HEIGHT);
        let label_limits = layout::Limits::new(Size::ZERO, size);
        let label =
            self.label
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &label_limits);
        let label_size = label.size();
        let label = label.move_to(Point::new(
            (size.width - label_size.width) / 2.0,
            (size.height - label_size.height) / 2.0,
        ));

        layout::Node::with_children(size, vec![label])
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.label.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.label));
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
            if let Some(label_layout) = layout.children().next() {
                self.label.as_widget_mut().operate(
                    &mut tree.children[0],
                    label_layout,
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
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = self.enabled && cursor.is_over(bounds);
        let dangerous = self.kind == DialogButtonKind::Dangerous;
        let state = tree.state.downcast_mut::<State>();

        if self.enabled && !state.was_enabled {
            state.fired = false;
            state.hold_value = 0.0;
            state.holding = false;
            state.cancel_at = None;
            state.cancel_started = None;
        }
        if !self.enabled {
            state.pressed = false;
            if state.holding {
                state.abort_hold(Instant::now());
            }
        }
        state.was_enabled = self.enabled;

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if self.enabled && hovered =>
            {
                if dangerous {
                    if state.fired {
                        state.fired = false;
                        state.hold_value = 0.0;
                    }
                    state.begin_hold(Instant::now());
                } else {
                    state.pressed = true;
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if dangerous {
                    if state.holding {
                        state.abort_hold(Instant::now());
                        shell.capture_event();
                        shell.request_redraw();
                    }
                } else if state.pressed {
                    state.pressed = false;

                    if hovered && let Some(message) = &self.on_press {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if dangerous && state.holding && !hovered {
                    state.abort_hold(*now);
                }

                if dangerous {
                    if state.holding
                        && let Some(started) = state.hold_started
                    {
                        let elapsed = now.saturating_duration_since(started).as_secs_f32();
                        let total = state.hold_duration.as_secs_f32().max(f32::EPSILON);
                        let t = (elapsed / total).clamp(0.0, 1.0);
                        let eased = 1.0 - (1.0 - t).powi(2);
                        state.hold_value = state.hold_from + (1.0 - state.hold_from) * eased;

                        if t >= 1.0 {
                            state.hold_value = 1.0;
                            state.holding = false;
                            state.hold_started = None;
                            state.fired = true;

                            if let Some(message) = &self.on_press {
                                shell.publish(message.clone());
                            }
                        } else {
                            shell.request_redraw();
                        }
                    } else if let Some(cancel_at) = state.cancel_at {
                        if *now >= cancel_at {
                            let started = *state.cancel_started.get_or_insert(*now);
                            let elapsed = now.saturating_duration_since(started).as_secs_f32();
                            let total = CANCEL_FADE.as_secs_f32().max(f32::EPSILON);
                            let t = (elapsed / total).clamp(0.0, 1.0);
                            let eased = t * t;
                            state.hold_value = state.cancel_from * (1.0 - eased);

                            if t >= 1.0 {
                                state.hold_value = 0.0;
                                state.cancel_at = None;
                                state.cancel_started = None;
                            } else {
                                shell.request_redraw();
                            }
                        } else {
                            shell.request_redraw();
                        }
                    }
                }

                let target = (hovered as u8 as f32, state.pressed as u8 as f32);

                if state.last != Some((hovered, state.pressed)) {
                    state.hover.go_mut(target.0, *now);
                    state.press.go_mut(target.1, *now);
                    state.last = Some((hovered, state.pressed));
                }

                if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) if state.holding => {
                state.abort_hold(Instant::now());
                shell.request_redraw();
            }
            _ => {}
        }

        if state.last != Some((hovered, state.pressed)) {
            shell.request_redraw();
        }

        let now = Instant::now();

        self.label.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().unwrap_or(layout),
            cursor,
            _renderer,
            _clipboard,
            shell,
            _viewport,
        );

        let state = tree.state.downcast_mut::<State>();
        state.progress = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled && cursor.is_over(layout.bounds()) {
            mouse::Interaction::None
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;
        let tokens = self.tokens;

        let base = match self.kind {
            DialogButtonKind::Ok => tokens.pink,
            DialogButtonKind::Cancel => tokens.blue,
            DialogButtonKind::Dangerous => tokens.red,
        };
        let rest = base;
        let hover_color = mix(base, Color::WHITE, 0.12);
        let press_color = mix(base, Color::BLACK, 0.08);
        let fill = mix(mix(hover_color, press_color, press), rest, 1.0 - hover);

        let opacity = if self.enabled { 1.0 } else { 0.5 };
        let radius = tokens.controllers_border_radius;
        let border_color = alpha(tokens.controllers_border, opacity);

        let scale = PRESSED_SCALE + (HOVER_SCALE - PRESSED_SCALE) * (1.0 - press);
        let scale = 1.0 + (scale - 1.0) * hover;
        let center = bounds.center();
        let transformation = Transformation::translate(center.x, center.y)
            * Transformation::scale(scale)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: border_color,
                        width: 1.0,
                        radius: Radius::from(radius),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(alpha(fill, opacity)),
            );

            if self.kind == DialogButtonKind::Dangerous {
                let progress = state.hold_value.clamp(0.0, 1.0);

                if progress > 0.0 {
                    let progress_bounds = Rectangle {
                        width: bounds.width * progress,
                        ..bounds
                    };
                    let sweep = mix(base, Color::WHITE, 0.34);

                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: progress_bounds,
                            border: Border {
                                color: Color::TRANSPARENT,
                                width: 0.0,
                                radius: Radius::from(radius),
                            },
                            shadow: Shadow::default(),
                            snap: true,
                        },
                        Background::Color(alpha(sweep, opacity)),
                    );
                }
            }

            let label_color = alpha(tokens.text_inverse, opacity);
            let style = renderer::Style {
                text_color: label_color,
            };

            self.label.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &style,
                layout.children().next().unwrap_or(layout),
                cursor,
                viewport,
            );
        });
    }
}

impl<'a, Message, Renderer> From<DialogButton<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer + text::Renderer<Font = Font> + 'a,
{
    fn from(button: DialogButton<'a, Message, Renderer>) -> Self {
        Self::new(button)
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}
