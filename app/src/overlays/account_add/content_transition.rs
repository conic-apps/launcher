// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Height and fade transitions for the add-account overlay's subpages.
//!
//! The outgoing page fades out over the first half of the transition, the
//! incoming page fades in over the second half, and the container's height eases
//! between the two natural heights over the whole transition. The overlay's
//! outer reveal still owns showing and hiding the panel.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, mouse, window};

/// The height and fade transition's duration.
pub const DURATION: Duration = Duration::from_millis(200);

const EASING: Easing = Easing::EaseOutCubic;

/// Swaps between two pages with a height ease and a fade-out then fade-in.
pub struct ContentTransition<'a, Message> {
    content: Element<'a, Message>,
    previous: Option<Element<'a, Message>>,
    key: u64,
}

impl<'a, Message> ContentTransition<'a, Message> {
    /// `content` at rest, identified by `key`; a new key starts a transition.
    pub fn new(content: impl Into<Element<'a, Message>>, key: u64) -> Self {
        Self {
            content: content.into(),
            previous: None,
            key,
        }
    }

    /// The outgoing page, kept faded out under the incoming one.
    pub fn previous(mut self, previous: Option<Element<'a, Message>>) -> Self {
        self.previous = previous;
        self
    }
}

struct State {
    initialized: bool,
    key: u64,
    pending_switch: bool,
    snap_height: bool,
    height: Animation<f32>,
    height_current: f32,
    height_target: f32,
    height_wanted: f32,
    fade: Animation<f32>,
    progress: f32,
}

