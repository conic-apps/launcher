// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/instances-list.slint`: the grouped instance list the game
//! screen is built around.
//!
//! [`InstancesList`] composes the [`InstancesListToolBar`] pinned over the top
//! right, the empty state and [`InstanceListContent`], whose view is a custom
//! list viewport. A row is an [`InstanceListCard`] or an [`InstanceGroupRow`]
//! with the geometry Rust computed for it.
//!
//! The viewport owns what Slint's `InstancesList` owned:
//!
//! * Rows are placed at the model's `row-y` and their own `flip` flag. A reorder
//!   glides on the 400ms `ease-out-quint` FLIP, a collapse on the 300ms cubic
//!   curve; the rail x follows the animated y. A collapsed group's cards stay in
//!   the model at their open positions and fade to zero in place.
//! * The entrance is the `.slint` ladder: the list jumps to the current row,
//!   captures that top, then plays `intro-dx` 40px / opacity over 300ms
//!   `ease-out-quart` at 165ms plus 30ms per row in the viewport; rows added
//!   later play `appear-dx` 24px / opacity after the 50ms reveal delay.
//! * The smooth scroll (`lerp: 0.16` per 60Hz frame, `wheel-step: 2`, trackpad
//!   pixels applied directly), the collapse/expand locks (`settling`,
//!   `toggle-locked`), the Alt-wheel selection step, selection centring and the
//!   opened-group scroll all live in the same widget state.
//! * The scrollbar is the `.slint` one: a 6px track inset from the top and
//!   bottom, a thumb that widens from 8px to 10px and scales to 90% while
//!   dragged, and the intro fade/slide.
//!
//! The frame shapes, fills and interaction states stay with each row: the card's
//! hover, press, current nudge/scale and background fade, and the group's hover
//! and chevron turn.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg::{Renderer as _, Svg as SvgImage};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::font::Weight;
use iced::keyboard::{self, Modifiers};
use iced::time::Instant;
use iced::widget::text::Wrapping;
use iced::widget::{Row, Stack, column, container, image, space, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Point, Radians, Rectangle, Shadow, Size, Theme, Transformation, Vector, mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::components::AppIcon;
use crate::graphics::icons;
use crate::graphics::widgets::Animate;
use crate::graphics::widgets::ease::EASE as CSS_EASE;

use super::instance_list_tool_bar::{self, InstancesListToolBar};

/// `width: 480px`, on both rows.
const ROW_WIDTH: f32 = 480.0;

/// `InstanceListCard`'s `height: 56px` and `InstanceGroupRow`'s `height: 40px`.
const CARD_HEIGHT: f32 = 56.0;
const GROUP_HEIGHT: f32 = 40.0;

/// Both rows' `y: 2px`, applied by the content.
const ROW_TOP: f32 = 2.0;

/// The outer frame's `ArcTo` radii, 8px on both rows.
const FRAME_RADIUS: f32 = 8.0;

/// The content card's and the group card's `border-radius: 6px`.
const CONTENT_RADIUS: f32 = 6.0;

/// `InstanceListCard`'s content card at `x: 16px`, and `InstanceGroupRow`'s at
/// `x: 20px`.
pub const CARD_LEFT: f32 = 16.0;
const GROUP_LEFT: f32 = 20.0;

/// The frame's 1px above, below and to the right of both content cards.
const FRAME_EDGE: f32 = 1.0;
const FRAME_RIGHT: f32 = 3.0;

/// `Theme.lavender`/`Theme.surface-1` at `with-alpha(0.85)`, and the group's
/// `accent.with-alpha(0.8)`.
const FRAME_ALPHA: f32 = 0.85;
const GROUP_FRAME_ALPHA: f32 = 0.8;

/// `Theme.surface-0`'s three alphas on the content card.
const CONTENT_ALPHA: f32 = 0.4;
const CONTENT_HOVER_ALPHA: f32 = 0.8;

/// `Theme.default-text-color.transparentize(0.1)`, on the card's name, the
/// group's title and the last-played value.
const LABEL_ALPHA: f32 = 0.9;

/// The name's `font-size: 15.2px`.
const NAME_SIZE: f32 = 15.2;

/// The name's `x: 16px + 16px` and `y: 8px`, measured from the row's own box.
const TEXT_INSET: f32 = 16.0;
const NAME_TOP: f32 = 8.0;

/// The details' `y: 27px` and `height: 14px`.
const DETAILS_TOP: f32 = 27.0;
const DETAILS_HEIGHT: f32 = 14.0;

/// The details' `width: parent.width - 48px`, which leaves 13px of the content
/// card after the 32px it starts at.
const DETAILS_RIGHT: f32 = 13.0;

/// The details' and the group title row's `spacing: 8px`.
const DETAILS_SPACING: f32 = 8.0;

/// The tag's and the count badge's `font-size: 10px`.
const TAG_SIZE: f32 = 10.0;

/// `height: 13px` on both pills, and `border-radius: 100px`.
const TAG_HEIGHT: f32 = 13.0;
const TAG_RADIUS: f32 = 100.0;

/// Half of the `12px` both pills add around their text.
const TAG_PADDING: f32 = 6.0;

/// `font-size: 10px` on the last-played line.
const TIME_SIZE: f32 = 10.0;

/// `Theme.default-text-color.with-alpha(0.509)` on the line's label.
const TIME_LABEL_ALPHA: f32 = 0.509;

/// `Image { x: 100px }`: the picture starts 100px into the row, which is 84px
/// into the content card it is clipped by.
const BACKGROUND_INSET: f32 = 100.0 - CARD_LEFT;

/// `transform-scale-x/y` of the card the list is on.
const CURRENT_SCALE: f32 = 1.03;

/// `transform-scale-x/y` of a non-current card while pressed.
const PRESSED_SCALE: f32 = 0.99;

/// `current-shift`: the current card's `x` nudge.
const CURRENT_SHIFT: f32 = -20.0;

/// `card-left`, and `group-left` 40px to its left.
pub const CONTENT_CARD_LEFT: f32 = 200.0;
pub const CONTENT_GROUP_LEFT: f32 = 160.0;

/// `rail-offset`: how far a row is pulled left at the viewport's centre.
const RAIL_OFFSET: f32 = 160.0;

/// A row's entrance offsets: `intro-dx` while `GameIntro.played` is false, and
/// `appear-dx` while the row has not been revealed.
const INTRO_DX: f32 = 40.0;
const APPEAR_DX: f32 = 24.0;

/// The entrance ladder: cards start 165ms in, staggered 30ms per card row over
/// the rows the viewport holds.
const INTRO_CARD_DELAY: u64 = 165;
const INTRO_STAGGER: u64 = 30;
const INTRO_ROW_PITCH: f32 = 58.0;
const INTRO_DURATION: u64 = 300;

/// `InstanceGroupRow`'s `AppIcon { size: 14px }`, at `x: 4px`.
const GROUP_CHEVRON: f32 = 14.0;
const GROUP_CHEVRON_LEFT: f32 = 4.0;

/// The group title row's `x: 20px + 16px`, `height: 14px` and `font-size: 14px`.
const GROUP_TITLE_LEFT: f32 = 36.0;
const GROUP_TITLE_HEIGHT: f32 = 14.0;
const GROUP_TITLE_SIZE: f32 = 14.0;

/// The placeholder's `AppIcon { name: "about"; size: 64px }`, the two gaps around
/// it and its `width: 380px`.
const PLACEHOLDER_ICON: f32 = 64.0;
const PLACEHOLDER_ICON_GAP: f32 = 12.0;
const PLACEHOLDER_TEXT_GAP: f32 = 8.0;
const PLACEHOLDER_WIDTH: f32 = 380.0;

/// The placeholder's two `font-size`s.
const PLACEHOLDER_TITLE_SIZE: f32 = 16.0;
const PLACEHOLDER_HINT_SIZE: f32 = 14.0;

/// The `.slint` root's 680px width and the 320px it hangs past the window's
/// right edge.
const ROOT_WIDTH: f32 = 680.0;
const OVERHANG: f32 = 320.0;
/// The visible slice of the list inside the window.
const VIEWPORT_WIDTH: f32 = ROOT_WIDTH - OVERHANG;

/// The toolbar's `y: 8px`.
const TOOL_BAR_TOP: f32 = 8.0;

/// `scrollbar-top: 8px + 112px + 6px`, the toolbar's height and its gap.
const SCROLLBAR_TOP: f32 = 8.0 + 112.0 + 6.0;

/// `scrollbar-bottom: 56px + 4px`, the footer's height and its gap.
const SCROLLBAR_BOTTOM: f32 = 56.0 + 4.0;

/// `scrollbar-right: 8px`, `scrollbar-width: 6px`, and the thumb's rest, hot
/// and minimum sizes.
const SCROLLBAR_RIGHT: f32 = 8.0;
const SCROLLBAR_WIDTH: f32 = 6.0;
const THUMB_REST: f32 = 8.0;
const THUMB_HOT: f32 = 10.0;
const THUMB_MIN: f32 = 32.0;
const THUMB_OPACITY_REST: f32 = 0.35;
const THUMB_OPACITY_HOT: f32 = 0.55;

/// `group-scroll-top: 8px + 112px + 6px`, where an opened group's header lands.
const GROUP_SCROLL_TOP: f32 = SCROLLBAR_TOP;

/// The scroll glide's fraction per 60Hz frame, its wheel multiplier and the
/// reveal delay for rows added after the first layout.
const SCROLL_LERP: f32 = 0.16;
const WHEEL_STEP: f32 = 2.0;
const REVEAL_DELAY: u64 = 50;
const APPEAR_DURATION: u64 = 300;
const FLIP_DURATION: u64 = 400;
const COLLAPSE_DURATION: u64 = 300;
const ROW_FADE_DURATION: u64 = 300;
const SCROLLBAR_INTRO_DELAY: u64 = 50;
const SCROLLBAR_INTRO_DURATION: u64 = 300;
const SCROLLBAR_HOT_DURATION: u64 = 160;
const SCROLLBAR_PRESS_DURATION: u64 = 120;

/// The messages this list reports.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `move-selection(direction)`, which Alt/Option + wheel raises.
    MoveSelection(i32),
    /// `group-clicked(key)`.
    GroupClicked(String),
    /// `card-clicked(key)`.
    CardClicked(String),
    /// `card-right-clicked(key, x, y)`: the menu opens on that card at the
    /// pointer without selecting it.
    CardRightClicked { key: String, x: f32, y: f32 },
    /// The list's `clicked => { FocusManager.clear() }`.
    FocusCleared,
    /// The toolbar's own.
    ToolBar(instance_list_tool_bar::Message),
}

