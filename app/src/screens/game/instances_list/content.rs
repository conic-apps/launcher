// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The list content and the composite view: rows, empty state and toolbar.

use std::time::Duration;

use iced::animation::Easing;
use iced::time::Instant;
use iced::widget::{Animate, Stack, column, container, space, text};
use iced::{Element, Length, Padding, Pixels};

use crate::graphics::Tokens;
use crate::graphics::widgets::AppIcon;

use super::instance_list_tool_bar::{self, InstancesListToolBar};
use super::row::InstanceListRow;
use super::viewport::{ListRow, ListWidget};
use super::{
    LABEL_ALPHA, Message, OVERHANG, PLACEHOLDER_HINT_SIZE, PLACEHOLDER_ICON, PLACEHOLDER_ICON_GAP,
    PLACEHOLDER_TEXT_GAP, PLACEHOLDER_TITLE_SIZE, PLACEHOLDER_WIDTH, ROOT_WIDTH, TOOL_BAR_TOP,
    alpha,
};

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

    pub fn rows(mut self, rows: Vec<InstanceListRow<'a>>) -> Self {
        self.rows = rows;
        self
    }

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
    tool_bar: Option<InstancesListToolBar>,
}

impl<'a> InstancesList<'a> {
    /// The defaults: no rows, no empty state and no toolbar.
    pub fn new() -> Self {
        Self {
            content: InstanceListContent::new(),
            show_placeholder: false,
            tool_bar: None,
        }
    }

    pub fn rows(mut self, rows: Vec<InstanceListRow<'a>>) -> Self {
        self.content = self.content.rows(rows);
        self
    }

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

    pub fn show_placeholder(mut self, show_placeholder: bool) -> Self {
        self.show_placeholder = show_placeholder;
        self
    }

    /// The `InstancesListToolBar`: the one its caller built, because the toolbar
    /// reads the game state.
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
            let x = ROOT_WIDTH - OVERHANG - instance_list_tool_bar::WIDTH;
            body = body.push(
                iced::widget::Position::new(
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

    fn placeholder(&self, tokens: Tokens) -> Element<'a, Message> {
        let line = |size: f32, label: &'static str| {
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
                line(
                    PLACEHOLDER_TITLE_SIZE,
                    crate::localization::game::instances_list::no_matching_instances(),
                ),
                space().height(Length::Fixed(PLACEHOLDER_TEXT_GAP)),
                line(
                    PLACEHOLDER_HINT_SIZE,
                    crate::localization::game::instances_list::consider_creating_a_new_instance(),
                ),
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
