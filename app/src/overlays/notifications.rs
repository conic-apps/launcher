// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/notifications.slint`: the floating previews in the window's
//! top-right corner and the notification centre they belong to.
//!
//! The `.slint` file owns two state globals — `TaskState` and
//! `NotificationState` — and calls into them from every card. The port takes the
//! two lists as fields and reports each call as its own [`Message`], so nothing
//! here reads application state.
//!
//! # What is the caller's
//!
//! Every timer in the file, because a widget owns none:
//!
//! * the entrance phase (`starting` for one frame, then `shown`) and the leave
//!   (`leaving` for 220ms, then `finished` / `dismiss-requested`),
//! * `TaskToast`'s five-second deadline and the hover that pauses it,
//! * the 160ms body fade before a preview's action runs,
//! * `NotificationRow`'s toss (a per-frame `animation-tick()` parabola with its
//!   own rotation), the `clear-index * 40ms` stagger of Clear all and the
//!   panel's 180ms slide.
//!
//! iced expresses neither a per-element opacity nor a subtree rotation, so the
//! cards are drawn at full strength in their final place: the caller keeps the
//! element mounted while a card is leaving and drops it when the animation ends.
//! The staggering and the toss are the shell's, next to the values they animate.
//!
//! `TaskToast`'s progress sweep (`animation-tick()` on a 1.25s period) is the
//! same kind of gap: an indeterminate task keeps a half-width bar while it has no
//! value, and does not sweep.
//!
//! # Gaps
//!
//! * `card.opacity` — a queued task's card reads 0.75 by colour here, which also
//!   dims its text.
//! * `overflow: elide` clips, as everywhere else in the port: a task's detail is
//!   cut rather than ellipsized.
//! * The 120ms `animate background` on a card's hover snaps.

use std::time::Duration;

use crate::graphics::motion::cubic_bezier;
use iced::animation::Easing;
use iced::border::Radius;
use iced::widget::Animate;
use iced::widget::Deadline;
use iced::widget::button;
use iced::widget::{
    column, container, keyed_column, mouse_area, opaque, row, space, stack, text,
};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, Vector, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::graphics::widgets::ScrollView;

const PANEL_ENTER: Duration = Duration::from_millis(220);
const PANEL_LEAVE: Duration = Duration::from_millis(180);
const ROW_ENTER: Duration = Duration::from_millis(240);
const ROW_LEAVE: Duration = Duration::from_millis(200);
const ROW_FADE_LEAVE: Duration = Duration::from_millis(160);
const CLEAR_STAGGER: Duration = Duration::from_millis(40);
const PREVIEW_LIFETIME: Duration = Duration::from_secs(5);
const PREVIEW_LEAVE: Duration = Duration::from_millis(220);

fn panel_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.0, 0.47, 0.25, 1.0, x)
}

fn panel_leave_curve(x: f32) -> f32 {
    cubic_bezier(0.47, 0.0, 1.0, 0.75, x)
}

fn row_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.0, 0.55, 0.35, 1.0, x)
}

fn row_leave_curve(x: f32) -> f32 {
    cubic_bezier(0.55, 0.0, 1.0, 0.45, x)
}

/// The toast column's `toast-width: 320px` and `toast-margin: 16px`.
const TOAST_WIDTH: f32 = 320.0;
const TOAST_MARGIN: f32 = 16.0;

/// `task-toast-pitch: 84px`, the 76px card plus its 8px gap.
const TASK_TOAST_PITCH: f32 = 84.0;

/// A task card's `height: 76px`.
const TASK_HEIGHT: f32 = 76.0;

/// A task card's and a notification card's `border-radius: 10px`.
const CARD_RADIUS: f32 = 10.0;

/// The `42px` icon column, the `32px` dismiss column, and the text's `x: 52px`
/// with a `root.width - 92px` width.
const ICON_COLUMN: f32 = 42.0;
const DISMISS_COLUMN: f32 = 32.0;
const TEXT_INSET_LEFT: f32 = 52.0;
const TEXT_INSET_RIGHT: f32 = 92.0;

/// `AppIcon`'s 20px in an icon column and its 16px in a dismiss column, plus the
/// 16px glyph on a notification's dismiss button.
const ICON_SIZE: f32 = 20.0;
const DISMISS_ICON: f32 = 16.0;

/// Both cards' 12px labels, with the title at weight 600.
const LABEL_SIZE: f32 = 12.0;

/// A task card's title's `y: 11px` / `height: 16px` and its detail's `y: 28px`
/// / `height: 36px`, and the 4px progress strip.
const TASK_TITLE_TOP: f32 = 11.0;
const TASK_TITLE_HEIGHT: f32 = 16.0;
const TASK_DETAIL_TOP: f32 = 28.0;
const TASK_DETAIL_HEIGHT: f32 = 36.0;
const TASK_BAR: f32 = 4.0;

