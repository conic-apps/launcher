// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! One card row of the licenses list: the project's name and its license.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow, Size,
    Theme, mouse, window,
};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;

const HEIGHT: f32 = 44.0;
const PADDING_HORIZONTAL: f32 = 14.0;
const PADDING_VERTICAL: f32 = 10.0;
const NAME_SIZE: f32 = 14.0;
const LICENSE_SIZE: f32 = 12.0;
const NAME_GAP: f32 = 12.0;
const AUTHOR_GAP: f32 = 8.0;
const DURATION: Duration = Duration::from_millis(100);
const EASING: Easing = Easing::Custom(row_ease);

/// A clickable card row of a list panel.
pub(super) struct LicenseRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    name: Element<'a, Message, Theme, Renderer>,
    license: Element<'a, Message, Theme, Renderer>,
    author: Option<Element<'a, Message, Theme, Renderer>>,
    tokens: Tokens,
    clickable: bool,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> LicenseRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    pub(super) fn new(tokens: Tokens, name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name_view(tokens, name.into()),
            license: license_view(tokens, Cow::Borrowed("")),
            author: None,
            tokens,
            clickable: false,
            on_press: None,
        }
    }

    pub(super) fn license(mut self, license: impl Into<Cow<'a, str>>) -> Self {
        self.license = license_view(self.tokens, license.into());
        self
    }

    pub(super) fn author(mut self, author: impl Into<Cow<'a, str>>) -> Self {
        let author = author.into();

        self.author = (!author.is_empty()).then(|| author_view(self.tokens, author));

        self
    }

    pub(super) fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    pub(super) fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    fn slots(&self) -> [Option<&Element<'a, Message, Theme, Renderer>>; 3] {
        [Some(&self.name), Some(&self.license), self.author.as_ref()]
    }

    fn slots_mut(&mut self) -> [Option<&mut Element<'a, Message, Theme, Renderer>>; 3] {
        [
            Some(&mut self.name),
            Some(&mut self.license),
            self.author.as_mut(),
        ]
    }

    fn hovered(layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        cursor.is_over(layout.bounds())
    }

    fn widgets(&self) -> Vec<&dyn Widget<Message, Theme, Renderer>> {
        self.slots()
            .into_iter()
            .flatten()
            .map(|element| element.as_widget())
            .collect()
    }
}

fn name_view<'a, Message, Renderer>(
    tokens: Tokens,
    name: Cow<'a, str>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(name)
        .size(Pixels(NAME_SIZE))
        .font(tokens.body_font())
        .color(tokens.default_text_color)
        .wrapping(Wrapping::None)
        .into()
}

fn license_view<'a, Message, Renderer>(
    tokens: Tokens,
    license: Cow<'a, str>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(license)
        .size(Pixels(LICENSE_SIZE))
        .font(tokens.body_font())
        .color(tokens.subtext_0)
        .wrapping(Wrapping::None)
        .into()
}

