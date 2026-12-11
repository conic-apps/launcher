// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/list-item.slint`: one row of a list panel.
//!
//! The row is an optional 28px rounded icon, a title with an optional
//! description, and an optional trailing element. The icon is an image rather
//! than an icon name, and a pressed trailing button is reported by the element
//! the caller put there rather than by this one.
//!
//! The whole row is clickable, so the 10px padding strips are live too: the
//! pointer is tested against the row, not against the text.
//!
//! A click clears the focus manager in the `.slint`; iced has no window-wide
//! focus to clear, so a screen that needs it runs
//! `iced::widget::operation::focusable::unfocus()` when the row's message
//! arrives.
//!
//! It is a widget of its own rather than a composed `container` + `row` because
//! the Slint row animates its fill (100ms) between the three surface tokens, and
//! that needs the pointer's state at draw time. `MouseArea` is not that state
//! either: it publishes messages and keeps its hover to itself, so the pointer is
//! tracked in its own widget state the way a `TouchArea` tracks it.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::image;
use iced::widget::svg;
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Pixels, Point, Rectangle,
    Shadow, Size, Theme, mouse, window,
};

use crate::iced_frontend::graphics::theme::Tokens;

/// The `.slint` root's height, one pixel more than [`ROW_HEIGHT`].
const HEIGHT: f32 = 54.0;

/// `row.height`: the painted part of the row; the pixel below it is the gap
/// between two rows.
const ROW_HEIGHT: f32 = 53.0;

/// The `HorizontalLayout`'s `padding-left` and `padding-right`.
const PADDING_HORIZONTAL: f32 = 12.0;

/// The `HorizontalLayout`'s `padding-top` and `padding-bottom`. Together with
/// [`ROW_HEIGHT`] they leave the 33px the children are centred in.
const PADDING_VERTICAL: f32 = 10.0;

/// `icon-box.width`: the 28px icon plus the 8px that separates it from the text.
const ICON_BOX: f32 = 36.0;

const ICON_SIZE: f32 = 28.0;

/// `icon-clip.x`: the icon sits 4px into its box, which centres it there.
const ICON_INSET: f32 = 4.0;

/// `icon-clip.border-radius`.
const ICON_RADIUS: f32 = 8.0;

/// `Text.font-size` of the title.
const TITLE_SIZE: f32 = 14.0;

/// `Text.font-size` of the description.
const DESCRIPTION_SIZE: f32 = 12.0;

/// The `VerticalLayout`'s `spacing`.
const TEXT_SPACING: f32 = 3.0;

/// The row's `animate background { duration: 100ms }`.
const DURATION: Duration = Duration::from_millis(100);

/// The row's `easing: cubic-bezier(0, 0.43, 0.25, 1)`.
const EASING: Easing = Easing::Custom(row_ease);

/// What a `.slint` `image` can be: a bitmapped source such as the Minecraft
/// version icons, or a vector one such as the mod loader logos. iced keeps the
/// two kinds apart, so an [`Icon`] is whichever the row was given.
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
        // `Image { width: 100%; height: 100% }` stretches the source to its box.
        // `Svg` takes no radius in iced, so a vector icon keeps square corners
        // where a bitmap gets the `.slint` clip's rounding.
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