/// A notification card's title at `y: 11px` and body starting at 28px, with the
/// `68px` floor and the `38px` / `20px` chrome above the body.
const NOTICE_TITLE_TOP: f32 = 11.0;
const NOTICE_TITLE_HEIGHT: f32 = 16.0;
const NOTICE_BODY_TOP: f32 = 28.0;
const NOTICE_MIN_HEIGHT: f32 = 68.0;
const NOTICE_TITLE_CHROME: f32 = 38.0;
const NOTICE_BODY_CHROME: f32 = 20.0;

/// The centre's `panel-width: 300px`, its `8px` scrollbar insets, `24px` side
/// padding and `8px` row spacing.
const PANEL_WIDTH: f32 = 300.0;
const PANEL_PADDING: f32 = 24.0;
const PANEL_SPACING: f32 = 8.0;

/// The two section headings, `height: 24px` at `font-size: 13px`.
const HEADING_HEIGHT: f32 = 24.0;
const HEADING_SIZE: f32 = 13.0;

/// A task row's `84px` pitch in the centre, and the `6px` / `8px` spacings.
const TASK_ROW_PITCH: f32 = 84.0;
const TASK_SPACING: f32 = 6.0;
const NOTICE_SPACING: f32 = 8.0;

/// `Clear all`: `font-size: 12px`.
const CLEAR_SIZE: f32 = 12.0;

/// The dismiss button's `Theme.surface-1.transparentize(0.82)`, and the
/// `transparentize(0.6)` its hover and press take.
const DISMISS_REST_ALPHA: f32 = 0.18;
const DISMISS_ACTIVE_ALPHA: f32 = 0.4;

/// `#f0f0f0`, the progress strip's fill.
const BAR_FILL: Color = Color {
    r: 0xf0 as f32 / 255.0,
    g: 0xf0 as f32 / 255.0,
    b: 0xf0 as f32 / 255.0,
    a: 1.0,
};

/// `drop-shadow-color: #00000073; drop-shadow-blur: 20px; drop-shadow-offset-y:
/// 6px`, the floating cards'.
const TOAST_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x73 as f32 / 255.0,
};
const TOAST_SHADOW_BLUR: f32 = 20.0;
const TOAST_SHADOW_OFFSET: f32 = 6.0;

/// `drop-shadow-color: #00000033; drop-shadow-blur: 10px`, the centre's panel.
const PANEL_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x33 as f32 / 255.0,
};
const PANEL_SHADOW_BLUR: f32 = 10.0;

/// A queued task's `opacity: 0.75`, carried by its colours.
const QUEUED_ALPHA: f32 = 0.75;

fn title() -> &'static str {
    crate::i18n::notifications::notification_overlay::notifications()
}
fn clear_all() -> &'static str {
    crate::i18n::notifications::notification_overlay::clear_all()
}
fn active_tasks() -> &'static str {
    crate::i18n::notifications::notification_overlay::active_tasks()
}

/// The two dismiss glyphs.
const TASK_DISMISS_ICON: &str = "xmark";
const NOTICE_DISMISS_ICON: &str = "checkmark-outline";

/// Slint's `Color.transparentize`.
fn transparentize(color: Color, amount: f32) -> Color {
    Color {
        a: color.a * (1.0 - amount),
        ..color
    }
}

/// The right half of a card's radius, which a dismiss column carries.
fn dismiss_border() -> Border {
    Border {
        radius: Radius {
            top_left: 0.0,
            bottom_left: 0.0,
            top_right: CARD_RADIUS,
            bottom_right: CARD_RADIUS,
        },
        ..Border::default()
    }
}

/// The dismiss column's resting fill: `surface-1.transparentize(0.82)`.
fn dismiss_rest(tokens: Tokens) -> container::Style {
    container::Style {
        background: Some(Background::Color(transparentize(
            tokens.surface_1,
            1.0 - DISMISS_REST_ALPHA,
        ))),
        border: dismiss_border(),
        ..container::Style::default()
    }
}

/// The three fills the `.slint` animates over 120ms: `surface-2` at 0.4 while
/// pressed, `surface-1` at 0.4 under the pointer, `surface-1` at 0.18 at rest.
fn dismiss_style(tokens: Tokens, status: button::Status) -> button::Style {
    let fill = match status {
        button::Status::Pressed => transparentize(tokens.surface_2, 1.0 - DISMISS_ACTIVE_ALPHA),
        button::Status::Hovered => transparentize(tokens.surface_1, 1.0 - DISMISS_ACTIVE_ALPHA),
        button::Status::Active | button::Status::Disabled => {
            transparentize(tokens.surface_1, 1.0 - DISMISS_REST_ALPHA)
        }
    };

    button::Style {
        background: Some(Background::Color(fill)),
        text_color: tokens.text,
        border: dismiss_border(),
        shadow: Shadow::default(),
        snap: false,
    }
}