/// `InstanceListContent.accent` and `GameLoader.accent`: the colour a row's tag,
/// count badge and frame take. A group is keyed by its own kind (`starred`), an
/// instance by its lower-case loader key.
pub fn accent(tokens: Tokens, key: &str) -> Color {
    match key {
        "starred" => tokens.yellow,
        "quilt" => tokens.mauve,
        "fabric" => tokens.yellow,
        "neoforge" => tokens.peach,
        "forge" => tokens.blue,
        "vanilla" => tokens.green,
        _ => tokens.lavender,
    }
}

/// One instance card: the frame carrying the state colour, the content card
/// inset into it, the loader tag and the last-played line.
pub struct InstanceListCard<'a> {
    name: &'a str,
    loader: &'a str,
    accent: Color,
    last_played: &'a str,
    last_played_label: &'a str,
    current: bool,
    background: Option<image::Handle>,
    on_clicked: Option<Message>,
    on_right_clicked: Option<String>,
}

impl<'a> InstanceListCard<'a> {
    /// The `.slint` component's defaults: an empty name, loader and time, no
    /// accent, not current and no picture.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            loader: "",
            accent: Color::TRANSPARENT,
            last_played: "",
            last_played_label: "",
            current: false,
            background: None,
            on_clicked: None,
            on_right_clicked: None,
        }
    }

    /// `item.loader`: the tag's text, which Rust fills with `Vanilla` for an
    /// instance with no mod loader.
    pub fn loader(mut self, loader: &'a str) -> Self {
        self.loader = loader;
        self
    }

    /// `accent`: the tag's and the frame's colour, from [`accent`].
    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }

    /// `GameTime.last-played(…)`, formatted by the caller.
    pub fn last_played(mut self, last_played: &'a str) -> Self {
        self.last_played = last_played;
        self
    }

    /// `@tr("Last played: ")`.
    pub fn last_played_label(mut self, last_played_label: &'a str) -> Self {
        self.last_played_label = last_played_label;
        self
    }

    /// `item.current`: the list is on this instance.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// `item.background`, drawn once it is there: `has-background` is what
    /// `background.width > 0` would report.
    pub fn background(mut self, background: image::Handle) -> Self {
        self.background = Some(background);
        self
    }

    /// `clicked`.
    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    /// `right-clicked`, which reports the card's key and the pointer position.
    pub fn on_right_clicked(mut self, key: impl Into<String>) -> Self {
        self.on_right_clicked = Some(key.into());
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        Element::new(CardWidget {
            tokens,
            current: self.current,
            child: self.content(tokens),
            on_clicked: self.on_clicked.clone(),
            on_right_clicked: self.on_right_clicked.clone(),
        })
    }

    /// The content card's children: the picture, the name and the details. The
    /// card's own fill and the punched-out frame are painted by [`CardWidget`],
    /// so a translucent content card lets the background through where the
    /// `.slint` path punches the frame out.
    fn content(&self, tokens: Tokens) -> Element<'a, Message> {
        let target = if self.background.is_some() { 1.0 } else { 0.0 };
        let picture: Element<'a, Message> = match &self.background {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                // iced's rounded clip is rectangular, so the picture carries the
                // corners the content card would have clipped it to.
                .border_radius(Radius {
                    top_right: CONTENT_RADIUS,
                    bottom_right: CONTENT_RADIUS,
                    ..Radius::default()
                })
                .into(),
            None => space().width(Length::Fill).height(Length::Fill).into(),
        };

        let picture = container(picture)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: BACKGROUND_INSET,
            });

        // `opacity: has-background && background.width > 0 ? 1 : 0; animate
        // opacity { 200ms; ease-out }`: `Animate` starts at rest when the picture
        // is already there and fades it in when it lands later.
        let picture = Animate::new(picture, target)
            .duration(std::time::Duration::from_millis(200))
            .easing(Easing::Custom(css_ease_out));

        Stack::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .push(picture)
            .push(self.name_layer(tokens))
            .push(self.details_layer(tokens))
            .into()
    }

    /// `Text { x: 32px; y: 8px }`.
    fn name_layer(&self, tokens: Tokens) -> Element<'a, Message> {
        container(
            text(self.name)
                .size(Pixels(NAME_SIZE))
                .font(tokens.body_font())
                .color(alpha(tokens.default_text_color, LABEL_ALPHA))
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: NAME_TOP - FRAME_EDGE,
            right: TEXT_INSET,
            bottom: 0.0,
            left: TEXT_INSET,
        })
        .into()
    }

    /// `details := HorizontalLayout { x: 32px; y: 27px; width: parent.width -
    /// 48px; spacing: 8px }`.
    fn details_layer(&self, tokens: Tokens) -> Element<'a, Message> {
        let accent = self.accent;

        let tag = container(
            text(self.loader)
                .size(Pixels(TAG_SIZE))
                // 700 falls out of the merged face into the fallback family;
                // 600 stays on Comfortaa Nunito at the boldest usable weight.
                .font(Font {
                    weight: Weight::Semibold,
                    ..tokens.body_font()
                })
                .color(tokens.text_inverse),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: TAG_PADDING,
            bottom: 0.0,
            left: TAG_PADDING,
        })
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| filled(accent, TAG_RADIUS));

        // No `spacing` on the last-played pair: the label's trailing space is the
        // only separator.
        let time = Row::new()
            .spacing(0.0)
            .align_y(Alignment::Center)
            .push(detail_text(
                tokens,
                self.last_played_label,
                Weight::Light,
                TIME_LABEL_ALPHA,
            ))
            .push(detail_text(
                tokens,
                self.last_played,
                Weight::Medium,
                LABEL_ALPHA,
            ));

        let details = Row::new()
            .spacing(DETAILS_SPACING)
            .height(Length::Fixed(DETAILS_HEIGHT))
            .align_y(Alignment::Center)
            .push(tag)
            .push(time);

        container(details)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: DETAILS_TOP - FRAME_EDGE,
                right: DETAILS_RIGHT,
                bottom: 0.0,
                left: TEXT_INSET,
            })
            .into()
    }
}

/// The card's box, its frame ring and its interaction state.
struct CardWidget<'a> {
    tokens: Tokens,
    current: bool,
    child: Element<'a, Message>,
    on_clicked: Option<Message>,
    on_right_clicked: Option<String>,
}

#[derive(Debug)]
struct CardState {
    hovered: bool,
    pressed: bool,
    scale: Animation<f32>,
    shift: Animation<f32>,
    scale_value: f32,
    shift_value: f32,
    scale_target: f32,
    shift_target: f32,
}

impl CardState {
    fn new(current: bool) -> Self {
        let scale = if current { CURRENT_SCALE } else { 1.0 };
        let shift = if current { CURRENT_SHIFT } else { 0.0 };

        Self {
            hovered: false,
            pressed: false,
            scale: Animation::new(scale)
                .duration(std::time::Duration::from_millis(100))
                .easing(Easing::Linear),
            shift: Animation::new(shift)
                .duration(std::time::Duration::from_millis(200))
                .easing(CSS_EASE),
            scale_value: scale,
            shift_value: shift,
            scale_target: scale,
            shift_target: shift,
        }
    }

