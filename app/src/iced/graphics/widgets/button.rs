// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! iced's `button`, with the design system's cursor.
//!
//! The `.slint` tree never asked for a hand over a button — `TouchArea` defaults
//! to the arrow — but iced's `button` reports [`mouse::Interaction::Pointer`] on
//! hover and has no switch for it. Every builder method iced's button has is
//! forwarded here, and [`Widget::mouse_interaction`] turns that one interaction
//! back into the arrow, so an import swap is the whole change at a call site.
//! The module also re-exports [`Status`] and [`Style`] so `button::Style` paths
//! keep resolving.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{Element, Event, Length, Padding, Rectangle, Size, Vector, mouse};

pub use iced::widget::button::{Status, Style};

/// The iced button this wraps, with the design system's cursor.
pub struct Button<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer,
    Theme: iced::widget::button::Catalog,
{
    inner: iced::widget::Button<'a, Message, Theme, Renderer>,
}

/// A button with the arrow cursor: the `iced::widget::button` of this tree.
pub fn button<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Button<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer + 'a,
    Theme: iced::widget::button::Catalog + 'a,
    Message: 'a,
{
    Button::new(content)
}

impl<'a, Message, Theme, Renderer> Button<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer,
    Theme: iced::widget::button::Catalog,
    Message: 'a,
    Theme: 'a,
    Renderer: 'a,
{
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            inner: iced::widget::button(content),
        }
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.inner = self.inner.height(height);
        self
    }

    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.inner = self.inner.padding(padding);
        self
    }

    pub fn on_press(mut self, on_press: Message) -> Self {
        self.inner = self.inner.on_press(on_press);
        self
    }

    pub fn on_press_with(mut self, on_press: impl Fn() -> Message + 'a) -> Self {
        self.inner = self.inner.on_press_with(on_press);
        self
    }

    pub fn on_press_maybe(mut self, on_press: Option<Message>) -> Self {
        self.inner = self.inner.on_press_maybe(on_press);
        self
    }

    pub fn clip(mut self, clip: bool) -> Self {
        self.inner = self.inner.clip(clip);
        self
    }

    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        Theme::Class<'a>: From<iced::widget::button::StyleFn<'a, Theme>>,
    {
        self.inner = self.inner.style(style);
        self
    }

    pub fn class(mut self, class: impl Into<Theme::Class<'a>>) -> Self {
        self.inner = self.inner.class(class);
        self
    }
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Button<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::text::Renderer + 'a,
    Theme: iced::widget::button::Catalog + 'a,
{
    // The inner button keeps the pressed flag in the tree, so the wrapper has to
    // carry the inner's tag and state: delegating `update`/`draw` to a tree of its
    // own would hand the inner a stateless node.
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        self.inner.tag()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        self.inner.state()
    }

    fn size(&self) -> Size<Length> {
        self.inner.size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.size_hint()
    }

    fn children(&self) -> Vec<Tree> {
        self.inner.children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.inner.diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner.layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.inner.operate(tree, layout, renderer, operation);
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
        self.inner.update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.inner
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match self
            .inner
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
        {
            mouse::Interaction::Pointer => mouse::Interaction::None,
            other => other,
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
        self.inner
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a, Message, Theme, Renderer> From<Button<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer + 'a,
    Theme: iced::widget::button::Catalog + 'a,
    Message: Clone + 'a,
{
    fn from(button: Button<'a, Message, Theme, Renderer>) -> Self {
        Element::new(button)
    }
}
