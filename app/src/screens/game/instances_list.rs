// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/instances-list.slint`: the grouped instance list the game
//! screen is built around.
//!
//! [`InstancesList`] is the component: a [`ScrollView`] of rows, the
//! [`InstancesListToolBar`] pinned over their top right, the empty state, and the
//! offset the rail is drawn from. Its rows are the caller's — the `.slint` builds
//! them from `GameState.rows`, which a `view` may not read — so a row is an
//! [`InstanceListCard`] or an [`InstanceGroupRow`] with the geometry Rust
//! computed for it.
//!
//! Rows are placed at the `row-y` they were given rather than stacked end to end,
//! so a gap in the model stays a gap.
//!
//! The view fills the box it is given, which is the `.slint` root's 680px: the
//! screen places it so that its rightmost 320px hangs past the window, and that
//! overhang is what the toolbar, the empty state and the scrollbar are inset from.
//!
//! What the port carries, and what stands in:
//!
//! * Rows animate their entrance with the `.slint` offsets and ladder: `intro-dx`
//!   40px over 300ms `ease-out-quart`, 165ms in plus 30ms per card row, then
//!   `appear-dx` 24px over 300ms `ease-out-quint`; the three opacities multiply
//!   through nested renderer groups.
//! * Each row's frame is the `.slint` path: a rounded outer rectangle with the
//!   rounded content card punched out by the even-odd rule, so the translucent
//!   content fill sits on the background rather than on a tinted second box.
//! * A card owns its hover, press and current state: the current nudge (`-20px`,
//!   200ms `ease`), the current scale (`1.03`) and the pressed scale (`0.99`,
//!   100ms), the three content fills, and a background picture that fades in over
//!   200ms `ease-out` when it arrives.
//! * A group row eases its hover fill over 200ms and turns its chevron 90° over
//!   200ms `ease`. Both rows take presses across the frame strip too, and a
//!   right press reports the context menu on the card.
//! * The dropdown's chevron flip lives with the dropdown.
//!
//! What is still not expressed:
//!
//! * The FLIP: `y` animates 400ms on a reorder and 300ms on a collapse in Slint.
//!   Here a row is drawn where the model put it, so a reorder moves the row and
//!   its rail in one frame. A row's `opacity` is animated by [`Animate`] when a
//!   caller supplies one, but the controller drops a collapsed group's cards
//!   rather than keeping them at zero.
//! * The scroll smoothing (`lerp: 0.16` per 60Hz frame, `wheel-step: 2`, the
//!   trackpad's direct offset), the collapse lock (`settling`, `toggle-locked`)
//!   and the Alt-wheel selection step are the shell's: iced's scrollable moves by
//!   what the gesture delivered, and a `view` sees neither the wheel nor its
//!   modifiers. [`InstancesList::scroll_to_current`] is the one move the `.slint`
//!   makes on its own that survives, as an offset a screen applies — iced jumps
//!   where the `.slint` glides.
//! * The `scrollbar`: the `.slint` draws a 6px track whose thumb widens from 8px
//!   to 10px and shrinks to 90% while dragged, inset `scrollbar-top: 126px` and
//!   `scrollbar-bottom: 60px`. The port uses the design system's [`ScrollView`],
//!   whose rail is the same 6px and 8px with the same two opacities; the viewport
//!   is shortened by the 320px overhang, so the rail lands where the `.slint`
//!   pins its track. The thumb keeps its resting width and scale, and neither
//!   inset moves it: iced runs the rail the whole length of the viewport.
//! * `changed dropdown-open => { root.target-y = root.scroll-y }` had nothing to
//!   freeze: iced's scrollable only moves on a gesture.
//! * `GameTime.last-played` and the group titles are `@tr` lookups; like every
//!   other translated string here they arrive as props.
//! * `right-clicked(x, y)` reports the window position so the global dropdown can
//!   anchor itself. iced positions its own overlays, so the message carries the
//!   row's key alone.

use iced::advanced::Widget;
use iced::advanced::graphics::geometry::{self, Renderer as _};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::canvas;
use iced::widget::text::Wrapping;
use iced::widget::{Id, Row, Stack, column, container, image, space, text};
use iced::widget::{operation, scrollable::AbsoluteOffset};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Point, Rectangle, Shadow, Size, Task, Theme, Transformation, Vector, mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::components::AppIcon;
use crate::graphics::components::scroll_view::{ScrollView, content_y};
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

