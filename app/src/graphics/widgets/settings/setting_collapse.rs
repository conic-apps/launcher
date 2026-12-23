// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `graphics/settings/setting-collapse.slint`: a settings group whose rows fold
//! away behind its header.
//!
//! Four things move, and each one is a separate track in the widget's state:
//!
//! * the header's bottom corner radius, `8px` to `0px` over 200ms with `ease`,
//!   because a header whose rows are gone is the last row of the group and rounds
//!   like one;
//! * the chevron's 180° turn, 200ms with `ease-in-out`;
//! * the content's height, 200ms with `cubic-bezier(0.215, 0.61, 0.355, 1)`;
//! * the header's own fill, 50ms and linear — Slint's `animate` defaults to
//!   `linear` when it names no easing.
//!
//! The content's opacity animates with the same curve as its height in the
//! `.slint` file through a renderer group, which also gives the revealed content
//! the group's 8px bottom corners while its height is clipped mid-row.
//!
//! The header is not the `.slint` `SettingItem`: that file is ported on its own.
//! What sits here is the part of it the group draws — the title, the optional
//! description, the reset button and the 8px group corners — with the same
//! metrics, because a setting row is what this component's header *is*. When the
//! `SettingItem` port lands, this header can be swapped for it.
//!
//! Two smaller things the row does are the caller's here, as they are in every
//! port of it: `FocusManager.clear()` on a click, because iced moves focus by an
//! operation on the widget tree rather than from a widget, and the title's
//! `overflow: elide`, which iced's text does not have — a long title is clipped
//! at the header edge instead of ending in an ellipsis.

use std::borrow::Cow;
use std::rc::Rc;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::svg::Svg as SvgImage;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::{Duration, Instant};
use iced::widget::button;
use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, Space, canvas, text};
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Pixels, Point, Radians, Rectangle,
    Renderer, Shadow, Size, Theme, Vector, alignment, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;

/// `private property <length> group-radius: 8px`.
const GROUP_RADIUS: f32 = 8.0;

/// `animate background { duration: 50ms; }`, which names no easing and so is
/// linear.
const BACKGROUND_DURATION: Duration = Duration::from_millis(50);

/// `animate border-bottom-left-radius, border-bottom-right-radius`, and the
/// content's own `animate height`.
const DURATION: Duration = Duration::from_millis(200);

/// The shortest gap between two relayouts of the animated height. iced's winit
/// loop sends a RedrawRequested again immediately whenever one invalidates the
/// layout; throttling lets the loop settle while the animation still runs at
/// roughly display cadence.
const LAYOUT_INTERVAL: Duration = Duration::from_millis(8);

/// `easing: ease`.
const CORNER_EASING: Easing = Easing::Custom(css_ease);

/// `animate height` and `animate opacity`: `cubic-bezier(0.215, 0.61, 0.355, 1)`.
const CONTENT_EASING: Easing = Easing::Custom(ease_out_cubic);

/// `animate transform-rotation { … easing: ease-in-out }`.
const CHEVRON_EASING: Easing = Easing::Custom(css_ease_in_out);

/// `AppIcon { size: 17px }`, the chevron.
const CHEVRON_SIZE: f32 = 17.0;
/// `chevron-down.svg` reaches x=424 of its 512 view box (the 400 endpoint plus
/// the 24 round cap), leaving this much empty space on the right; the drawing
/// box is shifted right by it so the glyph lines up with the row controls.
const CHEVRON_INK_INSET: f32 = CHEVRON_SIZE * (512.0 - 424.0) / 512.0;

/// The `SettingItem`'s own padding, which is what the header's height is made of.
const HEADER_PADDING: Padding = Padding {
    top: 10.0,
    right: 16.0,
    bottom: 10.0,
    left: 14.0,
};

/// `Text.font-size` of the title.
const TITLE_SIZE: f32 = 13.0;

/// `Text.font-size` of the description.
const DESCRIPTION_SIZE: f32 = 12.0;

/// The text column's `spacing`.
const TEXT_SPACING: f32 = 2.0;

/// `line-height-factor: 1.1` on the description.
const DESCRIPTION_LINE_HEIGHT: f32 = 1.1;

/// `Theme.default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;

/// `Theme.default-text-color.with-alpha(0.509)`.
const DESCRIPTION_ALPHA: f32 = 0.509;

