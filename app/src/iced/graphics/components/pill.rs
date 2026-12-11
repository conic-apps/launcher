// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `display/pill-face.slint`: one face of a cross-faded pill button.
//!
//! The face lays out its own row instead of leaning on `row!` because
//! `side-padding` insets the row on each side and the pill sizes itself from
//! what is left of it: a longer translation widens the pill rather than having
//! its label elided. In iced that width is the row's measured width, so a
//! parent that shrink-wraps the face gets `pill-width` without the `.slint`
//! component having to publish it.
//!
//! The glyph arrives as an [`Element`]: `display/app-icon.slint` has no port
//! yet, and the icon's artwork belongs to it. Everything the face decides about
//! the glyph — its box, and the colour it inherits — stays here.

use std::borrow::Cow;

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::widget::text::Wrapping;
use iced::{Element, Length, Pixels, Point, Rectangle, Size, Theme, mouse};

use crate::iced_frontend::graphics::theme::Tokens;

/// `icon-size`'s default: the glyph's box.
const ICON_SIZE: f32 = 20.0;

/// `side-padding`'s default, on each side of the icon and label.
const SIDE_PADDING: f32 = 24.0;

/// The row's `spacing`.
const SPACING: f32 = 4.0;

/// The label's `font-size`.
const LABEL_SIZE: f32 = 15.0;

/// One face of a cross-faded pill button: a glyph and its label as one centred
/// row.
pub struct PillFace<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    tokens: Tokens,
    icon: Element<'a, Message, Theme, Renderer>,
    label: Element<'a, Message, Theme, Renderer>,
    icon_size: f32,
    side_padding: f32,
}

impl<'a, Message, Renderer> PillFace<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    pub fn new(
        tokens: Tokens,
        icon: impl Into<Element<'a, Message, Theme, Renderer>>,
        text: impl Into<Cow<'a, str>>,
    ) -> Self {
        let text = text.into();

        Self {
            tokens,
            icon: icon.into(),
            label: iced::widget::text(text)
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .color(tokens.text_inverse)
                // `overflow: elide` has no iced counterpart. The row carries no
                // wrap, so the label keeps to one line and a caller that pins
                // the pill narrower than its label clips it, as the pill button
                // around this face already does.
                .wrapping(Wrapping::None)
                .into(),
            icon_size: ICON_SIZE,
            side_padding: SIDE_PADDING,
        }
    }

    /// `icon-size`.
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }

    /// `side-padding`: how far the row is inset on each side.
    pub fn side_padding(mut self, padding: f32) -> Self {
        self.side_padding = padding;
        self
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for PillFace<'_, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let content = (size.width - self.side_padding - self.side_padding).max(0.0);

        let icon_limits =
            layout::Limits::new(Size::ZERO, Size::new(self.icon_size, self.icon_size));
        let icon = self
            .icon
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &icon_limits);
        let icon_size = icon.size();

        let label_limits = layout::Limits::new(
            Size::ZERO,
            Size::new((content - icon_size.width - SPACING).max(0.0), size.height),
        );
        let label =
            self.label
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &label_limits);
        let label_size = label.size();

        // `alignment: center` on the row, `cross-axis-alignment: center` for
        // the glyph and the label.
        let row = icon_size.width + SPACING + label_size.width;
        let x = self.side_padding + (content - row) / 2.0;
        let middle = size.height / 2.0;

        layout::Node::with_children(
            size,
            vec![
                icon.move_to(Point::new(x, middle - icon_size.height / 2.0)),
                label.move_to(Point::new(
                    x + icon_size.width + SPACING,
                    middle - label_size.height / 2.0,
                )),
            ],
        )
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.icon.as_widget()),
            Tree::new(self.label.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.icon.as_widget(), self.label.as_widget()]);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // `icon-color: Theme.text-inverse`, handed to the glyph as the colour it
        // inherits rather than the one it was built with.
        let style = renderer::Style {
            text_color: self.tokens.text_inverse,
        };

        let mut children = layout.children();

        if let Some(icon) = children.next() {
            self.icon.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &style,
                icon,
                cursor,
                viewport,
            );
        }

        if let Some(label) = children.next() {
            self.label.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                &style,
                label,
                cursor,
                viewport,
            );
        }
    }
}

impl<'a, Message, Renderer> From<PillFace<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(pill: PillFace<'a, Message, Renderer>) -> Self {
        Self::new(pill)
    }
}