/// One running task: `TaskItem` in `globals/tasks.slint`, with the two
/// `TaskText` lookups resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaskItem {
    id: u64,
    icon: String,
    title: String,
    detail: String,
    value: f32,
    max: f32,
    indeterminate: bool,
    queued: bool,
    cancelling: bool,
    /// `action-kind`: what pressing the card runs, `"none"` when it runs
    /// nothing.
    action_kind: String,
    /// `closing`: the preview's deadline passed and it is leaving.
    closing: bool,
}

impl TaskItem {
    /// A task with the struct's defaults: nothing running, nothing to press.
    pub fn new(id: u64) -> Self {
        Self {
            id,
            icon: String::new(),
            title: String::new(),
            detail: String::new(),
            value: 0.0,
            max: 0.0,
            indeterminate: false,
            queued: false,
            cancelling: false,
            action_kind: String::new(),
            closing: false,
        }
    }

    /// `id`.
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// `icon`, an `AppIcon` name.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `TaskText.title(item)`, resolved.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `TaskText.detail(item)`, resolved.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    /// `value` and `max`, the progress strip's share.
    pub fn progress(mut self, value: f32, max: f32) -> Self {
        self.value = value;
        self.max = max;
        self
    }

    /// `indeterminate`: no measurable progress, so the strip does not fill.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// `queued`: the task has not written anything yet.
    pub fn queued(mut self, queued: bool) -> Self {
        self.queued = queued;
        self
    }

    /// `cancelling`: a stop was asked for and has not landed.
    pub fn cancelling(mut self, cancelling: bool) -> Self {
        self.cancelling = cancelling;
        self
    }

    /// `action-kind`, `"none"` when the card has nothing to press.
    pub fn action_kind(mut self, action_kind: impl Into<String>) -> Self {
        self.action_kind = action_kind.into();
        self
    }

    /// `closing`.
    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }
}

/// One notice: `NotificationItem` in `globals/notifications.slint`, with the two
/// `NotificationText` lookups resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationItem {
    id: u64,
    icon: String,
    title: String,
    body: String,
    /// `has-action`: the notice runs something when its body is pressed.
    has_action: bool,
    /// `closing`.
    closing: bool,
}

impl NotificationItem {
    /// A notice with the struct's defaults.
    pub fn new(id: u64) -> Self {
        Self {
            id,
            icon: String::new(),
            title: String::new(),
            body: String::new(),
            has_action: false,
            closing: false,
        }
    }

    /// `id`.
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// `icon`, an `AppIcon` name.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `NotificationText.notification-title(item)`, resolved; `""` for an
    /// untitled notice, whose body then centres in the floor's spare height.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `NotificationText.notification-body(item)`, resolved.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    /// `has-action`.
    pub fn has_action(mut self, has_action: bool) -> Self {
        self.has_action = has_action;
        self
    }

    /// `closing`.
    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }
}

/// The 4px progress strip at the bottom of a task card: `TaskBar` in the
/// `.slint` file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TaskBar {
    value: f32,
    max: f32,
    loading: bool,
}

impl TaskBar {
    /// The `.slint` defaults: empty and not loading.
    pub fn new() -> Self {
        Self {
            value: 0.0,
            max: 0.0,
            loading: false,
        }
    }

    /// `value`, against `max`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// `max`.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// `loading`: the strip shows a sweep instead of a share. The sweep is an
    /// `animation-tick()` phase, which a widget cannot read, so the bar holds a
    /// half-width fill.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The share of the width the fill takes.
    pub fn fill(&self) -> f32 {
        if self.loading {
            0.5
        } else if self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let fill = container(space())
            .width(Length::FillPortion(1))
            .height(Length::Fill);
        let rest = container(space())
            .width(Length::FillPortion(1))
            .height(Length::Fill);
        let share = (self.fill() * 1000.0).round() as u16;

        let line = if share == 0 {
            container(space()).width(Length::Fill).height(Length::Fill)
        } else {
            container(
                row![
                    fill.width(Length::FillPortion(share)),
                    rest.width(Length::FillPortion(1000_u16.saturating_sub(share).max(1))),
                ]
                .width(Length::Fill)
                .height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(BAR_FILL)),
                ..container::Style::default()
            })
        };

        container(line)
            .width(Length::Fill)
            .height(Length::Fixed(TASK_BAR))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_2)),
                ..container::Style::default()
            })
            .into()
    }
}

impl Default for TaskBar {
    fn default() -> Self {
        Self::new()
    }
}

/// One running task: `TaskRow` in the `.slint` file.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskRow<'a> {
    item: &'a TaskItem,
}

impl<'a> TaskRow<'a> {
    /// A row over `item`.
    pub fn new(item: &'a TaskItem) -> Self {
        Self { item }
    }

    /// `item`.
    pub fn item(mut self, item: &'a TaskItem) -> Self {
        self.item = item;
        self
    }

    /// `body-clicked` and the dismiss's `clicked`, as one press each.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let card = Self::card(item, tokens, false);

        if item.action_kind == "none" || item.cancelling {
            return card;
        }

