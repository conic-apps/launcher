// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A text link: blue by default, underlined only while the pointer is on it.

use std::borrow::Cow;

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{
    Background, Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Theme, mouse,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;

/// The underline's thickness.
const UNDERLINE_HEIGHT: f32 = 1.0;

/// A blue link label with an optional trailing glyph.
pub struct Link<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    tokens: Tokens,
    text: Cow<'a, str>,
    size: f32,
    font: Font,
    color: Color,
    icon: Option<Cow<'a, str>>,
    icon_size: f32,
    spacing: f32,
    label: Element<'a, Message, Theme, Renderer>,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> Link<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    pub fn new(tokens: Tokens, text: impl Into<Cow<'a, str>>) -> Self {
        let text = text.into();
        let size = 13.0;
        let font = tokens.body_font();
        let color = tokens.blue;

        Self {
            tokens,
            text: text.clone(),
            size,
            font,
            color,
            icon: None,
            icon_size: 12.0,
            spacing: 4.0,
            label: label_view(text, size, font, color),
            on_press: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self.refresh_label();
        self
    }

    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self.refresh_label();
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self.refresh_label();
        self
    }

    pub fn icon(mut self, icon: impl Into<Cow<'a, str>>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    fn refresh_label(&mut self) {
        self.label = label_view(self.text.clone(), self.size, self.font, self.color);
    }

    fn interactive(&self) -> bool {
        self.on_press.is_some()
    }
}

fn label_view<'a, Message, Renderer>(
    text: Cow<'a, str>,
    size: f32,
    font: Font,
    color: Color,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(text)
        .size(Pixels(size))
        .font(font)
        .color(color)
        .into()
}

#[derive(Debug, Default)]
struct State {
    hovered: bool,
    pressed: bool,
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for Link<'a, Message, Renderer>
where
    Message: Clone,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + 'a,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max = limits.max();
        let icon_width = if self.icon.is_some() {
            self.icon_size
        } else {
            0.0
        };
        let gap = if self.icon.is_some() {
            self.spacing
        } else {
            0.0
        };
        let label_limits = layout::Limits::new(
            Size::ZERO,
            Size::new((max.width - icon_width - gap).max(0.0), max.height),
        );
        let label =
            self.label
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &label_limits);
        let label_size = label.size();
        let height = label_size.height.max(icon_width);
        let width = label_size.width + gap + icon_width;

        layout::Node::with_children(
            Size::new(width, height),
            vec![label.move_to(Point::new(0.0, (height - label_size.height) / 2.0))],
        )
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.label.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.label.as_widget()]);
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
                self.label.as_widget_mut().operate(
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
        let hovered = self.interactive() && cursor.is_over(layout.bounds());
        let state = tree.state.downcast_mut::<State>();

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        if let Some(child) = layout.children().next() {
            self.label.as_widget_mut().update(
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

        if self.interactive() && !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                    state.pressed = true;
                    shell.capture_event();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    if state.pressed
                        && hovered
                        && let Some(message) = self.on_press.clone()
                    {
                        shell.publish(message);
                    }

                    state.pressed = false;
                }
                _ => {}
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.interactive() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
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
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();

        if let Some(child) = layout.children().next() {
            self.label.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );

            if state.hovered && self.interactive() {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: child.bounds().x,
                            y: child.bounds().y + self.size * 1.07,
                            width: child.bounds().width,
                            height: UNDERLINE_HEIGHT,
                        },
                        ..renderer::Quad::default()
                    },
                    Background::Color(self.color),
                );
            }
        }

        if let Some(icon) = &self.icon {
            let icon_x = bounds.x + bounds.width - self.icon_size;
            let icon_y = bounds.y + (bounds.height - self.icon_size) / 2.0;
            icons::draw_glyph(
                renderer,
                Rectangle::new(
                    Point::new(icon_x, icon_y),
                    Size::new(self.icon_size, self.icon_size),
                ),
                icon,
                self.icon_size,
                self.color,
                false,
            );
        }
    }
}

impl<'a, Message, Renderer> From<Link<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + 'a,
{
    fn from(link: Link<'a, Message, Renderer>) -> Self {
        Self::new(link)
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::Link;
    use crate::graphics::Tokens;

    #[test]
    fn a_link_builds_with_an_icon() {
        let link: Element<'_, (), Theme> = Link::new(Tokens::default(), "View on wiki")
            .icon("open-outline")
            .on_press(())
            .into();

        let _ = link;
    }
}