/// The id the list's scrollable carries, so a screen can centre a row on it.
const SCROLL_ID: &str = "conic-instances-list";

/// The messages this list reports.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `scroll-y`'s write-back: the offset the list was left at, which the rail
    /// and [`InstancesList::scroll_y`] are measured against.
    Scrolled(f32),
    /// `group-clicked(key)`.
    GroupClicked(String),
    /// `card-clicked(key)`.
    CardClicked(String),
    /// `card-right-clicked(key)`: the menu opens on that card without selecting
    /// it.
    CardRightClicked(String),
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
    on_right_clicked: Option<Message>,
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

    /// `right-clicked`.
    pub fn on_right_clicked(mut self, message: Message) -> Self {
        self.on_right_clicked = Some(message);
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
    on_right_clicked: Option<Message>,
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
                if let Some(message) = self.on_right_clicked.clone() {
                    shell.publish(message);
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

        let ring = ring_geometry(
            renderer,
            bounds.size(),
            FRAME_RADIUS,
            Point::new(CARD_LEFT, FRAME_EDGE),
            Size::new(
                ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
                CARD_HEIGHT - 2.0 * FRAME_EDGE,
            ),
            CONTENT_RADIUS,
            frame_color,
        );

        let center = bounds.center();
        let transformation = Transformation::translate(center.x + state.shift_value, center.y)
            * Transformation::scale(state.scale_value)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                renderer.draw_geometry(ring);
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

                    if hovered && let Some(message) = self.on_clicked.clone() {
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

        let ring = ring_geometry(
            renderer,
            bounds.size(),
            FRAME_RADIUS,
            Point::new(GROUP_LEFT, FRAME_EDGE),
            Size::new(
                ROW_WIDTH - GROUP_LEFT - FRAME_RIGHT,
                GROUP_HEIGHT - 2.0 * FRAME_EDGE,
            ),
            CONTENT_RADIUS,
            alpha(self.accent, GROUP_FRAME_ALPHA),
        );

        let rest = alpha(tokens.surface_0, CONTENT_ALPHA);
        let hover = alpha(tokens.surface_0, CONTENT_HOVER_ALPHA);
        let fill = mix_color(rest, hover, state.hover_value);

        let chevron_angle = state.chevron_value * std::f32::consts::FRAC_PI_2;
        let chevron = chevron_geometry(renderer, tokens, chevron_angle);

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(ring);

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

            renderer.with_translation(
                Vector::new(GROUP_CHEVRON_LEFT, (GROUP_HEIGHT - GROUP_CHEVRON) / 2.0),
                |renderer| {
                    renderer.draw_geometry(chevron);
                },
            );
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

/// The outer rounded rectangle with the content card's rounded rectangle
/// punched out, using the even-odd rule so only the frame and its 16px left
/// strip are filled.
fn ring_geometry<Renderer: geometry::Renderer>(
    renderer: &Renderer,
    size: Size,
    outer_radius: f32,
    inner_pos: Point,
    inner_size: Size,
    inner_radius: f32,
    color: Color,
) -> Renderer::Geometry {
    let mut frame = canvas::Frame::new(renderer, size);
    let path = canvas::Path::new(|builder| {
        builder.rounded_rectangle(Point::ORIGIN, size, outer_radius.into());
        builder.rounded_rectangle(inner_pos, inner_size, inner_radius.into());
    });

    frame.fill(
        &path,
        canvas::Fill {
            style: canvas::Style::Solid(color),
            rule: canvas::fill::Rule::EvenOdd,
        },
    );

    frame.into_geometry()
}

/// The group chevron, turned by its progress: 0° points right, 90° down.
fn chevron_geometry<Renderer: geometry::Renderer>(
    renderer: &Renderer,
    tokens: Tokens,
    angle: f32,
) -> Renderer::Geometry {
    let size = Size::new(GROUP_CHEVRON, GROUP_CHEVRON);
    let mut frame = canvas::Frame::new(renderer, size);

    if let Some(glyph) = crate::graphics::icons::glyph("chevron-forward") {
        let center = frame.center();
        frame.translate(Vector::new(center.x, center.y));
        frame.rotate(angle);
        frame.translate(Vector::new(-center.x, -center.y));

        let scale = GROUP_CHEVRON / glyph.viewbox;
        frame.scale(scale);
        frame.fill(&glyph.fill, tokens.text_inverse);

        if let Some(width) = glyph.stroke_width {
            frame.stroke(
                &glyph.stroke,
                canvas::Stroke::default()
                    .with_color(tokens.text_inverse)
                    .with_width(width * scale)
                    .with_line_cap(canvas::LineCap::Round)
                    .with_line_join(canvas::LineJoin::Round),
            );
        }
    }

    frame.into_geometry()
}

/// One flattened row of the list: a group header or an instance card, at the
/// position Rust gave it.
pub struct InstanceListRow<'a> {
    key: String,
    row_y: f32,
    height: f32,
    opacity: f32,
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
            body: RowBody::Card(row),
        }
    }

    /// `item.opacity`: a collapsed group's cards fade in place instead of leaving
    /// the model, so their slot stays until this reaches 0.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Stable identity for the keyed column, so a reorder keeps each row's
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
            RowBody::Card(card) => {
                let _ = card;
                CONTENT_CARD_LEFT
            }
        }
    }

    fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        match &self.body {
            RowBody::Group(row) => row.view(tokens),
            RowBody::Card(row) => row.view(tokens),
        }
    }
}

