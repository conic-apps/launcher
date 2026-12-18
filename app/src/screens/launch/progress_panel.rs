// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch screen's progress panel: a 340px translucent box that eases
//! between 58px and 50px when the error border appears.
//!
//! iced fixes a widget's height once it is laid out, so the height lives in this
//! widget's own state. Every frame of the 300ms change asks for both a redraw
//! and a layout, which is what moves the blocks under the panel.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::Animation;
use iced::time::{Duration, Instant};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme,
    mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::motion::EASE;

/// `width: 340px`.
pub(super) const PROGRESS_WIDTH: f32 = 340.0;
/// `height: LaunchState.error ? 50px : 58px`.
pub(super) const PROGRESS_HEIGHT: f32 = 58.0;
pub(super) const PROGRESS_ERROR_HEIGHT: f32 = 50.0;
/// Its 16/32px padding.
const PADDING_Y: f32 = 16.0;
const PADDING_X: f32 = 32.0;
/// `border-radius: 8px`, `background: overlay-2 with-alpha 0.16`, and the 2px
/// error border.
const RADIUS: f32 = 8.0;
const OVERLAY_ALPHA: f32 = 0.16;
const ERROR_BORDER: f32 = 2.0;
/// `animate height { duration: 300ms; easing: ease; }`.
const DURATION: Duration = Duration::from_millis(300);

/// The translucent panel holding the description and progress bar.
pub(super) struct ProgressPanel<'a, Message> {
    tokens: Tokens,
    error: bool,
    target: f32,
    content: Element<'a, Message>,
}

impl<'a, Message: 'a> ProgressPanel<'a, Message> {
    pub(super) fn new(
        tokens: Tokens,
        error: bool,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            tokens,
            error,
            target: if error {
                PROGRESS_ERROR_HEIGHT
            } else {
                PROGRESS_HEIGHT
            },
            content: content.into(),
        }
    }
}

#[derive(Debug)]
struct State {
    height: Animation<f32>,
    painted: f32,
    target: f32,
}

impl State {
    fn new(target: f32) -> Self {
        Self {
            height: Animation::new(target).duration(DURATION).easing(EASE),
            painted: target,
            target,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for ProgressPanel<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(PROGRESS_WIDTH), Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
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
        tree::State::new(State::new(self.target))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let height = tree.state.downcast_ref::<State>().painted;
        let inner_width = (PROGRESS_WIDTH - PADDING_X * 2.0).max(0.0);
        let inner_height = (height - PADDING_Y * 2.0).max(0.0);
        let child_limits = layout::Limits::new(
            Size::new(inner_width, 0.0),
            Size::new(inner_width, inner_height),
        );
        let child =
            self.content
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &child_limits);
        let child_size = child.size();
        let child = child.move_to(Point::new(
            PADDING_X + (inner_width - child_size.width) / 2.0,
            PADDING_Y + (inner_height - child_size.height) / 2.0,
        ));

        layout::Node::with_children(Size::new(PROGRESS_WIDTH, height), vec![child])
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
            if let Some(child_layout) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    child_layout,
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
        let state = tree.state.downcast_mut::<State>();

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            if state.target != self.target {
                state.target = self.target;
                state.height.go_mut(self.target, *now);
            }

            if state.height.is_animating(*now) {
                shell.request_redraw();
                shell.invalidate_layout();
            }
        }

        state.painted = state
            .height
            .interpolate_with(|height| height, Instant::now());

        if let Some(child_layout) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child_layout,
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
        layout
            .children()
            .next()
            .map_or(mouse::Interaction::default(), |child_layout| {
                self.content.as_widget().mouse_interaction(
                    &tree.children[0],
                    child_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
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

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: if self.error {
                        self.tokens.red
                    } else {
                        Color::TRANSPARENT
                    },
                    width: if self.error { ERROR_BORDER } else { 0.0 },
                    radius: RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(with_alpha(self.tokens.overlay_2, OVERLAY_ALPHA)),
        );

        if let Some(child_layout) = layout.children().next() {
            renderer.with_layer(bounds, |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child_layout,
                    cursor,
                    viewport,
                );
            });
        }
    }
}

impl<'a, Message> From<ProgressPanel<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(panel: ProgressPanel<'a, Message>) -> Self {
        Self::new(panel)
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
