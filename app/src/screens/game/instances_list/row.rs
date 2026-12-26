// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! One flattened list row: a group header or an instance card at its position.

use iced::Element;

use crate::graphics::Tokens;

use super::card::InstanceListCard;
use super::group::InstanceGroupRow;
use super::{CARD_HEIGHT, CONTENT_CARD_LEFT, CONTENT_GROUP_LEFT, GROUP_HEIGHT, Message};

/// One flattened row of the list: a group header or an instance card at its
/// position.
pub struct InstanceListRow<'a> {
    pub(super) key: String,
    pub(super) row_y: f32,
    pub(super) height: f32,
    pub(super) opacity: f32,
    pub(super) flip: bool,
    body: RowBody<'a>,
}

enum RowBody<'a> {
    Group(InstanceGroupRow<'a>),
    Card(InstanceListCard<'a>),
}

impl<'a> InstanceListRow<'a> {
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

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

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

    pub(super) fn base_left(&self) -> f32 {
        match &self.body {
            RowBody::Group(_) => CONTENT_GROUP_LEFT,
            RowBody::Card(_) => CONTENT_CARD_LEFT,
        }
    }

    pub(super) fn child_height(&self) -> f32 {
        match &self.body {
            RowBody::Group(_) => GROUP_HEIGHT,
            RowBody::Card(_) => CARD_HEIGHT,
        }
    }

    pub(super) fn right_clicked_key(&self) -> Option<&str> {
        match &self.body {
            RowBody::Group(_) => None,
            RowBody::Card(row) => row.on_right_clicked.as_deref(),
        }
    }

    pub(super) fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        match &self.body {
            RowBody::Group(row) => row.view(tokens),
            RowBody::Card(row) => row.view(tokens),
        }
    }
}
