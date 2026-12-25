// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The news overlay: a filtered card flow over the Mojang news and Java
//! changelog feeds, and the changelog detail that covers it.
//!
//! Each panel takes its values as builders and reports its own `Message`; the
//! owning controller keeps the state and card geometry.

pub mod controller;
pub mod detail;
pub mod news_body;
pub mod session;

pub use overlay::{Message, view};

pub mod news_card;
pub mod news_detail;
pub mod news_panel;
pub mod news_search_panel;
pub mod overlay;

use iced::widget::image;
use news::ChangelogKind;
use session::NewsKind;

/// One card of the news flow.
#[derive(Debug, Clone, PartialEq)]
pub struct NewsCard {
    /// Where the card sits inside the flow, and how tall it is.
    pub y: f32,
    pub height: f32,
    /// Whether the card is near enough to the scroll window to be drawn.
    pub in_view: bool,
    /// A banner or a changelog row.
    pub kind: NewsKind,
    pub id: String,
    pub title: String,
    /// The news category, or the changelog version.
    pub subtitle: String,
    /// The changelog's release or snapshot; `None` for a news banner.
    pub tag: Option<ChangelogKind>,
    /// The date, already formatted for the active language by the caller, which
    /// orders the parts the way the locale writes them.
    pub date: String,
    pub description: String,
    /// The card's artwork. `None` draws the card's surface alone.
    pub image: Option<image::Handle>,
    /// The artwork's width over its height.
    pub image_ratio: f32,
    /// Whether the image is still being fetched.
    pub image_loading: bool,
    /// The article a news card opens; empty for a changelog.
    pub link: String,
}

impl Default for NewsCard {
    fn default() -> Self {
        Self {
            y: 0.0,
            height: 0.0,
            in_view: true,
            kind: NewsKind::default(),
            id: String::new(),
            title: String::new(),
            subtitle: String::new(),
            tag: None,
            date: String::new(),
            description: String::new(),
            image: None,
            image_ratio: 1.0,
            image_loading: false,
            link: String::new(),
        }
    }
}

impl NewsCard {
    /// An empty card outside the window.
    pub fn new(kind: NewsKind, id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            y: 0.0,
            height: 0.0,
            in_view: true,
            kind,
            id: id.into(),
            title: title.into(),
            ..Self::default()
        }
    }

    /// Whether the card opens in the panel rather than in the browser.
    pub fn is_changelog(&self) -> bool {
        self.kind == NewsKind::Changelog
    }
}

/// One filter chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsChip {
    pub value: String,
    pub text: String,
    pub selected: bool,
}

impl NewsChip {
    /// An unselected chip that labels itself from `text`.
    pub fn new(value: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            selected: false,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