/// The reset button: `width: 20px`, `height: 20px`, `border-radius: 3px`, a
/// `refresh` glyph at 16px.
const RESET_SIZE: f32 = 20.0;
const RESET_RADIUS: f32 = 3.0;
const RESET_ICON: f32 = 16.0;

/// `background: reset-touch.has-hover ? #ffffff1c : transparent` — a literal in
/// the `.slint` file.
const RESET_HOVER: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 28.0 / 255.0,
};

/// `opacity: reset-touch.pressed ? 0.8 : 1.0`.
const RESET_PRESSED: f32 = 0.8;

/// The `VerticalLayout`'s `spacing: 1px` between the rows.
const ROW_SPACING: f32 = 1.0;

/// `opacity: root.collapse-disabled ? 0.6 : 1.0`. There is no per-widget
/// opacity, so the colours this widget paints carry the alpha.
const DISABLED: f32 = 0.6;

/// `visible: … || self.height > 0.5px`.
const CLOSED: f32 = 0.5;

/// A settings group that folds its rows away behind a clickable header.
pub struct SettingCollapse<'a, Message> {
    tokens: Tokens,
    title: Cow<'a, str>,
    description: Cow<'a, str>,
    resetable: bool,
    collapse_disabled: bool,
    on_reset: Option<Rc<dyn Fn() -> Message + 'a>>,
    rows: Vec<Element<'a, Message>>,
    header: Element<'a, Message>,
}

