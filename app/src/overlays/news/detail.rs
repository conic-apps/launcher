// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

#![allow(dead_code)] // the news overlay that mounts it is the other half

//! The changelog detail panel: opens a changelog, fetches its hero and body,
//! reduces the HTML to markdown and forwards the scroller, links and sections.
//!
//! The overlay owns when the detail is shown and when the body is dropped
//! ([`NewsDetail::hidden`]). `MarkdownView` draws the whole document it is given,
//! so a very long changelog is measured whole; the reduction strips `<details>`,
//! so [`Message::SectionToggled`] has no sections to toggle.

use std::sync::Arc;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::content_y;
use crate::graphics::widgets::markdown::markdown_view::MarkdownDocument;
use crate::overlays::news::news_body::NewsBody;
use crate::overlays::news::news_detail::{self, NewsDetailPanel};
use iced::widget::image::Handle;
use iced::widget::scrollable::Viewport;
use iced::{Element, Task};
use news::{ChangelogEntry, ChangelogKind};

use crate::support::html_to_markdown;

/// The changelog the detail panel is showing, and the two halves of it that
/// arrive after it opens.
#[derive(Debug, Default)]
pub struct NewsDetail {
    /// The open changelog, if any. [`NewsDetail::hidden`] clears it.
    open: Option<Open>,
    /// The body, parsed from the reduced HTML. `None` until the fetch lands, which
    /// is not the same as a changelog with an empty body.
    document: Option<MarkdownDocument>,
    /// The open state of the body's `<details>` sections, index-aligned with the
    /// document's sections.
    sections_open: Vec<bool>,
    /// The scroller's offset in the shared `ScrollView` sign — negative down.
    scroll_y: f32,
    /// The scroller's height.
    viewport_height: f32,
}

/// One opening: the card's data, and what the two fetches fill in.
#[derive(Debug)]
struct Open {
    id: String,
    title: String,
    kind: ChangelogKind,
    year: u16,
    month: u8,
    day: u8,
    loading: bool,
    hero: Option<Handle>,
}

impl NewsDetail {
    /// Whether the panel is showing a changelog at all.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether the body is still loading.
    pub fn loading(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.loading)
    }

    pub fn open(&mut self, entry: &ChangelogEntry) -> Task<Message> {
        self.open = Some(Open {
            id: entry.id.clone(),
            title: entry.title.clone(),
            kind: entry.kind,
            year: entry.year,
            month: entry.month,
            day: entry.day,
            loading: true,
            hero: None,
        });
        self.document = None;
        self.sections_open.clear();
        self.scroll_y = 0.0;

        let id = entry.id.clone();
        Task::batch([
            load_hero(id.clone(), entry.image_url.clone()),
            load_body(id, entry.content_path.clone()),
        ])
    }

    pub fn hidden(&mut self) {
        self.open = None;
        self.document = None;
        self.sections_open.clear();
        self.scroll_y = 0.0;
    }

    /// The scroller's viewport, as the panel's `on_scroll` hands it over.
    pub fn scroll(&mut self, viewport: Viewport) {
        self.scroll_y = content_y(&viewport);
        self.viewport_height = viewport.bounds().height;
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Open(entry) => return self.open(&entry),
            Message::Body { id, html } => self.deliver_body(&id, html),
            Message::Hero { id, image } => {
                if let Some(open) = self.open.as_mut().filter(|open| open.id == id) {
                    open.hero = image;
                }
            }
            Message::Scrolled(viewport) => self.scroll(viewport),
            Message::Link(url) => open_external(&url),
            Message::SectionToggled(index) => {
                if let Some(open) = self.sections_open.get_mut(index) {
                    *open = !*open;
                }
            }
        }
        Task::none()
    }

    /// Whether the panel is still on the changelog a fetch was started for.
    fn is_on(&self, id: &str) -> bool {
        self.open.as_ref().map(|open| open.id.as_str()) == Some(id)
    }

    /// The body's HTML, reduced to markdown and parsed. A fetch that failed leaves
    /// the panel out of its loading state on an empty body rather than spinning
    /// forever.
    fn deliver_body(&mut self, id: &str, html: Result<String, String>) {
        if !self.is_on(id) {
            return;
        }
        let markdown = match html {
            Ok(html) => html_to_markdown::reduce(&html),
            Err(error) => {
                log::error!("failed to fetch a changelog body: {error}");
                String::new()
            }
        };
        let document = MarkdownDocument::parse(&markdown);
        self.sections_open = document.default_sections();
        self.document = Some(document);
        if let Some(open) = self.open.as_mut() {
            open.loading = false;
        }
    }

    /// The panel, sized by the overlay.
    pub fn view<'a>(
        &'a self,
        tokens: Tokens,
        panel_width: f32,
        panel_height: f32,
    ) -> Element<'a, Message> {
        let Some(open) = self.open.as_ref() else {
            return NewsDetailPanel::new()
                .panel_width(panel_width)
                .panel_height(panel_height)
                .view(tokens)
                .map(into_message);
        };

        let mut body = NewsBody::new()
            .scroll_y(self.scroll_y)
            .viewport_height(self.viewport_height)
            .sections_open(&self.sections_open);
        if let Some(document) = self.document.as_ref() {
            body = body.document(document);
        }

        let mut panel = NewsDetailPanel::new()
            .panel_width(panel_width)
            .panel_height(panel_height)
            .title(open.title.clone())
            .loading(open.loading)
            .tag(open.kind)
            .date(open.year, open.month, open.day)
            .body(body)
            .on_scroll(news_detail::Message::Scrolled);

        if let Some(hero) = open.hero.clone() {
            panel = panel.hero(hero);
        }

        panel.view(tokens).map(into_message)
    }
}

