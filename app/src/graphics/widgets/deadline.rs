// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A hover-paused deadline and leave timer around a floating preview.
//!
//! Slint ran both from a 50ms `Timer` on the toast itself. iced widgets own no
//! timer, so the widget schedules redraws at the next tick with
//! [`Shell::request_redraw_at`] and accumulates only while the pointer is away.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, mouse, window};

/// How finely the hover-paused countdown wakes to advance its clock.
const TICK: Duration = Duration::from_millis(50);

pub struct Deadline<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    timeout: Duration,
    on_timeout: Message,
    closing: bool,
    leave: Duration,
    on_leave: Option<Message>,
}

impl<'a, Message, Theme, Renderer> Deadline<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    pub fn new(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        timeout: Duration,
        on_timeout: Message,
    ) -> Self {
        Self {
            content: content.into(),
            timeout,
            on_timeout,
            closing: false,
            leave: Duration::ZERO,
            on_leave: None,
        }
    }

    /// `closing`: the toast is leaving; start the leave timer instead of the
    /// deadline. `on_leave` is published once it elapses.
    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }

    /// The leave track's duration and the message that drops the preview.
    pub fn leave(mut self, duration: Duration, message: Message) -> Self {
        self.leave = duration;
        self.on_leave = Some(message);
        self
    }
}

struct State {
    elapsed: Duration,
    last: Option<Instant>,
    timeout_sent: bool,
    leave_started: Option<Instant>,
    leave_sent: bool,
    was_closing: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            elapsed: Duration::ZERO,
            last: None,
            timeout_sent: false,
            leave_started: None,
            leave_sent: false,
            was_closing: false,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Deadline<'_, Message, Theme, Renderer>
where
    Message: Clone,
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
        tree::State::new(State::default())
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

        let state = tree.state.downcast_mut::<State>();
        let hovered = cursor.is_over(layout.bounds());

        if self.closing {
            if !state.was_closing {
                state.was_closing = true;
                state.leave_started = Some(Instant::now());
            }

            if let Some(started) = state.leave_started
                && !state.leave_sent
            {
                let due = started + self.leave;
                let now = match event {
                    Event::Window(window::Event::RedrawRequested(now)) => *now,
                    _ => Instant::now(),
                };

                if now >= due {
                    state.leave_sent = true;
                    if let Some(message) = self.on_leave.clone() {
                        shell.publish(message);
                    }
                } else {
                    shell.request_redraw_at(due);
                }
            }

            return;
        }

        if state.timeout_sent {
            return;
        }

        if !hovered {
            if state.last.is_none() {
                state.last = Some(Instant::now());
            }

            if let Event::Window(window::Event::RedrawRequested(now)) = event {
                if let Some(last) = state.last.replace(*now) {
                    state.elapsed += now.saturating_duration_since(last);
                }

                let remaining = self.timeout.saturating_sub(state.elapsed);
                if remaining.is_zero() {
                    state.timeout_sent = true;
                    state.last = None;
                    shell.publish(self.on_timeout.clone());
                } else {
                    shell.request_redraw_at(*now + remaining.min(TICK));
                }
            } else if let Some(last) = state.last {
                let now = Instant::now();
                state.elapsed += now.saturating_duration_since(last);
                state.last = Some(now);
                let remaining = self.timeout.saturating_sub(state.elapsed);
                if !remaining.is_zero() {
                    shell.request_redraw_at(now + remaining.min(TICK));
                }
            }
        } else {
            if let Some(last) = state.last.take() {
                state.elapsed += Instant::now().saturating_duration_since(last);
            }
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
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

impl<'a, Message, Theme, Renderer> From<Deadline<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(deadline: Deadline<'a, Message, Theme, Renderer>) -> Self {
        Self::new(deadline)
    }
}