impl<'a, Message> SettingCollapse<'a, Message>
where
    Message: Clone + 'a,
{
    /// A closed group with `title` and no description, rows or reset button.
    pub fn new(tokens: Tokens, title: impl Into<Cow<'a, str>>) -> Self {
        let mut collapse = Self {
            tokens,
            title: title.into(),
            description: Cow::Borrowed(""),
            resetable: false,
            collapse_disabled: false,
            on_reset: None,
            rows: Vec::new(),
            header: Space::new().into(),
        };

        collapse.header = collapse.build_header();

        collapse
    }

    /// `description`: the second header line, drawn only when it is not empty.
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = description.into();
        self.header = self.build_header();
        self
    }

    /// `resetable`: whether the header offers the row's reset button.
    pub fn resetable(mut self, resetable: bool) -> Self {
        self.resetable = resetable;
        self.header = self.build_header();
        self
    }

    /// `collapse-disabled`: dims the group and takes its controls away. The
    /// header stops hovering and clicking, and every row in the slot is covered.
    pub fn collapse_disabled(mut self, collapse_disabled: bool) -> Self {
        self.collapse_disabled = collapse_disabled;
        self.header = self.build_header();
        self
    }

    /// `reset`: what the header's reset button reports.
    pub fn on_reset(mut self, on_reset: impl Fn() -> Message + 'a) -> Self {
        self.on_reset = Some(Rc::new(on_reset));
        self.header = self.build_header();
        self
    }

    /// One row of the group's `@children`, in the order they stack.
    pub fn push(mut self, row: impl Into<Element<'a, Message>>) -> Self {
        self.rows.push(row.into());
        self
    }

    /// The header: the title row with its reset button, the description under it,
    /// and the box the chevron is drawn in.
    fn build_header(&self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let dim = if self.collapse_disabled {
            DISABLED
        } else {
            1.0
        };

        let mut title_row = Row::new().align_y(alignment::Vertical::Center).push(
            iced::widget::container(
                text(self.title.clone())
                    .size(Pixels(TITLE_SIZE))
                    .font(tokens.body_font())
                    .color(with_alpha(tokens.default_text_color, LABEL_ALPHA * dim))
                    .width(Length::Fill)
                    .wrapping(Wrapping::None),
            )
            .width(Length::Fill)
            .clip(true),
        );

        // `reset => { if !root.collapse-disabled { root.reset(); } }`: the button
        // does nothing while the group is disabled, so it is not built.
        if self.resetable
            && !self.collapse_disabled
            && let Some(on_reset) = &self.on_reset
        {
            title_row = title_row.push(reset_button(tokens, on_reset()));
        }

        let mut column = Column::new()
            .width(Length::Fill)
            .spacing(TEXT_SPACING)
            .align_x(alignment::Horizontal::Left)
            .push(title_row);

        if !self.description.is_empty() {
            column = column.push(
                text(self.description.clone())
                    .size(Pixels(DESCRIPTION_SIZE))
                    .font(tokens.body_font())
                    .color(with_alpha(
                        tokens.default_text_color,
                        DESCRIPTION_ALPHA * dim,
                    ))
                    .line_height(DESCRIPTION_LINE_HEIGHT)
                    .width(Length::Fill)
                    .wrapping(Wrapping::Word),
            );
        }

        Row::new()
            .width(Length::Fill)
            .padding(HEADER_PADDING)
            .align_y(alignment::Vertical::Center)
            .push(column)
            // The chevron is drawn by the group over this box, so the title
            // column cannot run under it.
            .push(Space::new().width(Length::Fixed(CHEVRON_SIZE)))
            .into()
    }

    fn widgets(&self) -> Vec<&dyn Widget<Message, Theme, Renderer>> {
        std::iter::once(self.header.as_widget())
            .chain(self.rows.iter().map(|row| row.as_widget()))
            .collect()
    }

    /// `background: root.pressed || (clickable && touch.pressed) ?
    /// setting-item-background-active : root.hovered || (clickable && touch.has-hover)
    /// ? setting-item-background-hover : setting-item-background`.
    fn background(&self, pressed: bool, hovered: bool) -> Color {
        let color = if self.collapse_disabled {
            self.tokens.setting_item_background
        } else if pressed {
            self.tokens.setting_item_background_active
        } else if hovered {
            self.tokens.setting_item_background_hover
        } else {
            self.tokens.setting_item_background
        };

        if self.collapse_disabled {
            with_alpha(color, DISABLED)
        } else {
            color
        }
    }

    /// The chevron, turned by the animation as a cached SVG image.
    ///
    /// `AppIcon` cannot turn: iced's `Transformation` has translation and scale
    /// and nothing else, and a widget's transformation is applied to the whole
    /// renderer. A `canvas::Frame` carries the rotation into the image primitive,
    /// where the renderer reuses the rasterized glyph across angles.
    fn draw_chevron(&self, renderer: &mut Renderer, header: Rectangle, angle: f32) {
        let Some(handle) = icons::svg_handle("chevron-down") else {
            return;
        };

        let bounds = Rectangle {
            x: header.x + header.width - HEADER_PADDING.right - CHEVRON_SIZE + CHEVRON_INK_INSET,
            y: header.y + (header.height - CHEVRON_SIZE) / 2.0,
            width: CHEVRON_SIZE,
            height: CHEVRON_SIZE,
        };

        let dim = if self.collapse_disabled {
            DISABLED
        } else {
            1.0
        };
        let color = with_alpha(self.tokens.default_text_color, LABEL_ALPHA * dim);

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        frame.translate(Vector::new(center.x, center.y));
        frame.rotate(Radians(angle));
        frame.translate(Vector::new(-center.x, -center.y));
        frame.draw_svg(
            Rectangle::new(Point::ORIGIN, bounds.size()),
            SvgImage::new(handle).color(color),
        );

        let geometry = frame.into_geometry();

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

/// The reset button of the header: `refresh` at 16px in a 20px box.
fn reset_button<'a, Message>(tokens: Tokens, message: Message) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    button(
        iced::widget::container(AppIcon::new(tokens, "refresh").size(RESET_ICON))
            .center(Length::Fill),
    )
    .width(Length::Fixed(RESET_SIZE))
    .height(Length::Fixed(RESET_SIZE))
    .padding(0)
    .style(move |_theme: &Theme, status| {
        let pressed = matches!(status, button::Status::Pressed);
        let hovered = matches!(status, button::Status::Hovered);
        let dim = if pressed { RESET_PRESSED } else { 1.0 };

        button::Style {
            background: Some(Background::Color(if hovered {
                with_alpha(RESET_HOVER, RESET_HOVER.a * dim)
            } else {
                Color::TRANSPARENT
            })),
            text_color: with_alpha(tokens.default_text_color, LABEL_ALPHA * dim),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RESET_RADIUS.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    })
    .on_press(message)
    .into()
}