impl State {
    fn new(key: u64) -> Self {
        Self {
            initialized: false,
            key,
            pending_switch: false,
            snap_height: false,
            height: Animation::new(0.0).duration(DURATION).easing(EASING),
            height_current: 0.0,
            height_target: 0.0,
            height_wanted: 0.0,
            fade: Animation::new(1.0).duration(DURATION).easing(EASING),
            progress: 1.0,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for ContentTransition<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.key))
    }

    fn children(&self) -> Vec<Tree> {
        let mut children = vec![Tree::new(&self.content)];

        if let Some(previous) = &self.previous {
            children.push(Tree::new(previous));
        }

        children
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.content);

        if let Some(previous) = &self.previous {
            if tree.children.len() < 2 {
                tree.children.push(Tree::new(previous));
            } else {
                tree.children[1].diff(previous);
            }
        } else if tree.children.len() > 1 {
            tree.children.truncate(1);
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let content_limits =
            layout::Limits::new(Size::new(width, 0.0), Size::new(width, limits.max().height));

        let content =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &content_limits);
        let natural = content.size().height;

        let mut children = vec![content];

        if let Some(previous) = self.previous.as_mut() {
            let previous =
                previous
                    .as_widget_mut()
                    .layout(&mut tree.children[1], renderer, &content_limits);
            children.push(previous);
        }

        let state = tree.state.downcast_mut::<State>();

        if !state.initialized || state.snap_height {
            state.initialized = true;
            state.snap_height = false;
            state.height = Animation::new(natural).duration(DURATION).easing(EASING);
            state.height_current = natural;
            state.height_target = natural;
            state.height_wanted = natural;
        } else {
            state.height_wanted = natural;
        }

        layout::Node::with_children(Size::new(width, state.height_current), children)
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
            if let Some(content_layout) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    content_layout,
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
        let redraw_now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };

        let key_changed = tree.state.downcast_ref::<State>().key != self.key;
        let mut redraw = false;
        let mut invalidate = false;

        if key_changed {
            let state = tree.state.downcast_mut::<State>();

            state.key = self.key;

            if self.previous.is_some() {
                state.pending_switch = true;
                state.progress = 0.0;
            } else {
                state.pending_switch = false;
                state.snap_height = true;
                state.progress = 1.0;
                state.fade = Animation::new(1.0).duration(DURATION).easing(EASING);
            }

            redraw = true;
            invalidate = true;
        } else if let Some(now) = redraw_now {
            let state = tree.state.downcast_mut::<State>();

            if state.initialized {
                if state.pending_switch {
                    state.pending_switch = false;
                    state.fade = Animation::new(0.0).duration(DURATION).easing(EASING);
                    state.fade.go_mut(1.0, now);
                    state.progress = 0.0;
                    redraw = true;
                }

                if state.height_target != state.height_wanted {
                    state.height_target = state.height_wanted;
                    state.height.go_mut(state.height_target, now);
                    redraw = true;
                    invalidate = true;
                }

                if state.fade.is_animating(now) || state.progress < 1.0 {
                    let moving = state.fade.is_animating(now);
                    let progress = if moving {
                        state.fade.interpolate_with(|value| value, now)
                    } else {
                        1.0
                    };

                    if progress != state.progress {
                        state.progress = progress;
                        redraw = true;
                    }

                    if moving {
                        redraw = true;
                    }
                }

                if state.height.is_animating(now) || state.height_current != state.height_target {
                    let moving = state.height.is_animating(now);
                    let height = if moving {
                        state.height.interpolate_with(|value| value, now)
                    } else {
                        state.height_target
                    };

                    if height != state.height_current {
                        state.height_current = height;
                        redraw = true;
                        invalidate = true;
                    }

                    if moving {
                        redraw = true;
                        invalidate = true;
                    }
                }
            }
        }

        if invalidate {
            shell.invalidate_layout();
        }

        if redraw {
            shell.request_redraw();
        }

        if let Some(content_layout) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content_layout,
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
        let state = tree.state.downcast_ref::<State>();
        let current_opacity = current_opacity(state.progress, self.previous.is_some());

        if current_opacity <= 0.01 {
            return mouse::Interaction::None;
        }

        match layout.children().next() {
            Some(content_layout) => self.content.as_widget().mouse_interaction(
                &tree.children[0],
                content_layout,
                cursor,
                viewport,
                renderer,
            ),
            None => mouse::Interaction::None,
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
        let bounds = layout.bounds();

        if bounds.height <= 0.5 {
            return;
        }

        let state = tree.state.downcast_ref::<State>();
        let progress = state.progress.clamp(0.0, 1.0);
        let has_previous = self.previous.is_some();
        let previous_opacity = if has_previous {
            (1.0 - progress * 2.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let current_opacity = current_opacity(progress, has_previous);

        let mut children = layout.children();
        let content_layout = children.next();
        let previous_layout = children.next();

        renderer.with_layer(bounds, |renderer| {
            if let (Some(previous_layout), Some(previous)) =
                (previous_layout, self.previous.as_ref())
                && previous_opacity > 0.0
            {
                draw_faded(
                    renderer,
                    previous,
                    &tree.children[1],
                    previous_layout,
                    theme,
                    style,
                    cursor,
                    viewport,
                    bounds,
                    previous_opacity,
                );
            }

            if let Some(content_layout) = content_layout
                && current_opacity > 0.0
            {
                draw_faded(
                    renderer,
                    &self.content,
                    &tree.children[0],
                    content_layout,
                    theme,
                    style,
                    cursor,
                    viewport,
                    bounds,
                    current_opacity,
                );
            }
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let content_layout = layout.children().next()?;

        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            content_layout,
            renderer,
            viewport,
            translation,
        )
    }
}

fn current_opacity(progress: f32, has_previous: bool) -> f32 {
    if has_previous {
        ((progress - 0.5) * 2.0).clamp(0.0, 1.0)
    } else {
        progress.clamp(0.0, 1.0)
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_faded<'a, Message>(
    renderer: &mut iced::Renderer,
    content: &Element<'a, Message>,
    tree: &Tree,
    layout: Layout<'_>,
    theme: &Theme,
    style: &renderer::Style,
    cursor: mouse::Cursor,
    viewport: &Rectangle,
    bounds: Rectangle,
    opacity: f32,
) {
    if opacity >= 0.999 {
        content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);

        return;
    }

    renderer.with_group(bounds, renderer::Group::opacity(opacity), |renderer| {
        content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    });
}

impl<'a, Message> From<ContentTransition<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(transition: ContentTransition<'a, Message>) -> Self {
        Self::new(transition)
    }
}