    fn hit_bounds(&self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            x: bounds.x + self.shift_value,
            y: bounds.y,
            ..bounds
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for CardWidget<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(ROW_WIDTH), Length::Fixed(CARD_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<CardState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(CardState::new(self.current))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.child));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let size = Size::new(ROW_WIDTH, CARD_HEIGHT);
        let content = Size::new(
            ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
            CARD_HEIGHT - 2.0 * FRAME_EDGE,
        );
        let child = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(content, content),
        );

        layout::Node::with_children(size, vec![child.move_to(Point::new(CARD_LEFT, FRAME_EDGE))])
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
            if let Some(child) = layout.children().next() {
                self.child.as_widget_mut().operate(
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<CardState>();
        let hit = state.hit_bounds(bounds);
        let hovered = cursor.is_over(hit);

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    shell.request_redraw();

                    if hovered && let Some(message) = self.on_clicked.clone() {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) if hovered => {
                if let Some(key) = self.on_right_clicked.clone()
                    && let Some(position) = cursor.position()
                {
                    shell.publish(Message::CardRightClicked {
                        key,
                        x: position.x,
                        y: position.y,
                    });
                }

                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let scale = if state.pressed && !self.current {
                    PRESSED_SCALE
                } else if self.current {
                    CURRENT_SCALE
                } else {
                    1.0
                };
                let shift = if self.current { CURRENT_SHIFT } else { 0.0 };
                let now = *now;

                if state.scale_target != scale {
                    state.scale_target = scale;
                    state.scale.go_mut(scale, now);
                }
                if state.shift_target != shift {
                    state.shift_target = shift;
                    state.shift.go_mut(shift, now);
                }

                state.scale_value = state.scale.interpolate_with(|value| value, now);
                state.shift_value = state.shift.interpolate_with(|value| value, now);

                if state.scale.is_animating(now) || state.shift.is_animating(now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        if let Some(child) = layout.children().next() {
            self.child.as_widget_mut().update(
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
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<CardState>();
        let tokens = self.tokens;

        let frame_color = if self.current {
            alpha(tokens.lavender, FRAME_ALPHA)
        } else {
            alpha(tokens.surface_1, FRAME_ALPHA)
        };
        let content_color = if state.pressed && !self.current {
            tokens.surface_0
        } else if state.hovered && !self.current {
            alpha(tokens.surface_0, CONTENT_HOVER_ALPHA)
        } else {
            alpha(tokens.surface_0, CONTENT_ALPHA)
        };

        let center = bounds.center();
        let transformation = Transformation::translate(center.x + state.shift_value, center.y)
            * Transformation::scale(state.scale_value)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                let ring_size = bounds.size();
                let ring_bounds = Rectangle::new(Point::ORIGIN, ring_size);
                let ring = SvgImage::new(ring_handle(
                    FRAME_RADIUS,
                    Point::new(CARD_LEFT, FRAME_EDGE),
                    Size::new(
                        ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
                        CARD_HEIGHT - 2.0 * FRAME_EDGE,
                    ),
                    CONTENT_RADIUS,
                    ring_size,
                ))
                .color(frame_color);
                renderer.draw_svg(ring, ring_bounds, ring_bounds);
            });

            let content = Rectangle {
                x: bounds.x + CARD_LEFT,
                y: bounds.y + FRAME_EDGE,
                width: ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
                height: CARD_HEIGHT - 2.0 * FRAME_EDGE,
            };

            renderer.fill_quad(
                renderer::Quad {
                    bounds: content,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: Radius::from(CONTENT_RADIUS),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(content_color),
            );

            if let Some(child) = layout.children().next() {
                self.child.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child,
                    cursor,
                    viewport,
                );
            }
        });
    }
}

/// A group header: the accent bar, the collapse chevron, the title and the count
/// badge.
pub struct InstanceGroupRow<'a> {
    title: &'a str,
    count: i32,
    accent: Color,
    collapsed: bool,
    locked_until: Option<Instant>,
    on_clicked: Option<Message>,
}

impl<'a> InstanceGroupRow<'a> {
    /// The `.slint` component's defaults: an empty title and count, an expanded
    /// group and no accent.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            count: 0,
            accent: Color::TRANSPARENT,
            collapsed: false,
            locked_until: None,
            on_clicked: None,
        }
    }

    /// `item.count`.
    pub fn count(mut self, count: i32) -> Self {
        self.count = count;
        self
    }

    /// `accent`: the group's key colour, from [`accent`].
    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }

    /// `item.collapsed`: the chevron points at the group while it is open.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// The global toggle lock: a second header press before the collapse/expand
    /// animation settles is ignored.
    pub fn locked_until(mut self, locked_until: Option<Instant>) -> Self {
        self.locked_until = locked_until;
        self
    }

    /// `clicked`.
    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        Element::new(GroupWidget {
            tokens,
            accent: self.accent,
            collapsed: self.collapsed,
            locked_until: self.locked_until,
            child: self.content(tokens),
            on_clicked: self.on_clicked.clone(),
        })
    }

    /// The card's title row, over the fill [`GroupWidget`] paints.
    fn content(&self, tokens: Tokens) -> Element<'a, Message> {
        let accent = self.accent;

        let badge = container(
            text(self.count.to_string())
                .size(Pixels(TAG_SIZE))
                .font(Font {
                    weight: Weight::Medium,
                    ..tokens.body_font()
                })
                .color(tokens.text_inverse),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: TAG_PADDING,
            bottom: 0.0,
            left: TAG_PADDING,
        })
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| filled(accent, TAG_RADIUS));

        let title = Row::new()
            .spacing(DETAILS_SPACING)
            .height(Length::Fixed(GROUP_TITLE_HEIGHT))
            .align_y(Alignment::Center)
            .push(
                text(self.title)
                    .size(Pixels(GROUP_TITLE_SIZE))
                    .font(tokens.body_font())
                    .color(alpha(tokens.default_text_color, LABEL_ALPHA))
                    .wrapping(Wrapping::None),
            )
            .push(badge);

        container(title)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: GROUP_TITLE_LEFT - GROUP_LEFT,
            })
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }
}

/// The group row's box, its frame ring, its hover fill and its turning chevron.
struct GroupWidget<'a> {
    tokens: Tokens,
    accent: Color,
    collapsed: bool,
    locked_until: Option<Instant>,
    child: Element<'a, Message>,
    on_clicked: Option<Message>,
}

#[derive(Debug)]
struct GroupState {
    hovered: bool,
    pressed: bool,
    hover: Animation<f32>,
    chevron: Animation<f32>,
    hover_value: f32,
    chevron_value: f32,
    hover_target: f32,
    chevron_target: f32,
}

impl GroupState {
    fn new(collapsed: bool) -> Self {
        let chevron = if collapsed { 0.0 } else { 1.0 };

        Self {
            hovered: false,
            pressed: false,
            hover: Animation::new(0.0)
                .duration(std::time::Duration::from_millis(200))
                .easing(Easing::Linear),
            chevron: Animation::new(chevron)
                .duration(std::time::Duration::from_millis(200))
                .easing(CSS_EASE),
            hover_value: 0.0,
            chevron_value: chevron,
            hover_target: 0.0,
            chevron_target: chevron,
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for GroupWidget<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(ROW_WIDTH), Length::Fixed(GROUP_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<GroupState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(GroupState::new(self.collapsed))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.child));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let size = Size::new(ROW_WIDTH, GROUP_HEIGHT);
        let content = Size::new(
            ROW_WIDTH - GROUP_LEFT - FRAME_RIGHT,
            GROUP_HEIGHT - 2.0 * FRAME_EDGE,
        );
        let child = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(content, content),
        );

