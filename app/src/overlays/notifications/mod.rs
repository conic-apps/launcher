// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The floating previews in the window's top-right corner and the notification
//! centre they belong to.
//!
//! The two lists are fields and each call is reported as its own [`Message`], so
//! nothing here reads application state. Widgets own no timers: the caller keeps
//! a card mounted for its leave, drops it when the animation ends, and drives
//! the five-second deadline and Clear all stagger through
//! [`iced::widget::Deadline`] and its own clock.
//!
//! iced has no opacity on a plain container, so a queued card dims its ink
//! rather than the whole card; long task details are clipped rather than
//! ellipsized, and the toast body fade runs as the normal leave.

mod notice_row;
mod panel;
mod task_row;
mod toasts;
mod toss;

pub use notice_row::{NotificationRow, NotificationToast};
pub use panel::{NotificationOverlay, PANEL_WIDTH};
pub use task_row::{TaskBar, TaskRow, TaskToast};
pub use toasts::NotificationToasts;

use std::time::Duration;

use iced::border::Radius;
use iced::widget::container;
use iced::{Background, Border, Color, Element, Length, alignment};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, PressableFill};

pub(super) const ROW_ENTER: Duration = Duration::from_millis(240);
pub(super) const ROW_LEAVE: Duration = Duration::from_millis(200);
pub(super) const ROW_FADE_LEAVE: Duration = Duration::from_millis(160);
pub(crate) const PREVIEW_LIFETIME: Duration = Duration::from_secs(5);
pub(crate) use crate::services::notifications::{CLEAR_STAGGER, PREVIEW_LEAVE};

pub(super) const TASK_HEIGHT: f32 = 76.0;
pub(super) const CARD_RADIUS: f32 = 10.0;

pub(super) const ICON_COLUMN: f32 = 42.0;
pub(super) const DISMISS_COLUMN: f32 = 32.0;
pub(super) const TEXT_INSET_LEFT: f32 = 52.0;
pub(super) const TEXT_INSET_RIGHT: f32 = 92.0;

const ICON_SIZE: f32 = 20.0;
const DISMISS_ICON: f32 = 16.0;

pub(super) const LABEL_SIZE: f32 = 12.0;
pub(super) const NOTICE_SPACING: f32 = 8.0;

const DISMISS_REST_ALPHA: f32 = 0.18;
const DISMISS_ACTIVE_ALPHA: f32 = 0.4;

pub(super) const TOAST_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x73 as f32 / 255.0,
};
pub(super) const TOAST_SHADOW_BLUR: f32 = 20.0;
pub(super) const TOAST_SHADOW_OFFSET: f32 = 6.0;

pub(super) fn row_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.0, 0.55, 0.35, 1.0, x)
}

pub(super) fn row_leave_curve(x: f32) -> f32 {
    cubic_bezier(0.55, 0.0, 1.0, 0.45, x)
}

/// Scales the alpha by `1 - amount`.
pub(super) fn transparentize(color: Color, amount: f32) -> Color {
    Color {
        a: color.a * (1.0 - amount),
        ..color
    }
}

fn dismiss_radius() -> Radius {
    Radius {
        top_left: 0.0,
        bottom_left: 0.0,
        top_right: CARD_RADIUS,
        bottom_right: CARD_RADIUS,
    }
}

pub(super) fn dismiss_button(
    tokens: Tokens,
    icon: &'static str,
    ink: Color,
    enabled: bool,
    message: Message,
) -> Element<'static, Message> {
    let content = container(AppIcon::new(tokens, icon).size(DISMISS_ICON).color(ink))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center);

    let mut dismiss = PressableFill::new(content)
        .rest(transparentize(tokens.surface_1, 1.0 - DISMISS_REST_ALPHA))
        .hover(transparentize(tokens.surface_1, 1.0 - DISMISS_ACTIVE_ALPHA))
        .press(transparentize(tokens.surface_2, 1.0 - DISMISS_ACTIVE_ALPHA))
        .border(Border {
            radius: dismiss_radius(),
            ..Border::default()
        })
        .size(Length::Fixed(DISMISS_COLUMN), Length::Fill)
        .duration(Duration::from_millis(120))
        .enabled(enabled);
    if enabled {
        dismiss = dismiss.on_press(message);
    }
    dismiss.into()
}

pub(super) fn icon_column(tokens: Tokens, icon: String, ink: Color) -> Element<'static, Message> {
    container(AppIcon::new(tokens, icon).size(ICON_SIZE).color(ink))
        .width(Length::Fixed(ICON_COLUMN))
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.mantle)),
            border: Border {
                radius: Radius {
                    top_left: CARD_RADIUS,
                    bottom_left: CARD_RADIUS,
                    top_right: 0.0,
                    bottom_right: 0.0,
                },
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// What a press on a task card runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TaskActionKind {
    #[default]
    None,
    Cancel,
}

