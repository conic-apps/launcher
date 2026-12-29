// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A wrapping row and single-line text elision helpers.
//!
//! [`wrap`] lays its children out against the live width constraint during
//! `Widget::layout`, so rows reflow synchronously when the window resizes.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Shaping, Text as TextLayout, Wrapping,
};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{
    Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Theme, Vector, alignment, mouse,
};

/// A label's width at `size` points, which stands in for a measurement.
pub fn estimated_text_width(label: &str, size: f32) -> f32 {
    label
        .chars()
        .map(|character| {
            if character.is_ascii() {
                0.62 * size
            } else {
                size
            }
        })
        .sum()
}

/// The items laid out in rows no wider than the live width limit (falling back
/// to `available` when unconstrained), with `spacing` between items and rows.
///
/// An item wider than the row still gets a row to itself rather than being
/// dropped — clipping a chip is the failure this exists to avoid.
pub fn wrap<'a, Message: 'a>(
    items: Vec<(f32, Element<'a, Message>)>,
    available: f32,
    spacing: f32,
) -> Element<'a, Message> {
    Element::new(Wrap {
        children: items.into_iter().map(|(_, item)| item).collect(),
        available,
        spacing,
    })
}

struct Wrap<'a, Message> {
    children: Vec<Element<'a, Message>>,
    available: f32,
    spacing: f32,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Wrap<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        self.children
            .iter()
            .map(|child| Tree::new(child.as_widget()))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max_width = if limits.max().width.is_finite() {
            limits.max().width
        } else if self.available > 0.0 {
            self.available
        } else {
            f32::INFINITY
        };

        let child_limits = layout::Limits::new(Size::ZERO, Size::new(max_width, f32::INFINITY));
        let mut nodes: Vec<layout::Node> = Vec::with_capacity(self.children.len());
        let mut line_start = 0usize;
        let mut line_x = 0.0f32;
        let mut line_y = 0.0f32;
        let mut line_height = 0.0f32;
        let mut max_line_width = 0.0f32;

        let flush_line = |nodes: &mut [layout::Node], start: usize, y: f32, height: f32| {
            for node in &mut nodes[start..] {
                let bounds = node.bounds();
                let dy = ((height - bounds.height) / 2.0).max(0.0);
                node.move_to_mut(Point::new(bounds.x, y + dy));
            }
        };

        for (child, child_tree) in self.children.iter_mut().zip(tree.children.iter_mut()) {
            let mut node = child
                .as_widget_mut()
                .layout(child_tree, renderer, &child_limits);
            let size = node.size();

            if line_x > 0.0 && line_x + self.spacing + size.width > max_width {
                flush_line(&mut nodes, line_start, line_y, line_height);
                max_line_width = max_line_width.max(line_x);
                line_start = nodes.len();
                line_y += line_height + self.spacing;
                line_x = 0.0;
                line_height = 0.0;
            }

            let x = if line_x > 0.0 {
                line_x + self.spacing
            } else {
                0.0
            };
            node.move_to_mut(Point::new(x, line_y));
            line_x = x + size.width;
            line_height = line_height.max(size.height);
            nodes.push(node);
        }

        if line_start < nodes.len() {
            flush_line(&mut nodes, line_start, line_y, line_height);
            max_line_width = max_line_width.max(line_x);
        }

        let total_height = if nodes.is_empty() {
            0.0
        } else {
            line_y + line_height
        };
        let intrinsic = Size::new(max_line_width, total_height);
        let size = limits.resolve(Length::Fill, Length::Shrink, intrinsic);
        layout::Node::with_children(size, nodes)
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
            for ((child, child_tree), child_layout) in self
                .children
                .iter_mut()
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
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
        viewport: &Rectangle,
    ) {
        for ((child, child_tree), child_layout) in self
            .children
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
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

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(tree.children.iter())
            .zip(layout.children())
            .map(|((child, child_tree), child_layout)| {
                child.as_widget().mouse_interaction(
                    child_tree,
                    child_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .max()
            .unwrap_or_default()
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
        for ((child, child_tree), child_layout) in self
            .children
            .iter()
            .zip(tree.children.iter())
            .zip(layout.children())
        {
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

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, iced::Renderer>> {
        iced::advanced::overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// Fits `text` on one line inside `width`, ending the result with `…` when it
/// does not. The ellipsis itself has to fit; a width narrower than one glyph
/// draws nothing rather than overflowing.
pub fn elide_one_line<Renderer>(
    text: &str,
    font: Font,
    size: f32,
    line_height: f32,
    width: f32,
) -> String
where
    Renderer: iced::advanced::text::Renderer<Font = Font>,
{
    elide_with(text, width, |candidate| {
        let paragraph =
            <Renderer::Paragraph as iced::advanced::text::Paragraph>::with_text(TextLayout {
                content: candidate,
                bounds: Size::new(1_000_000.0, 1_000_000.0),
                size: Pixels(size),
                line_height: LineHeight::Relative(line_height),
                font,
                align_x: Alignment::Left,
                align_y: alignment::Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
        paragraph.min_width()
    })
}

/// Fits `text` inside `width` using `measure`, appending `…` when truncated.
pub fn elide_with(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> String {
    if width <= 0.0 {
        return String::new();
    }
    if measure(text) <= width {
        return text.to_owned();
    }

    let ellipsis = "…";
    if measure(ellipsis) > width {
        return String::new();
    }

    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0usize, chars.len());
    while low < high {
        let middle = (low + high).div_ceil(2);
        let mut candidate: String = chars[..middle].iter().collect();
        candidate.push_str(ellipsis);

        if measure(&candidate) <= width {
            low = middle;
        } else {
            high = middle - 1;
        }
    }

    let mut fitted: String = chars[..low].iter().collect();
    fitted.push_str(ellipsis);
    fitted
}

#[cfg(test)]
mod tests {
    use super::{estimated_text_width, wrap};

    #[test]
    fn a_latin_glyph_is_a_little_over_half_its_size() {
        assert!((estimated_text_width("abc", 10.0) - 18.6).abs() < 0.01);
    }

    #[test]
    fn a_cjk_glyph_is_its_size() {
        assert!((estimated_text_width("月", 10.0) - 10.0).abs() < 0.01);
        assert!((estimated_text_width("10月", 10.0) - 22.4).abs() < 0.01);
    }

    #[test]
    fn nothing_available_is_one_row() {
        let element = wrap(Vec::<(f32, iced::Element<'_, ()>)>::new(), 0.0, 6.0);

        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }

    #[test]
    fn elide_with_truncates_with_ellipsis_when_wider_than_available() {
        let measure = |candidate: &str| candidate.chars().count() as f32 * 8.0;

        assert_eq!(super::elide_with("short", 80.0, measure), "short");
        assert_eq!(
            super::elide_with("very long mod title", 64.0, measure),
            "very lo…"
        );
        assert_eq!(super::elide_with("text", 4.0, measure), "");
    }
}
