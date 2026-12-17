// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A subtree that fades and moves as one picture.
//!
//! Slint lets any element carry `opacity`, `x`/`y` and `transform-scale`, and
//! animates them with `animate`. iced applies opacity only through a renderer
//! group and translates or scales only through a draw transformation, so this
//! widget owns the one animated value and applies the configured effects to its
//! content at draw time.
//!
//! `Animate::new` starts at its target: it is the wrapper for a cross-fade or a
//! collapse that should not replay when it mounts. `Animate::enter` starts at its
//! `from` value and plays towards the target the first time it is shown — which
//! is what `GameIntro` does to every block of the game screen, and what replays
//! when the screen is mounted again.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Theme, Transformation, Vector, mouse, window};

/// CSS `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`.
use crate::graphics::widgets::ease::EASE as CSS_EASE;

/// The default duration for a transition that does not name one.
const DEFAULT_DURATION: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Copy)]
struct Timing {
    duration: Duration,
    delay: Duration,
    easing: Easing,
}

/// Draws `content` at an animated opacity and transform.
pub struct Animate<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    target: f32,
    replay: bool,
    enter: Timing,
    leave: Timing,
    gate: bool,
    opacity: (f32, f32),
    translate: (Vector, Vector),
    scale: (f32, f32),
}

impl<'a, Message, Theme, Renderer> Animate<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// A transition at rest on `target`, animating when it changes.
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>, target: f32) -> Self {
        Self {
            content: content.into(),
            target,
            replay: false,
            enter: Timing {
                duration: DEFAULT_DURATION,
                delay: Duration::ZERO,
                easing: CSS_EASE,
            },
            leave: Timing {
                duration: DEFAULT_DURATION,
                delay: Duration::ZERO,
                easing: CSS_EASE,
            },
            gate: false,
            opacity: (0.0, 1.0),
            translate: (Vector::ZERO, Vector::ZERO),
            scale: (1.0, 1.0),
        }
    }

    /// An entrance: rests at the start value until `played` is true, then plays to
    /// the end. A widget that mounts already `played` replays on its first frame,
    /// which is how a screen remount restarts its introduction.
    pub fn enter(content: impl Into<Element<'a, Message, Theme, Renderer>>, played: bool) -> Self {
        let mut animate = Self::new(content, f32::from(played));

        animate.replay = true;

        animate
    }

    /// `opacity`: the value at the start and the end of the transition.
    pub fn opacity(mut self, from: f32, to: f32) -> Self {
        self.opacity = (from, to);
        self
    }

    /// A translation from `(dx, dy)` at the start to the resting position.
    pub fn offset(mut self, dx: f32, dy: f32) -> Self {
        self.translate = (Vector::new(dx, dy), Vector::ZERO);
        self
    }

    /// `translate`: the translation at the start and the end.
    pub fn translate(mut self, from: (f32, f32), to: (f32, f32)) -> Self {
        self.translate = (Vector::new(from.0, from.1), Vector::new(to.0, to.1));
        self
    }

    /// `scale`: the uniform scale at the start and the end, about the center.
    pub fn scale(mut self, from: f32, to: f32) -> Self {
        self.scale = (from, to);
        self
    }

    /// `delay`.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.enter.delay = delay;
        self.leave.delay = delay;
        self
    }

    /// `duration`.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.enter.duration = duration;
        self.leave.duration = duration;
        self
    }

    /// `easing`.
    pub fn easing(mut self, easing: Easing) -> Self {
        self.enter.easing = easing;
        self.leave.easing = easing;
        self
    }

    /// The duration of the transition towards a higher target.
    pub fn enter_duration(mut self, duration: Duration) -> Self {
        self.enter.duration = duration;
        self
    }

    /// The duration of the transition towards a lower target.
    pub fn leave_duration(mut self, duration: Duration) -> Self {
        self.leave.duration = duration;
        self
    }

    /// The delay of the transition towards a higher target.
    pub fn enter_delay(mut self, delay: Duration) -> Self {
        self.enter.delay = delay;
        self
    }

    /// The delay of the transition towards a lower target.
    pub fn leave_delay(mut self, delay: Duration) -> Self {
        self.leave.delay = delay;
        self
    }

    /// The easing of the transition towards a higher target.
    pub fn enter_easing(mut self, easing: Easing) -> Self {
        self.enter.easing = easing;
        self
    }

    /// The easing of the transition towards a lower target.
    pub fn leave_easing(mut self, easing: Easing) -> Self {
        self.leave.easing = easing;
        self
    }

    /// Makes the wrapper non-interactive and undrawn once it settles at zero.
    pub fn gate(mut self, gate: bool) -> Self {
        self.gate = gate;
        self
    }

    fn effects(&self, value: f32) -> (f32, Vector, f32) {
        let lerp = |from: f32, to: f32| from + (to - from) * value;
        let opacity = lerp(self.opacity.0, self.opacity.1).clamp(0.0, 1.0);
        let translate = Vector::new(
            lerp(self.translate.0.x, self.translate.1.x),
            lerp(self.translate.0.y, self.translate.1.y),
        );
        let scale = lerp(self.scale.0, self.scale.1);

        (opacity, translate, scale)
    }
}

struct State {
    animation: Animation<f32>,
    value: f32,
    started: bool,
    last_target: f32,
}