/// Opens an external URL in the browser.
fn open_external(url: &str) {
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open {url}: {error}");
    }
}

/// The panel's own callbacks, which are its body's.
fn into_message(message: news_detail::Message) -> Message {
    match message {
        news_detail::Message::OpenUrl(url) => Message::Link(url),
        news_detail::Message::SectionToggled(index) => Message::SectionToggled(index),
        news_detail::Message::Scrolled(viewport) => Message::Scrolled(viewport),
    }
}

/// Fetches the changelog's body and hands back its HTML as it arrived.
fn load_body(id: String, content_path: String) -> Task<Message> {
    Task::perform(
        async move {
            news::fetch_changelog_body(&content_path)
                .await
                .map_err(|error| error.to_string())
        },
        move |html| Message::Body {
            id: id.clone(),
            html,
        },
    )
}

/// Fetches and decodes the hero. iced is built without `image`'s codecs, so the
/// bytes are decoded here into the rgba handle it can upload.
fn load_hero(id: String, url: String) -> Task<Message> {
    Task::perform(fetch_hero(url), move |image| Message::Hero {
        id: id.clone(),
        image,
    })
}

async fn fetch_hero(url: String) -> Option<Handle> {
    if url.is_empty() {
        return None;
    }
    let bytes = shared::http_cache::fetch(&url).await?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = decoded.dimensions();
    Some(Handle::from_rgba(width, height, decoded.into_raw()))
}

/// What the detail panel reports back: its two fetches, the scroller and its body's
/// press messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// A card chose this changelog.
    Open(Arc<ChangelogEntry>),
    /// The body arrived, or the fetch failed with the error to log.
    Body {
        id: String,
        html: Result<String, String>,
    },
    /// The hero arrived; `None` is a failed fetch or decode.
    Hero {
        id: String,
        image: Option<Handle>,
    },
    Scrolled(Viewport),
    Link(String),
    /// A `<details>` row in the body, which never exists after the reduction.
    SectionToggled(usize),
}

impl Message {
    /// The card press, which the list hands over by value and this side shares.
    pub fn open(entry: &ChangelogEntry) -> Self {
        Self::Open(Arc::new(entry.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::{Message, NewsDetail};
    use crate::localization::Lang;

    // `Message::Scrolled` carries a `Viewport`, which iced only builds from a
    // running scroller: no constructor is public, so the offset round-trip is
    // exercised by the app rather than here.

    fn changelog() -> news::ChangelogEntry {
        news::ChangelogEntry {
            id: "26-4-snapshot-2".to_string(),
            title: "Minecraft 26.4 Snapshot 2".to_string(),
            version: "26.4-snapshot-2".to_string(),
            kind: news::ChangelogKind::Snapshot,
            date: "2026-04-14".to_string(),
            year: 2026,
            month: 4,
            day: 14,
            image_url: String::new(),
            image_width: 540,
            image_height: 540,
            short_text: "A snapshot.".to_string(),
            content_path: "javaPatchNotes/26-4-snapshot-2.json".to_string(),
        }
    }

    #[test]
    fn a_closed_panel_is_not_loading_anything() {
        let detail = NewsDetail::default();

        assert!(!detail.is_open());
        assert!(!detail.loading());
    }

    #[test]
    fn opening_a_changelog_shows_it_while_its_body_is_still_on_its_way() {
        let mut detail = NewsDetail::default();
        let _ = detail.update(Message::open(&changelog()));

        assert!(detail.is_open());
        assert!(detail.loading());
    }

    #[test]
    fn the_body_becomes_a_document_and_ends_the_loading_state() {
        let mut detail = NewsDetail::default();
        let _ = detail.update(Message::open(&changelog()));
        let _ = detail.update(Message::Body {
            id: "26-4-snapshot-2".to_string(),
            html: Ok("<h1>Snapshot 2</h1><p>Some prose.</p>".to_string()),
        });

        assert!(!detail.loading());
        assert!(detail.document.is_some());
    }

    #[test]
    fn a_body_for_the_changelog_that_was_left_is_dropped() {
        let mut detail = NewsDetail::default();
        let _ = detail.update(Message::open(&changelog()));
        let _ = detail.update(Message::Body {
            id: "an-earlier-changelog".to_string(),
            html: Ok("<p>stale</p>".to_string()),
        });

        assert!(detail.document.is_none());
        assert!(detail.loading());
    }

    #[test]
    fn a_failed_body_stops_the_spinner_on_an_empty_document() {
        let mut detail = NewsDetail::default();
        let _ = detail.update(Message::open(&changelog()));
        let _ = detail.update(Message::Body {
            id: "26-4-snapshot-2".to_string(),
            html: Err("no route to host".to_string()),
        });

        assert!(!detail.loading());
        assert!(detail.document.is_some());
    }

    #[test]
    fn hiding_the_panel_drops_the_document_and_the_changelog() {
        let mut detail = NewsDetail::default();
        let _ = detail.update(Message::open(&changelog()));
        let _ = detail.update(Message::Body {
            id: "26-4-snapshot-2".to_string(),
            html: Ok("<p>a body</p>".to_string()),
        });
        detail.hidden();

        assert!(!detail.is_open());
        assert!(detail.document.is_none());
    }

    #[test]
    fn a_hero_for_the_changelog_that_was_left_is_dropped() {
        let mut detail = NewsDetail::default();
        let _ = detail.update(Message::open(&changelog()));
        let _ = detail.update(Message::Hero {
            id: "an-earlier-changelog".to_string(),
            image: Some(iced::widget::image::Handle::from_rgba(
                1,
                1,
                vec![0, 0, 0, 0],
            )),
        });

        assert!(
            detail
                .open
                .as_ref()
                .expect("the panel is open")
                .hero
                .is_none()
        );
    }
}