        layout::Node::with_children(
            size,
            vec![child.move_to(Point::new(GROUP_LEFT, FRAME_EDGE))],
        )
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
            if let Some(child) = layout.children().next() {
                self.child.as_widget_mut().operate(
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<GroupState>();
        let hovered = cursor.is_over(bounds);

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    shell.request_redraw();

                    let locked = self
                        .locked_until
                        .is_some_and(|until| Instant::now() < until);
                    if hovered
                        && !locked
                        && let Some(message) = self.on_clicked.clone()
                    {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let hover = f32::from(state.hovered);
                let chevron = if self.collapsed { 0.0 } else { 1.0 };
                let now = *now;

                if state.hover_target != hover {
                    state.hover_target = hover;
                    state.hover.go_mut(hover, now);
                }
                if state.chevron_target != chevron {
                    state.chevron_target = chevron;
                    state.chevron.go_mut(chevron, now);
                }

                state.hover_value = state.hover.interpolate_with(|value| value, now);
                state.chevron_value = state.chevron.interpolate_with(|value| value, now);

                if state.hover.is_animating(now) || state.chevron.is_animating(now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        if let Some(child) = layout.children().next() {
            self.child.as_widget_mut().update(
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
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<GroupState>();
        let tokens = self.tokens;

        let ring_color = alpha(self.accent, GROUP_FRAME_ALPHA);

        let rest = alpha(tokens.surface_0, CONTENT_ALPHA);
        let hover = alpha(tokens.surface_0, CONTENT_HOVER_ALPHA);
        let fill = mix_color(rest, hover, state.hover_value);

        let chevron_color = tokens.text_inverse;
        let chevron_angle = state.chevron_value * std::f32::consts::FRAC_PI_2;

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            let ring_size = bounds.size();
            let ring_bounds = Rectangle::new(Point::ORIGIN, ring_size);
            let ring = SvgImage::new(ring_handle(
                FRAME_RADIUS,
                Point::new(GROUP_LEFT, FRAME_EDGE),
                Size::new(
                    ROW_WIDTH - GROUP_LEFT - FRAME_RIGHT,
                    GROUP_HEIGHT - 2.0 * FRAME_EDGE,
                ),
                CONTENT_RADIUS,
                ring_size,
            ))
            .color(ring_color);
            renderer.draw_svg(ring, ring_bounds, ring_bounds);

            let content = Rectangle {
                x: GROUP_LEFT,
                y: FRAME_EDGE,
                width: ROW_WIDTH - GROUP_LEFT - FRAME_RIGHT,
                height: GROUP_HEIGHT - 2.0 * FRAME_EDGE,
            };

            renderer.fill_quad(
                renderer::Quad {
                    bounds: content,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: Radius::from(CONTENT_RADIUS),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(fill),
            );

            if let Some(handle) = icons::svg_handle("chevron-forward") {
                let chevron_bounds = Rectangle::new(
                    Point::new(GROUP_CHEVRON_LEFT, (GROUP_HEIGHT - GROUP_CHEVRON) / 2.0),
                    Size::new(GROUP_CHEVRON, GROUP_CHEVRON),
                );
                let chevron = SvgImage::new(handle)
                    .color(chevron_color)
                    .rotation(Radians(chevron_angle));
                renderer.draw_svg(chevron, chevron_bounds, chevron_bounds);
            }
        });

        if let Some(child) = layout.children().next() {
            self.child.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RingKey {
    width: u32,
    height: u32,
    outer_radius: u32,
    inner_x: u32,
    inner_y: u32,
    inner_width: u32,
    inner_height: u32,
    inner_radius: u32,
}

fn ring_handle(
    outer_radius: f32,
    inner_pos: Point,
    inner_size: Size,
    inner_radius: f32,
    size: Size,
) -> iced::advanced::svg::Handle {
    static RINGS: OnceLock<Mutex<HashMap<RingKey, iced::advanced::svg::Handle>>> = OnceLock::new();

    let key = RingKey {
        width: size.width.to_bits(),
        height: size.height.to_bits(),
        outer_radius: outer_radius.to_bits(),
        inner_x: inner_pos.x.to_bits(),
        inner_y: inner_pos.y.to_bits(),
        inner_width: inner_size.width.to_bits(),
        inner_height: inner_size.height.to_bits(),
        inner_radius: inner_radius.to_bits(),
    };

    let rings = RINGS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut rings = rings.lock().expect("Lock ring handles");
    if let Some(handle) = rings.get(&key) {
        return handle.clone();
    }

    let mut path = String::new();
    rounded_rect_path(&mut path, 0.0, 0.0, size.width, size.height, outer_radius);
    rounded_rect_path(
        &mut path,
        inner_pos.x,
        inner_pos.y,
        inner_size.width,
        inner_size.height,
        inner_radius,
    );

    let markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">\
         <path d=\"{path}\" fill=\"currentColor\" fill-rule=\"evenodd\"/></svg>",
        w = size.width,
        h = size.height,
    );
    let handle = iced::advanced::svg::Handle::from_memory(markup.into_bytes());
    let _ = rings.insert(key, handle.clone());
    handle
}

fn rounded_rect_path(out: &mut String, x: f32, y: f32, w: f32, h: f32, radius: f32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }

    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    if r <= 0.0 {
        let _ = write!(out, "M {} {} H {} V {} H {} Z ", x, y, x + w, y + h, x);
        return;
    }

    let _ = write!(
        out,
        "M {} {} H {} A {} {} 0 0 1 {} {} V {} A {} {} 0 0 1 {} {} H {} A {} {} 0 0 1 {} {} V {} A {} {} 0 0 1 {} {} Z ",
        x + r,
        y,
        x + w - r,
        r,
        r,
        x + w,
        y + r,
        y + h - r,
        r,
        r,
        x + w - r,
        y + h,
        x + r,
        r,
        r,
        x,
        y + h - r,
        y + r,
        r,
        r,
        x + r,
        y,
    );
}

/// One flattened row of the list: a group header or an instance card, at the
/// position Rust gave it.
pub struct InstanceListRow<'a> {
    key: String,
    row_y: f32,
    height: f32,
    opacity: f32,
    flip: bool,
    body: RowBody<'a>,
}

enum RowBody<'a> {
    Group(InstanceGroupRow<'a>),
    Card(InstanceListCard<'a>),
}

impl<'a> InstanceListRow<'a> {
    /// A `GameRow` of kind `group`, at the `row-y` and `height` the model gives
    /// it.
    pub fn group(row_y: f32, height: f32, row: InstanceGroupRow<'a>) -> Self {
        Self {
            key: String::new(),
            row_y,
            height,
            opacity: 1.0,
            flip: true,
            body: RowBody::Group(row),
        }
    }

    /// A `GameRow` of kind `instance`, at the `row-y` and `height` the model
    /// gives it.
    pub fn card(row_y: f32, height: f32, row: InstanceListCard<'a>) -> Self {
        Self {
            key: String::new(),
            row_y,
            height,
            opacity: 1.0,
            flip: true,
            body: RowBody::Card(row),
        }
    }

    /// `item.opacity`: a collapsed group's cards fade in place instead of leaving
    /// the model, so their slot stays until this reaches 0.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// `row.flip`: a collapse animates on the 300ms curve, a reorder on the
    /// 400ms FLIP curve.
    pub fn flip(mut self, flip: bool) -> Self {
        self.flip = flip;
        self
    }

    /// Stable identity for the keyed list, so a reorder keeps each row's
    /// animation and card state with its own instance.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Where the row's own box starts along the rail: `card-left` or
    /// `group-left`, plus the current card's `current-shift`.
    fn base_left(&self) -> f32 {
        match &self.body {
            RowBody::Group(_) => CONTENT_GROUP_LEFT,
            RowBody::Card(_) => CONTENT_CARD_LEFT,
        }
    }

    fn child_height(&self) -> f32 {
        match &self.body {
            RowBody::Group(_) => GROUP_HEIGHT,
            RowBody::Card(_) => CARD_HEIGHT,
        }
    }

    fn right_clicked_key(&self) -> Option<&str> {
        match &self.body {
            RowBody::Group(_) => None,
            RowBody::Card(row) => row.on_right_clicked.as_deref(),
        }
    }

    fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        match &self.body {
            RowBody::Group(row) => row.view(tokens),
            RowBody::Card(row) => row.view(tokens),
        }
    }
}

/// `rail-x`: a row is pulled `rail-offset` left at the viewport's centre and
/// rests near its top and bottom, along a parabola of its own `y`.
fn rail_x(viewport_center_y: f32, viewport_height: f32) -> f32 {
    if viewport_height <= 0.0 {
        return 0.0;
    }

    let t = ((viewport_center_y - viewport_height / 2.0) / viewport_height).clamp(-1.0, 1.0);

    -RAIL_OFFSET * (1.0 - t * t)
}

/// The rows, their entrance and the scroll state the list reads.
pub struct InstanceListContent<'a> {
    rows: Vec<InstanceListRow<'a>>,
    intro_played: bool,
    list_intro: bool,
    content_height: f32,
    current_row: Option<(f32, f32)>,
    selection_serial: u64,
    group_scroll_y: f32,
    group_scroll_serial: u64,
    settle_until: Option<Instant>,
    toggle_lock_until: Option<Instant>,
    dropdown_open: bool,
}

impl<'a> InstanceListContent<'a> {
    /// An empty list at rest.
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            intro_played: true,
            list_intro: true,
            content_height: 0.0,
            current_row: None,
            selection_serial: 0,
            group_scroll_y: 0.0,
            group_scroll_serial: 0,
            settle_until: None,
            toggle_lock_until: None,
            dropdown_open: false,
        }
    }

    /// `GameState.rows`, flattened by the caller.
    pub fn rows(mut self, rows: Vec<InstanceListRow<'a>>) -> Self {
        self.rows = rows;
        self
    }

    /// `GameIntro.played`: false while the entrance has not played.
    pub fn intro_played(mut self, intro_played: bool) -> Self {
        self.intro_played = intro_played;
        self
    }

    /// Whether this batch of rows is the first entrance or rows added later.
    pub fn list_intro(mut self, list_intro: bool) -> Self {
        self.list_intro = list_intro;
        self
    }

    /// The total scrollable height of the content.
    pub fn content_height(mut self, content_height: f32) -> Self {
        self.content_height = content_height;
        self
    }

    pub fn current_row(mut self, current_row: Option<(f32, f32)>) -> Self {
        self.current_row = current_row;
        self
    }

    pub fn selection_serial(mut self, selection_serial: u64) -> Self {
        self.selection_serial = selection_serial;
        self
    }

    pub fn group_scroll_y(mut self, group_scroll_y: f32) -> Self {
        self.group_scroll_y = group_scroll_y;
        self
    }

    pub fn group_scroll_serial(mut self, group_scroll_serial: u64) -> Self {
        self.group_scroll_serial = group_scroll_serial;
        self
    }

    pub fn settle_until(mut self, settle_until: Option<Instant>) -> Self {
        self.settle_until = settle_until;
        self
    }

    pub fn toggle_lock_until(mut self, toggle_lock_until: Option<Instant>) -> Self {
        self.toggle_lock_until = toggle_lock_until;
        self
    }

    pub fn dropdown_open(mut self, dropdown_open: bool) -> Self {
        self.dropdown_open = dropdown_open;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let mut keys = Vec::with_capacity(self.rows.len());
        let mut rows = Vec::with_capacity(self.rows.len());
        for (index, row) in self.rows.into_iter().enumerate() {
            let key = if row.key.is_empty() {
                format!("row-{index}")
            } else {
                row.key.clone()
            };
            let base_left = row.base_left();
            let child_height = row.child_height();
            let right_clicked = row.right_clicked_key().map(str::to_owned);
            keys.push(key);
            rows.push(ListRow {
                row_y: row.row_y,
                height: row.height,
                opacity: row.opacity,
                flip: row.flip,
                base_left,
                child_height,
                right_clicked,
                content: row.view(tokens),
            });
        }

        Element::new(ListWidget {
            tokens,
            keys,
            rows,
            content_height: self.content_height,
            current_row: self.current_row,
            intro_played: self.intro_played,
            list_intro: self.list_intro,
            selection_serial: self.selection_serial,
            group_scroll_y: self.group_scroll_y,
            group_scroll_serial: self.group_scroll_serial,
            settle_until: self.settle_until,
            toggle_lock_until: self.toggle_lock_until,
            dropdown_open: self.dropdown_open,
        })
    }
}

impl Default for InstanceListContent<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Grouped instance list, anchored so the cards peek in from the right.
pub struct InstancesList<'a> {
    content: InstanceListContent<'a>,
    show_placeholder: bool,
    placeholder_title: &'a str,
    placeholder_hint: &'a str,
    tool_bar: Option<InstancesListToolBar>,
}