        mouse_area(card)
            .on_press(Message::TaskActivate(item.id))
            .into()
    }

    /// The card itself: icon column, two lines of text, the dismiss column and
    /// the progress strip.
    fn card(item: &TaskItem, tokens: Tokens, floating: bool) -> Element<'static, Message> {
        let icon_name = item.icon.clone();
        let title_text = item.title.clone();
        let detail_text = item.detail.clone();
        let ink = if item.queued {
            transparentize(tokens.text, 1.0 - QUEUED_ALPHA)
        } else {
            tokens.text
        };

        let icon = container(AppIcon::new(tokens, icon_name).size(ICON_SIZE).color(ink))
            .width(Length::Fixed(ICON_COLUMN))
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.mantle)),
                border: Border {
                    radius: iced::border::Radius {
                        top_left: CARD_RADIUS,
                        bottom_left: CARD_RADIUS,
                        top_right: 0.0,
                        bottom_right: 0.0,
                    },
                    ..Border::default()
                },
                ..container::Style::default()
            });

        let title = container(
            text(title_text)
                .size(LABEL_SIZE)
                .color(ink)
                .width(Length::Fill),
        )
        .height(Length::Fixed(TASK_TITLE_HEIGHT))
        .align_y(alignment::Vertical::Center);

        let detail = container(text(detail_text).size(LABEL_SIZE).color(ink))
            .height(Length::Fixed(TASK_DETAIL_HEIGHT))
            .align_y(alignment::Vertical::Top);

        let text_block = container(
            column![title, detail].spacing(TASK_DETAIL_TOP - TASK_TITLE_TOP - TASK_TITLE_HEIGHT),
        )
        .width(Length::Fill)
        .padding(Padding {
            top: TASK_TITLE_TOP,
            left: TEXT_INSET_LEFT,
            right: TEXT_INSET_RIGHT - TEXT_INSET_LEFT - ICON_COLUMN,
            bottom: 0.0,
        });

        let dismiss_ink = if item.cancelling {
            tokens.subtext_0
        } else {
            tokens.text
        };
        let dismiss_icon = container(
            AppIcon::new(tokens, TASK_DISMISS_ICON)
                .size(DISMISS_ICON)
                .color(dismiss_ink),
        )
        .width(Length::Fixed(DISMISS_COLUMN))
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center);

        let dismiss: Element<'static, Message> = if item.cancelling {
            container(dismiss_icon)
                .width(Length::Fixed(DISMISS_COLUMN))
                .height(Length::Fill)
                .style(move |_| dismiss_rest(tokens))
                .into()
        } else {
            button(dismiss_icon)
                .width(Length::Fixed(DISMISS_COLUMN))
                .height(Length::Fill)
                .padding(0)
                .style(move |_, status| dismiss_style(tokens, status))
                .on_press(Message::TaskCancel(item.id))
                .into()
        };

        let strip = TaskBar::new()
            .value(item.value)
            .max(item.max)
            .loading(item.indeterminate || item.queued)
            .view(tokens);

        let body = container(stack![
            container(
                row![icon, text_block, dismiss]
                    .width(Length::Fill)
                    .height(Length::Fixed(TASK_HEIGHT - TASK_BAR)),
            )
            .width(Length::Fill)
            .height(Length::Fixed(TASK_HEIGHT - TASK_BAR)),
            column![space().height(Length::Fill), strip]
                .width(Length::Fill)
                .height(Length::Fill),
        ])
        .width(Length::Fill)
        .height(Length::Fixed(TASK_HEIGHT))
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            },
            shadow: if floating {
                Shadow {
                    color: TOAST_SHADOW,
                    offset: Vector::new(0.0, TOAST_SHADOW_OFFSET),
                    blur_radius: TOAST_SHADOW_BLUR,
                }
            } else {
                Shadow::default()
            },
            ..container::Style::default()
        });

        body.into()
    }
}

/// One floating preview of a running task: `TaskToast` in the `.slint` file.
///
/// The card is [`TaskRow`]'s with a shadow; the entrance, the deadline and the
/// body fade are the caller's, as the module documentation says.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskToast<'a> {
    item: &'a TaskItem,
}

impl<'a> TaskToast<'a> {
    /// A toast over `item`.
    pub fn new(item: &'a TaskItem) -> Self {
        Self { item }
    }

    /// `item`.
    pub fn item(mut self, item: &'a TaskItem) -> Self {
        self.item = item;
        self
    }

    /// The 76px slot: the card floats on its own shadow, so the card is drawn
    /// inside a transparent slot rather than carrying it.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let card = TaskRow::card(item, tokens, true);

        let slot: Element<'static, Message> = container(card)
            .width(Length::Fill)
            .height(Length::Fixed(TASK_HEIGHT))
            .into();