impl State {
    fn new(initial: f32) -> Self {
        Self {
            animation: Animation::new(initial),
            value: initial,
            started: false,
            last_target: initial,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Animate<'_, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        let initial = if self.replay { 0.0 } else { self.target };

        tree::State::new(State::new(initial))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        let redraw_now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };
        let redraw = redraw_now.is_some();

        {
            let state = tree.state.downcast_mut::<State>();

            if !state.started {
                state.started = true;

                if (state.value - self.target).abs() > f32::EPSILON {
                    let now = redraw_now.unwrap_or_else(Instant::now);
                    let timing = if self.target > state.value {
                        self.enter
                    } else {
                        self.leave
                    };

                    state.animation = Animation::new(state.value)
                        .duration(timing.duration)
                        .easing(timing.easing)
                        .delay(timing.delay);
                    state.animation.go_mut(self.target, now);
                    shell.request_redraw();
                }

                state.last_target = self.target;
            } else if state.last_target != self.target {
                let now = redraw_now.unwrap_or_else(Instant::now);
                let timing = if self.target > state.last_target {
                    self.enter
                } else {
                    self.leave
                };

                state.animation = Animation::new(state.value)
                    .duration(timing.duration)
                    .easing(timing.easing)
                    .delay(timing.delay);
                state.animation.go_mut(self.target, now);
                state.last_target = self.target;
                shell.request_redraw();
            }

            if let Some(now) = redraw_now {
                state.value = state.animation.interpolate_with(|value| value, now);

                if state.animation.is_animating(now) {
                    shell.request_redraw();
                } else {
                    state.value = self.target;
                }
            }
        }

        let state = tree.state.downcast_ref::<State>();
        let (opacity, _, _) = self.effects(state.value);

        if self.gate && self.target <= 0.0 && state.value <= 0.001 {
            return;
        }

        // A nested entrance still has to see redraw ticks while its ancestor is
        // at zero opacity, or it only starts animating after the ancestor has
        // finished and the whole entrance plays in two separate beats.
        if opacity <= 0.01 && !redraw {
            return;
        }

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let (opacity, _, _) = self.effects(state.value);

        if opacity <= 0.01 || (self.gate && self.target <= 0.0 && state.value <= 0.001) {
            return mouse::Interaction::None;
        }

        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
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
        let state = tree.state.downcast_ref::<State>();
        let (opacity, translate, scale) = self.effects(state.value);

        if opacity <= 0.0 || (self.gate && self.target <= 0.0 && state.value <= 0.001) {
            return;
        }

        let bounds = layout.bounds();
        let center = bounds.center();
        let transformed = opacity >= 0.999
            && translate.x.abs() < 0.001
            && translate.y.abs() < 0.001
            && (scale - 1.0).abs() < 0.001;

        if transformed {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );

            return;
        }

        let transformation =
            Transformation::translate(center.x + translate.x, center.y + translate.y)
                * Transformation::scale(scale)
                * Transformation::translate(-center.x, -center.y);

        let margin = translate.x.abs()
            + translate.y.abs()
            + bounds.width.max(bounds.height) * (scale - 1.0).abs()
            + 2.0;
        let group_bounds = Rectangle {
            x: bounds.x - margin,
            y: bounds.y - margin,
            width: bounds.width + margin * 2.0,
            height: bounds.height + margin * 2.0,
        };

        let draw = |renderer: &mut Renderer| {
            renderer.with_transformation(transformation, |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    layout,
                    cursor,
                    viewport,
                );
            });
        };

        if opacity >= 0.999 {
            draw(renderer);
        } else {
            renderer.with_group(group_bounds, renderer::Group::opacity(opacity), draw);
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

impl<'a, Message, Theme, Renderer> From<Animate<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(animate: Animate<'a, Message, Theme, Renderer>) -> Self {
        Self::new(animate)
    }
}

#[allow(dead_code)]
fn _instant(_: Instant) {}

#[cfg(test)]
mod tests {
    use super::Animate;
    use iced::widget::space;
    use iced::{Element, Theme};

    #[test]
    fn the_effects_interpolate_between_their_two_ends() {
        let animate: Animate<'_, (), Theme, iced::Renderer> = Animate::new(space(), 1.0)
            .opacity(0.2, 0.8)
            .offset(40.0, 0.0)
            .scale(0.9, 1.0);

        let (opacity, translate, scale) = animate.effects(0.0);
        assert!((opacity - 0.2).abs() < 1e-6);
        assert_eq!(translate.x, 40.0);
        assert!((scale - 0.9).abs() < 1e-6);

        let (opacity, translate, scale) = animate.effects(1.0);
        assert!((opacity - 0.8).abs() < 1e-6);
        assert_eq!(translate.x, 0.0);
        assert!((scale - 1.0).abs() < 1e-6);
    }

    #[test]
    fn an_entrance_replays_from_zero_while_a_fade_starts_at_rest() {
        let enter: Animate<'_, (), Theme, iced::Renderer> = Animate::enter(space(), true);
        let rest: Animate<'_, (), Theme, iced::Renderer> = Animate::new(space(), 1.0);

        assert!(enter.replay);
        assert!(!rest.replay);
        assert_eq!(enter.target, 1.0);
    }
}
