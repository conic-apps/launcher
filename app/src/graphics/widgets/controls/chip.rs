// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The 20px filter chip shared by the content filters and the news search rows.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Shadow, Size, Theme, mouse, window,
};

use crate::graphics::theme::Tokens;

const CHIP_HEIGHT: f32 = 20.0;
const CHIP_PADDING_X: f32 = 8.0;
const CHIP_RADIUS: f32 = 999.0;

const DURATION: Duration = Duration::from_millis(120);

/// A rounded filter chip whose background eases between its states.
pub struct Chip<'a, Message> {
    tokens: Tokens,
    selected: bool,
    accent: Color,
    child: Element<'a, Message>,
    on_press: Option<Message>,
}

impl<'a, Message> Chip<'a, Message> {
    /// A chip holding `child`, filled with `accent` when selected.
    pub fn new(
        tokens: Tokens,
        selected: bool,
        accent: Color,
        child: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            tokens,
            selected,
            accent,
            child: child.into(),
            on_press: None,
        }
    }

    /// The message a click reports.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    fn target(&self, hovered: bool, pressed: bool) -> Color {
        if self.selected {
            self.accent
        } else if pressed {
            self.tokens.surface_2
        } else if hovered {
            self.tokens.surface_1
        } else {
            Color::TRANSPARENT
        }
    }
}

struct ChipState {
    hovered: bool,
    pressed: bool,
    from: Color,
    to: Color,
    current: Color,
    progress: Animation<f32>,
    animating: bool,
    last_target: Color,
}

impl ChipState {
    fn new(initial: Color) -> Self {
        Self {
            hovered: false,
            pressed: false,
            from: initial,
            to: initial,
            current: initial,
            progress: Animation::new(1.0)
                .duration(DURATION)
                .easing(Easing::EaseOut),
            animating: false,
            last_target: initial,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Chip<'_, Message>
where
    Message: Clone,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ChipState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ChipState::new(self.target(false, false)))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(CHIP_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.child.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.child.as_widget()]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max_width = (limits.max().width - 2.0 * CHIP_PADDING_X).max(0.0);
        let child_node = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(max_width, CHIP_HEIGHT)),
        );
        let child_size = child_node.size();
        let width = child_size.width + 2.0 * CHIP_PADDING_X;
        let size = Size::new(width, CHIP_HEIGHT);
        let child_node = child_node.move_to(Point::new(
            CHIP_PADDING_X,
            (CHIP_HEIGHT - child_size.height) / 2.0,
        ));

        layout::Node::with_children(size, vec![child_node])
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
            if let (Some(child_layout), Some(child_tree)) =
                (layout.children().next(), tree.children.get_mut(0))
            {
                self.child
                    .as_widget_mut()
                    .operate(child_tree, child_layout, renderer, operation);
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
        viewport: &iced::Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<ChipState>();
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.pressed => {
                state.pressed = false;
                if hovered && let Some(message) = self.on_press.clone() {
                    shell.publish(message);
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = self.target(state.hovered, state.pressed);
                if state.last_target != target {
                    let instant = !self.selected && state.hovered && !state.pressed;
                    state.last_target = target;
                    state.from = state.current;
                    state.to = target;
                    if instant {
                        state.current = target;
                        state.animating = false;
                    } else {
                        state.progress = Animation::new(0.0)
                            .duration(DURATION)
                            .easing(Easing::EaseOut);
                        state.progress.go_mut(1.0, *now);
                        state.animating = true;
                    }
                    shell.request_redraw();
                }

                if state.animating {
                    let progress = state
                        .progress
                        .interpolate_with(|value| value, *now)
                        .clamp(0.0, 1.0);
                    state.current = mix_color(state.from, state.to, progress);
                    if state.progress.is_animating(*now) {
                        shell.request_redraw();
                    } else {
                        state.current = state.to;
                        state.animating = false;
                        shell.request_redraw();
                    }
                }
            }
            _ => {}
        }

        if let (Some(child_layout), Some(child_tree)) =
            (layout.children().next(), tree.children.get_mut(0))
        {
            self.child.as_widget_mut().update(
                child_tree,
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
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &iced::Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        let state = tree.state.downcast_ref::<ChipState>();
        if state.current.a > 0.001 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border {
                        radius: CHIP_RADIUS.into(),
                        ..Border::default()
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(state.current),
            );
        }

        if let (Some(child_layout), Some(child_tree)) =
            (layout.children().next(), tree.children.first())
        {
            self.child.as_widget().draw(
                child_tree,
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
        }
    }
}

fn mix_color(from: Color, to: Color, value: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * value,
        g: from.g + (to.g - from.g) * value,
        b: from.b + (to.b - from.b) * value,
        a: from.a + (to.a - from.a) * value,
    }
}
