// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The travel a full-window panel overlay enters on.
//!
//! `shell/overlay-panel.slint` parks its container two window heights below the
//! frame and animates `y` up to 0 over 800ms `ease-out-quint` (500ms
//! `ease-in-quad` on the way out). iced cannot offset a container — only a
//! renderer transformation moves what is already laid out — so the travel lives
//! in this widget: the content is laid out where it belongs and drawn through a
//! translation that closes as the entrance plays.
//!
//! The exit is not here: iced unmounts an element when its layer stops asking
//! for it, so a leaving panel has nothing to draw the travel on. The entrance is
//! the half that can be carried, and the panel keeps its resting position once
//! the envelope has been drawn once.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Theme, Transformation, Vector, mouse, window};

/// The `.slint`'s `appear`: 800ms `ease-out-quint`.
const APPEAR: Duration = Duration::from_millis(800);

/// `ease-out-quint`: `1 - (1 - t)^5`.
fn ease_out_quint(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(5)
}

/// `ease-in-quad`: `t^2`.
fn ease_in_quad(x: f32) -> f32 {
    x * x
}

/// The `.slint`'s `parked`: two window heights below the frame, which is where
/// the container waits before it arrives.
const PARKED: f32 = 2.0;

/// Draws `content` sliding up from `travel` heights below its resting place.
pub struct SlideIn<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    playing: bool,
}

impl<'a, Message, Theme, Renderer> SlideIn<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// The content, entering once the widget is first drawn.
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            playing: true,
        }
    }

    /// A panel that is already at rest: no entrance plays.
    pub fn settled(mut self) -> Self {
        self.playing = false;
        self
    }
}

/// The entrance's progress, from the widget's own state.
struct State {
    progress: Animation<f32>,
    /// The last interpolated progress, kept because `draw` has no `Instant` to
    /// interpolate with.
    value: f32,
    started: bool,
}

impl State {
    fn new() -> Self {
        Self {
            progress: Animation::new(0.0)
                .duration(APPEAR)
                .easing(Easing::Custom(ease_out_quint)),
            value: 0.0,
            started: false,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for SlideIn<'_, Message, Theme, Renderer>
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
        tree::State::new(State::new())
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<State>();

            if self.playing {
                if !state.started {
                    state.started = true;
                    state.progress.go_mut(1.0, *now);
                }

                state.value = state.progress.interpolate_with(|value| value, *now);

                if state.progress.is_animating(*now) {
                    shell.request_redraw();
                } else {
                    state.value = 1.0;
                }
            } else {
                state.value = 1.0;
            }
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
        let value = if self.playing && state.started {
            state.value
        } else if self.playing {
            0.0
        } else {
            1.0
        };

        if value >= 1.0 {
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

        let bounds = layout.bounds();
        let offset = (1.0 - value) * PARKED * bounds.height;

        // Clipped to the widget's own box: the part that has not arrived yet is
        // the part below the frame.
        renderer.with_layer(bounds, |renderer| {
            renderer.with_transformation(Transformation::translate(0.0, offset), |renderer| {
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
        });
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

impl<'a, Message, Theme, Renderer> From<SlideIn<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(slide: SlideIn<'a, Message, Theme, Renderer>) -> Self {
        Element::new(slide)
    }
}

/// `ease-in-quad`, exposed for the tests and for a caller that leaves on the same
/// curve the `.slint` did.
pub fn leaving_easing(x: f32) -> f32 {
    ease_in_quad(x)
}

#[allow(dead_code)]
fn _instant(_: Instant) {}
