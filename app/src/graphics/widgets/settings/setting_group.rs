// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/setting-group.slint`: a titled group of settings rows.
//!
//! A group is an optional 16px title row — the title and its reset button — and
//! the rows it was handed, stacked with a 1px seam. The hairline is drawn *over*
//! the rows rather than around them: the `.slint` refuses to clip the wrapper
//! (a value tooltip rises out of the first row) and refuses to round every row
//! (that would notch each corner), so the rows round the group's two outer
//! corners themselves and the border sits on top. That is why this is a widget
//! of its own and not a styled `container`: iced draws a container's border
//! under its content.
//!
//! `Tokens::setting_group_border` already carries what the two dark flavors do
//! with it — nothing, unless high contrast, and Mocha's high-contrast hairline
//! points at Latte's `overlay2` — so the border is the token and nothing here
//! second-guesses it.
//!
//! `opacity: group-disabled ? 0.6 : 1.0` has no iced counterpart: this file
//! dims the parts it draws, and the rows are the caller's elements, so a
//! disabled group's rows need `SettingItem::item_disabled` too. What the
//! `.slint` gets from a cover `TouchArea` — no pointer events reach a disabled
//! group's controls — is what this widget already owns: it simply does not hand
//! its children the event. The wheel is not handed down either, which is what
//! the cover's rejecting `scroll-event` does, so the scroller the group sits in
//! still gets it.

use std::borrow::Cow;

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::widget::canvas;
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow, Size,
    Theme, Vector, mouse,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;

/// The title row's `height`, which the label and the reset button are centred
/// in.
const TITLE_HEIGHT: f32 = 16.0;
/// The title `HorizontalLayout`'s `padding-left`.
const TITLE_PADDING_LEFT: f32 = 8.0;
/// Its `spacing`, which is the gap between the label and the reset button.
const TITLE_SPACING: f32 = 3.0;
const TITLE_SIZE: f32 = 13.5;

/// The reset button and its `refresh` glyph.
const RESET_SIZE: f32 = 20.0;
const RESET_RADIUS: f32 = 3.0;
const RESET_ICON: f32 = 16.0;
/// `#ffffff1c`.
const RESET_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 28.0 / 255.0);
const RESET_PRESSED_ALPHA: f32 = 0.8;
/// The reset button is four pixels taller than the row it sits in: cross-axis
/// centring puts it at -2.
const RESET_TOP: f32 = (TITLE_HEIGHT - RESET_SIZE) / 2.0;

/// The root `VerticalLayout`'s `spacing`.
const SPACING: f32 = 10.0;
/// The rows' `VerticalLayout`'s `spacing`: the hairline seam between two rows.
const SEAM: f32 = 1.0;
/// `group-border`'s `border-radius`.
const GROUP_RADIUS: f32 = 8.0;

/// `transparentize(0.1)`, the alpha of the title label.
const LABEL_ALPHA: f32 = 0.9;
/// `opacity: group-disabled ? 0.6 : 1.0`.
const DISABLED_ALPHA: f32 = 0.6;

/// A titled group of settings rows.
pub struct SettingGroup<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer,
{
    tokens: Tokens,
    title: Cow<'a, str>,
    resetable: bool,
    danger: bool,
    group_disabled: bool,
    on_reset: Option<Message>,
    /// `@children`: the group's rows.
    items: Vec<Element<'a, Message, Theme, Renderer>>,
    /// The title label, rebuilt whenever the state its colour depends on
    /// changes: an element cannot be recoloured once built.
    title_view: Option<Element<'a, Message, Theme, Renderer>>,
}

impl<'a, Message, Renderer> SettingGroup<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + 'a,
{
    /// A group of `items` with no title.
    pub fn new(
        tokens: Tokens,
        items: impl IntoIterator<Item = impl Into<Element<'a, Message, Theme, Renderer>>>,
    ) -> Self {
        let mut group = Self {
            tokens,
            title: Cow::Borrowed(""),
            resetable: false,
            danger: false,
            group_disabled: false,
            on_reset: None,
            items: items.into_iter().map(Into::into).collect(),
            title_view: None,
        };

        group.refresh_title();

        group
    }