/// The rows, laid out along the rail: every row placed where the model put it and
/// pulled left at the viewport's centre.
pub struct InstanceListContent<'a> {
    rows: Vec<InstanceListRow<'a>>,
    scroll_y: f32,
    viewport_height: f32,
    intro_played: bool,
    list_intro: bool,
    content_height: f32,
}

impl<'a> InstanceListContent<'a> {
    /// An empty list at rest.
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            scroll_y: 0.0,
            viewport_height: 0.0,
            intro_played: true,
            list_intro: true,
            content_height: 0.0,
        }
    }

    /// `GameState.rows`, flattened by the caller.
    pub fn rows(mut self, rows: Vec<InstanceListRow<'a>>) -> Self {
        self.rows = rows;
        self
    }

    /// `scroll-y`: the list's smoothed offset, which the rail is measured
    /// against.
    pub fn scroll_y(mut self, scroll_y: f32) -> Self {
        self.scroll_y = scroll_y;
        self
    }

    /// `viewport-height`: the list's own height, which a `view` cannot read.
    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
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

    /// `rail-x`: a row is pulled `rail-offset` left at the viewport's centre and
    /// rests near its top and bottom, along a parabola of its own `y`.
    pub fn rail_x(&self, viewport_center_y: f32) -> f32 {
        if self.viewport_height <= 0.0 {
            return 0.0;
        }

        let t = ((viewport_center_y - self.viewport_height / 2.0) / self.viewport_height)
            .clamp(-1.0, 1.0);

        -RAIL_OFFSET * (1.0 - t * t)
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let intro_steps = (self.viewport_height / INTRO_ROW_PITCH).max(1.0);

        let mut items: Vec<(u64, Element<'a, Message>)> = Vec::with_capacity(self.rows.len() + 1);
        let mut end = 0.0_f32;

        for (index, row) in self.rows.iter().enumerate() {
            let gap = (row.row_y - end).max(0.0);
            let center = row.row_y + row.height / 2.0 - self.scroll_y;
            let left = row.base_left() + self.rail_x(center);

            let rank = ((row.row_y - self.scroll_y) / INTRO_ROW_PITCH).clamp(0.0, intro_steps);
            let delay =
                std::time::Duration::from_millis(INTRO_CARD_DELAY + (rank as u64) * INTRO_STAGGER);

            let content: Element<'a, Message> = row.view(tokens);

            // The first batch slides from 40px with the staggered ladder; a row
            // added later replays only the 24px `appear` slide.
            let content = if self.list_intro {
                Animate::enter(content, self.intro_played)
                    .offset(INTRO_DX, 0.0)
                    .duration(std::time::Duration::from_millis(INTRO_DURATION))
                    .delay(delay)
                    .easing(Easing::EaseOutQuart)
            } else {
                Animate::enter(content, true)
                    .offset(APPEAR_DX, 0.0)
                    .duration(std::time::Duration::from_millis(INTRO_DURATION))
                    .easing(Easing::EaseOutQuint)
            };

            // `row-alpha`: the collapse fade.
            let content = Animate::new(content, row.opacity)
                .duration(std::time::Duration::from_millis(300))
                .easing(Easing::EaseOutCubic);

            let slot_height = gap + row.height;
            let item: Element<'a, Message> = container(content)
                .width(Length::Fill)
                .height(Length::Fixed(slot_height))
                .padding(Padding {
                    top: gap + ROW_TOP,
                    right: 0.0,
                    bottom: 0.0,
                    left: left.max(0.0),
                })
                .into();

            let key = if row.key.is_empty() {
                stable_key(&format!("row-{index}"))
            } else {
                stable_key(&row.key)
            };
            items.push((key, item));

            end = row.row_y + row.height;
        }

        let bottom = (self.content_height - end).max(0.0);
        items.push((
            u64::MAX,
            container(space())
                .width(Length::Fill)
                .height(Length::Fixed(bottom))
                .into(),
        ));

        Element::new(RowColumn::new(items))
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
    /// The height the list is drawn at.
    ///
    /// The `.slint` element read its own `height`; iced hands a widget limits, and
    /// a `scrollable` laid out against a `Fill` limit resolves to nothing here, so
    /// the screen states the height it has to fill.
    height: Option<f32>,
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
            height: None,
            show_placeholder: false,
            placeholder_title: "",
            placeholder_hint: "",
            tool_bar: None,
        }
    }

    /// The height the list fills.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);

        self
    }

    /// `GameState.rows`.
    pub fn rows(mut self, rows: Vec<InstanceListRow<'a>>) -> Self {
        self.content = self.content.rows(rows);
        self
    }

    /// `scroll-y`: the offset the list reported last, so the rail matches the
    /// rows iced has already moved.
    pub fn scroll_y(mut self, scroll_y: f32) -> Self {
        self.content = self.content.scroll_y(scroll_y);
        self
    }

    /// `viewport-height`, which the `.slint` reads off its own `height`.
    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.content = self.content.viewport_height(viewport_height);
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

    /// `scroll-to-current`: the offset that centres the row at `row_y` in the
    /// list.
    ///
    /// iced clamps the offset to the content of the scrollable the list built and
    /// jumps where the `.slint` glides unless the move passes `smooth: false`.
    pub fn scroll_to_current(row_y: f32, row_height: f32, viewport_height: f32) -> Task<Message> {
        let y = (row_y + row_height / 2.0 - viewport_height / 2.0).max(0.0);

        operation::scroll_to(
            Id::new(SCROLL_ID),
            AbsoluteOffset {
                x: None,
                y: Some(-y),
            },
        )
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let height = self.height.map_or(Length::Fill, Length::Fixed);

        let scrollable = ScrollView::new(tokens, self.content.view(tokens))
            .id(Id::new(SCROLL_ID))
            .scrollbar_top(SCROLLBAR_TOP)
            .scrollbar_bottom(SCROLLBAR_BOTTOM)
            .on_scroll(|viewport| Message::Scrolled(content_y(&viewport)))
            .on_background_clicked(Message::FocusCleared)
            .view();

        let scrollable = container(scrollable)
            .width(Length::Fixed(VIEWPORT_WIDTH))
            .height(height);

        // The `.slint` root is 680px wide and the screen places it 320px past the
        // window's right edge, so only the first 360px are ever seen. The
        // scrollable is narrowed to that slice so iced's rail lands 8px inside
        // the window edge, where the `.slint` pins its track; the rows keep their
        // 480px width and are clipped at the same line the window clips them.

        if !self.show_placeholder && self.tool_bar.is_none() {
            return container(scrollable)
                .width(Length::Fixed(ROOT_WIDTH))
                .height(height)
                .into();
        }

        let mut body = Stack::new()
            .width(Length::Fixed(ROOT_WIDTH))
            .height(Length::Fill)
            .push(scrollable);

        if self.show_placeholder {
            body = body.push(self.placeholder(tokens));
        }

        if let Some(tool_bar) = &self.tool_bar {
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

        Animate::enter(placeholder, self.show_placeholder)
            .scale(0.9, 1.0)
            .duration(std::time::Duration::from_millis(350))
            .easing(Easing::EaseOutBack)
            .into()
    }
}