        let slot: Element<'static, Message> = if item.action_kind == "none" {
            slot
        } else {
            mouse_area(slot)
                .on_press(Message::TaskActivate(item.id))
                .into()
        };

        let animated: Element<'static, Message> = Animate::enter(slot, !item.closing)
            .opacity(0.0, 1.0)
            .translate((48.0, 0.0), (0.0, 0.0))
            .enter_duration(ROW_ENTER)
            .enter_easing(Easing::Custom(row_enter_curve))
            .leave_duration(ROW_LEAVE)
            .leave_easing(Easing::Custom(row_leave_curve))
            .gate(true)
            .into();

        Deadline::new(animated, PREVIEW_LIFETIME, Message::TaskDeadline(item.id))
            .closing(item.closing)
            .leave(PREVIEW_LEAVE, Message::TaskExpireToast(item.id))
            .into()
    }
}

/// One notification card: `NotificationRow` in the `.slint` file.
///
/// The `.slint` component carries eight properties that only steer its own
/// animations; they are kept as builders so the caller can read the same
/// configuration, but each one's effect is the caller's: `slide-distance` and
/// `slide-on-exit` its slide, `clearing` and `clear-index` its stagger,
/// `fall-on-dismiss` its toss, `floating` this card's shadow, and
/// `fade-on-body-click` the 160ms body fade.
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationRow<'a> {
    item: &'a NotificationItem,
    slide_distance: f32,
    floating: bool,
    clearing: bool,
    clear_index: usize,
    fall_on_dismiss: bool,
    slide_on_exit: bool,
    fade_on_body_click: bool,
}

impl<'a> NotificationRow<'a> {
    /// A centre row: 24px of travel, flat, sliding on exit.
    pub fn new(item: &'a NotificationItem) -> Self {
        Self {
            item,
            slide_distance: 24.0,
            floating: false,
            clearing: false,
            clear_index: 0,
            fall_on_dismiss: false,
            slide_on_exit: true,
            fade_on_body_click: false,
        }
    }

    /// `item`.
    pub fn item(mut self, item: &'a NotificationItem) -> Self {
        self.item = item;
        self
    }

    /// `slide-distance`: how far the card travels on its way out.
    pub fn slide_distance(mut self, slide_distance: f32) -> Self {
        self.slide_distance = slide_distance;
        self
    }

    /// `floating`: a preview draws a shadow, the centre card stays flat.
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }

    /// `clearing`: the centre's Clear all is running.
    pub fn clearing(mut self, clearing: bool) -> Self {
        self.clearing = clearing;
        self
    }

    /// `clear-index`: the row's place in Clear all's 40ms stagger.
    pub fn clear_index(mut self, clear_index: usize) -> Self {
        self.clear_index = clear_index;
        self
    }

    /// `fall-on-dismiss`: a toast's toss drops the card instead of sliding it.
    pub fn fall_on_dismiss(mut self, fall_on_dismiss: bool) -> Self {
        self.fall_on_dismiss = fall_on_dismiss;
        self
    }

    /// `slide-on-exit`.
    pub fn slide_on_exit(mut self, slide_on_exit: bool) -> Self {
        self.slide_on_exit = slide_on_exit;
        self
    }

    /// `fade-on-body-click`.
    pub fn fade_on_body_click(mut self, fade_on_body_click: bool) -> Self {
        self.fade_on_body_click = fade_on_body_click;
        self
    }

    /// The slide distance's own property, which the caller's animation uses.
    pub fn travel(&self) -> f32 {
        if self.slide_on_exit || self.clearing {
            self.slide_distance
        } else {
            0.0
        }
    }

    /// The body's press runs the notice's action; the dismiss's press drops the
    /// notice (the caller decides whether only the preview goes).
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let floating = self.floating;
        let title_text = item.title.clone();
        let body_text = item.body.clone();
        let icon_name = item.icon.clone();

        let title = if item.title.is_empty() {
            None
        } else {
            Some(
                container(text(title_text).size(LABEL_SIZE).color(tokens.text))
                    .height(Length::Fixed(NOTICE_TITLE_HEIGHT))
                    .align_y(alignment::Vertical::Center),
            )
        };

        let body =
            container(text(body_text).size(LABEL_SIZE).color(tokens.text)).width(Length::Fill);

        let body_block = container(column![
            match title {
                Some(title) => column![space().height(Length::Fixed(NOTICE_TITLE_TOP)), title],
                None => column![space().height(Length::Fixed(NOTICE_BODY_TOP))],
            }
            .push(space().height(Length::Fixed(
                NOTICE_TITLE_TOP + NOTICE_TITLE_CHROME - NOTICE_BODY_CHROME
            )))
            .push(body)
            .width(Length::Fill)
        ])
        .width(Length::Fill)
        .padding(Padding {
            left: TEXT_INSET_LEFT,
            right: TEXT_INSET_RIGHT - TEXT_INSET_LEFT - ICON_COLUMN,
            ..Padding::ZERO
        });

        let icon = container(
            AppIcon::new(tokens, icon_name)
                .size(ICON_SIZE)
                .color(tokens.text),
        )
        .width(Length::Fixed(ICON_COLUMN))
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.mantle)),
            border: Border {
                radius: iced::border::Radius {
                    top_left: CARD_RADIUS,
                    bottom_left: CARD_RADIUS,
                    top_right: 0.0,
                    bottom_right: 0.0,
                },
                ..Border::default()
            },
            ..container::Style::default()
        });

        let dismiss: Element<'static, Message> = button(
            container(
                AppIcon::new(tokens, NOTICE_DISMISS_ICON)
                    .size(DISMISS_ICON)
                    .color(tokens.text),
            )
            .width(Length::Fixed(DISMISS_COLUMN))
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center),
        )
        .width(Length::Fixed(DISMISS_COLUMN))
        .height(Length::Fill)
        .padding(0)
        .style(move |_, status| dismiss_style(tokens, status))
        .on_press(Message::NotificationDismiss(item.id))
        .into();

        let card = container(
            row![icon, body_block, dismiss]
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(NOTICE_MIN_HEIGHT))
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            },
            shadow: if floating {
                Shadow {
                    color: TOAST_SHADOW,
                    offset: Vector::new(0.0, TOAST_SHADOW_OFFSET),
                    blur_radius: TOAST_SHADOW_BLUR,
                }
            } else {
                Shadow::default()
            },
            ..container::Style::default()
        });

        let content: Element<'static, Message> = if item.has_action {
            mouse_area(card)
                .on_press(Message::NotificationActivate(item.id))
                .into()
        } else {
            card.into()
        };

        let closing = item.closing || self.clearing;
        let fading_only = !self.slide_on_exit;
        let leave = if self.clearing || fading_only {
            ROW_FADE_LEAVE
        } else {
            ROW_LEAVE
        };
        let delay = if self.clearing {
            CLEAR_STAGGER * self.clear_index as u32
        } else {
            Duration::ZERO
        };
        let easing = if self.clearing || fading_only {
            Easing::EaseOutQuad
        } else {
            Easing::Custom(row_leave_curve)
        };

        let mut animate = Animate::enter(content, !closing)
            .opacity(0.0, 1.0)
            .enter_duration(ROW_ENTER)
            .enter_easing(Easing::Custom(row_enter_curve))
            .leave_duration(leave)
            .leave_easing(easing)
            .leave_delay(delay)
            .gate(true);

        if self.slide_on_exit {
            animate = animate.translate((self.slide_distance, 0.0), (0.0, 0.0));
        }

        animate.into()
    }
}

