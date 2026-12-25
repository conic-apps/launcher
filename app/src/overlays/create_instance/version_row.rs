// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! One card of the version choosers: an icon and identity on the left, and the
//! Minecraft release date and wiki link on the right.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::image;
use iced::widget::svg;
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Point, Rectangle, Shadow, Size,
    Theme, mouse, window,
};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;

/// The painted card's height.
const CARD_HEIGHT: f32 = 54.0;
/// The gap between two cards.
const CARD_SPACING: f32 = 8.0;
/// The height one row takes in the virtualized list.
pub(super) const ROW_HEIGHT: f32 = CARD_HEIGHT + CARD_SPACING;
const CARD_RADIUS: f32 = 8.0;
const PADDING_HORIZONTAL: f32 = 12.0;
const PADDING_VERTICAL: f32 = 10.0;
const ICON_BOX: f32 = 36.0;
const ICON_SIZE: f32 = 28.0;
const ICON_INSET: f32 = 4.0;
const ICON_RADIUS: f32 = 8.0;
const RIGHT_GAP: f32 = 12.0;
const RIGHT_LINE_SPACING: f32 = 3.0;
const DURATION: Duration = Duration::from_millis(100);
const EASING: Easing = Easing::Custom(row_ease);

#[derive(Debug, Clone, PartialEq)]
pub enum Icon {
    Raster(image::Handle),
    Vector(svg::Handle),
}

impl From<image::Handle> for Icon {
    fn from(handle: image::Handle) -> Self {
        Self::Raster(handle)
    }
}

impl From<svg::Handle> for Icon {
    fn from(handle: svg::Handle) -> Self {
        Self::Vector(handle)
    }
}

impl Icon {
    fn view<'a, Message, Renderer>(&self, opacity: f32) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::svg::Renderer
            + 'a,
    {
        match self {
            Self::Raster(handle) => iced::widget::image(handle.clone())
                .width(ICON_SIZE)
                .height(ICON_SIZE)
                .content_fit(ContentFit::Fill)
                .border_radius(ICON_RADIUS)
                .opacity(opacity)
                .into(),
            Self::Vector(handle) => iced::widget::svg(handle.clone())
                .width(ICON_SIZE)
                .height(ICON_SIZE)
                .content_fit(ContentFit::Fill)
                .opacity(opacity)
                .into(),
        }
    }
}