fn author_view<'a, Message, Renderer>(
    tokens: Tokens,
    author: Cow<'a, str>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(author)
        .size(Pixels(LICENSE_SIZE))
        .font(tokens.body_font())
        .color(tokens.overlay_1)
        .wrapping(Wrapping::None)
        .into()
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    progress: (f32, f32),
    pressed: bool,
    last: Option<(bool, bool)>,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0).duration(DURATION).easing(EASING),
            press: Animation::new(0.0).duration(DURATION).easing(EASING),
            progress: (0.0, 0.0),
            pressed: false,
            last: None,
        }
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for LicenseRow<'a, Message, Renderer>
where
    Message: Clone,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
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
        let width = limits.max().width;
        let content_width = (width - 2.0 * PADDING_HORIZONTAL).max(0.0);
        let content_height = (HEIGHT - 2.0 * PADDING_VERTICAL).max(0.0);

        let mut remaining = content_width;
        let mut author_gap = 0.0;
        let author_node = if let Some(author) = self.author.as_mut() {
            let limits = layout::Limits::new(Size::ZERO, Size::new(remaining, content_height));
            let node = author
                .as_widget_mut()
                .layout(&mut tree.children[2], renderer, &limits);
            let width = node.size().width.min(remaining);
            remaining = (remaining - width).max(0.0);
            author_gap = AUTHOR_GAP.min(remaining);
            remaining = (remaining - author_gap).max(0.0);
            Some((node, width))
        } else {
            None
        };

        let license = self.license.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(remaining, content_height)),
        );
        let license_width = license.size().width.min(remaining);
        remaining = (remaining - license_width).max(0.0);
        let name_gap = NAME_GAP.min(remaining);
        remaining = (remaining - name_gap).max(0.0);

        let name = self.name.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(remaining, content_height)),
        );
        let name_width = name.size().width.min(remaining);

        let mut children = Vec::with_capacity(3);
        let name_y = PADDING_VERTICAL + (content_height - name.size().height).max(0.0) / 2.0;
        children.push(name.move_to(Point::new(PADDING_HORIZONTAL, name_y)));

        let license_x = PADDING_HORIZONTAL + name_width + name_gap;
        let license_y = PADDING_VERTICAL + (content_height - license.size().height).max(0.0) / 2.0;
        children.push(license.move_to(Point::new(license_x, license_y)));

        if let Some((author, author_width)) = author_node {
            let author_x = license_x + license_width + author_gap;
            let author_y =
                PADDING_VERTICAL + (content_height - author.size().height).max(0.0) / 2.0;
            children.push(author.move_to(Point::new(
                author_x.min(width - PADDING_HORIZONTAL - author_width),
                author_y,
            )));
        }

        layout::Node::with_children(Size::new(width, HEIGHT), children)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        self.widgets().into_iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.widgets());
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
            let children: Vec<Layout<'_>> = layout.children().collect();

            for (slot, (element, child)) in self
                .slots_mut()
                .into_iter()
                .flatten()
                .zip(children)
                .enumerate()
            {
                element.as_widget_mut().operate(
                    &mut tree.children[slot],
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
        let hovered = Self::hovered(layout, cursor);
        let children: Vec<Layout<'_>> = layout.children().collect();

        for (slot, (element, child)) in self
            .slots_mut()
            .into_iter()
            .flatten()
            .zip(children)
            .enumerate()
        {
            element.as_widget_mut().update(
                &mut tree.children[slot],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        let state = tree.state.downcast_mut::<State>();

        if !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                    state.pressed = true;
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    if state.pressed
                        && hovered
                        && self.clickable
                        && let Some(message) = self.on_press.clone()
                    {
                        shell.publish(message);
                    }

                    state.pressed = false;
                }
                _ => {}
            }
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let target = (hovered as u8 as f32, state.pressed as u8 as f32);

            if state.last != Some((hovered, state.pressed)) {
                state.hover.go_mut(target.0, *now);
                state.press.go_mut(target.1, *now);
                state.last = Some((hovered, state.pressed));
            }

            if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                shell.request_redraw();
            }
        }

        if state.last != Some((hovered, state.pressed)) {
            shell.request_redraw();
        }

        let now = iced::time::Instant::now();

        state.progress = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.clickable && Self::hovered(layout, cursor) {
            mouse::Interaction::None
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;
        let tokens = &self.tokens;

        let fill = mix(
            tokens.setting_item_background_hover,
            tokens.setting_item_background_active,
            press,
        );
        let fill = mix(tokens.card_background, fill, hover);

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    radius: tokens.controllers_border_radius.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fill),
        );

        let widgets: Vec<&Element<'a, Message, Theme, Renderer>> =
            self.slots().into_iter().flatten().collect();
        let layouts: Vec<Layout<'_>> = layout.children().collect();
        let content = Rectangle {
            x: bounds.x + PADDING_HORIZONTAL,
            y: bounds.y + PADDING_VERTICAL,
            width: (bounds.width - 2.0 * PADDING_HORIZONTAL).max(0.0),
            height: (bounds.height - 2.0 * PADDING_VERTICAL).max(0.0),
        };

        renderer.with_layer(content, |renderer| {
            for (slot, (element, child)) in widgets.iter().zip(layouts.iter()).enumerate() {
                element.as_widget().draw(
                    &tree.children[slot],
                    renderer,
                    theme,
                    style,
                    *child,
                    cursor,
                    viewport,
                );
            }
        });
    }
}

impl<'a, Message, Renderer> From<LicenseRow<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(row: LicenseRow<'a, Message, Renderer>) -> Self {
        Self::new(row)
    }
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

fn row_ease(x: f32) -> f32 {
    cubic_bezier(0.0, 0.43, 0.25, 1.0, x)
}