impl<'a> InstancesList<'a> {
    /// The `.slint` component's defaults: no rows, no empty state and no toolbar.
    pub fn new() -> Self {
        Self {
            content: InstanceListContent::new(),
            show_placeholder: false,
            placeholder_title: "",
            placeholder_hint: "",
            tool_bar: None,
        }
    }

    /// `GameState.rows`.
    pub fn rows(mut self, rows: Vec<InstanceListRow<'a>>) -> Self {
        self.content = self.content.rows(rows);
        self
    }

    /// `GameIntro.played`.
    pub fn intro_played(mut self, intro_played: bool) -> Self {
        self.content = self.content.intro_played(intro_played);
        self
    }

    /// Whether the rows are the first batch or rows added later.
    pub fn list_intro(mut self, list_intro: bool) -> Self {
        self.content = self.content.list_intro(list_intro);
        self
    }

    /// The total scrollable height the list content must take.
    pub fn content_height(mut self, content_height: f32) -> Self {
        self.content = self.content.content_height(content_height);
        self
    }

    pub fn current_row(mut self, current_row: Option<(f32, f32)>) -> Self {
        self.content = self.content.current_row(current_row);
        self
    }

    pub fn selection_serial(mut self, selection_serial: u64) -> Self {
        self.content = self.content.selection_serial(selection_serial);
        self
    }

    pub fn group_scroll_y(mut self, group_scroll_y: f32) -> Self {
        self.content = self.content.group_scroll_y(group_scroll_y);
        self
    }

    pub fn group_scroll_serial(mut self, group_scroll_serial: u64) -> Self {
        self.content = self.content.group_scroll_serial(group_scroll_serial);
        self
    }

    pub fn settle_until(mut self, settle_until: Option<Instant>) -> Self {
        self.content = self.content.settle_until(settle_until);
        self
    }

    pub fn toggle_lock_until(mut self, toggle_lock_until: Option<Instant>) -> Self {
        self.content = self.content.toggle_lock_until(toggle_lock_until);
        self
    }

    pub fn dropdown_open(mut self, dropdown_open: bool) -> Self {
        self.content = self.content.dropdown_open(dropdown_open);
        self
    }

    /// `GameState.show-placeholder`: the empty state over the list.
    pub fn show_placeholder(mut self, show_placeholder: bool) -> Self {
        self.show_placeholder = show_placeholder;
        self
    }

    /// `@tr(crate::i18n::game::instances_list::no_matching_instances())`.
    pub fn placeholder_title(mut self, placeholder_title: &'a str) -> Self {
        self.placeholder_title = placeholder_title;
        self
    }

    /// `@tr(crate::i18n::game::instances_list::consider_creating_a_new_instance())`.
    pub fn placeholder_hint(mut self, placeholder_hint: &'a str) -> Self {
        self.placeholder_hint = placeholder_hint;
        self
    }

    /// The `InstancesListToolBar` the `.slint` places itself. The port takes the
    /// one its caller built, because the toolbar reads `GameState`.
    pub fn tool_bar(mut self, tool_bar: InstancesListToolBar) -> Self {
        self.tool_bar = Some(tool_bar);
        self
    }

    pub fn view(mut self, tokens: Tokens) -> Element<'a, Message> {
        let placeholder = self.placeholder(tokens);
        let tool_bar = self.tool_bar.take();
        let list = self.content.view(tokens);

        let mut body = Stack::new()
            .width(Length::Fixed(ROOT_WIDTH))
            .height(Length::Fill)
            .push(list);

        // Always present, so toggling it does not shift the toolbar's keyed tree
        // slot; at zero opacity it is inert and takes no input.
        body = body.push(placeholder);

        if let Some(tool_bar) = &tool_bar {
            // `x: root.width - 320px - self.width`, `y: 8px`, and above both the
            // list and the empty state.
            let x = ROOT_WIDTH - OVERHANG - instance_list_tool_bar::WIDTH;
            body = body.push(
                crate::graphics::widgets::Position::new(
                    tool_bar.view(tokens).map(Message::ToolBar),
                    x,
                    TOOL_BAR_TOP,
                )
                .width(instance_list_tool_bar::WIDTH)
                .height(instance_list_tool_bar::HEIGHT),
            );
        }

        body.into()
    }

    /// The empty state: a 64px `about` glyph, the title and the hint, centred on
    /// the list and kept 320px off its right edge.
    fn placeholder(&self, tokens: Tokens) -> Element<'a, Message> {
        let line = |size: f32, label: &'a str| {
            text(label)
                .size(Pixels(size))
                .font(tokens.body_font())
                .color(alpha(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
        };

        let placeholder: Element<'a, Message> = container(
            column![
                container(AppIcon::new(tokens, "about").size(PLACEHOLDER_ICON).view())
                    .width(Length::Fill)
                    .height(Length::Fixed(PLACEHOLDER_ICON))
                    .align_x(iced::alignment::Horizontal::Center),
                space().height(Length::Fixed(PLACEHOLDER_ICON_GAP)),
                line(PLACEHOLDER_TITLE_SIZE, self.placeholder_title),
                space().height(Length::Fixed(PLACEHOLDER_TEXT_GAP)),
                line(PLACEHOLDER_HINT_SIZE, self.placeholder_hint),
            ]
            .width(Length::Fixed(PLACEHOLDER_WIDTH)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: OVERHANG,
            bottom: 0.0,
            left: 0.0,
        })
        .align_x(iced::alignment::Horizontal::Right)
        .align_y(iced::alignment::Vertical::Center)
        .into();

        if self.show_placeholder {
            Animate::enter(placeholder, true)
                .scale(0.9, 1.0)
                .duration(Duration::from_millis(350))
                .easing(Easing::EaseOutBack)
                .into()
        } else {
            container(space())
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }
    }
}

impl Default for InstancesList<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// One row owned by the list widget: the geometry Rust computed and the
/// element that draws it.
struct ListRow<'a> {
    row_y: f32,
    height: f32,
    opacity: f32,
    flip: bool,
    base_left: f32,
    child_height: f32,
    right_clicked: Option<String>,
    content: Element<'a, Message>,
}

/// One row's animated values. Kept with its key across reorders so a moved row
/// keeps its animation and its move target.
struct RowAnim {
    y: Animation<f32>,
    y_value: f32,
    y_target: f32,
    opacity: Animation<f32>,
    opacity_value: f32,
    opacity_target: f32,
    intro: Animation<f32>,
    intro_value: f32,
    intro_started: bool,
    intro_enabled: bool,
    appear: Animation<f32>,
    appear_value: f32,
    appear_started: bool,
    appear_enabled: bool,
}

impl RowAnim {
    fn new(row: &ListRow<'_>, list_intro: bool) -> Self {
        let (intro_value, intro_enabled, intro_started) = if list_intro {
            (0.0, true, false)
        } else {
            (1.0, false, true)
        };
        let (appear_value, appear_enabled, appear_started) = if list_intro {
            (1.0, false, true)
        } else {
            (0.0, true, false)
        };

        Self {
            y: Animation::new(row.row_y)
                .duration(Duration::from_millis(COLLAPSE_DURATION))
                .easing(Easing::EaseOutCubic),
            y_value: row.row_y,
            y_target: row.row_y,
            opacity: Animation::new(row.opacity)
                .duration(Duration::from_millis(ROW_FADE_DURATION))
                .easing(Easing::EaseOutCubic),
            opacity_value: row.opacity,
            opacity_target: row.opacity,
            intro: Animation::new(intro_value),
            intro_value,
            intro_started,
            intro_enabled,
            appear: Animation::new(appear_value),
            appear_value,
            appear_started,
            appear_enabled,
        }
    }
}

struct ScrollbarGeom {
    track: Rectangle,
    thumb_y: f32,
    thumb_height: f32,
}

struct ListState {
    keys: Vec<String>,
    rows: Vec<RowAnim>,
    scroll_y: f32,
    target_y: f32,
    scrolling: bool,
    last_tick: Option<Instant>,
    height: f32,
    content_height: f32,
    last_max_scroll: f32,
    last_selection_serial: u64,
    last_group_scroll_serial: u64,
    serials_initialized: bool,
    intro_top: Option<f32>,
    keyboard_modifiers: Modifiers,
    scrollbar_hovered: bool,
    scrollbar_dragging: bool,
    drag_anchor: f32,
    scrollbar_hot: Animation<f32>,
    scrollbar_hot_value: f32,
    scrollbar_hot_target: f32,
    scrollbar_press: Animation<f32>,
    scrollbar_press_value: f32,
    scrollbar_press_target: f32,
    scrollbar_intro: Animation<f32>,
    scrollbar_intro_value: f32,
    scrollbar_intro_started: bool,
    scrollbar_intro_enabled: bool,
    last_toggle_lock_until: Option<Instant>,
    toggle_clamp_done: bool,
    last_dropdown_open: bool,
}

