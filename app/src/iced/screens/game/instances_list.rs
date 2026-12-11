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
//! so a gap in the model stays a gap, and a row that is fading out keeps its slot
//! until the model drops the row.
//!
//! The view fills the box it is given, which is the `.slint` root's 680px: the
//! screen places it so that its rightmost 320px hangs past the window, and that
//! overhang is what the toolbar, the empty state and the scrollbar are inset from.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `opacity` on a row, and the three values the entrance multiplies into it
//!   (`intro-alpha`, `appear-alpha`, `row-alpha`): iced has no per-widget
//!   opacity. The `.slint` removes a row once `opacity > 0.01` fails, which is the
//!   test the port applies, so the entrance, the collapse and the empty state's
//!   own `enter` (350ms, `ease-out-back`, with its 0.9 to 1.0 scale) all jump to
//!   their ends instead of playing — the one gap every gathered `animate` below
//!   shares, since they are all widget state and this is a `view`.
//! * The entrance's delay ladder (`intro-card-delay` 165ms, `intro-stagger` 30ms
//!   per card row, `intro-top` captured when it starts): the offsets (`intro-dx`
//!   40px, `appear-dx` 24px, and the scrollbar's own `intro-dx`) are exact, the
//!   easing and the stagger are not.
//! * The two `Path`s: each row's frame is one path with the content card punched
//!   out of it, so the card's translucent fill lands on whatever is behind the
//!   row. Two nested boxes paint the frame first and the fill over it, which
//!   leaves the card body tinted where the punch-out keeps it clear — the same
//!   two-box stand-in `components/instance_card.rs` uses.
//! * `changed dropdown-open => { root.target-y = root.scroll-y }`, which freezes
//!   the glide while a menu is down: iced's scrollable only moves on a gesture, so
//!   there is no glide to freeze.
//! * The FLIP: `y` animates 400ms on a reorder and 300ms on a collapse, which is
//!   what makes a row glide along the rail. A row is drawn where the model put
//!   it, and the rail's `rail-x` follows it there.
//! * `transform-scale-x/y` on a card: 0.99 while pressed and 1.03 while it is the
//!   current one, over 100ms. The current card's 1.03 is
//!   `Scaled`'s; the 0.99 is the pointer's state, which
//!   a `view` cannot read.
//! * `InstanceListCard`'s `TouchArea` covers the frame's left strip as well as
//!   the content card, and a press anywhere on it counts. iced's `button` hovers
//!   over its own bounds only, so the strip is a `MouseArea` that reports the
//!   same press but lights no fill; the content card keeps the three fills
//!   (`has-hover` 0.8, `pressed` 1.0, at rest 0.4).
//! * The group row's `animate background { 200ms }`, its chevron's
//!   `transform-rotation` over 200ms and the dropdown's `chevron-flip`: a
//!   `button`'s status style and an `AppIcon` are drawn once per frame, so the
//!   group's fill snaps and the chevron swaps `chevron-forward` for
//!   `chevron-down`, which is where its 90 degrees end.
//! * `Image`'s `animate opacity { 200ms }` on a card's background: a picture that
//!   is decoded after the row is up pops instead of fading. An `image::Handle`
//!   cannot be measured from a `view` either, so `background.width > 0` is read
//!   as "the caller passed a handle".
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
//! * `GameTime.last-played` and the group titles are `@tr` lookups; like every
//!   other translated string here they arrive as props.
//! * `right-clicked(x, y)` reports the window position so the global dropdown can
//!   anchor itself. iced positions its own overlays, so the message carries the
//!   row's key alone.

use iced::border::Radius;
use iced::font::Weight;
use iced::widget::text::Wrapping;
use iced::widget::{Id, MouseArea, Row, Stack, button, column, container, image, space, text};
use iced::widget::{operation, scrollable::AbsoluteOffset};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Font, Length, Padding, Pixels,
    Shadow, Task,
};

use conic_iced_ui::components::AppIcon;
use conic_iced_ui::components::scroll_view::{ScrollView, content_y};
use conic_iced_ui::{Scaled, Tokens};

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
const CARD_LEFT: f32 = 16.0;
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

/// `current-shift`: the current card's `x` nudge.
const CURRENT_SHIFT: f32 = -20.0;

