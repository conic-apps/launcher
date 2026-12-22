// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The 36px search button: a rounded square whose icon turns inverse while pressed.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::{Background, Border, Element, Event, Length, Point, Shadow, Size, Theme, mouse};

use crate::graphics::theme::Tokens;

const SIZE: f32 = 36.0;
const RADIUS: f32 = 8.0;

/// A square icon button with a normal and a pressed face.
pub struct SearchButton<'a, Message> {
    tokens: Tokens,
    normal: Element<'a, Message>,
    inverse: Element<'a, Message>,
    on_press: Option<Message>,
}

impl<'a, Message> SearchButton<'a, Message> {
    /// A button that draws `normal`, or `inverse` while pressed.
    pub fn new(
        tokens: Tokens,
        normal: impl Into<Element<'a, Message>>,
        inverse: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            tokens,
            normal: normal.into(),
            inverse: inverse.into(),
            on_press: None,
        }
    }

    /// The message a click reports.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

struct ButtonState {
    hovered: bool,
    pressed: bool,
}

impl ButtonState {
    fn new() -> Self {
        Self {
            hovered: false,
            pressed: false,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for SearchButton<'_, Message>
where
    Message: Clone,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ButtonState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ButtonState::new())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(SIZE), Length::Fixed(SIZE))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.normal.as_widget()),
            Tree::new(self.inverse.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.normal.as_widget(), self.inverse.as_widget()]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let limits = layout::Limits::new(Size::new(SIZE, SIZE), Size::new(SIZE, SIZE));
        let normal = self
            .normal
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits);
        let inverse = self
            .inverse
            .as_widget_mut()
            .layout(&mut tree.children[1], renderer, &limits);
        let place = |node: layout::Node| {
            let size = node.size();
            node.move_to(Point::new(
                (SIZE - size.width) / 2.0,
                (SIZE - size.height) / 2.0,
            ))
        };
        layout::Node::with_children(Size::new(SIZE, SIZE), vec![place(normal), place(inverse)])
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
            let (first, rest) = tree.children.split_at_mut(1);
            let faces: [(&mut Element<'_, Message>, &mut Tree); 2] = [
                (&mut self.normal, &mut first[0]),
                (&mut self.inverse, &mut rest[0]),
            ];
            for ((child, child_tree), child_layout) in faces.into_iter().zip(layout.children()) {
                child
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
        let hovered = cursor.is_over(layout.bounds());
        let state = tree.state.downcast_mut::<ButtonState>();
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
            _ => {}
        }

        {
            let (first, rest) = tree.children.split_at_mut(1);
            let faces: [(&mut Element<'_, Message>, &mut Tree); 2] = [
                (&mut self.normal, &mut first[0]),
                (&mut self.inverse, &mut rest[0]),
            ];
            for ((child, child_tree), child_layout) in faces.into_iter().zip(layout.children()) {
                child.as_widget_mut().update(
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
        let state = tree.state.downcast_ref::<ButtonState>();
        let background = if state.pressed {
            self.tokens.lavender
        } else if state.hovered {
            self.tokens.surface_1
        } else {
            self.tokens.surface_0
        };
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(background),
        );

        let (child, child_tree, child_layout) = if state.pressed {
            (&self.inverse, &tree.children[1], layout.children().nth(1))
        } else {
            (&self.normal, &tree.children[0], layout.children().next())
        };

        if let Some(child_layout) = child_layout {
            child.as_widget().draw(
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