/// A chooser row: the left content is always present, the right side is the
/// Minecraft chooser's.
pub struct VersionRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    tokens: Tokens,
    icon: Option<Icon>,
    icon_view: Option<Element<'a, Message, Theme, Renderer>>,
    icon_opacity: f32,
    content: Element<'a, Message, Theme, Renderer>,
    date: Option<Element<'a, Message, Theme, Renderer>>,
    wiki: Option<Element<'a, Message, Theme, Renderer>>,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> VersionRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    pub fn new(tokens: Tokens, content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            tokens,
            icon: None,
            icon_view: None,
            icon_opacity: 1.0,
            content: content.into(),
            date: None,
            wiki: None,
            on_press: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self
    where
        Message: 'a,
        Renderer: iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::svg::Renderer
            + 'a,
    {
        self.icon = Some(icon.into());
        self.refresh_icon();
        self
    }

    pub fn icon_opacity(mut self, icon_opacity: f32) -> Self
    where
        Message: 'a,
        Renderer: iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::svg::Renderer
            + 'a,
    {
        self.icon_opacity = icon_opacity;
        self.refresh_icon();
        self
    }

    pub fn date(mut self, date: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.date = Some(date.into());
        self
    }

    pub fn wiki(mut self, wiki: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.wiki = Some(wiki.into());
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    fn refresh_icon(&mut self)
    where
        Message: 'a,
        Renderer: iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::svg::Renderer
            + 'a,
    {
        self.icon_view = self.icon.as_ref().map(|icon| icon.view(self.icon_opacity));
    }

    fn slots(&self) -> [Option<&Element<'a, Message, Theme, Renderer>>; 4] {
        [
            self.icon_view.as_ref(),
            Some(&self.content),
            self.date.as_ref(),
            self.wiki.as_ref(),
        ]
    }

    fn slots_mut(&mut self) -> [Option<&mut Element<'a, Message, Theme, Renderer>>; 4] {
        [
            self.icon_view.as_mut(),
            Some(&mut self.content),
            self.date.as_mut(),
            self.wiki.as_mut(),
        ]
    }

    fn card(bounds: Rectangle) -> Rectangle {
        Rectangle {
            height: CARD_HEIGHT.min(bounds.height),
            ..bounds
        }
    }

    fn wiki_bounds(&self, layout: Layout<'_>) -> Option<Rectangle> {
        self.wiki.as_ref()?;

        layout.children().last().map(|child| child.bounds())
    }

    fn hovered(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        cursor.is_over(Self::card(layout.bounds()))
            && self
                .wiki_bounds(layout)
                .is_none_or(|bounds| !cursor.is_over(bounds))
    }

    fn widgets(&self) -> Vec<&dyn Widget<Message, Theme, Renderer>> {
        self.slots()
            .into_iter()
            .flatten()
            .map(|element| element.as_widget())
            .collect()
    }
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

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for VersionRow<'a, Message, Renderer>
where
    Message: Clone,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(ROW_HEIGHT))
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
        let content_height = CARD_HEIGHT - 2.0 * PADDING_VERTICAL;

        let has_icon = self.icon_view.is_some();
        let content_slot = usize::from(has_icon);
        let date_slot = self.date.as_ref().map(|_| content_slot + 1);
        let wiki_slot = self
            .wiki
            .as_ref()
            .map(|_| content_slot + 1 + usize::from(self.date.is_some()));

        let icon = self.icon_view.as_mut().map(|icon| {
            icon.as_widget_mut().layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(ICON_SIZE, ICON_SIZE)),
            )
        });

        let icon_width = if has_icon { ICON_BOX } else { 0.0 };
        let right_available = (content_width - icon_width).max(0.0);
        let right_limits =
            layout::Limits::new(Size::ZERO, Size::new(right_available, content_height));

        let date = match (self.date.as_mut(), date_slot) {
            (Some(date), Some(slot)) => Some(date.as_widget_mut().layout(
                &mut tree.children[slot],
                renderer,
                &right_limits,
            )),
            _ => None,
        };
        let wiki = match (self.wiki.as_mut(), wiki_slot) {
            (Some(wiki), Some(slot)) => Some(wiki.as_widget_mut().layout(
                &mut tree.children[slot],
                renderer,
                &right_limits,
            )),
            _ => None,
        };

        let right_width = [date.as_ref(), wiki.as_ref()]
            .into_iter()
            .flatten()
            .map(|child| child.bounds().width)
            .fold(0.0_f32, f32::max);
        let right_gap = if right_width > 0.0 { RIGHT_GAP } else { 0.0 };
        let left_width = (content_width - icon_width - right_width - right_gap).max(0.0);
        let left_limits = layout::Limits::new(
            Size::new(left_width, 0.0),
            Size::new(left_width, f32::INFINITY),
        );

        let content = self.content.as_widget_mut().layout(
            &mut tree.children[content_slot],
            renderer,
            &left_limits,
        );

        let text_top = PADDING_VERTICAL + (content_height - content.bounds().height).max(0.0) / 2.0;
        let column_left = PADDING_HORIZONTAL + icon_width;

        let right_height = date.as_ref().map_or(0.0, |date| date.bounds().height)
            + if date.is_some() && wiki.is_some() {
                RIGHT_LINE_SPACING
            } else {
                0.0
            }
            + wiki.as_ref().map_or(0.0, |wiki| wiki.bounds().height);
        let mut right_top = PADDING_VERTICAL + (content_height - right_height).max(0.0) / 2.0;

        let mut children = Vec::with_capacity(4);

        if let Some(icon) = icon {
            children.push(icon.move_to(Point::new(
                PADDING_HORIZONTAL + ICON_INSET,
                PADDING_VERTICAL + (content_height - ICON_SIZE) / 2.0,
            )));
        }

        children.push(content.move_to(Point::new(column_left, text_top)));

        if let Some(date) = date {
            let bounds = date.bounds();
            children.push(date.move_to(Point::new(
                width - PADDING_HORIZONTAL - bounds.width,
                right_top,
            )));
            if wiki.is_some() {
                right_top += bounds.height + RIGHT_LINE_SPACING;
            }
        }

        if let Some(wiki) = wiki {
            let bounds = wiki.bounds();
            children.push(wiki.move_to(Point::new(
                width - PADDING_HORIZONTAL - bounds.width,
                right_top,
            )));
        }

        layout::Node::with_children(Size::new(width, ROW_HEIGHT), children)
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
        let hovered = self.hovered(layout, cursor);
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
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let children: Vec<Layout<'_>> = layout.children().collect();
        for (slot, (widget, child)) in self.widgets().into_iter().zip(children.iter()).enumerate() {
            if !cursor.is_over(child.bounds()) {
                continue;
            }

            let interaction =
                widget.mouse_interaction(&tree.children[slot], *child, cursor, viewport, renderer);

            if interaction != mouse::Interaction::default() {
                return interaction;
            }
        }

        if self.on_press.is_some() && self.hovered(layout, cursor) {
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
                bounds: Self::card(bounds),
                border: Border {
                    radius: CARD_RADIUS.into(),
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

        for (slot, (widget, child)) in widgets.iter().zip(layouts.iter()).enumerate() {
            widget.as_widget().draw(
                &tree.children[slot],
                renderer,
                theme,
                style,
                *child,
                cursor,
                viewport,
            );
        }
    }
}

impl<'a, Message, Renderer> From<VersionRow<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(row: VersionRow<'a, Message, Renderer>) -> Self {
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
