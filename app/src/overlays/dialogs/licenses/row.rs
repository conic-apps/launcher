// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! One row of the licenses list: a title and an optional description.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow, Size,
    Theme, mouse, window,
};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;

const HEIGHT: f32 = 54.0;
const ROW_HEIGHT: f32 = 53.0;
const PADDING_HORIZONTAL: f32 = 12.0;
const PADDING_VERTICAL: f32 = 10.0;
const TITLE_SIZE: f32 = 14.0;
const DESCRIPTION_SIZE: f32 = 12.0;
const TEXT_SPACING: f32 = 3.0;
const DURATION: Duration = Duration::from_millis(100);
const EASING: Easing = Easing::Custom(row_ease);

/// A row of a list panel.
pub(super) struct LicenseRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    title: Element<'a, Message, Theme, Renderer>,
    description: Option<Element<'a, Message, Theme, Renderer>>,
    tokens: Tokens,
    clickable: bool,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> LicenseRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    pub(super) fn new(tokens: Tokens, title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title_view(tokens, title.into()),
            description: None,
            tokens,
            clickable: false,
            on_press: None,
        }
    }

    pub(super) fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        let description = description.into();

        self.description =
            (!description.is_empty()).then(|| description_view(self.tokens, description));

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

    fn slots(&self) -> [Option<&Element<'a, Message, Theme, Renderer>>; 2] {
        [Some(&self.title), self.description.as_ref()]
    }

    fn slots_mut(&mut self) -> [Option<&mut Element<'a, Message, Theme, Renderer>>; 2] {
        [Some(&mut self.title), self.description.as_mut()]
    }

    fn row(bounds: Rectangle) -> Rectangle {
        Rectangle {
            height: ROW_HEIGHT.min(bounds.height),
            ..bounds
        }
    }

    fn hovered(layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        cursor.is_over(Self::row(layout.bounds()))
    }

    fn widgets(&self) -> Vec<&dyn Widget<Message, Theme, Renderer>> {
        self.slots()
            .into_iter()
            .flatten()
            .map(|element| element.as_widget())
            .collect()
    }
}

fn title_view<'a, Message, Renderer>(
    tokens: Tokens,
    title: Cow<'a, str>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(title)
        .size(Pixels(TITLE_SIZE))
        .font(tokens.body_font())
        .color(with_alpha(tokens.default_text_color, 0.9))
        .width(Length::Fill)
        .into()
}

fn description_view<'a, Message, Renderer>(
    tokens: Tokens,
    description: Cow<'a, str>,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(description)
        .size(Pixels(DESCRIPTION_SIZE))
        .font(tokens.body_font())
        .color(with_alpha(tokens.text, 0.6))
        .width(Length::Fill)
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
        let content_height = ROW_HEIGHT - 2.0 * PADDING_VERTICAL;
        let column_limits = layout::Limits::new(
            Size::new(content_width, 0.0),
            Size::new(content_width, f32::INFINITY),
        );

        let title =
            self.title
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &column_limits);
        let description = self.description.as_mut().map(|description| {
            description
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &column_limits)
        });

        let title_height = title.bounds().height;
        let text_height = title_height
            + description.as_ref().map_or(0.0, |description| {
                TEXT_SPACING + description.bounds().height
            });
        let text_top = PADDING_VERTICAL + (content_height - text_height).max(0.0) / 2.0;

        let mut children = Vec::with_capacity(2);
        children.push(title.move_to(Point::new(PADDING_HORIZONTAL, text_top)));

        if let Some(description) = description {
            children.push(description.move_to(Point::new(
                PADDING_HORIZONTAL,
                text_top + title_height + TEXT_SPACING,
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

        let fill = mix(tokens.surface_1, tokens.surface_2, press);
        let fill = mix(tokens.surface_0, fill, hover);

        renderer.fill_quad(
            renderer::Quad {
                bounds: Self::row(bounds),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fill),
        );

        let widgets: Vec<&Element<'a, Message, Theme, Renderer>> =
            self.slots().into_iter().flatten().collect();
        let layouts: Vec<Layout<'_>> = layout.children().collect();
        let column = Rectangle {
            x: bounds.x + PADDING_HORIZONTAL,
            y: bounds.y + PADDING_VERTICAL,
            width: (bounds.width - 2.0 * PADDING_HORIZONTAL).max(0.0),
            height: ROW_HEIGHT - 2.0 * PADDING_VERTICAL,
        };

        renderer.with_layer(column, |renderer| {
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

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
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