/// `card-left`, and `group-left` 40px to its left.
const CONTENT_CARD_LEFT: f32 = 200.0;
const CONTENT_GROUP_LEFT: f32 = 160.0;

/// `rail-offset`: how far a row is pulled left at the viewport's centre.
const RAIL_OFFSET: f32 = 160.0;

/// A row's entrance offsets: `intro-dx` while `GameIntro.played` is false, and
/// `appear-dx` while the row has not been revealed.
const INTRO_DX: f32 = 40.0;
const APPEAR_DX: f32 = 24.0;

/// `visible: self.opacity > 0.01`.
const ROW_VISIBLE: f32 = 0.01;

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

/// The 320px the `.slint` keeps the toolbar, the placeholder and the scrollbar
/// away from its root's right edge, since the root overhangs the window.
const OVERHANG: f32 = 320.0;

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
        let current = self.current;
        let frame = if current {
            alpha(tokens.lavender, FRAME_ALPHA)
        } else {
            alpha(tokens.surface_1, FRAME_ALPHA)
        };

        let frame = container(self.content(tokens))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: FRAME_EDGE,
                right: FRAME_RIGHT,
                bottom: FRAME_EDGE,
                left: CARD_LEFT,
            })
            .style(move |_| filled(frame, FRAME_RADIUS));

        let row = container(frame)
            .width(Length::Fixed(ROW_WIDTH))
            .height(Length::Fixed(CARD_HEIGHT));

        // `card-touch` covers the frame as well as the content card, so a press
        // on the colour strip counts too.
        let row: Element<'a, Message> = match &self.on_right_clicked {
            Some(message) => MouseArea::new(row).on_right_press(message.clone()).into(),
            None => row.into(),
        };

        let row = match &self.on_clicked {
            Some(message) => MouseArea::new(row).on_press(message.clone()).into(),
            None => row,
        };

        // `transform-scale-x: root.item.current ? 1.03 : 1.0`.
        if current {
            Scaled::new(row, CURRENT_SCALE).into()
        } else {
            row
        }
    }

    /// The content card: the fill the pointer changes, the picture, the name and
    /// the details.
    fn content(&self, tokens: Tokens) -> Element<'a, Message> {
        let mut card = Stack::new().width(Length::Fill).height(Length::Fill);

        if let Some(background) = self.background.clone() {
            card = card.push(self.background_layer(background));
        }

        card = card.push(self.name_layer(tokens));
        card = card.push(self.details_layer(tokens));

        let current = self.current;
        let card = button(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(0)
            .style(move |_, status| content_fill(tokens, current, status));

        match &self.on_clicked {
            Some(message) => card.on_press(message.clone()).into(),
            None => card.into(),
        }
    }

    /// `Image { x: 100px; width: parent.width - 100px; height: 100%;
    /// image-fit: cover }`, flush with the content card's right edge.
    fn background_layer(&self, handle: image::Handle) -> Element<'a, Message> {
        let picture = image(handle)
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover)
            // iced's rounded clip is rectangular, so the picture carries the two
            // corners the content card would have clipped it to.
            .border_radius(Radius {
                top_right: CONTENT_RADIUS,
                bottom_right: CONTENT_RADIUS,
                ..Radius::default()
            });

        container(picture)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: BACKGROUND_INSET,
            })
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
                .font(Font {
                    weight: Weight::Bold,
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
        let accent = self.accent;

        let frame = container(self.content(tokens))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: FRAME_EDGE,
                right: FRAME_RIGHT,
                bottom: FRAME_EDGE,
                left: GROUP_LEFT,
            })
            .style(move |_| filled(alpha(accent, GROUP_FRAME_ALPHA), FRAME_RADIUS));

        // `AppIcon { name: "chevron-forward" }` at `x: 4px`, over the accent
        // strip. An open group turns it 90 degrees into `chevron-down`.
        let chevron = container(
            AppIcon::new(
                tokens,
                if self.collapsed {
                    "chevron-forward"
                } else {
                    "chevron-down"
                },
            )
            .size(GROUP_CHEVRON)
            .color(tokens.text_inverse)
            .view(),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: (GROUP_HEIGHT - GROUP_CHEVRON) / 2.0,
            right: 0.0,
            bottom: 0.0,
            left: GROUP_CHEVRON_LEFT,
        });

        let row = Stack::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .push(chevron)
            .push(frame);

        let row = container(row)
            .width(Length::Fixed(ROW_WIDTH))
            .height(Length::Fixed(GROUP_HEIGHT));

        // `group-touch` covers the accent strip as well as the content card.
        match &self.on_clicked {
            Some(message) => MouseArea::new(row).on_press(message.clone()).into(),
            None => row.into(),
        }
    }

    /// The card's fill and the title row over it.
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

        // `HorizontalLayout { x: 20px + 16px; height: 14px }` with no `y`: the row
        // starts at the content card's top edge.
        let title = container(title)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: GROUP_TITLE_LEFT - GROUP_LEFT,
            });

        let card = button(title)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(0)
            .style(move |_, status| group_fill(tokens, status));

        match &self.on_clicked {
            Some(message) => card.on_press(message.clone()).into(),
            None => card.into(),
        }
    }
}