impl ListState {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            rows: Vec::new(),
            scroll_y: 0.0,
            target_y: 0.0,
            scrolling: false,
            last_tick: None,
            height: 0.0,
            content_height: 0.0,
            last_max_scroll: 0.0,
            last_selection_serial: 0,
            last_group_scroll_serial: 0,
            serials_initialized: false,
            intro_top: None,
            keyboard_modifiers: Modifiers::default(),
            scrollbar_hovered: false,
            scrollbar_dragging: false,
            drag_anchor: 0.0,
            scrollbar_hot: Animation::new(0.0)
                .duration(Duration::from_millis(SCROLLBAR_HOT_DURATION))
                .easing(Easing::Linear),
            scrollbar_hot_value: 0.0,
            scrollbar_hot_target: 0.0,
            scrollbar_press: Animation::new(0.0)
                .duration(Duration::from_millis(SCROLLBAR_PRESS_DURATION))
                .easing(Easing::Linear),
            scrollbar_press_value: 0.0,
            scrollbar_press_target: 0.0,
            scrollbar_intro: Animation::new(0.0),
            scrollbar_intro_value: 0.0,
            scrollbar_intro_started: true,
            scrollbar_intro_enabled: false,
            last_toggle_lock_until: None,
            toggle_clamp_done: true,
            last_dropdown_open: false,
        }
    }

    fn max_scroll(&self) -> f32 {
        (self.content_height - self.height).max(0.0)
    }

    fn center_target(&self, row_y: f32, row_height: f32) -> f32 {
        let max = self.max_scroll();
        (row_y + row_height / 2.0 - self.height / 2.0).clamp(0.0, max)
    }

    fn scrollbar_geom(&self) -> Option<ScrollbarGeom> {
        let max = self.max_scroll();
        if max <= 0.5 || self.height <= 0.0 {
            return None;
        }

        let track = Rectangle {
            x: ROOT_WIDTH - OVERHANG - SCROLLBAR_RIGHT - SCROLLBAR_WIDTH,
            y: SCROLLBAR_TOP,
            width: SCROLLBAR_WIDTH,
            height: (self.height - SCROLLBAR_TOP - SCROLLBAR_BOTTOM).max(0.0),
        };
        if track.height <= 0.0 {
            return None;
        }

        let thumb_height = (track.height * self.height / self.content_height.max(self.height))
            .max(THUMB_MIN)
            .min(track.height);
        let travel = (track.height - thumb_height).max(0.0);
        let thumb_y = if travel > 0.0 {
            (self.scroll_y / max).clamp(0.0, 1.0) * travel
        } else {
            0.0
        };

        Some(ScrollbarGeom {
            track,
            thumb_y,
            thumb_height,
        })
    }

    fn settling(&self, settle_until: Option<Instant>, now: Instant) -> bool {
        settle_until.is_some_and(|until| now < until)
    }
}

/// A custom list viewport: absolute row placement, per-row glide/fade tracks,
/// the list's own smooth scroll and its draggable scrollbar.
struct ListWidget<'a> {
    tokens: Tokens,
    keys: Vec<String>,
    rows: Vec<ListRow<'a>>,
    content_height: f32,
    current_row: Option<(f32, f32)>,
    intro_played: bool,
    list_intro: bool,
    selection_serial: u64,
    group_scroll_y: f32,
    group_scroll_serial: u64,
    settle_until: Option<Instant>,
    toggle_lock_until: Option<Instant>,
    dropdown_open: bool,
}

impl<'a> ListWidget<'a> {
    fn row_translation(
        &self,
        row: &ListRow<'_>,
        anim: &RowAnim,
        state: &ListState,
    ) -> (f32, f32, f32) {
        let center_y = anim.y_value + row.height / 2.0 - state.scroll_y;
        let rail = rail_x(center_y, state.height);
        let intro_dx = INTRO_DX * (1.0 - anim.intro_value);
        let appear_dx = APPEAR_DX * (1.0 - anim.appear_value);
        let x = intro_dx + appear_dx + row.base_left + rail;
        let y = anim.y_value - state.scroll_y + ROW_TOP;
        let opacity = (anim.intro_value * anim.appear_value * anim.opacity_value).clamp(0.0, 1.0);
        (x, y, opacity)
    }

    fn tick(&self, state: &mut ListState, now: Instant, shell: &mut Shell<'_, Message>) {
        let max = state.max_scroll();
        let settling = state.settling(self.settle_until, now);

        if (max - state.last_max_scroll).abs() > 0.001 {
            state.last_max_scroll = max;
            if !settling {
                state.target_y = state.target_y.clamp(0.0, max);
            }
        }

        if self.toggle_lock_until != state.last_toggle_lock_until {
            state.last_toggle_lock_until = self.toggle_lock_until;
            state.toggle_clamp_done = false;
        }
        if let Some(until) = self.toggle_lock_until
            && !state.toggle_clamp_done
            && now >= until
        {
            state.target_y = state.target_y.clamp(0.0, max);
            state.toggle_clamp_done = true;
        }

        if self.dropdown_open && !state.last_dropdown_open {
            state.target_y = state.scroll_y;
            state.scrolling = false;
        }
        state.last_dropdown_open = self.dropdown_open;

        if self.selection_serial != state.last_selection_serial {
            state.last_selection_serial = self.selection_serial;
            if let Some((row_y, row_height)) = self.current_row {
                state.target_y = state.center_target(row_y, row_height);
            }
        }
        if self.group_scroll_serial != state.last_group_scroll_serial {
            state.last_group_scroll_serial = self.group_scroll_serial;
            state.target_y = (self.group_scroll_y - GROUP_SCROLL_TOP).clamp(0.0, max);
        }

        // The intro waits for the list to be measured: jump to the current row
        // first, capture that top, then start the stagger from it.
        if state.intro_top.is_none() && self.intro_played {
            if let Some((row_y, row_height)) = self.current_row {
                let target = state.center_target(row_y, row_height);
                state.scroll_y = target;
                state.target_y = target;
            }
            state.intro_top = Some(state.scroll_y);
            state.scrollbar_intro_enabled = true;
            state.scrollbar_intro_started = false;
            state.scrollbar_intro_value = 0.0;
            state.scrollbar_intro = Animation::new(0.0)
                .duration(Duration::from_millis(SCROLLBAR_INTRO_DURATION))
                .delay(Duration::from_millis(SCROLLBAR_INTRO_DELAY))
                .easing(Easing::EaseOutQuart);
        }

        // The smooth scroll: 16% of the remaining distance per 60Hz frame, scaled
        // by the real elapsed time.
        let clamped_target = if settling {
            state.target_y
        } else {
            state.target_y.clamp(0.0, max)
        };
        let remaining = clamped_target - state.scroll_y;
        if remaining.abs() > 0.5 {
            if !state.scrolling {
                state.scrolling = true;
                state.last_tick = Some(now);
            } else {
                let last = state.last_tick.unwrap_or(now);
                let dt = now.duration_since(last).as_secs_f32().clamp(0.004, 0.05);
                let factor = 1.0 - (1.0 - SCROLL_LERP).powf(dt * 60.0);
                state.scroll_y += remaining * factor;
                state.last_tick = Some(now);
            }
            shell.request_redraw();
        } else {
            state.scrolling = false;
            state.scroll_y = clamped_target;
        }

        // Scrollbar hover and press fades.
        let hot_target = f32::from(state.scrollbar_hovered || state.scrollbar_dragging);
        if state.scrollbar_hot_target != hot_target {
            state.scrollbar_hot_target = hot_target;
            state.scrollbar_hot.go_mut(hot_target, now);
        }
        state.scrollbar_hot_value = state.scrollbar_hot.interpolate_with(|value| value, now);
        let press_target = f32::from(state.scrollbar_dragging);
        if state.scrollbar_press_target != press_target {
            state.scrollbar_press_target = press_target;
            state.scrollbar_press.go_mut(press_target, now);
        }
        state.scrollbar_press_value = state.scrollbar_press.interpolate_with(|value| value, now);
        if state.scrollbar_hot.is_animating(now) || state.scrollbar_press.is_animating(now) {
            shell.request_redraw();
        }

        if state.scrollbar_intro_enabled && !state.scrollbar_intro_started && self.intro_played {
            state.scrollbar_intro_started = true;
            state.scrollbar_intro.go_mut(1.0, now);
        }
        if state.scrollbar_intro_enabled && state.scrollbar_intro_started {
            state.scrollbar_intro_value =
                state.scrollbar_intro.interpolate_with(|value| value, now);
            if state.scrollbar_intro.is_animating(now) {
                shell.request_redraw();
            } else {
                state.scrollbar_intro_value = 1.0;
            }
        } else if !state.scrollbar_intro_enabled {
            state.scrollbar_intro_value = 1.0;
        }

        let intro_steps = (state.height / INTRO_ROW_PITCH).max(1.0);
        for (row, anim) in self.rows.iter().zip(&mut state.rows) {
            if anim.opacity_target != row.opacity {
                anim.opacity_target = row.opacity;
                anim.opacity.go_mut(row.opacity, now);
            }
            if anim.y_target != row.row_y {
                let current = anim.y.interpolate_with(|value| value, now);
                let (duration, easing) = if row.flip {
                    (FLIP_DURATION, Easing::EaseOutQuint)
                } else {
                    (COLLAPSE_DURATION, Easing::EaseOutCubic)
                };
                anim.y = Animation::new(current)
                    .duration(Duration::from_millis(duration))
                    .easing(easing);
                anim.y.go_mut(row.row_y, now);
                anim.y_target = row.row_y;
            }

            if anim.intro_enabled && !anim.intro_started && self.intro_played {
                let intro_top = state.intro_top.unwrap_or(state.scroll_y);
                let rank = ((row.row_y - intro_top) / INTRO_ROW_PITCH).clamp(0.0, intro_steps);
                let delay = Duration::from_secs_f32(
                    (INTRO_CARD_DELAY as f32 + rank * INTRO_STAGGER as f32) / 1000.0,
                );
                anim.intro = Animation::new(0.0)
                    .duration(Duration::from_millis(INTRO_DURATION))
                    .delay(delay)
                    .easing(Easing::EaseOutQuart);
                anim.intro.go_mut(1.0, now);
                anim.intro_started = true;
            }
            if anim.appear_enabled && !anim.appear_started {
                anim.appear = Animation::new(0.0)
                    .duration(Duration::from_millis(APPEAR_DURATION))
                    .delay(Duration::from_millis(REVEAL_DELAY))
                    .easing(Easing::EaseOutQuint);
                anim.appear.go_mut(1.0, now);
                anim.appear_started = true;
            }

            anim.y_value = anim.y.interpolate_with(|value| value, now);
            anim.opacity_value = anim.opacity.interpolate_with(|value| value, now);
            if anim.intro_started {
                anim.intro_value = anim.intro.interpolate_with(|value| value, now);
            }
            if anim.appear_started {
                anim.appear_value = anim.appear.interpolate_with(|value| value, now);
            }

            let animating = anim.y.is_animating(now)
                || anim.opacity.is_animating(now)
                || (anim.intro_started && anim.intro.is_animating(now))
                || (anim.appear_started && anim.appear.is_animating(now));
            if animating {
                shell.request_redraw();
            } else {
                anim.y_value = row.row_y;
                anim.opacity_value = row.opacity;
                if anim.intro_started {
                    anim.intro_value = 1.0;
                }
                if anim.appear_started {
                    anim.appear_value = 1.0;
                }
            }
        }

        let mut deadline: Option<Instant> = None;
        if let Some(until) = self.toggle_lock_until
            && now < until
            && !state.toggle_clamp_done
        {
            deadline = Some(deadline.map_or(until, |current| current.min(until)));
        }
        if let Some(until) = self.settle_until
            && now < until
        {
            deadline = Some(deadline.map_or(until, |current| current.min(until)));
        }
        if let Some(deadline) = deadline {
            shell.request_redraw_at(deadline);
        }
    }

