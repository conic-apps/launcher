// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The notification centre panel overlaid on the right side of the window.

use std::time::Duration;

use iced::animation::Easing;
use iced::widget::{
    Animate, column, container, keyed_column, mouse_area, opaque, row, space, stack, text,
};
use iced::{Background, Color, Element, Font, Length, Padding, Shadow, Vector, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::ScrollView;

use super::{
    Message, NOTICE_SPACING, NotificationItem, NotificationRow, ROW_ENTER, TaskItem, TaskRow,
    row_enter_curve,
};

pub const PANEL_WIDTH: f32 = 300.0;

const PANEL_TRANSITION: Duration = Duration::from_millis(600);
const PANEL_FADE: Duration = Duration::from_millis(300);
const PANEL_PADDING: f32 = 24.0;
const PANEL_SPACING: f32 = 8.0;

const HEADING_HEIGHT: f32 = 24.0;
const HEADING_SIZE: f32 = 13.0;

const TASK_ROW_PITCH: f32 = 84.0;
const TASK_SPACING: f32 = 6.0;
const CLEAR_SIZE: f32 = 12.0;

const PANEL_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x33 as f32 / 255.0,
};
const PANEL_SHADOW_BLUR: f32 = 10.0;

fn title() -> &'static str {
    crate::localization::notifications::notification_overlay::notifications()
}

fn clear_all() -> &'static str {
    crate::localization::notifications::notification_overlay::clear_all()
}

fn active_tasks() -> &'static str {
    crate::localization::notifications::notification_overlay::active_tasks()
}

/// The notification centre: a right-side panel over the shared scrim.
///
/// The panel's slide and fade and the Clear all stagger belong to the caller, as
/// does keeping the rows mounted while they leave.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationOverlay {
    visible: bool,
    clearing: bool,
    tasks: Vec<TaskItem>,
    notifications: Vec<NotificationItem>,
}

impl NotificationOverlay {
    /// The default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the panel is drawn.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Clear all has started and the rows are leaving.
    pub fn clearing(mut self, clearing: bool) -> Self {
        self.clearing = clearing;
        self
    }

    /// Drawn above the notices.
    pub fn tasks(mut self, tasks: Vec<TaskItem>) -> Self {
        self.tasks = tasks;
        self
    }

    /// The notices drawn below the tasks.
    pub fn notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.notifications = notifications;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let visible = self.visible;

        let mut panel = column![self.heading(tokens)]
            .spacing(PANEL_SPACING)
            .push(self.task_section(tokens, visible));

        if !self.notifications.is_empty() {
            panel = panel.push(self.notice_section(tokens, visible));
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
            .enter_duration(PANEL_TRANSITION)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(PANEL_TRANSITION)
            .leave_easing(Easing::EaseOutQuint)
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
            .opacity(0.0, 1.0)
            .enter_duration(PANEL_FADE)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(PANEL_FADE)
            .leave_easing(Easing::EaseOutQuint)
            .gate(true)
            .into();

        container(root)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }

    /// The panel's scroller.
    fn scroll(
        &self,
        tokens: Tokens,
        content: impl Into<Element<'static, Message>>,
    ) -> Element<'static, Message> {
        container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 16.0,
                bottom: 16.0,
                ..Padding::ZERO
            })
            .into()
    }

    /// The heading row: the title, the count, the slack and Clear all.
    fn heading(&self, tokens: Tokens) -> Element<'static, Message> {
        let bold = Font {
            weight: iced::font::Weight::Bold,
            ..tokens.body_font()
        };

        let clear: Element<'static, Message> = if self.clearing || self.notifications.is_empty() {
            text(clear_all()).size(CLEAR_SIZE).color(tokens.text).into()
        } else {
            mouse_area(text(clear_all()).size(CLEAR_SIZE).color(tokens.text))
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

    /// The active-tasks heading and its rows.
    fn task_section(&self, tokens: Tokens, visible: bool) -> Element<'static, Message> {
        let bold = Font {
            weight: iced::font::Weight::Bold,
            ..tokens.body_font()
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
                let content = container(self.task_row(tokens, item))
                    .width(Length::Fill)
                    .height(Length::Fixed(TASK_ROW_PITCH - 8.0));
                let animate = if visible {
                    Animate::enter(content, true)
                } else {
                    Animate::new(content, 1.0)
                };
                let row: Element<'static, Message> = animate
                    .opacity(0.0, 1.0)
                    .translate((24.0, 0.0), (0.0, 0.0))
                    .enter_duration(ROW_ENTER)
                    .enter_easing(Easing::Custom(row_enter_curve))
                    .into();
                (item.id, row)
            }))
            .width(Length::Fill)
            .spacing(NOTICE_SPACING),
        );

        container(rows)
            .width(Length::Fill)
            .padding(Padding::ZERO.horizontal(PANEL_PADDING))
            .into()
    }

    fn task_row(&self, tokens: Tokens, item: &TaskItem) -> Element<'static, Message> {
        TaskRow::new(item).view(tokens)
    }

    /// The notices, each in its own slot; their heights follow their text.
    fn notice_section(&self, tokens: Tokens, visible: bool) -> Element<'static, Message> {
        let rows = keyed_column(self.notifications.iter().enumerate().map(|(index, item)| {
            let row: Element<'static, Message> = NotificationRow::new(item)
                .clearing(self.clearing)
                .clear_index(index)
                .slide_on_exit(false)
                .play_entrance(visible)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn tokens() -> Tokens {
        Tokens::new(Flavor::Mocha, false)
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
}
