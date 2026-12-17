// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Places a child at a given offset with an explicit layout size, clipping it
//! to the parent when asked.
//!
//! Slint positions absolute elements against a parent box: the instance list is
//! 680px wide and hangs 320px past the window, and its toolbar is placed at
//! `root.width - 320 - toolbar.width`. iced's containers shrink child limits by
//! their padding, which clamps such an overhanging child to the visible box, so
//! this wrapper gives the child the full box and moves it afterwards.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, mouse};

/// Which edge the horizontal offset is measured from.
#[derive(Clone, Copy)]
enum Horizontal {
    Left(f32),
    /// `parent.width - child.width + overhang`, the `.slint`'s right-anchored
    /// form, evaluated against the parent's laid-out width rather than a stored
    /// window size.
    Right {
        overhang: f32,
    },
}

/// Draws `content` at an offset inside the parent's box.
pub struct Position<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    x: Horizontal,
    y: f32,
    width: Option<f32>,
    height: Option<f32>,
    clip: bool,
}

impl<'a, Message, Theme, Renderer> Position<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>, x: f32, y: f32) -> Self {
        Self {
            content: content.into(),
            x: Horizontal::Left(x),
            y,
            width: None,
            height: None,
            clip: false,
        }
    }

    /// Anchors the child's right edge `overhang` past the parent's right edge,
    /// so it follows the parent's actual width on every layout pass.
    pub fn right_anchored(mut self, overhang: f32) -> Self {
        self.x = Horizontal::Right { overhang };
        self
    }

    /// Gives the child this explicit layout width, instead of the parent's.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Gives the child this explicit layout height, instead of the parent's.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Clips the child to the parent's bounds, which is what makes a list wider
    /// than the window disappear past the window edge.
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }
}

impl Horizontal {
    fn x(self, parent_width: f32, child_width: f32) -> f32 {
        match self {
            Self::Left(x) => x,
            Self::Right { overhang } => parent_width - child_width + overhang,
        }
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Position<'_, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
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

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let child_size = Size::new(
            self.width.unwrap_or(size.width),
            self.height.unwrap_or(size.height),
        );
        let child = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(child_size, child_size),
        );

        let x = self.x.x(size.width, child_size.width);

        layout::Node::with_children(size, vec![child.move_to(iced::Point::new(x, self.y))])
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
            if let Some(child) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    child,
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
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(child) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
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
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match layout.children().next() {
            Some(child) => self.content.as_widget().mouse_interaction(
                &tree.children[0],
                child,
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
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(child) = layout.children().next() else {
            return;
        };

        let draw = |renderer: &mut Renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        };

        if self.clip {
            renderer.with_layer(layout.bounds(), draw);
        } else {
            draw(renderer);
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
        let child = layout.children().next()?;

        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            child,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Position<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(position: Position<'a, Message, Theme, Renderer>) -> Self {
        Self::new(position)
    }
}

#[cfg(test)]
mod tests {
    use super::Horizontal;

    #[test]
    fn a_right_anchored_child_follows_the_parent_width() {
        let anchor = Horizontal::Right { overhang: 320.0 };

        assert_eq!(anchor.x(840.0, 680.0), 480.0);
        assert_eq!(anchor.x(1280.0, 680.0), 920.0);
        assert_eq!(Horizontal::Left(12.0).x(1280.0, 680.0), 12.0);
    }
}