/// One flattened row of the list: a group header or an instance card, at the
/// position Rust gave it.
pub struct InstanceListRow<'a> {
    row_y: f32,
    height: f32,
    opacity: f32,
    appear: bool,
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
            row_y,
            height,
            opacity: 1.0,
            appear: true,
            body: RowBody::Group(row),
        }
    }

    /// A `GameRow` of kind `instance`, at the `row-y` and `height` the model
    /// gives it.
    pub fn card(row_y: f32, height: f32, row: InstanceListCard<'a>) -> Self {
        Self {
            row_y,
            height,
            opacity: 1.0,
            appear: true,
            body: RowBody::Card(row),
        }
    }

    /// `item.opacity`: a collapsed group's cards fade in place instead of leaving
    /// the model, so their slot stays until this reaches 0.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// `item.appear`: false while a row that was just added is being revealed.
    pub fn appear(mut self, appear: bool) -> Self {
        self.appear = appear;
        self
    }

    /// Where the row's own box starts along the rail: `card-left` or
    /// `group-left`, plus the current card's `current-shift`.
    fn base_left(&self) -> f32 {
        match &self.body {
            RowBody::Group(_) => CONTENT_GROUP_LEFT,
            RowBody::Card(card) => {
                CONTENT_CARD_LEFT + if card.current { CURRENT_SHIFT } else { 0.0 }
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
}

impl<'a> InstanceListContent<'a> {
    /// An empty list at rest.
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            scroll_y: 0.0,
            viewport_height: 0.0,
            intro_played: true,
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
        let mut rows = column![].width(Length::Fill);
        let intro_dx = if self.intro_played { 0.0 } else { INTRO_DX };

        // Rows carry the `y` Rust computed, so a gap between two of them is a gap
        // here too, including the slot a fading row still holds.
        let mut end = 0.0_f32;

        for row in &self.rows {
            if row.row_y > end {
                rows = rows.push(space().height(Length::Fixed(row.row_y - end)));
            }

            // `visible: self.opacity > 0.01`: a fading row must not take a press
            // from what it covers, and keeps its slot while it goes.
            if row.opacity <= ROW_VISIBLE {
                rows = rows.push(space().height(Length::Fixed(row.height)));
            } else {
                let center = row.row_y + row.height / 2.0 - self.scroll_y;
                let appear_dx = if row.appear { 0.0 } else { APPEAR_DX };
                let left = intro_dx + appear_dx + row.base_left() + self.rail_x(center);

                rows = rows.push(
                    container(row.view(tokens))
                        .width(Length::Fill)
                        .height(Length::Fixed(row.height))
                        .padding(Padding {
                            top: ROW_TOP,
                            right: 0.0,
                            bottom: 0.0,
                            left: left.max(0.0),
                        }),
                );
            }

            end = row.row_y + row.height;
        }

        rows.into()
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
    tool_bar: Option<InstancesListToolBar<'a>>,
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

    /// `GameState.show-placeholder`: the empty state over the list.
    pub fn show_placeholder(mut self, show_placeholder: bool) -> Self {
        self.show_placeholder = show_placeholder;
        self
    }

    /// `@tr("No matching instances")`.
    pub fn placeholder_title(mut self, placeholder_title: &'a str) -> Self {
        self.placeholder_title = placeholder_title;
        self
    }

    /// `@tr("Consider creating a new instance")`.
    pub fn placeholder_hint(mut self, placeholder_hint: &'a str) -> Self {
        self.placeholder_hint = placeholder_hint;
        self
    }

    /// The `InstancesListToolBar` the `.slint` places itself. The port takes the
    /// one its caller built, because the toolbar reads `GameState`.
    pub fn tool_bar(mut self, tool_bar: InstancesListToolBar<'a>) -> Self {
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

        let scrollable = container(scrollable).width(Length::Fill).height(height);

        // The `.slint` root is 680px wide and the screen places it 320px past the
        // window's right edge, so that strip is never seen and the `.slint` pins
        // its scrollbar 8px its side of it. Narrowing the viewport by the same
        // 320px puts iced's rail where the `.slint` draws its track and clips
        // exactly what the window clips.
        let scrollable = container(scrollable)
            .width(Length::Fill)
            .height(height)
            .padding(Padding {
                top: 0.0,
                right: OVERHANG,
                bottom: 0.0,
                left: 0.0,
            });

        if !self.show_placeholder && self.tool_bar.is_none() {
            return scrollable.into();
        }

        let mut body = Stack::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .push(scrollable);

        if self.show_placeholder {
            body = body.push(self.placeholder(tokens));
        }

        if let Some(tool_bar) = &self.tool_bar {
            // `x: root.width - 320px - self.width`, `y: 8px`, and above both the
            // list and the empty state.
            body = body.push(
                container(tool_bar.view(tokens).map(Message::ToolBar))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Padding {
                        top: TOOL_BAR_TOP,
                        right: OVERHANG,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .align_x(iced::alignment::Horizontal::Right)
                    .align_y(iced::alignment::Vertical::Top),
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

        container(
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
        .into()
    }
}

impl Default for InstancesList<'_> {
    fn default() -> Self {
        Self::new()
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

/// `card-touch.pressed && !current ? Theme.surface-0 : has-hover ?
/// Theme.surface-0.with-alpha(0.8) : Theme.surface-0.with-alpha(0.4)`.
fn content_fill(tokens: Tokens, current: bool, status: button::Status) -> button::Style {
    // The `.slint` leaves the pressed fill alone for the card the list is on, so
    // a current card keeps the hover fill under the pointer.
    let fill = match status {
        button::Status::Pressed if !current => tokens.surface_0,
        button::Status::Pressed | button::Status::Hovered => {
            alpha(tokens.surface_0, CONTENT_HOVER_ALPHA)
        }
        button::Status::Active | button::Status::Disabled => alpha(tokens.surface_0, CONTENT_ALPHA),
    };

    button_style(tokens, fill, CONTENT_RADIUS)
}

/// `group-touch.has-hover ? Theme.surface-0.with-alpha(0.8) :
/// Theme.surface-0.with-alpha(0.4)`.
fn group_fill(tokens: Tokens, status: button::Status) -> button::Style {
    let fill = match status {
        button::Status::Hovered | button::Status::Pressed => {
            alpha(tokens.surface_0, CONTENT_HOVER_ALPHA)
        }
        button::Status::Active | button::Status::Disabled => alpha(tokens.surface_0, CONTENT_ALPHA),
    };

    button_style(tokens, fill, CONTENT_RADIUS)
}

fn button_style(tokens: Tokens, fill: Color, radius: f32) -> button::Style {
    button::Style {
        background: Some(Background::Color(fill)),
        text_color: tokens.default_text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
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
    use iced::{Element, Length, Theme};

    use conic_iced_ui::Tokens;

    use super::{
        CURRENT_SHIFT, GROUP_HEIGHT, InstanceGroupRow, InstanceListCard, InstanceListContent,
        Message, ROW_WIDTH, accent,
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

        let row = super::InstanceListRow::card(0.0, 58.0, InstanceListCard::new("Latest"));
        let nudge =
            super::InstanceListRow::card(0.0, 58.0, InstanceListCard::new("Latest").current(true));

        assert_eq!(nudge.base_left(), row.base_left() + CURRENT_SHIFT);
    }
}
