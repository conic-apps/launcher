// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/news/`: the news overlay — a filtered card flow over the Mojang
//! news and Java changelog feeds, and the changelog detail that covers it.
//!
//! The `.slint` tree binds every panel to `NewsState` and `NewsSearch`, globals
//! that Rust fills and the view writes back to. Neither is a type in iced, so
//! each panel takes the values it draws as builders and reports its own
//! `Message` type; the owning screen keeps the state and the card geometry.
//!
//! What the `.slint` does that a `view` cannot, and where it went:
//!
//! * **Absolute card placement and culling.** Rust computed each card's `y` and
//!   `height` and the flow drew only the in-view ones. iced lays a column out
//!   itself, so [`news_panel::NewsListPanel`] stacks every card and leaves the
//!   geometry in [`NewsCard`]: a caller that needs the height of the flow reads
//!   [`NewsCard::height`] rather than the drawn box.
//! * **`list-resized` / `list-scrolled` / `body-resized` measurements.** They fed
//!   Rust's wrapping and culling. iced measures text itself, so the first two
//!   survive only as the search rows' chip wrapping and are reported by the
//!   caller; see [`news_search_panel::NewsSearchPanel`].
//! * **The 150ms / 300ms loading fade**: iced has no per-element opacity, so
//!   [`news_panel::NewsListPanel`] draws the dim at full strength and the caller
//!   decides whether it is up at all.
//! * **The panel-open scroll reset**: iced's `scrollable` owns its offset, so the
//!   caller keeps the [`iced::widget::Id`] and scrolls it on the same edge.

pub mod controller;
pub mod detail;
pub mod news_body;

pub use overlay::{Message, view};

pub mod news_card;
pub mod news_detail;
pub mod news_panel;
pub mod news_search_panel;
pub mod overlay;

use iced::widget::image;

/// One card of the news flow, from `ui/globals/news.slint`'s `NewsCard`.
#[derive(Debug, Clone, PartialEq)]
pub struct NewsCard {
    /// Where the card sits inside the flow, and how tall it is. Rust computed
    /// both from the panel's width and the image's aspect ratio; the port keeps
    /// them so a caller can still stack the flow itself.
    pub y: f32,
    pub height: f32,
    /// Whether the card is near enough to the scroll window to be drawn.
    pub in_view: bool,
    /// `"news"` for a banner, `"changelog"` for a row.
    pub kind: String,
    pub id: String,
    pub title: String,
    /// The news category, or the changelog version.
    pub subtitle: String,
    /// The changelog's `"release"` or `"snapshot"`.
    pub tag: String,
    /// The date, already formatted for the active language by the caller: the
    /// `.slint` reads `GameTime.year-month-day`, a Rust formatter that orders the
    /// parts the way the locale writes them.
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
            kind: String::new(),
            id: String::new(),
            title: String::new(),
            subtitle: String::new(),
            tag: String::new(),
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
    /// The `.slint` struct's defaults: an empty news card outside the window.
    pub fn new(kind: impl Into<String>, id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            y: 0.0,
            height: 0.0,
            in_view: true,
            kind: kind.into(),
            id: id.into(),
            title: title.into(),
            ..Self::default()
        }
    }

    /// Whether the card opens in the panel rather than in the browser.
    pub fn is_changelog(&self) -> bool {
        self.kind == "changelog"
    }
}

/// One filter chip, from `ui/globals/news.slint`'s `NewsChip`.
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

    /// `selected`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}