/// One floating preview: `NotificationToast` in the `.slint` file, a
/// [`NotificationRow`] with the toast's own configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationToast<'a> {
    item: &'a NotificationItem,
}

impl<'a> NotificationToast<'a> {
    /// A toast over `item`.
    pub fn new(item: &'a NotificationItem) -> Self {
        Self { item }
    }

    /// `item`.
    pub fn item(mut self, item: &'a NotificationItem) -> Self {
        self.item = item;
        self
    }

    /// `slide-distance: 48px`, floating, tossing on dismiss and fading before its
    /// action runs.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let content: Element<'static, Message> = NotificationRow::new(item)
            .slide_distance(48.0)
            .floating(true)
            .fall_on_dismiss(true)
            .fade_on_body_click(true)
            .view(tokens);

        Deadline::new(
            content,
            PREVIEW_LIFETIME,
            Message::NotificationDeadline(item.id),
        )
        .closing(item.closing)
        .leave(PREVIEW_LEAVE, Message::NotificationExpire(item.id))
        .into()
    }
}

/// The floating previews in the window's top-right corner: `NotificationToasts`
/// in the `.slint` file. Expiry leaves the centre untouched.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationToasts {
    tasks: Vec<TaskItem>,
    notifications: Vec<NotificationItem>,
}