#[derive(Debug)]
struct State {
    /// The `.slint` file's private `opened`.
    opened: bool,
    background: Fade,
    /// `border-bottom-*-radius`: `8px` while the group is closed, `0px` once it
    /// is the middle of a longer stack.
    corners: Animation<f32>,
    /// `0` folded away, `1` fully open: the content's height.
    content: Animation<f32>,
    /// `transform-rotation` in radians.
    chevron: Animation<f32>,
    /// Latched between the press and the release, so a drag away from the header
    /// cancels the toggle the way `TouchArea` does.
    pressed: bool,
    last_pointer: Option<(bool, bool)>,
    /// The last interpolated values, kept because `draw` has no `Instant`.
    painted: Painted,
    /// The last time the animated height was handed to a relayout.
    last_layout: Option<Instant>,
    /// The painted height moved since that relayout.
    layout_stale: bool,
}

#[derive(Debug)]
struct Painted {
    background: Color,
    corners: f32,
    content: f32,
    chevron: f32,
}

impl State {
    fn new(tokens: Tokens) -> Self {
        let closed = tokens.setting_item_background;

        Self {
            opened: false,
            background: Fade::new(closed),
            corners: Animation::new(GROUP_RADIUS)
                .duration(DURATION)
                .easing(CORNER_EASING),
            content: Animation::new(0.0)
                .duration(DURATION)
                .easing(CONTENT_EASING),
            chevron: Animation::new(0.0)
                .duration(DURATION)
                .easing(CHEVRON_EASING),
            pressed: false,
            last_pointer: None,
            painted: Painted {
                background: closed,
                corners: GROUP_RADIUS,
                content: 0.0,
                chevron: 0.0,
            },
            last_layout: None,
            layout_stale: false,
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for SettingCollapse<'_, Message>
where
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.tokens))
    }

    fn children(&self) -> Vec<Tree> {
        self.widgets().into_iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.widgets());
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Tree {
            state, children, ..
        } = tree;

        let width = limits.max().width;
        let limits =
            layout::Limits::new(Size::new(width, 0.0), Size::new(width, limits.max().height));

        let header = self
            .header
            .as_widget_mut()
            .layout(&mut children[0], renderer, &limits);
        let header_height = header.size().height;

        let mut nodes = Vec::with_capacity(self.rows.len() + 1);
        nodes.push(header.move_to(Point::ORIGIN));

        let mut y = header_height;

        for (row, child) in self.rows.iter_mut().zip(children[1..].iter_mut()) {
            let node = row.as_widget_mut().layout(child, renderer, &limits);
            let height = node.size().height;

            nodes.push(node.move_to(Point::new(0.0, y)));
            y += height + ROW_SPACING;
        }

        // The rows keep their own height and the group is as tall as the open
        // fraction of them; the clip in `draw` is what hides the rest.
        let natural = (y - header_height - ROW_SPACING).max(0.0);
        let open = state.downcast_ref::<State>().painted.content;
        let height = header_height + natural * open;

        layout::Node::with_children(Size::new(width, height), nodes)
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
            let header = layout.children().next().unwrap_or(layout);
            let content = content_bounds(layout.bounds(), header.bounds());

            self.header
                .as_widget_mut()
                .operate(&mut tree.children[0], header, renderer, operation);

            for ((row, child), child_layout) in self
                .rows
                .iter_mut()
                .zip(tree.children[1..].iter_mut())
                .zip(layout.children().skip(1))
            {
                if !child_layout.bounds().intersects(&content) {
                    continue;
                }

                row.as_widget_mut()
                    .operate(child, child_layout, renderer, operation);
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
        let bounds = layout.bounds();
        let header = layout.children().next().unwrap_or(layout);
        // `clickable: !root.collapse-disabled`: a disabled header never hovers.
        let interactive = !self.collapse_disabled;
        let hovered = interactive && cursor.is_over(header.bounds());

        // A press the reset button took belongs to it, not to the header.
        self.header.as_widget_mut().update(
            &mut tree.children[0],
            event,
            header,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        let captured = shell.is_event_captured();
        let content = content_bounds(bounds, header.bounds());
        let disabled_over_content = self.collapse_disabled && cursor.is_over(content);

        // The `.slint` file covers a disabled group's rows with a bare
        // `TouchArea`: the rows keep their paint and lose their pointer.
        if !disabled_over_content {
            for ((row, child), child_layout) in self
                .rows
                .iter_mut()
                .zip(tree.children[1..].iter_mut())
                .zip(layout.children().skip(1))
            {
                if !child_layout.bounds().intersects(&content) {
                    continue;
                }

                row.as_widget_mut().update(
                    child,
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

        let state = tree.state.downcast_mut::<State>();

        if disabled_over_content && matches!(event, Event::Mouse(_)) {
            shell.capture_event();
        }

        if !captured {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                    state.pressed = true;
                    shell.request_redraw();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    let toggled = state.pressed && hovered;
                    state.pressed = false;

                    if toggled {
                        state.opened = !state.opened;
                        shell.invalidate_layout();
                    }
                    shell.request_redraw();
                }
                Event::Window(window::Event::RedrawRequested(now)) => {
                    let now = *now;
                    let target_background = self.background(state.pressed, hovered);
                    let target_corners = if state.opened { 0.0 } else { GROUP_RADIUS };
                    let target_content = if state.opened { 1.0 } else { 0.0 };
                    let target_chevron = if state.opened {
                        std::f32::consts::PI
                    } else {
                        0.0
                    };

                    state.background.go(target_background, now);
                    state.corners.go_mut(target_corners, now);
                    state.content.go_mut(target_content, now);
                    state.chevron.go_mut(target_chevron, now);

                    let background_moving = state.background.is_animating(now);
                    let corners_moving = state.corners.is_animating(now);
                    let content_moving = state.content.is_animating(now);
                    let chevron_moving = state.chevron.is_animating(now);

                    let painted = Painted {
                        background: if background_moving {
                            state.background.value(now)
                        } else {
                            target_background
                        },
                        corners: if corners_moving {
                            state.corners.interpolate_with(|value| value, now)
                        } else {
                            target_corners
                        },
                        content: if content_moving {
                            state.content.interpolate_with(|value| value, now)
                        } else {
                            target_content
                        },
                        chevron: if chevron_moving {
                            state.chevron.interpolate_with(|value| value, now)
                        } else {
                            target_chevron
                        },
                    };
                    let content_changed = state.painted.content != painted.content;
                    let changed = content_changed
                        || state.painted.corners != painted.corners
                        || state.painted.background != painted.background
                        || state.painted.chevron != painted.chevron;
                    state.painted = painted;
                    state.layout_stale |= content_changed;

                    if background_moving
                        || corners_moving
                        || content_moving
                        || chevron_moving
                        || changed
                    {
                        shell.request_redraw();
                    }

                    // Only the folded rows' height changes the layout; the hover
                    // wash and chevron are paint-only. Invalidating the layout for
                    // them relaid the whole drawer on every hover frame while the
                    // list scrolled under the pointer.
                    if content_moving || state.layout_stale {
                        let due = !content_moving
                            || state
                                .last_layout
                                .is_none_or(|last| now.duration_since(last) >= LAYOUT_INTERVAL);

                        if due {
                            state.last_layout = Some(now);
                            state.layout_stale = false;
                            shell.invalidate_layout();
                        }
                    }
                }
                _ => {}
            }
        }

        let pointer = (hovered, state.pressed);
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
        let header = layout.children().next().unwrap_or(layout);

        if !self.collapse_disabled && cursor.is_over(header.bounds()) {
            return mouse::Interaction::None;
        }

        if self.collapse_disabled {
            return mouse::Interaction::default();
        }

        let content = content_bounds(layout.bounds(), header.bounds());

        for ((row, child), child_layout) in self
            .rows
            .iter()
            .zip(tree.children[1..].iter())
            .zip(layout.children().skip(1))
        {
            if !child_layout.bounds().intersects(&content) {
                continue;
            }

            let interaction =
                row.as_widget()
                    .mouse_interaction(child, child_layout, cursor, viewport, renderer);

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
        style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let header = layout.children().next().unwrap_or(layout).bounds();
        let state = tree.state.downcast_ref::<State>();
        let painted = &state.painted;

        // The header's own fill, with the corners the rows would round: a closed
        // group's header is the last row, an open one's only the first.
        renderer.fill_quad(
            iced::advanced::renderer::Quad {
                bounds: header,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius {
                        top_left: GROUP_RADIUS,
                        top_right: GROUP_RADIUS,
                        bottom_right: painted.corners,
                        bottom_left: painted.corners,
                    },
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(painted.background),
        );

        self.header.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout.children().next().unwrap_or(layout),
            cursor,
            viewport,
        );

        self.draw_chevron(renderer, header, painted.chevron);

        let content = content_bounds(bounds, header);

        if painted.content <= 0.0 || content.height <= CLOSED {
            return;
        }

        // The content fades with its height, and its visible bottom edge keeps
        // the group's 8px corners while the clip cuts through a row. The rows
        // themselves still carry `group-last`; this rounded group is what keeps
        // the shape during the transition rather than showing a raw rectangular
        // clip.
        let content_height = painted.content.clamp(0.0, 1.0);
        renderer.with_group(
            content,
            iced::advanced::renderer::Group::opacity(content_height).radius(Radius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_right: GROUP_RADIUS,
                bottom_left: GROUP_RADIUS,
            }),
            |renderer| {
                for ((row, child), child_layout) in self
                    .rows
                    .iter()
                    .zip(tree.children[1..].iter())
                    .zip(layout.children().skip(1))
                {
                    row.as_widget().draw(
                        child,
                        renderer,
                        theme,
                        style,
                        child_layout,
                        cursor,
                        viewport,
                    );
                }
            },
        );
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
        let header = children.first().copied().unwrap_or(layout);
        let content = content_bounds(layout.bounds(), header.bounds());
        let mut tree_children = tree.children.iter_mut();
        let mut overlays = Vec::new();

        if let Some(header_tree) = tree_children.next()
            && let Some(overlay) = self.header.as_widget_mut().overlay(
                header_tree,
                header,
                renderer,
                viewport,
                translation,
            )
        {
            overlays.push(overlay);
        }

        for (row, child_tree, child) in self
            .rows
            .iter_mut()
            .zip(tree_children)
            .zip(children.iter().skip(1))
            .map(|((row, child_tree), child)| (row, child_tree, *child))
        {
            if !child.bounds().intersects(&content) {
                continue;
            }

            if let Some(overlay) =
                row.as_widget_mut()
                    .overlay(child_tree, child, renderer, viewport, translation)
            {
                overlays.push(overlay);
            }
        }

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, Message> From<SettingCollapse<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(collapse: SettingCollapse<'a, Message>) -> Self {
        Self::new(collapse)
    }
}

/// The box the rows are drawn in: everything under the header, which is as tall as
/// the open fraction of the rows.
fn content_bounds(bounds: Rectangle, header: Rectangle) -> Rectangle {
    Rectangle {
        x: bounds.x,
        y: header.y + header.height,
        width: bounds.width,
        height: (bounds.height - header.height).max(0.0),
    }
}

/// One value the `.slint` file `animate`s between colours.
#[derive(Debug)]
struct Fade {
    from: Color,
    to: Color,
    /// `0` at `from`, `1` at `to`.
    progress: Animation<f32>,
}

impl Fade {
    fn new(color: Color) -> Self {
        Self {
            from: color,
            to: color,
            progress: Animation::new(0.0).duration(BACKGROUND_DURATION),
        }
    }

    /// Starts a fade towards `color` unless it is already the destination. A
    /// fresh [`Animation`] restarts from the colour on screen, so re-hovering
    /// mid-fade continues from what the pointer last saw.
    fn go(&mut self, color: Color, now: Instant) {
        if color == self.to {
            return;
        }

        self.from = self.value(now);
        self.to = color;
        self.progress = Animation::new(0.0).duration(BACKGROUND_DURATION);
        self.progress.go_mut(1.0, now);
    }

    fn value(&self, now: Instant) -> Color {
        mix(
            self.from,
            self.to,
            self.progress.interpolate_with(|value| value, now),
        )
    }

    fn is_animating(&self, now: Instant) -> bool {
        self.progress.is_animating(now)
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

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

/// CSS `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`.
fn css_ease(x: f32) -> f32 {
    cubic_bezier(x, (0.25, 0.1), (0.25, 1.0))
}

/// CSS `ease-in-out`: `cubic-bezier(0.42, 0, 0.58, 1)`.
fn css_ease_in_out(x: f32) -> f32 {
    cubic_bezier(x, (0.42, 0.0), (0.58, 1.0))
}

/// `cubic-bezier(0.215, 0.61, 0.355, 1)`, CSS `ease-out-cubic`.
fn ease_out_cubic(x: f32) -> f32 {
    cubic_bezier(x, (0.215, 0.61), (0.355, 1.0))
}

/// Solves a cubic bézier for a time fraction the way a browser does: the curve is
/// parametric as `(x(t), y(t))`, so inverting `x(t) = x` by bisection and reading
/// `y(t)` gives the eased value.
fn cubic_bezier(x: f32, control1: (f32, f32), control2: (f32, f32)) -> f32 {
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if curve(mid, control1.0, control2.0) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    curve((low + high) / 2.0, control1.1, control2.1)
}

fn curve(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;

    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collapse<'a>() -> SettingCollapse<'a, ()> {
        SettingCollapse::new(Tokens::default(), "Advanced")
    }

    #[test]
    fn a_group_starts_closed_with_a_rounded_header() {
        let state = State::new(Tokens::default());

        assert!(!state.opened);
        assert_eq!(state.painted.corners, GROUP_RADIUS);
        assert_eq!(state.painted.content, 0.0);
        assert_eq!(state.painted.chevron, 0.0);
    }

    /// A closed header is the group's last row, so all four corners round; an open
    /// one passes the bottom pair to its rows.
    #[test]
    fn the_header_corners_are_the_closed_groups_last_row() {
        let tokens = Tokens::default();
        let collapse = collapse();

        assert_eq!(
            collapse.background(false, false),
            tokens.setting_item_background
        );
        assert_eq!(
            collapse.background(false, true),
            tokens.setting_item_background_hover
        );
        assert_eq!(
            collapse.background(true, true),
            tokens.setting_item_background_active
        );
        assert_eq!(GROUP_RADIUS, 8.0);
    }

    /// `opacity: 0.6` on a disabled group: the colours carry it, and the header
    /// stops hovering.
    #[test]
    fn a_disabled_group_dims_the_header_and_ignores_the_pointer() {
        let tokens = Tokens::default();
        let collapse = collapse().collapse_disabled(true);

        assert_eq!(
            collapse.background(false, false),
            with_alpha(tokens.setting_item_background, DISABLED)
        );
        assert_eq!(
            collapse.background(false, true),
            with_alpha(tokens.setting_item_background, DISABLED)
        );
    }

    #[test]
    fn the_reset_button_exists_only_while_the_group_is_enabled() {
        let resetable = collapse().resetable(true);

        assert!(resetable.resetable);
        assert!(resetable.on_reset.is_none());

        let dimmed = collapse().resetable(true).collapse_disabled(true);

        assert!(dimmed.collapse_disabled);
    }

    /// The header's fill fades from the colour on screen to the one the pointer
    /// asks for, and a fade already aimed at its destination does not restart.
    #[test]
    fn the_fill_fades_to_its_destination_and_stays_there() {
        let tokens = Tokens::default();
        let mut fade = Fade::new(tokens.setting_item_background);
        let now = Instant::now();

        assert!(!fade.is_animating(now));
        assert_eq!(fade.value(now), tokens.setting_item_background);

        fade.go(tokens.setting_item_background_hover, now);

        assert!(fade.is_animating(now));
        assert_eq!(fade.value(now), tokens.setting_item_background);
        assert_eq!(
            fade.value(now + BACKGROUND_DURATION),
            tokens.setting_item_background_hover
        );

        fade.go(tokens.setting_item_background_hover, now);
        assert!(!fade.is_animating(now + BACKGROUND_DURATION));
    }

    /// `cubic-bezier(0.215, 0.61, 0.355, 1)` leaves the origin fast; `ease` and
    /// `ease-in-out` are the two other curves the file names.
    #[test]
    fn each_track_has_its_own_curve() {
        for curve in [css_ease, css_ease_in_out, ease_out_cubic] {
            assert!(curve(0.0).abs() < 1e-4);
            assert!((curve(1.0) - 1.0).abs() < 1e-4);
        }

        assert!(ease_out_cubic(0.25) > css_ease_in_out(0.25));
    }

    /// The four tracks: the fill fades in 50ms, everything else in 200ms.
    #[test]
    fn the_fill_fades_more_quickly_than_the_rest() {
        assert_eq!(BACKGROUND_DURATION, Duration::from_millis(50));
        assert_eq!(DURATION, Duration::from_millis(200));
        assert_eq!(CHEVRON_SIZE, 17.0);
        assert_eq!(ROW_SPACING, 1.0);
    }

    #[test]
    fn a_group_fills_the_width_it_is_given() {
        let element: Element<'_, (), Theme, iced::Renderer> = collapse().into();

        assert_eq!(element.as_widget().size().width, Length::Fill);
        assert_eq!(element.as_widget().size().height, Length::Shrink);
    }
}
