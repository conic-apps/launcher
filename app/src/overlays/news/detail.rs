// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

#![allow(dead_code)] // the news overlay that mounts it is the other half

//! The changelog detail panel: `app/src/ui/overlays/news/{mod,body}.rs`'s detail
//! half, joined to the ported [`NewsDetailPanel`].
//!
//! # What it does not cover
//!
//! The news overlay is split in two, and the split is the scrim's: the list and
//! the root own *when* the detail is up — `detail-visible`, the scrim press, the
//! Escape key and the slide-away animation, which is also what decides when the
//! body may be dropped — while this module owns *what* the panel draws once it is
//! up. `news.rs` therefore calls [`NewsDetail::open`] from a card press, forwards
//! its panel's messages into [`NewsDetail::update`], and keeps the panel in the
//! tree while the animation runs.
//!
//! The projection is `NewsState`'s eight detail properties minus the ones the
//! port moved: `detail-title`, `detail-subtitle`, the date's three parts, the
//! hero image and `detail-loading` are fields of this struct, and `body-chunks`,
//! `body-section-open`, `body-height` and `body-hovered` no longer exist — the
//! `MarkdownDocument` the body draws is one element iced measures, not runs it
//! places.
//!
//! # Gaps
//!
//! * **Culling.** `body.rs` laid the document out into runs and the `.slint` drew
//!   only those inside a window it placed from `scroller.content-y` and
//!   `scroller.height`. Those two now arrive ([`Message::Scrolled`]) and are
//!   handed to [`NewsBody`], whose `viewport_y()` is the window's top — but
//!   `MarkdownView` draws the whole document it is given, so nothing consumes the
//!   window yet and a very long changelog is measured whole. The wire is here;
//!   the cull is the markdown view's.
//! * **`detail-hidden`.** In the `.slint` the exit animation told Rust when the
//!   body could be dropped, which is [`NewsDetail::hidden`]. The animation is the
//!   overlay's, so the call is `news.rs`'s to make; nothing here times it.
//! * **Hovered links.** `body-hovered` was cleared when the body scrolled under
//!   the pointer. Hover is the engine's own in iced and needs no state here.
//! * **`<details>`.** The reduction strips the tag, so no section exists to
//!   toggle and [`Message::SectionToggled`] is forwarded and dropped. `body.rs`
//!   carried a `section-open` model that was false for every run for the same
//!   reason.
//! * **The hero on a cache hit.** `fetch_detail_image` answered from the decoded
//!   icon cache before it went to the network. The news list's cache is that
//!   module's (it decodes cards at their own size); this one decodes the URL it
//!   is given, once per opening.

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

use crate::i18n::Lang;
use crate::support::html_to_markdown;

/// The changelog the detail panel is showing, and the two halves of it that
/// arrive after it opens.
#[derive(Debug, Default)]
pub struct NewsDetail {
    /// `detail-visible` plus the seven properties it draws. `None` is closed, and
    /// [`NewsDetail::hidden`] is what puts it back.
    open: Option<Open>,
    /// The body, parsed from the reduced HTML. `None` until the fetch lands, which
    /// is not the same as a changelog with an empty body.
    document: Option<MarkdownDocument>,
    /// The open state of the body's `<details>` sections, index-aligned with the
    /// document's sections.
    sections_open: Vec<bool>,
    /// The scroller's offset in the shared `ScrollView` sign — negative down.
    scroll_y: f32,
    /// The scroller's height, `scroller.height` in the `.slint`.
    viewport_height: f32,
}

/// One opening: the card's data, and what the two fetches fill in.
#[derive(Debug)]
struct Open {
    /// The changelog the panel is on, which is what a late body is checked
    /// against: a fetch that lands after the reader moved on is dropped.
    id: String,
    title: String,
    kind: ChangelogKind,
    year: u16,
    month: u8,
    day: u8,
    /// `detail-loading`: the body is still on its way.
    loading: bool,
    /// `detail-image`.
    hero: Option<Handle>,
}

impl NewsDetail {
    /// Whether the panel is showing a changelog at all.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// `detail-loading`, for a surface that draws its own spinner.
    pub fn loading(&self) -> bool {
        self.open.as_ref().is_some_and(|open| open.loading)
    }

    /// `open-detail`: the panel takes the card's data and fetches its hero and its
    /// body. The body's width is iced's to measure, so nothing waits on a layout.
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

    /// `detail-hidden`: the panel has finished leaving, so the document goes. The
    /// next opening fetches its own.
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

    /// The panel, sized by the overlay. `catalog` resolves the two names the panel
    /// prints in the reader's language: the tag's label and the date's format.
    pub fn view<'a>(
        &'a self,
        tokens: Tokens,
        catalog: Lang,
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
            .tag(open.kind.key())
            .tag_label(kind_label(catalog, open.kind))
            .date(date(catalog, open.year, open.month, open.day))
            .body(body)
            .on_scroll(news_detail::Message::Scrolled);

        if let Some(hero) = open.hero.clone() {
            panel = panel.hero(hero);
        }

        panel.view(tokens).map(into_message)
    }
}

/// `NewsText.kind-label`: the pill's word, which the `.slint` resolved through the
/// catalogue so a language change moved it.
fn kind_label(catalog: Lang, kind: ChangelogKind) -> String {
    match kind {
        ChangelogKind::Release => crate::i18n::news::news_text::release_in(catalog).to_string(),
        ChangelogKind::Snapshot => crate::i18n::news::news_text::snapshot_in(catalog).to_string(),
    }
}

/// `GameTime.year-month-day`, which prints a value in every language's own order.
fn date(catalog: Lang, year: u16, month: u8, day: u8) -> String {
    let (month, day, year) = (i32::from(month), i32::from(day), i32::from(year));
    crate::i18n::fill(
        crate::i18n::game::game_time::month_day_year_in(catalog),
        &[&month, &day, &year],
    )
}

/// `open_external`: the browser, or whatever the platform has for an `https` URL.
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
    /// The hero arrived. `None` is a fetch or a decode that failed, which leaves
    /// the panel's empty `surface-0` box.
    Hero { id: String, image: Option<Handle> },
    /// `scrolled`: the body's scroller moved.
    Scrolled(Viewport),
    /// `open-url`: a link in the body.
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
    use super::{Message, NewsDetail, date, kind_label};
    use crate::i18n::Lang;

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

    #[test]
    fn the_tag_label_follows_the_kind() {
        let catalog = Lang::default();
        let release = kind_label(catalog, news::ChangelogKind::Release);
        let snapshot = kind_label(catalog, news::ChangelogKind::Snapshot);

        assert_ne!(release, snapshot);
        assert!(!release.is_empty());
    }

    #[test]
    fn the_date_is_formatted_with_the_catalogues_order() {
        let catalog = Lang::default();

        assert_eq!(date(catalog, 2026, 4, 14), "4/14/2026");
    }
}