    fn drag_scrollbar(&self, state: &mut ListState, mouse_y: f32) {
        let Some(geom) = state.scrollbar_geom() else {
            return;
        };
        let max = state.max_scroll();
        let travel = geom.track.height - geom.thumb_height;
        if max <= 0.0 || travel <= 0.0 {
            return;
        }
        let relative = mouse_y - geom.track.y;
        let ratio = ((relative - state.drag_anchor) / travel).clamp(0.0, 1.0);
        state.target_y = ratio * max;
        state.scroll_y = state.target_y;
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for ListWidget<'a> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ListState>()
    }

    fn state(&self) -> tree::State {
        let mut state = ListState::new();
        state.keys = self.keys.clone();
        state.rows = self
            .rows
            .iter()
            .map(|row| RowAnim::new(row, self.list_intro))
            .collect();
        state.serials_initialized = true;
        state.last_selection_serial = self.selection_serial;
        state.last_group_scroll_serial = self.group_scroll_serial;
        tree::State::new(state)
    }

    fn children(&self) -> Vec<Tree> {
        self.rows
            .iter()
            .map(|row| Tree::new(&row.content))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<ListState>();
        let old_keys = std::mem::replace(&mut state.keys, self.keys.clone());
        let old_rows = std::mem::take(&mut state.rows);
        let mut old: HashMap<String, (Tree, RowAnim)> = old_keys
            .into_iter()
            .zip(children.drain(..).zip(old_rows))
            .collect();
        let mut new_children = Vec::with_capacity(self.rows.len());
        let mut new_rows = Vec::with_capacity(self.rows.len());

        for (index, row) in self.rows.iter().enumerate() {
            let key = &self.keys[index];
            if let Some((mut old_tree, old_anim)) = old.remove(key) {
                old_tree.diff(&row.content);
                new_children.push(old_tree);
                new_rows.push(old_anim);
            } else {
                new_children.push(Tree::new(&row.content));
                new_rows.push(RowAnim::new(row, self.list_intro));
            }
        }

        *children = new_children;
        state.rows = new_rows;

        if !state.serials_initialized {
            state.serials_initialized = true;
            state.last_selection_serial = self.selection_serial;
            state.last_group_scroll_serial = self.group_scroll_serial;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(ROOT_WIDTH), Length::Fill)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(
            Length::Fixed(ROOT_WIDTH),
            Length::Fill,
            Size::new(ROOT_WIDTH, 0.0),
        );
        let state = tree.state.downcast_mut::<ListState>();
        state.height = size.height;
        state.content_height = self.content_height;

        let mut nodes = Vec::with_capacity(self.rows.len());
        for (row, child_tree) in self.rows.iter_mut().zip(tree.children.iter_mut()) {
            let size = Size::new(ROW_WIDTH, row.child_height);
            let limits = layout::Limits::new(size, size);
            let mut node = row
                .content
                .as_widget_mut()
                .layout(child_tree, renderer, &limits);
            node.move_to_mut(Point::ORIGIN);
            nodes.push(node);
        }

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
            self.rows
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((row, state), layout)| {
                    row.content
                        .as_widget_mut()
                        .operate(state, layout, renderer, operation);
                });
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
        let bounds = layout.bounds();
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<ListState>();

        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.keyboard_modifiers = *modifiers;
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            self.tick(state, *now, shell);
        }

        state.content_height = self.content_height;
        let local = cursor.position_in(bounds);
        let geom = state.scrollbar_geom();
        let track_hit = geom.as_ref().is_some_and(|geom| {
            local.is_some_and(|point| {
                let hit = Rectangle {
                    x: geom.track.x - 2.0,
                    y: geom.track.y,
                    width: geom.track.width + 4.0,
                    height: geom.track.height,
                };
                hit.contains(point)
            })
        });
        if state.scrollbar_hovered != track_hit {
            state.scrollbar_hovered = track_hit;
            shell.request_redraw();
        }

        let now = Instant::now();
        let settling = state.settling(self.settle_until, now);
        let max_scroll = state.max_scroll();

        // The scrollbar sits above the rows: a press on the track starts a drag
        // before any row can take the click.
        if state.scrollbar_dragging {
            match event {
                Event::Mouse(mouse::Event::ButtonReleased(_)) => {
                    state.scrollbar_dragging = false;
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    if let Some(point) = local {
                        self.drag_scrollbar(state, point.y);
                        shell.request_redraw();
                    }
                    shell.capture_event();
                    return;
                }
                _ => {}
            }
        } else if track_hit
            && let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
        {
            if settling || max_scroll <= 0.0 {
                return;
            }
            let Some(geom) = geom.as_ref() else {
                return;
            };
            let Some(point) = local else {
                return;
            };
            let relative = point.y - geom.track.y;
            state.drag_anchor =
                if relative >= geom.thumb_y && relative <= geom.thumb_y + geom.thumb_height {
                    relative - geom.thumb_y
                } else {
                    geom.thumb_height / 2.0
                };
            state.scrollbar_dragging = true;
            self.drag_scrollbar(state, point.y);
            shell.publish(Message::FocusCleared);
            shell.request_redraw();
            shell.capture_event();
            return;
        }

        if let Event::Mouse(mouse::Event::WheelScrolled { delta }) = event
            && cursor.is_over(bounds)
            && !state.scrollbar_dragging
        {
            if self.dropdown_open {
                shell.capture_event();
                return;
            }
            if !settling {
                if state.keyboard_modifiers.alt()
                    && let mouse::ScrollDelta::Lines { y, .. } = *delta
                    && y != 0.0
                {
                    shell.publish(Message::MoveSelection(if y > 0.0 { -1 } else { 1 }));
                    shell.capture_event();
                    return;
                }
                if max_scroll > 0.0 {
                    match *delta {
                        mouse::ScrollDelta::Lines { y, .. } => {
                            state.target_y =
                                (state.target_y - y * WHEEL_STEP).clamp(0.0, max_scroll);
                        }
                        mouse::ScrollDelta::Pixels { y, .. } => {
                            state.scroll_y = (state.scroll_y - y).clamp(0.0, max_scroll);
                            state.target_y = state.scroll_y;
                        }
                    }
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
            }
        }

        // A card reports the context-menu anchor in window coordinates; doing
        // the hit test here keeps the reported position unshifted while the rows
        // draw at their animated offsets.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event
            && let Some(position) = cursor.position()
        {
            let origin = bounds;
            for index in (0..self.rows.len()).rev() {
                let row = &self.rows[index];
                let anim = &state.rows[index];
                let (tx, ty, opacity) = self.row_translation(row, anim, state);
                if opacity <= 0.01 {
                    continue;
                }
                let shift = if children[index].tag == tree::Tag::of::<CardState>() {
                    children[index]
                        .state
                        .downcast_ref::<CardState>()
                        .shift_value
                } else {
                    0.0
                };
                let hit = Rectangle {
                    x: origin.x + tx + shift,
                    y: origin.y + ty,
                    width: ROW_WIDTH,
                    height: row.child_height,
                };
                if hit.contains(position) {
                    if let Some(key) = row.right_clicked.clone() {
                        shell.publish(Message::CardRightClicked {
                            key,
                            x: position.x,
                            y: position.y,
                        });
                    }
                    shell.capture_event();
                    return;
                }
            }
        }

        // Rows draw later rows on top, so intercept the pointer from the back.
        for index in (0..self.rows.len()).rev() {
            let (tx, ty, opacity) =
                self.row_translation(&self.rows[index], &state.rows[index], state);
            if opacity <= 0.01 {
                continue;
            }

            let child_cursor = cursor - Vector::new(tx, ty);
            let child_layout = layout.child(index);
            self.rows[index].content.as_widget_mut().update(
                &mut children[index],
                event,
                child_layout,
                child_cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );

            if shell.is_event_captured() {
                return;
            }
        }

        // A press no row took clears focus, as the `.slint`'s background
        // `TouchArea` does.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && cursor.is_over(bounds)
            && !shell.is_event_captured()
        {
            shell.publish(Message::FocusCleared);
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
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
        let Some(visible_bounds) = layout.bounds().intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<ListState>();

        renderer.with_layer(visible_bounds, |renderer| {
            for index in 0..self.rows.len() {
                let row = &self.rows[index];
                let anim = &state.rows[index];
                let (tx, ty, opacity) = self.row_translation(row, anim, state);
                if opacity <= 0.01 {
                    continue;
                }

                let child_layout = layout.child(index);
                let child_state = &tree.children[index];
                let draw = |renderer: &mut iced::Renderer| {
                    renderer.with_translation(Vector::new(tx, ty), |renderer| {
                        row.content.as_widget().draw(
                            child_state,
                            renderer,
                            theme,
                            style,
                            child_layout,
                            cursor,
                            viewport,
                        );
                    });
                };

                if opacity >= 0.999 {
                    draw(renderer);
                } else {
                    let bounds = child_layout.bounds();
                    // The margin covers the current card's -20px shift and its
                    // 1.03 scale, whose draw transformation can reach past the
                    // row's own box.
                    let margin = 32.0;
                    let bounds = Rectangle {
                        x: bounds.x + tx - margin,
                        y: bounds.y + ty - margin,
                        width: bounds.width + margin * 2.0,
                        height: bounds.height + margin * 2.0,
                    };
                    renderer.with_group(bounds, renderer::Group::opacity(opacity), draw);
                }
            }

            self.draw_scrollbar(renderer, state, layout.bounds());
        });
    }
}

