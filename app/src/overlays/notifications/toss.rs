// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The dismiss-toss animation widget for floating notification toasts.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Theme, Transformation, Vector, mouse, window};

use crate::graphics::motion::cubic_bezier;

const FALL_DURATION: Duration = Duration::from_millis(450);
const FALL_SECONDS: f32 = 0.45;
const FALL_DX: f32 = -620.0;
const FALL_DY_LIFT: f32 = -110.0;
const FALL_DY_GRAVITY: f32 = 2400.0;
const FALL_ROTATION: f32 = -50.0;
const FALL_SLOT_DELAY: Duration = Duration::from_millis(250);
const FALL_SLOT_COLLAPSE: Duration = Duration::from_millis(200);
const FALL_GROUP_MARGIN: f32 = 36.0;

fn fall_slot_easing(x: f32) -> f32 {
    cubic_bezier(0.33, 1.0, 0.68, 1.0, x)
}

/// The toss's horizontal and vertical travel, rotation and alpha at a time
/// fraction.
fn fall_pose(progress: f32) -> (f32, f32, f32, f32) {
    let t = progress.clamp(0.0, 1.0) * FALL_SECONDS;
    let dx = t * FALL_DX;
    let dy = t * FALL_DY_LIFT + t * t * FALL_DY_GRAVITY;
    let rotation = (t * FALL_ROTATION).to_radians();
    let alpha = (1.0 - t / FALL_SECONDS).clamp(0.0, 1.0);

    (dx, dy, rotation, alpha)
}

/// The animated row height while the card tosses.
fn fall_slot(elapsed: Duration) -> f32 {
    let after_delay = elapsed.saturating_sub(FALL_SLOT_DELAY);
    let progress = (after_delay.as_secs_f32() / FALL_SLOT_COLLAPSE.as_secs_f32()).clamp(0.0, 1.0);

    if progress <= 0.0 {
        return 1.0;
    }
    if progress >= 1.0 {
        return 0.0;
    }

    1.0 - fall_slot_easing(progress)
}

/// Draws a dismissed toast along a 450ms toss, fading it as it goes and
/// collapsing the slot it leaves behind.
pub(super) struct Toss<'a, Message> {
    content: Element<'a, Message>,
    falling: bool,
    on_finish: Message,
}

impl<'a, Message> Toss<'a, Message> {
    pub(super) fn new(
        content: impl Into<Element<'a, Message>>,
        falling: bool,
        on_finish: Message,
    ) -> Self {
        Self {
            content: content.into(),
            falling,
            on_finish,
        }
    }
}

struct TossState {
    active: bool,
    started: Option<Instant>,
    progress: f32,
    slot: f32,
    finished: bool,
}

impl TossState {
    fn new() -> Self {
        Self {
            active: false,
            started: None,
            progress: 0.0,
            slot: 1.0,
            finished: false,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Toss<'_, Message> {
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
        tree::Tag::of::<TossState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TossState::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let slot = if self.falling {
            tree.state.downcast_ref::<TossState>().slot
        } else {
            1.0
        };

        layout::Node::with_children(Size::new(size.width, size.height * slot), vec![content])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<TossState>();

            if self.falling {
                if !state.active {
                    state.active = true;
                    state.started = Some(*now);
                    state.progress = 0.0;
                    state.slot = 1.0;
                    state.finished = false;
                }

                let started = state.started.unwrap_or(*now);
                let elapsed = now.saturating_duration_since(started);
                let progress =
                    (elapsed.as_secs_f32() / FALL_DURATION.as_secs_f32()).clamp(0.0, 1.0);
                let slot = fall_slot(elapsed);

                if (slot - state.slot).abs() > f32::EPSILON {
                    state.slot = slot;
                    shell.invalidate_layout();
                }
                state.progress = progress;

                if progress < 1.0 {
                    shell.request_redraw();
                } else if !state.finished {
                    state.finished = true;
                    shell.publish(self.on_finish.clone());
                }
            } else if state.active {
                *state = TossState::new();
                shell.invalidate_layout();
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
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.falling {
            return mouse::Interaction::default();
        }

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
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(content) = layout.children().next() else {
            return;
        };
        let state = tree.state.downcast_ref::<TossState>();
        let progress = if self.falling { state.progress } else { 0.0 };

        if progress <= 0.0 {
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
        if progress >= 1.0 {
            return;
        }

        let (dx, dy, rotation, alpha) = fall_pose(progress);
        if alpha <= 0.0 {
            return;
        }

        let bounds = content.bounds();
        let center = bounds.center();
        let transformation = Transformation::translate(center.x + dx, center.y + dy)
            * Transformation::rotate(rotation)
            * Transformation::translate(-center.x, -center.y);
        let group_bounds = Rectangle {
            x: bounds.x - FALL_GROUP_MARGIN,
            y: bounds.y - FALL_GROUP_MARGIN,
            width: bounds.width + FALL_GROUP_MARGIN * 2.0,
            height: bounds.height + FALL_GROUP_MARGIN * 2.0,
        };

        renderer.with_group(
            group_bounds,
            renderer::Group::opacity(alpha).transformed(transformation),
            |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    content,
                    cursor,
                    viewport,
                );
            },
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: Clone + 'a> From<Toss<'a, Message>> for Element<'a, Message> {
    fn from(toss: Toss<'a, Message>) -> Self {
        Self::new(toss)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toss_follows_the_parabola() {
        let (dx, dy, rotation, alpha) = fall_pose(1.0);
        assert!((dx + 279.0).abs() < 0.01);
        assert!((dy - 436.5).abs() < 0.01);
        assert!((rotation.to_degrees() + 22.5).abs() < 0.01);
        assert!(alpha.abs() < 1e-6);

        let (_, rising, turn, half) = fall_pose(0.5);
        assert!(half > 0.0 && half < 1.0);
        assert!((half - 0.5).abs() < 1e-6);
        assert!(rising > 0.0);
        assert!((turn.to_degrees() + 11.25).abs() < 0.01);

        // The toss lifts a little before gravity takes it down.
        let (_, lift, _, _) = fall_pose(0.05);
        assert!(lift < 0.0);
    }

    #[test]
    fn the_toss_slot_holds_then_collapses() {
        assert_eq!(fall_slot(Duration::ZERO), 1.0);
        assert_eq!(fall_slot(Duration::from_millis(250)), 1.0);
        assert_eq!(fall_slot(Duration::from_millis(450)), 0.0);
        assert!(fall_slot(Duration::from_millis(350)) > 0.0);
    }
}