/// One running task, with its two sentences resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaskItem {
    pub(super) id: u64,
    pub(super) icon: String,
    pub(super) title: String,
    pub(super) detail: String,
    pub(super) value: f32,
    pub(super) max: f32,
    pub(super) indeterminate: bool,
    pub(super) queued: bool,
    pub(super) cancelling: bool,
    /// What pressing the card runs.
    pub(super) action_kind: TaskActionKind,
    /// The preview's deadline passed and it is leaving.
    pub(super) closing: bool,
}

impl TaskItem {
    /// A task with nothing running and nothing to press.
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
            action_kind: TaskActionKind::None,
            closing: false,
        }
    }

    /// An `AppIcon` name.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    /// The progress strip's share.
    pub fn progress(mut self, value: f32, max: f32) -> Self {
        self.value = value;
        self.max = max;
        self
    }

    /// No measurable progress, so the strip does not fill.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// The task has not written anything yet.
    pub fn queued(mut self, queued: bool) -> Self {
        self.queued = queued;
        self
    }

    /// A stop was asked for and has not landed.
    pub fn cancelling(mut self, cancelling: bool) -> Self {
        self.cancelling = cancelling;
        self
    }

    /// What pressing the card runs.
    pub fn action_kind(mut self, action_kind: TaskActionKind) -> Self {
        self.action_kind = action_kind;
        self
    }

    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }
}

/// One notice, with its two sentences resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationItem {
    pub(super) id: u64,
    pub(super) icon: String,
    pub(super) title: String,
    pub(super) body: String,
    /// The notice runs something when its body is pressed.
    pub(super) has_action: bool,
    pub(super) closing: bool,
    /// A toast's toss is in flight.
    pub(super) falling: bool,
}

impl NotificationItem {
    /// A notice with no content.
    pub fn new(id: u64) -> Self {
        Self {
            id,
            icon: String::new(),
            title: String::new(),
            body: String::new(),
            has_action: false,
            closing: false,
            falling: false,
        }
    }

    /// An `AppIcon` name.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// The resolved title; empty for an untitled notice, whose body centres in
    /// the floor's spare height.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    pub fn has_action(mut self, has_action: bool) -> Self {
        self.has_action = has_action;
        self
    }

    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }

    pub fn falling(mut self, falling: bool) -> Self {
        self.falling = falling;
        self
    }
}

/// The notification card for one projected centre entry.
pub fn notification_item(
    card: &crate::services::notifications::NotificationCard,
) -> NotificationItem {
    NotificationItem::new(card.id)
        .icon(card.icon.as_str())
        .title(card.title.as_str())
        .body(card.body.as_str())
        .has_action(card.has_action)
        .closing(card.closing)
        .falling(card.falling)
}

/// The task card for one shared task row.
pub fn task_item(item: &crate::shared::TaskItem) -> TaskItem {
    TaskItem::new(item.id)
        .icon(item.icon)
        .title(item.title.clone())
        .detail(item.detail.clone())
        .progress(item.value, item.max)
        .indeterminate(item.indeterminate)
        .queued(item.queued)
        .cancelling(item.cancelling)
        .action_kind(if item.failed {
            TaskActionKind::None
        } else if item.running {
            TaskActionKind::Cancel
        } else {
            TaskActionKind::None
        })
        .closing(item.closing)
}

/// The notification centre layer from the shared controllers' state.
pub fn overlay_layer(
    notifications: &crate::services::notifications::Notifications,
    tasks: &crate::shared::TaskState,
    tokens: Tokens,
) -> Element<'static, Message> {
    NotificationOverlay::new()
        .visible(notifications.visible())
        .clearing(notifications.clearing())
        .notifications(
            notifications
                .items()
                .iter()
                .map(notification_item)
                .collect(),
        )
        .tasks(tasks.items.iter().map(task_item).collect())
        .view(tokens)
}

/// The floating notification previews from the shared controllers' state.
pub fn toasts_layer(
    notifications: &crate::services::notifications::Notifications,
    tasks: &crate::shared::TaskState,
    tokens: Tokens,
) -> Element<'static, Message> {
    NotificationToasts::new()
        .notifications(
            notifications
                .previews()
                .iter()
                .map(notification_item)
                .collect(),
        )
        .tasks(tasks.previews.iter().map(task_item).collect())
        .view(tokens)
}

/// The two lists' calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The scrim was pressed.
    Close,
    /// Clear all's stagger ended, so the cards go.
    ClearAll,
    /// The task's card was pressed.
    TaskActivate(u64),
    /// The task's X was pressed.
    TaskCancel(u64),
    /// A task preview's five seconds ran out with the pointer away.
    TaskDeadline(u64),
    /// The preview's deadline passed or it was dismissed.
    TaskExpireToast(u64),
    /// A notice preview's five seconds ran out with the pointer away.
    NotificationDeadline(u64),
    /// The notice's action runs.
    NotificationActivate(u64),
    /// The notice itself goes.
    NotificationDismiss(u64),
    /// The checkmark on a toast started its toss.
    NotificationFall(u64),
    /// The toss landed: the notice and its preview are dropped.
    NotificationFallDone(u64),
    /// Only the preview goes.
    NotificationExpire(u64),
}