impl NotificationToasts {
    /// The `.slint` default: no previews.
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskState.toasts`: the running task previews, drawn first.
    pub fn tasks(mut self, tasks: Vec<TaskItem>) -> Self {
        self.tasks = tasks;
        self
    }

    /// `NotificationState.toasts`: the notice previews, below the task ones.
    pub fn notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.notifications = notifications;
        self
    }

    /// The bottom of the task stack, and so the top of the notice stack.
    pub fn notice_offset(&self) -> f32 {
        if self.tasks.is_empty() {
            TOAST_MARGIN
        } else {
            TOAST_MARGIN + self.tasks.len() as f32 * TASK_TOAST_PITCH - 8.0 + 8.0
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let tasks = keyed_column(self.tasks.iter().map(|item| {
            (
                item.id,
                container(TaskToast::new(item).view(tokens))
                    .width(Length::Fill)
                    .height(Length::Fixed(TASK_TOAST_PITCH - 8.0))
                    .padding(Padding {
                        bottom: 8.0,
                        ..Padding::ZERO
                    })
                    .into(),
            )
        }))
        .width(Length::Fill);

        let notices = keyed_column(self.notifications.iter().map(|item| {
            (
                item.id,
                container(NotificationToast::new(item).view(tokens))
                    .width(Length::Fill)
                    .padding(Padding {
                        bottom: NOTICE_SPACING,
                        ..Padding::ZERO
                    })
                    .into(),
            )
        }))
        .width(Length::Fill);

        let column_ = column![tasks, notices].spacing(0.0);

        container(column_)
            .width(Length::Fixed(TOAST_WIDTH))
            .padding(Padding {
                top: TOAST_MARGIN,
                right: TOAST_MARGIN,
                ..Padding::ZERO
            })
            .into()
    }
}

/// The notification centre: `NotificationOverlay` in the `.slint` file, a
/// right-side panel like the news surface, over the shared scrim.
///
/// The panel's 180ms slide, its 220ms entrance and the `clear-index * 40ms`
/// stagger of Clear all are the caller's; so is keeping the rows mounted while
/// they leave.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationOverlay {
    visible: bool,
    clearing: bool,
    tasks: Vec<TaskItem>,
    notifications: Vec<NotificationItem>,
}

impl NotificationOverlay {
    /// The `.slint` default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `NotificationState.visible`, and with it whether the panel is drawn.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The centre's `clearing`: Clear all has started and the rows are leaving.
    pub fn clearing(mut self, clearing: bool) -> Self {
        self.clearing = clearing;
        self
    }

    /// `TaskState.tasks`, drawn above the notices.
    pub fn tasks(mut self, tasks: Vec<TaskItem>) -> Self {
        self.tasks = tasks;
        self
    }

    /// `NotificationState.notifications`.
    pub fn notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.notifications = notifications;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let visible = self.visible;

        let mut panel = column![self.heading(tokens)].spacing(PANEL_SPACING);

        if !self.tasks.is_empty() {
            panel = panel.push(self.task_section(tokens));
        }

        if !self.notifications.is_empty() {
            panel = panel.push(self.notice_section(tokens));
        }

        let panel = opaque(
            container(self.scroll(tokens, panel))
                .width(Length::Fixed(PANEL_WIDTH))
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(tokens.base)),
                    shadow: Shadow {
                        color: PANEL_SHADOW,
                        offset: Vector::ZERO,
                        blur_radius: PANEL_SHADOW_BLUR,
                    },
                    ..container::Style::default()
                }),
        );

        let panel: Element<'static, Message> = Animate::enter(panel, visible)
            .opacity(1.0, 1.0)
            .translate((PANEL_WIDTH, 0.0), (0.0, 0.0))
            .enter_duration(PANEL_ENTER)
            .enter_easing(Easing::Custom(panel_enter_curve))
            .leave_duration(PANEL_LEAVE)
            .leave_easing(Easing::Custom(panel_leave_curve))
            .into();

        let panel = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Top);

        let dismiss: Element<'static, Message> =
            mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Close)
                .into();

        let root: Element<'static, Message> = stack![dismiss, panel]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'static, Message> = opaque(root);

        let root: Element<'static, Message> = Animate::enter(root, visible)
            .opacity(1.0, 1.0)
            .enter_duration(PANEL_ENTER)
            .leave_duration(PANEL_LEAVE)
            .gate(true)
            .into();

        container(root)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }

    /// The panel's `ScrollView`, 8px inset top and bottom.
    fn scroll(
        &self,
        tokens: Tokens,
        content: impl Into<Element<'static, Message>>,
    ) -> Element<'static, Message> {
        container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 8.0,
                bottom: 8.0,
                ..Padding::ZERO
            })
            .into()
    }

    /// The heading row: the title, the count in `mauve`, the slack, Clear all.
    fn heading(&self, tokens: Tokens) -> Element<'static, Message> {
        let bold = iced::Font {
            weight: iced::font::Weight::Bold,
            ..iced::Font::DEFAULT
        };

        let clear: Element<'static, Message> = if self.clearing || self.notifications.is_empty() {
            text(clear_all()).size(CLEAR_SIZE).color(tokens.text).into()
        } else {
            mouse_area(
                text(clear_all())
                    .size(CLEAR_SIZE)
                    .color(tokens.text)
                    .width(Length::Fill),
            )
            .on_press(Message::ClearAll)
            .into()
        };

        container(
            row![
                text(title())
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.text),
                text(format!("{}", self.notifications.len()))
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.mauve),
                space().width(Length::Fill),
                Element::from(clear),
            ]
            .spacing(PANEL_SPACING)
            .align_y(alignment::Vertical::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(HEADING_HEIGHT))
        .padding(Padding::ZERO.horizontal(PANEL_PADDING))
        .into()
    }

    /// "Active tasks" and the rows under it, each at its own 84px pitch.
    fn task_section(&self, tokens: Tokens) -> Element<'static, Message> {
        let bold = iced::Font {
            weight: iced::font::Weight::Bold,
            ..iced::Font::DEFAULT
        };

        let header = container(
            row![
                text(active_tasks())
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.text),
                text(format!("{}", self.tasks.len()))
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.mauve),
            ]
            .spacing(PANEL_SPACING),
        )
        .width(Length::Fill)
        .height(Length::Fixed(HEADING_HEIGHT));

        let rows = column![header].spacing(TASK_SPACING).push(
            keyed_column(self.tasks.iter().map(|item| {
                let row: Element<'static, Message> = Animate::enter(
                    container(self.task_row(tokens, item))
                        .width(Length::Fill)
                        .height(Length::Fixed(TASK_ROW_PITCH - 8.0)),
                    true,
                )
                .opacity(0.0, 1.0)
                .translate((24.0, 0.0), (0.0, 0.0))
                .enter_duration(ROW_ENTER)
                .enter_easing(Easing::Custom(row_enter_curve))
                .into();
                (item.id, row)
            }))
            .width(Length::Fill)
            .spacing(TASK_SPACING),
        );

        container(rows)
            .width(Length::Fill)
            .padding(Padding::ZERO.horizontal(PANEL_PADDING))
            .into()
    }

    fn task_row(&self, tokens: Tokens, item: &TaskItem) -> Element<'static, Message> {
        TaskRow::new(item).view(tokens)
    }

    /// The notices, each in its own slot: a card's height follows its text, so
    /// they stack in a column rather than at a pitch.
    fn notice_section(&self, tokens: Tokens) -> Element<'static, Message> {
        let rows = keyed_column(self.notifications.iter().enumerate().map(|(index, item)| {
            let row: Element<'static, Message> = NotificationRow::new(item)
                .clearing(self.clearing)
                .clear_index(index)
                .slide_on_exit(false)
                .view(tokens);
            (item.id, row)
        }))
        .spacing(NOTICE_SPACING)
        .width(Length::Fill);

        container(rows)
            .width(Length::Fill)
            .padding(Padding::ZERO.horizontal(PANEL_PADDING))
            .into()
    }
}

/// The two lists' calls, one variant per `TaskState` / `NotificationState` call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `NotificationState.close`, from the scrim.
    Close,
    /// `NotificationState.clear`, once Clear all's stagger ended.
    ClearAll,
    /// `TaskState.activate`: the task's card was pressed.
    TaskActivate(u64),
    /// `TaskState.request-cancel`: the task's X was pressed.
    TaskCancel(u64),
    /// A task preview's five seconds ran out with the pointer away.
    TaskDeadline(u64),
    /// `TaskState.expire-toast`: the preview's deadline passed or it was
    /// dismissed.
    TaskExpireToast(u64),
    /// A notice preview's five seconds ran out with the pointer away.
    NotificationDeadline(u64),
    /// `NotificationState.activate`: the notice's action runs.
    NotificationActivate(u64),
    /// `NotificationState.dismiss`: the notice itself goes.
    NotificationDismiss(u64),
    /// `NotificationState.expire`: only the preview goes.
    NotificationExpire(u64),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn tokens() -> Tokens {
        Tokens::new(Flavor::Mocha, false)
    }

    #[test]
    fn the_bar_fills_by_its_share() {
        assert_eq!(TaskBar::new().max(10.0).value(5.0).fill(), 0.5);
        assert_eq!(TaskBar::new().max(10.0).value(20.0).fill(), 1.0);
        assert_eq!(TaskBar::new().max(0.0).value(3.0).fill(), 0.0);
        assert_eq!(TaskBar::new().loading(true).fill(), 0.5);
    }

    #[test]
    fn a_closed_centre_draws_nothing() {
        let centre = NotificationOverlay::new();

        assert!(!centre.visible);
        let _: Element<'_, Message> = centre.view(tokens());
    }

    #[test]
    fn the_centre_draws_both_lists() {
        let centre = NotificationOverlay::new()
            .visible(true)
            .tasks(vec![
                TaskItem::new(1)
                    .icon("download")
                    .title("Downloading")
                    .detail("assets")
                    .progress(1.0, 4.0),
            ])
            .notifications(vec![
                NotificationItem::new(2).icon("checkmark").body("Done"),
                NotificationItem::new(3)
                    .icon("alert")
                    .title("Heads up")
                    .body("Something happened")
                    .has_action(true),
            ]);

        let _: Element<'_, Message> = centre.view(tokens());
    }

    #[test]
    fn the_previews_stack_tasks_first() {
        let toasts = NotificationToasts::new()
            .tasks(vec![TaskItem::new(1), TaskItem::new(2)])
            .notifications(vec![NotificationItem::new(3).body("Done")]);

        assert_eq!(
            toasts.notice_offset(),
            TOAST_MARGIN + 2.0 * TASK_TOAST_PITCH - 8.0 + 8.0
        );
        let _: Element<'_, Message> = toasts.view(tokens());
    }

    #[test]
    fn a_centre_row_does_not_slide_but_a_toast_does() {
        let item = NotificationItem::new(1);
        let row = NotificationRow::new(&item).slide_on_exit(false);
        let toast = NotificationRow::new(&item);

        assert_eq!(row.travel(), 0.0);
        assert_eq!(toast.travel(), 24.0);
    }
}