    /// `title`: drawn above the rows, with the reset button beside it.
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = title.into();
        self.refresh_title();
        self
    }

    /// `resetable`: shows the reset button, which reports `reset`.
    pub fn resetable(mut self, resetable: bool) -> Self {
        self.resetable = resetable;
        self
    }

    /// `danger`: paints the hairline in `setting-group-danger-border`.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// `group-disabled`: dims the group and stops its rows taking the pointer.
    pub fn group_disabled(mut self, group_disabled: bool) -> Self {
        self.group_disabled = group_disabled;
        self.refresh_title();
        self
    }

    /// `reset`.
    pub fn on_reset(mut self, message: Message) -> Self {
        self.on_reset = Some(message);
        self
    }

    /// `opacity: group-disabled ? 0.6 : 1.0`, as the factor this file's own
    /// colours are multiplied by.
    fn dim(&self) -> f32 {
        if self.group_disabled {
            DISABLED_ALPHA
        } else {
            1.0
        }
    }

    /// The hairline: `danger ? setting-group-danger-border : setting-group-border`.
    fn border_color(&self) -> Color {
        let color = if self.danger {
            self.tokens.setting_group_danger_border
        } else {
            self.tokens.setting_group_border
        };

        fade(color, self.dim())
    }

    fn refresh_title(&mut self) {
        self.title_view = (!self.title.is_empty()).then(|| {
            iced::widget::text(self.title.clone())
                .size(Pixels(TITLE_SIZE))
                .font(self.tokens.body_font())
                .color(fade(
                    self.tokens.default_text_color,
                    LABEL_ALPHA * self.dim(),
                ))
                .width(Length::Fill)
                // `overflow: elide`: one line, cut by the title row's clip.
                .wrapping(Wrapping::None)
                .into()
        });
    }

    /// Where the reset button sits in the title row.
    fn reset_box(width: f32) -> Rectangle {
        Rectangle {
            x: width - RESET_SIZE,
            y: RESET_TOP,
            width: RESET_SIZE,
            height: RESET_SIZE,
        }
    }
}

#[derive(Debug)]
struct State {
    reset_pressed: bool,
    last_pointer: Option<(bool, bool)>,
    /// The boxes the layout worked out: the reset button, the rows the hairline
    /// wraps, and the title's clip. Neither `draw` nor `update` can measure the
    /// group again, and `update` has to know what the pointer is on.
    reset: Rectangle,
    items: Rectangle,
    title: Rectangle,
}

impl State {
    fn new() -> Self {
        Self {
            reset_pressed: false,
            last_pointer: None,
            reset: Rectangle::default(),
            items: Rectangle::default(),
            title: Rectangle::default(),
        }
    }
}