impl Default for InstancesList<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// A vertical column that keeps each child's state with its key across reorders
/// and insertions.
///
/// iced's `keyed_column` reconciles its tree by position rather than by key, so
/// inserting a row (expanding a group) shifts the trees onto the wrong widgets
/// and the trailing spacer's stateless tree ends up backing a row whose `Animate`
/// then downcasts its state and panics.
struct RowColumn<'a> {
    keys: Vec<u64>,
    children: Vec<Element<'a, Message>>,
}

struct RowColumnState {
    keys: Vec<u64>,
}

impl<'a> RowColumn<'a> {
    fn new(items: Vec<(u64, Element<'a, Message>)>) -> Self {
        let (keys, children) = items.into_iter().unzip();

        Self { keys, children }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for RowColumn<'a> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowColumnState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowColumnState {
            keys: self.keys.clone(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<RowColumnState>();
        let old_keys = std::mem::replace(&mut state.keys, self.keys.clone());
        let mut old_children: Vec<Option<Tree>> = std::mem::take(&mut tree.children)
            .into_iter()
            .map(Some)
            .collect();
        let mut children = Vec::with_capacity(self.children.len());

        for (key, child) in self.keys.iter().zip(&self.children) {
            let reused = old_keys
                .iter()
                .position(|old| old == key)
                .and_then(|index| old_children[index].take());

            match reused {
                Some(mut old) => {
                    old.diff(child);
                    children.push(old);
                }
                None => children.push(Tree::new(child)),
            }
        }

        tree.children = children;
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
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
        let limits = limits.width(Length::Fill).height(Length::Shrink);

        layout::flex::resolve(
            layout::flex::Axis::Vertical,
            renderer,
            &limits,
            Length::Fill,
            Length::Shrink,
            Padding::ZERO,
            0.0,
            Alignment::Start,
            &mut self.children,
            &mut tree.children,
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
            self.children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((child, state), layout)| {
                    child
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
        for ((child, tree), layout) in self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, tree), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        for ((child, state), layout) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            child
                .as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }
}

/// A keyed column needs a `Copy` key; this stable hash of the row uid keeps the
/// mapping identical across frames and reorders.
fn stable_key(key: &str) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    hasher.finish()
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
    use iced::advanced::Widget;
    use iced::advanced::widget::Tree;
    use iced::widget::space;
    use iced::{Element, Length, Theme};

    use crate::graphics::Tokens;

    use super::{
        CURRENT_SHIFT, CardState, GROUP_HEIGHT, GroupState, InstanceGroupRow, InstanceListCard,
        InstanceListContent, Message, ROW_WIDTH, RowColumn, accent,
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
        let content = InstanceListContent::new().viewport_height(400.0);

        assert_eq!(content.rail_x(200.0), -160.0);
        // Half a viewport above or below the centre the pull is at its end.
        assert_eq!(content.rail_x(-200.0), 0.0);
        assert_eq!(content.rail_x(600.0), 0.0);
        assert_eq!(content.rail_x(0.0), -120.0);
        // Past the viewport the parabola is clamped rather than turned around.
        assert_eq!(content.rail_x(-600.0), 0.0);
        assert_eq!(content.rail_x(1000.0), 0.0);
    }

    /// A list that has not been given its height yet has nothing to pull against,
    /// which is the `.slint`'s own guard.
    #[test]
    fn a_list_with_no_height_leaves_its_rows_on_the_rail() {
        assert_eq!(InstanceListContent::new().rail_x(120.0), 0.0);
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
        let group = || InstanceGroupRow::new("Fabric").view(tokens);
        let card = |name| InstanceListCard::new(name).view(tokens);
        let spacer = || Element::from(space());

        let old: Element<'_, Message, Theme, iced::Renderer> = Element::new(RowColumn::new(vec![
            (1, group()),
            (2, card("a")),
            (u64::MAX, spacer()),
        ]));
        let new = RowColumn::new(vec![
            (1, group()),
            (3, card("b")),
            (2, card("a")),
            (u64::MAX, spacer()),
        ]);

        let mut tree = Tree::new(&old);
        new.diff(&mut tree);

        assert_eq!(tree.children.len(), new.children.len());
        let _: &GroupState = tree.children[0].state.downcast_ref::<GroupState>();
        let _: &CardState = tree.children[1].state.downcast_ref::<CardState>();
        let _: &CardState = tree.children[2].state.downcast_ref::<CardState>();
        assert_eq!(
            tree.children[3].tag,
            new.children[3].as_widget().tag(),
            "the trailing spacer keeps its stateless tree"
        );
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
