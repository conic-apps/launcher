// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The reveal a floating list grows out of its anchor on.
//!
//! `overlays/dropdown-overlay.slint` and `overlays/instance-menu.slint` both
//! animate a clipping viewport's height from 0 to the panel's natural height over
//! 200ms `ease` while the panel inside stays at its final size, downward from the
//! anchor or upward from the bottom edge when the list had to flip. A `view`
//! cannot clip a subtree to a growing rectangle, so the travel lives in this
//! widget: the content is laid out at its final size and drawn through a layer
//! clipped to the band that has been revealed so far.
//!
//! The `.slint` also faded the panel in over the same 200ms, and so does this:
//! the band is drawn in a [`renderer::Group`] at the reveal's progress, which
//! the patched renderer flattens into a texture and fades as one picture (see
//! `framework/PATCHES.md`). The panel's shadow is cast here rather than by the
//! panel: inside the clipped layer it would be cut away at the band's edge, so
//! the `.slint` casts it from a separate box that follows the revealed band, and
//! so does this — faded by the same progress.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{
    Background, Border, Color, Element, Event, Length, Rectangle, Shadow, Size, Theme, Vector,
    mouse, window,
};

/// `animate revealed, panel-opacity { duration: 200ms; easing: ease; }`.
const REVEAL: Duration = Duration::from_millis(200);

/// Slint's `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1.0)`.
fn ease(x: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1.0, x)
}

/// The `y` of the unit cubic Bézier with the given control points at `x`.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0_f32, 1.0_f32);

    for _ in 0..24 {
        let t = (low + high) / 2.0;
        let cx = 3.0 * (1.0 - t).powi(2) * t * x1 + 3.0 * (1.0 - t) * t * t * x2 + t * t * t;

        if cx < x {
            low = t;
        } else {
            high = t;
        }
    }

    let t = (low + high) / 2.0;

    3.0 * (1.0 - t).powi(2) * t * y1 + 3.0 * (1.0 - t) * t * t * y2 + t * t * t
}

/// Draws `content` clipped to a band that grows from the anchor while `shown`.
pub struct Reveal<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    shown: bool,
    /// `flip-y`: the panel grew upwards, so the band is pinned to the bottom edge.
    flip_y: bool,
    /// The shadow cast from the revealed band itself, which the clip would
    /// otherwise cut off the panel.
    shadow: Option<(Shadow, f32)>,
}

impl<'a, Message, Theme, Renderer> Reveal<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// `content`, revealed from its top edge while `shown`.
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>, shown: bool) -> Self {
        Self {
            content: content.into(),
            shown,
            flip_y: false,
            shadow: None,
        }
    }

    /// `flip-y`: the band is pinned to the content's bottom edge.
    pub fn flip_y(mut self, flip_y: bool) -> Self {
        self.flip_y = flip_y;
        self
    }

    /// A shadow cast by the band itself, at `radius`, following the reveal.
    pub fn shadow(mut self, shadow: Shadow, radius: f32) -> Self {
        self.shadow = Some((shadow, radius));
        self
    }
}

struct State {
    progress: Animation<f32>,
    value: f32,
    started: bool,
    shown: bool,
}

impl State {
    /// A reveal always starts collapsed: a panel that mounts because it was just
    /// asked for plays its growth, and one that mounts closed has nothing to draw.
    fn new() -> Self {
        Self {
            progress: Animation::new(0.0)
                .duration(REVEAL)
                .easing(Easing::Custom(ease)),
            value: 0.0,
            started: false,
            shown: false,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Reveal<'_, Message, Theme, Renderer>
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
        let redraw_now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };

        {
            let state = tree.state.downcast_mut::<State>();

            if state.shown != self.shown || !state.started {
                let now = redraw_now.unwrap_or_else(Instant::now);
                state.shown = self.shown;
                state.started = true;
                state
                    .progress
                    .go_mut(if self.shown { 1.0 } else { 0.0 }, now);
                shell.request_redraw();
            }

            if let Some(now) = redraw_now {
                state.value = state.progress.interpolate_with(|value| value, now);

                if state.progress.is_animating(now) {
                    shell.request_redraw();
                } else {
                    state.value = if self.shown { 1.0 } else { 0.0 };
                }
            }
        }

        // A collapsed band takes no press: the `.slint`'s rows sit in the clipped
        // viewport, so nothing outside the revealed band can be hit.
        let state = tree.state.downcast_ref::<State>();
        if state.value <= 0.0 && !self.shown {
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
        let value = state.value.clamp(0.0, 1.0);

        if value <= 0.0 {
            return;
        }

        let bounds = layout.bounds();
        let height = bounds.height * value;
        let clip = if self.flip_y {
            Rectangle {
                y: bounds.y + bounds.height - height,
                height,
                ..bounds
            }
        } else {
            Rectangle { height, ..bounds }
        };

        if let Some((shadow, radius)) = self.shadow {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: clip,
                    border: Border {
                        radius: radius.into(),
                        ..Border::default()
                    },
                    shadow: Shadow {
                        color: fade(shadow.color, value),
                        ..shadow
                    },
                    snap: true,
                },
                Background::Color(Color::TRANSPARENT),
            );
        }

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

        // `panel-opacity`: the band clips the content to what has been revealed
        // and fades what is inside it as one picture.
        renderer.with_group(clip, renderer::Group::opacity(value), |renderer| {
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
        if state.value <= 0.0 && !self.shown {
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

impl<'a, Message, Theme, Renderer> From<Reveal<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(reveal: Reveal<'a, Message, Theme, Renderer>) -> Self {
        Element::new(reveal)
    }
}

/// `color` with its alpha scaled by `factor`.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;

    color
}

#[allow(dead_code)]
fn _instant(_: Instant) {}