impl ListWidget<'_> {
    fn draw_scrollbar(&self, renderer: &mut iced::Renderer, state: &ListState, origin: Rectangle) {
        let Some(geom) = state.scrollbar_geom() else {
            return;
        };
        let intro = state.scrollbar_intro_value.clamp(0.0, 1.0);
        if intro <= 0.01 {
            return;
        }

        let hot = state.scrollbar_hot_value.clamp(0.0, 1.0);
        let press = state.scrollbar_press_value.clamp(0.0, 1.0);
        let intro_dx = (SCROLLBAR_WIDTH + SCROLLBAR_RIGHT) * (1.0 - intro);
        let width = THUMB_REST + (THUMB_HOT - THUMB_REST) * hot;
        let x = geom.track.x + intro_dx - 2.0 * hot;
        let opacity = THUMB_OPACITY_REST + (THUMB_OPACITY_HOT - THUMB_OPACITY_REST) * hot;
        let scale = 1.0 - 0.1 * press;
        let thumb_height = geom.thumb_height * scale;
        let thumb_width = width * scale;
        let center_x = x + width / 2.0;
        let center_y = geom.track.y + geom.thumb_y + geom.thumb_height / 2.0;
        let thumb = Rectangle {
            x: origin.x + center_x - thumb_width / 2.0,
            y: origin.y + center_y - thumb_height / 2.0,
            width: thumb_width,
            height: thumb_height,
        };

        renderer.fill_quad(
            renderer::Quad {
                bounds: thumb,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: (thumb_width.min(thumb_height) / 2.0).into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(alpha(self.tokens.text, opacity * intro)),
        );
    }
}

/// A piece of the last-played line: `font-weight` and the `.slint`'s two alphas
/// are all that differ between its two halves.
fn detail_text<'a>(
    tokens: Tokens,
    label: &'a str,
    weight: Weight,
    label_alpha: f32,
) -> Element<'a, Message> {
    text(label)
        .size(Pixels(TIME_SIZE))
        .font(Font {
            weight,
            ..tokens.body_font()
        })
        .color(alpha(tokens.default_text_color, label_alpha))
        .into()
}

/// `fill` mixed `factor` of the way from `rest` to `hover`.
fn mix_color(rest: Color, hover: Color, factor: f32) -> Color {
    Color {
        r: rest.r + (hover.r - rest.r) * factor,
        g: rest.g + (hover.g - rest.g) * factor,
        b: rest.b + (hover.b - rest.b) * factor,
        a: rest.a + (hover.a - rest.a) * factor,
    }
}

/// CSS `ease-out`: `cubic-bezier(0, 0, 0.58, 1)`.
fn css_ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0_f32, 1.0_f32);

    for _ in 0..24 {
        let t = (low + high) / 2.0;
        let cx = 3.0 * (1.0 - t).powi(2) * t * 0.58 + t * t * t;

        if cx < x {
            low = t;
        } else {
            high = t;
        }
    }

    let t = (low + high) / 2.0;

    3.0 * (1.0 - t).powi(2) * t + 3.0 * (1.0 - t) * t * t + t * t * t
}

fn filled(color: Color, radius: f32) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..iced::widget::container::Style::default()
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::advanced::widget::Tree;
    use iced::{Element, Length, Theme};

    use crate::graphics::Tokens;

    use super::{
        CURRENT_SHIFT, CardState, GROUP_HEIGHT, GroupState, InstanceGroupRow, InstanceListCard,
        InstanceListContent, InstanceListRow, Message, ROW_WIDTH, accent, rail_x,
    };

    /// `GameLoader.accent` and `InstanceListContent.accent`: a group is keyed by
    /// its own kind, an instance by its lower-case loader key, and anything else
    /// is the lavender one.
    #[test]
    fn a_row_takes_the_colour_its_key_names() {
        let tokens = Tokens::default();

        assert_eq!(accent(tokens, "quilt"), tokens.mauve);
        assert_eq!(accent(tokens, "fabric"), tokens.yellow);
        assert_eq!(accent(tokens, "neoforge"), tokens.peach);
        assert_eq!(accent(tokens, "forge"), tokens.blue);
        assert_eq!(accent(tokens, "vanilla"), tokens.green);
        assert_eq!(accent(tokens, "starred"), tokens.yellow);
        assert_eq!(accent(tokens, "unknown"), tokens.lavender);
    }

    /// `rail-x`: a row at the viewport's centre is pulled the whole `rail-offset`
    /// left, and the pull eases to nothing at either end.
    #[test]
    fn the_rail_pulls_hardest_at_the_viewports_centre() {
        assert_eq!(rail_x(200.0, 400.0), -160.0);
        // Half a viewport above or below the centre the pull is at its end.
        assert_eq!(rail_x(-200.0, 400.0), 0.0);
        assert_eq!(rail_x(600.0, 400.0), 0.0);
        assert_eq!(rail_x(0.0, 400.0), -120.0);
        // Past the viewport the parabola is clamped rather than turned around.
        assert_eq!(rail_x(-600.0, 400.0), 0.0);
        assert_eq!(rail_x(1000.0, 400.0), 0.0);
    }

    /// A list that has not been given its height yet has nothing to pull against,
    /// which is the `.slint`'s own guard.
    #[test]
    fn a_list_with_no_height_leaves_its_rows_on_the_rail() {
        assert_eq!(rail_x(120.0, 0.0), 0.0);
    }

    /// `width: 480px` on both rows, whatever the list is given.
    #[test]
    fn a_row_is_480_wide() {
        let tokens = Tokens::default();

        let card: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListCard::new("Latest").view(tokens);
        assert_eq!(card.as_widget().size_hint().width, Length::Fixed(ROW_WIDTH));

        let group: Element<'_, Message, Theme, iced::Renderer> =
            InstanceGroupRow::new("Favorites").view(tokens);
        assert_eq!(
            group.as_widget().size_hint().width,
            Length::Fixed(ROW_WIDTH)
        );
        assert_eq!(
            group.as_widget().size_hint().height,
            Length::Fixed(GROUP_HEIGHT)
        );
    }

    #[test]
    fn inserting_a_row_keeps_each_child_tree_with_its_key() {
        let tokens = Tokens::default();
        let group = || InstanceListRow::group(0.0, 42.0, InstanceGroupRow::new("Fabric")).key("g");
        let card =
            |name, key| InstanceListRow::card(42.0, 58.0, InstanceListCard::new(name)).key(key);

        let old: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListContent::new().rows(vec![group()]).view(tokens);
        let new: Element<'_, Message, Theme, iced::Renderer> = InstanceListContent::new()
            .rows(vec![group(), card("b", "b"), card("a", "a")])
            .view(tokens);

        let mut tree = Tree::new(&old);
        new.as_widget().diff(&mut tree);

        assert_eq!(tree.children.len(), 3);
        let _: &GroupState = tree.children[0].state.downcast_ref::<GroupState>();
        let _: &CardState = tree.children[1].state.downcast_ref::<CardState>();
        let _: &CardState = tree.children[2].state.downcast_ref::<CardState>();
    }

    /// The current card rests 20px further left than the others, which is what
    /// `current-shift` does to the rail.
    #[test]
    fn the_current_card_is_nudged_left() {
        let tokens = Tokens::default();

        let plain: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListCard::new("Latest").view(tokens);
        let current: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListCard::new("Latest").current(true).view(tokens);

        assert_eq!(
            plain.as_widget().size_hint().width,
            Length::Fixed(ROW_WIDTH)
        );
        assert_eq!(
            current.as_widget().size_hint().width,
            Length::Fixed(ROW_WIDTH)
        );

        assert_eq!(super::CardState::new(false).shift_value, 0.0);
        assert_eq!(super::CardState::new(true).shift_value, CURRENT_SHIFT);
    }
}