/// The parts, moved from the group's own coordinates into the window's.
fn absolute(rect: Rectangle, origin: Point) -> Rectangle {
    Rectangle {
        x: rect.x + origin.x,
        y: rect.y + origin.y,
        ..rect
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for SettingGroup<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + 'a,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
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
        let mut children = Vec::with_capacity(self.items.len() + 1);
        let mut y = 0.0f32;

        let has_title = self.title_view.is_some();
        let reset = if has_title {
            Some(Self::reset_box(width))
        } else {
            None
        };
        let title_label_width = (width
            - TITLE_PADDING_LEFT
            - if self.resetable {
                RESET_SIZE + TITLE_SPACING
            } else {
                0.0
            })
        .max(0.0);

        let title = self.title_view.as_mut().map(|title| {
            title.as_widget_mut().layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(
                    Size::new(title_label_width, 0.0),
                    Size::new(title_label_width, f32::INFINITY),
                ),
            )
        });

        if let Some(title) = title {
            let height = title.size().height;

            children.push(title.move_to(Point::new(
                TITLE_PADDING_LEFT,
                (TITLE_HEIGHT - height) / 2.0,
            )));
            y = TITLE_HEIGHT + SPACING;
        }

        // The rows keep their own height and are stacked with the 1px seam; the
        // group is as tall as they make it.
        let offset = usize::from(has_title);

        for (index, item) in self.items.iter_mut().enumerate() {
            if index > 0 {
                y += SEAM;
            }

            let node = item.as_widget_mut().layout(
                &mut tree.children[offset + index],
                renderer,
                &layout::Limits::new(Size::new(width, 0.0), Size::new(width, f32::INFINITY)),
            );

            let size = node.size();
            y += size.height;
            children.push(node.move_to(Point::new(0.0, y - size.height)));
        }

        let items_top = if has_title {
            TITLE_HEIGHT + SPACING
        } else {
            0.0
        };
        let items = Rectangle {
            x: 0.0,
            y: items_top,
            width,
            height: (y - items_top).max(0.0),
        };

        let state = tree.state.downcast_mut::<State>();
        state.reset = reset.unwrap_or_default();
        state.items = items;
        state.title = Rectangle {
            x: TITLE_PADDING_LEFT,
            y: 0.0,
            width: title_label_width,
            height: TITLE_HEIGHT,
        };

        layout::Node::with_children(Size::new(width, y), children)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        let mut trees: Vec<Tree> = Vec::with_capacity(self.items.len() + 1);

        if let Some(title) = &self.title_view {
            trees.push(Tree::new(title.as_widget()));
        }

        trees.extend(self.items.iter().map(|item| Tree::new(item.as_widget())));

        trees
    }

    fn diff(&self, tree: &mut Tree) {
        let mut widgets: Vec<&dyn Widget<Message, Theme, Renderer>> =
            Vec::with_capacity(self.items.len() + 1);

        if let Some(title) = &self.title_view {
            widgets.push(title.as_widget());
        }

        widgets.extend(self.items.iter().map(|item| item.as_widget()));

        tree.diff_children(&widgets);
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
            let offset = usize::from(self.title_view.is_some());

            if let (Some(title), Some(child)) = (self.title_view.as_mut(), children.first()) {
                title
                    .as_widget_mut()
                    .operate(&mut tree.children[0], *child, renderer, operation);
            }

            for (index, (item, child)) in self
                .items
                .iter_mut()
                .zip(children.iter().skip(offset))
                .enumerate()
            {
                item.as_widget_mut().operate(
                    &mut tree.children[offset + index],
                    *child,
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
        let origin = layout.bounds().position();
        let state = tree.state.downcast_ref::<State>();
        let has_title = self.title_view.is_some();
        let reset = absolute(state.reset, origin);
        // The button is two pixels taller than the row holding it, and the
        // `.slint` hit-tests it there rather than inside the group's box.
        let over_reset =
            self.resetable && has_title && !self.group_disabled && cursor.is_over(reset);

        // A disabled group covers its rows in the `.slint`, so nothing under it
        // sees the pointer — and the wheel is not handed down either, which is
        // what leaves it to the scroller around the group. The cover does not
        // stop time, so the rest of the stream still reaches the rows.
        if !self.group_disabled || !is_pointer(event) {
            let children: Vec<Layout<'_>> = layout.children().collect();
            let offset = usize::from(self.title_view.is_some());

            if let (Some(title), Some(child)) = (self.title_view.as_mut(), children.first()) {
                title.as_widget_mut().update(
                    &mut tree.children[0],
                    event,
                    *child,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }

            for (index, (item, child)) in self
                .items
                .iter_mut()
                .zip(children.iter().skip(offset))
                .enumerate()
            {
                item.as_widget_mut().update(
                    &mut tree.children[offset + index],
                    event,
                    *child,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
        }

        let state = tree.state.downcast_mut::<State>();

        if !self.group_disabled && !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over_reset => {
                    state.reset_pressed = true;
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    if state.reset_pressed
                        && over_reset
                        && let Some(message) = self.on_reset.clone()
                    {
                        shell.publish(message);
                    }

                    state.reset_pressed = false;
                }
                _ => {}
            }
        }

        let pointer = (over_reset, state.reset_pressed);
        if state.last_pointer != Some(pointer) {
            state.last_pointer = Some(pointer);
            shell.request_redraw();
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
        if self.group_disabled {
            return mouse::Interaction::default();
        }

        let state = tree.state.downcast_ref::<State>();
        let reset = absolute(state.reset, layout.bounds().position());

        if self.resetable && self.title_view.is_some() && cursor.is_over(reset) {
            return mouse::Interaction::None;
        }

        let children: Vec<Layout<'_>> = layout.children().collect();
        let offset = usize::from(self.title_view.is_some());

        for (index, (item, child)) in self
            .items
            .iter()
            .zip(children.iter().skip(offset))
            .enumerate()
        {
            let interaction = item.as_widget().mouse_interaction(
                &tree.children[offset + index],
                *child,
                cursor,
                viewport,
                renderer,
            );

            if interaction != mouse::Interaction::default() {
                return interaction;
            }
        }

        mouse::Interaction::default()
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
        let origin = layout.bounds().position();
        let state = tree.state.downcast_ref::<State>();
        let children: Vec<Layout<'_>> = layout.children().collect();
        let offset = usize::from(self.title_view.is_some());

        if let (Some(title), Some(child)) = (self.title_view.as_ref(), children.first()) {
            let title_clip = absolute(state.title, origin);
            if let Some(child_viewport) = viewport.intersection(&title_clip) {
                title.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    *child,
                    cursor,
                    &child_viewport,
                );
            }
        }

        if self.resetable && self.title_view.is_some() {
            let reset = absolute(state.reset, origin);

            if cursor.is_over(reset) && !self.group_disabled {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: reset,
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: RESET_RADIUS.into(),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Background::Color(fade(RESET_HOVER, self.dim())),
                );
            }

            // `opacity: pressed ? 0.8 : 1`, on the button rather than its glyph,
            // which for a fill and a glyph in one box is the same alpha on both.
            let alpha = LABEL_ALPHA
                * self.dim()
                * if state.reset_pressed {
                    RESET_PRESSED_ALPHA
                } else {
                    1.0
                };

            draw_glyph(
                renderer,
                Rectangle {
                    x: reset.x + (RESET_SIZE - RESET_ICON) / 2.0,
                    y: reset.y + (RESET_SIZE - RESET_ICON) / 2.0,
                    width: RESET_ICON,
                    height: RESET_ICON,
                },
                "refresh",
                RESET_ICON,
                fade(self.tokens.default_text_color, alpha),
                false,
            );
        }

        for (index, (item, child)) in self
            .items
            .iter()
            .zip(children.iter().skip(offset))
            .enumerate()
        {
            item.as_widget().draw(
                &tree.children[offset + index],
                renderer,
                theme,
                style,
                *child,
                cursor,
                viewport,
            );
        }

        // The hairline is an overlay: drawn after the rows so the 1px sits on
        // top, which is what the `.slint`'s `group-border` is declared for. It
        // is transparent on the dark flavors without high contrast.
        let border = self.border_color();
        let items = absolute(state.items, origin);

        if border.a > 0.0 && items.height > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: items,
                    border: Border {
                        color: border,
                        width: 1.0,
                        radius: GROUP_RADIUS.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(Color::TRANSPARENT),
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let children: Vec<Layout<'b>> = layout.children().collect();
        let offset = usize::from(self.title_view.is_some());
        let mut tree_children = tree.children.iter_mut();
        let mut overlays = Vec::new();

        if let (Some(title), Some(child)) = (self.title_view.as_mut(), children.first()) {
            let child_tree = tree_children.next().expect("the title child");
            if let Some(overlay) =
                title
                    .as_widget_mut()
                    .overlay(child_tree, *child, renderer, viewport, translation)
            {
                overlays.push(overlay);
            }
        }

        for (item, child_tree, child) in self
            .items
            .iter_mut()
            .zip(tree_children)
            .zip(children.iter().skip(offset))
            .map(|((item, child_tree), child)| (item, child_tree, *child))
        {
            if let Some(overlay) =
                item.as_widget_mut()
                    .overlay(child_tree, child, renderer, viewport, translation)
            {
                overlays.push(overlay);
            }
        }

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, Message, Renderer> From<SettingGroup<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + 'a,
{
    fn from(group: SettingGroup<'a, Message, Renderer>) -> Self {
        Self::new(group)
    }
}

/// Draws the glyph `name` into a `size`-sized box at `at`'s top-left corner,
/// the way `AppIcon` does: the SVG's view box is scaled to the box, the fill is
/// painted in `color` unless `no_fill`, and the stroke keeps it.
fn draw_glyph<Renderer>(
    renderer: &mut Renderer,
    at: Rectangle,
    name: &str,
    size: f32,
    color: Color,
    no_fill: bool,
) where
    Renderer: geometry::Renderer,
{
    crate::graphics::icons::draw_glyph(renderer, at, name, size, color, no_fill);
}

/// Whether the event is pointer input, which is what a disabled group withholds
/// from its rows.
fn is_pointer(event: &Event) -> bool {
    matches!(event, Event::Mouse(_) | Event::Touch(_))
}

/// `opacity` multiplies the whole subtree in the `.slint`; with no per-widget
/// opacity here, it multiplies into each colour instead.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use super::SettingGroup;
    use crate::graphics::theme::Tokens;
    use iced::widget::text;
    use iced::{Element, Theme};

    #[test]
    fn a_group_builds_from_iced_renderer() {
        let tokens = Tokens::default();
        let rows: Vec<Element<'_, (), Theme>> = vec![text("row").into()];

        let group: Element<'_, (), Theme> = SettingGroup::new(tokens, rows)
            .title("Launch")
            .resetable(true)
            .danger(true)
            .group_disabled(true)
            .on_reset(())
            .into();

        let _ = group;
    }
}