/// A row of a list panel.
pub struct ListItem<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    title: Element<'a, Message, Theme, Renderer>,
    description: Option<Element<'a, Message, Theme, Renderer>>,
    icon: Option<Icon>,
    icon_view: Option<Element<'a, Message, Theme, Renderer>>,
    icon_opacity: f32,
    trailing: Option<Element<'a, Message, Theme, Renderer>>,
    tokens: Tokens,
    clickable: bool,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> ListItem<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    /// A row whose only content is `title`; every other part has its own
    /// builder.
    pub fn new(tokens: Tokens, title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title_view(tokens, title.into()),
            description: None,
            icon: None,
            icon_view: None,
            icon_opacity: 1.0,
            trailing: None,
            tokens,
            clickable: false,
            on_press: None,
        }
    }

    /// The second line, drawn only when it is not empty.
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        let description = description.into();

        // `if root.description != "": Text { … }`
        self.description =
            (!description.is_empty()).then(|| description_view(self.tokens, description));

        self
    }

    /// The 28px icon, or none at all: an icon of no width is what the `.slint`
    /// row tests for before it gives the icon a box.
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

    /// `icon-opacity`: the release icon of a Minecraft version is drawn at 80%.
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

    /// What the `.slint` row's `buttons` names, built by the caller: the element
    /// is what knows which icon a name draws and what a press reports.
    pub fn trailing(mut self, trailing: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// `clickable`: whether a click on the row reports `clicked`. The press
    /// itself still darkens the row either way, as a `TouchArea` does.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// The icon is one image, but the `.slint` lets its opacity be set on either
    /// side of the source, so both builders rebuild it.
    fn refresh_icon(&mut self)
    where
        Message: 'a,
        Renderer: iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::svg::Renderer
            + 'a,
    {
        self.icon_view = self.icon.as_ref().map(|icon| icon.view(self.icon_opacity));
    }

    /// The children in tree order, with the absent ones already dropped.
    fn slots(&self) -> [Option<&Element<'a, Message, Theme, Renderer>>; 4] {
        [
            self.icon_view.as_ref(),
            Some(&self.title),
            self.description.as_ref(),
            self.trailing.as_ref(),
        ]
    }

    fn slots_mut(&mut self) -> [Option<&mut Element<'a, Message, Theme, Renderer>>; 4] {
        [
            self.icon_view.as_mut(),
            Some(&mut self.title),
            self.description.as_mut(),
            self.trailing.as_mut(),
        ]
    }

    /// The row's bounds: the root is one pixel taller than what the row paints.
    fn row(bounds: Rectangle) -> Rectangle {
        Rectangle {
            height: ROW_HEIGHT.min(bounds.height),
            ..bounds
        }
    }

    /// Where the pointer stops belonging to the row: a trailing button takes the
    /// hover from under itself, the way the topmost `TouchArea` does.
    fn trailing_bounds(&self, layout: Layout<'_>) -> Option<Rectangle> {
        self.trailing.as_ref()?;

        layout.children().last().map(|child| child.bounds())
    }

    fn hovered(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> bool {
        cursor.is_over(Self::row(layout.bounds()))
            && self
                .trailing_bounds(layout)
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
        .color(transparentize(tokens.default_text_color, 0.1))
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
    /// The last interpolated `(hover, press)` progress, kept because `draw` has
    /// no `Instant` to interpolate with.
    progress: (f32, f32),
    /// Latched between the press and the release, so a drag away from the row
    /// cancels the click the way `TouchArea` does.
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

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for ListItem<'a, Message, Renderer>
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

        let has_icon = self.icon_view.is_some();
        let title_slot = usize::from(has_icon);
        let description_slot = title_slot + 1;
        let trailing_slot = description_slot + usize::from(self.description.is_some());

        let icon = self.icon_view.as_mut().map(|icon| {
            icon.as_widget_mut().layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(ICON_SIZE, ICON_SIZE)),
            )
        });

        let icon_width = if has_icon { ICON_BOX } else { 0.0 };

        // A trailing button is as wide as it wants and takes it off the text
        // column's width, which is what `horizontal-stretch: 1` does in Slint.
        let trailing = self.trailing.as_mut().map(|trailing| {
            trailing.as_widget_mut().layout(
                &mut tree.children[trailing_slot],
                renderer,
                &layout::Limits::new(
                    Size::ZERO,
                    Size::new((content_width - icon_width).max(0.0), content_height),
                ),
            )
        });

        let trailing_width = trailing
            .as_ref()
            .map_or(0.0, |trailing| trailing.bounds().width);

        let column_width = (content_width - icon_width - trailing_width).max(0.0);
        let column_limits = layout::Limits::new(
            Size::new(column_width, 0.0),
            Size::new(column_width, f32::INFINITY),
        );

        let title = self.title.as_widget_mut().layout(
            &mut tree.children[title_slot],
            renderer,
            &column_limits,
        );

        let description = self.description.as_mut().map(|description| {
            description.as_widget_mut().layout(
                &mut tree.children[description_slot],
                renderer,
                &column_limits,
            )
        });

        // The title/description block is centred in the row: a row without a
        // description would otherwise draw its title as high as the room the
        // description would have taken.
        let title_height = title.bounds().height;
        let text_height = title_height
            + description.as_ref().map_or(0.0, |description| {
                TEXT_SPACING + description.bounds().height
            });
        let text_top = PADDING_VERTICAL + (content_height - text_height).max(0.0) / 2.0;
        let column_left = PADDING_HORIZONTAL + icon_width;

        let mut children = Vec::with_capacity(4);

        if let Some(icon) = icon {
            children.push(icon.move_to(Point::new(
                PADDING_HORIZONTAL + ICON_INSET,
                PADDING_VERTICAL + (content_height - ICON_SIZE) / 2.0,
            )));
        }

        children.push(title.move_to(Point::new(column_left, text_top)));

        if let Some(description) = description {
            children.push(description.move_to(Point::new(
                column_left,
                text_top + title_height + TEXT_SPACING,
            )));
        }

        if let Some(trailing) = trailing {
            let height = trailing.bounds().height;

            children.push(trailing.move_to(Point::new(
                width - PADDING_HORIZONTAL - trailing_width,
                PADDING_VERTICAL + (content_height - height) / 2.0,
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

        // A press a child already took belongs to that child, not to the row.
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
        if self.clickable && self.hovered(layout, cursor) {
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;
        let tokens = &self.tokens;

        // `background: touch.pressed ? surface-2
        //   : touch.has-hover ? surface-1
        //   : surface-0`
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
        let text_slot = usize::from(self.icon_view.is_some());
        let text_count = 1 + usize::from(self.description.is_some());

        // `text-column { clip: true }`: the title and the description are cut at
        // the column's edge, which is what `overflow: elide` does in Slint short
        // of the ellipsis iced does not shape.
        let column = layouts
            .get(text_slot)
            .map_or_else(Rectangle::default, |title| Rectangle {
                x: title.bounds().x,
                y: bounds.y + PADDING_VERTICAL,
                width: title.bounds().width,
                height: ROW_HEIGHT - 2.0 * PADDING_VERTICAL,
            });

        if self.icon_view.is_some()
            && let (Some(icon), Some(child)) = (widgets.first(), layouts.first())
        {
            icon.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                *child,
                cursor,
                viewport,
            );
        }

        renderer.with_layer(column, |renderer| {
            for (offset, element) in widgets.iter().skip(text_slot).take(text_count).enumerate() {
                let slot = text_slot + offset;

                if let Some(child) = layouts.get(slot) {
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
            }
        });

        if self.trailing.is_some()
            && let (Some(trailing), Some(child)) = (widgets.last(), layouts.last())
        {
            trailing.as_widget().draw(
                &tree.children[widgets.len() - 1],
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

impl<'a, Message, Renderer> From<ListItem<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(list_item: ListItem<'a, Message, Renderer>) -> Self {
        Self::new(list_item)
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

fn transparentize(color: Color, factor: f32) -> Color {
    alpha(color, 1.0 - factor)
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
    cubic_bezier(x, 0.0, 0.43, 0.25, 1.0)
}

/// The `y` of a CSS `cubic-bezier(x1, y1, x2, y2)` at `x`, solved the way a
/// browser does: the curve is parametric, so `x(t) = x` is inverted by bisection
/// and `y(t)` read off at that `t`.
fn cubic_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier(mid, x1, x2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, y1, y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

#[cfg(test)]
mod tests {
    use super::row_ease;

    #[test]
    fn the_row_easing_starts_and_ends_on_its_targets() {
        assert!(row_ease(0.0).abs() < 1e-4);
        assert!((row_ease(1.0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_row_easing_never_runs_backwards() {
        let mut previous = 0.0;

        for step in 0..=100 {
            let value = row_ease(step as f32 / 100.0);

            assert!(value >= previous, "{value} after {previous}");
            previous = value;
        }
    }
}
