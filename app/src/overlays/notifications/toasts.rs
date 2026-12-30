// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The floating previews in the window's top-right corner.

use iced::widget::{column, container, keyed_column};
use iced::{Element, Length, Padding, alignment};

use crate::graphics::theme::Tokens;

use super::{
    Message, NOTICE_SPACING, NotificationItem, NotificationToast, TASK_HEIGHT, TaskItem, TaskToast,
};

const TOAST_WIDTH: f32 = 320.0;
const TOAST_MARGIN: f32 = 16.0;

#[cfg(test)]
const TASK_TOAST_PITCH: f32 = 84.0;

/// The floating previews in the window's top-right corner. Expiry leaves the
/// centre untouched.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationToasts {
    tasks: Vec<TaskItem>,
    notifications: Vec<NotificationItem>,
}

impl NotificationToasts {
    /// The default: no previews.
    pub fn new() -> Self {
        Self::default()
    }

    /// The running task previews, drawn first.
    pub fn tasks(mut self, tasks: Vec<TaskItem>) -> Self {
        self.tasks = tasks;
        self
    }

    /// The notice previews, below the task ones.
    pub fn notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.notifications = notifications;
        self
    }

    /// The bottom of the task stack, and so the top of the notice stack.
    #[cfg(test)]
    pub fn notice_offset(&self) -> f32 {
        if self.tasks.is_empty() {
            TOAST_MARGIN
        } else {
            TOAST_MARGIN + self.tasks.len() as f32 * TASK_TOAST_PITCH - 8.0 + 8.0
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut stack = column![]
            .width(Length::Fixed(TOAST_WIDTH))
            .spacing(NOTICE_SPACING);

        if !self.tasks.is_empty() {
            let tasks = keyed_column(self.tasks.iter().map(|item| {
                (
                    item.id,
                    container(TaskToast::new(item).view(tokens))
                        .width(Length::Fill)
                        .height(Length::Fixed(TASK_HEIGHT))
                        .into(),
                )
            }))
            .width(Length::Fill)
            .spacing(NOTICE_SPACING);
            stack = stack.push(tasks);
        }

        if !self.notifications.is_empty() {
            let notices = keyed_column(self.notifications.iter().map(|item| {
                (
                    item.id,
                    container(NotificationToast::new(item).view(tokens))
                        .width(Length::Fill)
                        .into(),
                )
            }))
            .width(Length::Fill)
            .spacing(NOTICE_SPACING);
            stack = stack.push(notices);
        }

        container(stack)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: TOAST_MARGIN,
                right: TOAST_MARGIN,
                ..Padding::ZERO
            })
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Top)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    #[test]
    fn the_previews_stack_tasks_first() {
        let toasts = NotificationToasts::new()
            .tasks(vec![TaskItem::new(1), TaskItem::new(2)])
            .notifications(vec![NotificationItem::new(3).body("Done")]);

        assert_eq!(
            toasts.notice_offset(),
            TOAST_MARGIN + 2.0 * TASK_TOAST_PITCH - 8.0 + 8.0
        );
        let view: Element<'_, Message> = toasts.view(Tokens::new(Flavor::Mocha, false));
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }
}
