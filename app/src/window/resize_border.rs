// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Frameless window chrome for Linux: an 8-direction resize border, rounded
//! corner clipping and a 1px hairline border, disabled while maximized.
//!
//! macOS keeps its native frame and Windows handles resize hit-testing and
//! corner rounding in `app/src/native/windows/caption.rs`; Linux has neither,
//! so the app draws and hit-tests its own frame matching `ui/app.slint`.

#![cfg_attr(any(target_os = "macos", target_os = "windows"), allow(dead_code))]

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::border::Radius;
use iced::window::Direction;
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Renderer, Shadow, Size,
    Theme, mouse,
};

/// Matches `resize-border-width: 6px` in `ui/app.slint`.
pub const BORDER_WIDTH: f32 = 6.0;

/// Matches `border-radius: 16px` on the root container in `ui/app.slint`.
pub const CORNER_RADIUS: f32 = 16.0;

/// Matches `border-width: 1px; border-color: #ffffff.with-alpha(0.16)` in `ui/app.slint`.
const HAIRLINE_WIDTH: f32 = 1.0;
const HAIRLINE_COLOR: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.16);

/// Wraps the root window view on Linux to provide resize handles, rounded
/// clipping and a hairline outline while unmaximized.
pub struct ResizeBorder<'a, Message> {
    content: Element<'a, Message>,
    border_width: f32,
    corner_radius: f32,
    enabled: bool,
    on_resize: fn(Direction) -> Message,
}

impl<'a, Message> ResizeBorder<'a, Message> {
    pub fn new(
        content: impl Into<Element<'a, Message>>,
        on_resize: fn(Direction) -> Message,
    ) -> Self {
        Self {
            content: content.into(),
            border_width: BORDER_WIDTH,
            corner_radius: CORNER_RADIUS,
            enabled: true,
            on_resize,
        }
    }

    /// Disables the resize handles, rounded clip and hairline (e.g. while maximized).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl<Message> Widget<Message, Theme, Renderer> for ResizeBorder<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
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
            .operate(tree, layout, renderer, operation);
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
        if self.enabled
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            )
            && let Some(position) = cursor.position_over(layout.bounds())
            && let Some(direction) = direction_at(layout.bounds(), position, self.border_width)
        {
            shell.publish((self.on_resize)(direction));
            shell.capture_event();
            return;
        }

        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        if self.enabled
            && let Some(position) = cursor.position_over(layout.bounds())
            && let Some(direction) = direction_at(layout.bounds(), position, self.border_width)
        {
            return resize_interaction(direction);
        }

        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        if !self.enabled || self.corner_radius <= 0.0 {
            self.content
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
            return;
        }

        let bounds = layout.bounds();
        let radius = Radius::from(self.corner_radius);
        let group = renderer::Group::opacity(1.0).radius(radius);

        renderer.with_group(bounds, group, |renderer| {
            self.content
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);

            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border {
                        color: HAIRLINE_COLOR,
                        width: HAIRLINE_WIDTH,
                        radius,
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(Color::TRANSPARENT),
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a, Message> From<ResizeBorder<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(border: ResizeBorder<'a, Message>) -> Self {
        Element::new(border)
    }
}

/// Which edge or corner `position` falls in, if it lies within `border` logical
/// pixels of `bounds`.
fn direction_at(bounds: Rectangle, position: Point, border: f32) -> Option<Direction> {
    if border <= 0.0 {
        return None;
    }

    let left = position.x - bounds.x < border;
    let right = bounds.x + bounds.width - position.x < border;
    let top = position.y - bounds.y < border;
    let bottom = bounds.y + bounds.height - position.y < border;

    match (top, bottom, left, right) {
        (true, _, true, _) => Some(Direction::NorthWest),
        (true, _, _, true) => Some(Direction::NorthEast),
        (_, true, true, _) => Some(Direction::SouthWest),
        (_, true, _, true) => Some(Direction::SouthEast),
        (true, _, _, _) => Some(Direction::North),
        (_, true, _, _) => Some(Direction::South),
        (_, _, true, _) => Some(Direction::West),
        (_, _, _, true) => Some(Direction::East),
        _ => None,
    }
}

fn resize_interaction(direction: Direction) -> mouse::Interaction {
    match direction {
        Direction::North | Direction::South => mouse::Interaction::ResizingVertically,
        Direction::East | Direction::West => mouse::Interaction::ResizingHorizontally,
        Direction::NorthWest | Direction::SouthEast => mouse::Interaction::ResizingDiagonallyDown,
        Direction::NorthEast | Direction::SouthWest => mouse::Interaction::ResizingDiagonallyUp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Rectangle = Rectangle {
        x: 0.0,
        y: 0.0,
        width: 840.0,
        height: 532.0,
    };

    #[test]
    fn corners_and_edges_map_to_expected_directions() {
        assert!(matches!(
            direction_at(BOUNDS, Point::new(2.0, 2.0), BORDER_WIDTH),
            Some(Direction::NorthWest)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(838.0, 2.0), BORDER_WIDTH),
            Some(Direction::NorthEast)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(2.0, 530.0), BORDER_WIDTH),
            Some(Direction::SouthWest)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(838.0, 530.0), BORDER_WIDTH),
            Some(Direction::SouthEast)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(400.0, 2.0), BORDER_WIDTH),
            Some(Direction::North)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(400.0, 530.0), BORDER_WIDTH),
            Some(Direction::South)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(2.0, 250.0), BORDER_WIDTH),
            Some(Direction::West)
        ));
        assert!(matches!(
            direction_at(BOUNDS, Point::new(838.0, 250.0), BORDER_WIDTH),
            Some(Direction::East)
        ));
    }

    #[test]
    fn interior_and_linux_window_controls_are_not_resize_edges() {
        assert!(direction_at(BOUNDS, Point::new(400.0, 250.0), BORDER_WIDTH).is_none());
        // Rightmost Linux window button sits 12px from the right edge and 13px
        // from the top edge, well inside the 6px resize border.
        assert!(direction_at(BOUNDS, Point::new(840.0 - 12.0 - 1.0, 13.0), BORDER_WIDTH).is_none());
    }
}
