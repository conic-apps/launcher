// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The news overlay's list half — the two feeds, the flow
//! of cards over them, its geometry and its images.
//!
//! The feeds and the filter over them are [`NewsSession`]; what this module adds
//! is the projection behind them — `cards`, `list_height` and `loading`, read back
//! through [`News::cards`], [`News::list_height`] and [`News::loading`].
//!
//! # How it works
//!
//! * [`Message::Opened`] claims the one fetch through `NewsSession::begin_load`
//!   and reports the two results as [`Message::FeedsArrived`]. iced's `scrollable`
//!   owns its offset, so the caller keeps the `scrollable::Id` and resets the
//!   flow's scroll itself.
//! * [`News::relayout`] walks the active feed's filtered entries, gives every
//!   card its `y`, `height` and `in_view`, and memos the images.
//!   [`NewsCard::in_view`] is the culling flag, and
//!   `news_panel::NewsListPanel` filters on it before it stacks anything.
//! * `list-resized` / `list-scrolled` — [`Message::Resized`] and
//!   [`Message::Scrolled`], the second carrying the scroller's offset and height.
//!   Only the height matters here: every card's height is fixed, so the panel's
//!   width never enters the geometry.
//! * `fetch_icon` / `ImageQueue` — [`News::image_for`] and
//!   [`News::load_images`]: a card that scrolls into view is handed its decoded
//!   picture if one is already in hand, and otherwise queued once per URL. The
//!   fetch blocks on the round trip and the decode inside the task
//!   (`shared::http_cache::fetch` then `image::load_from_memory`), the same trade
//!   the content grid's icons make.
//! * `open-card` — not a message here: a press is the panel's, and the shell
//!   routes it, because a changelog opens the detail panel and a banner its
//!   article.
//!
//! The dates are formatted here rather than in the view: `NewsCard.date` is what
//! `GameTime.year-month-day` resolved to, and a catalogue lookup is a projection
//! a `view` cannot do.
//!
//! //! The search chips and the detail half are projected by
//! [`super::news_search_panel`] and [`super::detail`]; the shell resets the
//! list's scroll with the id [`super::news_panel::SCROLL_ID`].

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::overlays::news::NewsCard;
use crate::overlays::news::NewsChip;
use futures::{StreamExt, stream};
use iced::Task;
use iced::widget::image::Handle;
use news::{ChangelogEntry, NewsItem};

use crate::i18n::Lang;
use crate::overlays::news::session::{NewsKind, NewsSession};
use crate::shared::Shared;

/// How many images one rebuild may have in flight.
const IMAGE_FETCH_CONCURRENCY: usize = 8;

/// The gap between two cards, and the flow's top and bottom padding.
pub(crate) const FLOW_GAP: f32 = 12.0;
pub(crate) const FLOW_PAD_TOP: f32 = 16.0;
pub(crate) const FLOW_PAD_BOTTOM: f32 = 32.0;

/// A news entry's banner height: the 200px picture plus the 110px copy block
/// under it. Fixed rather than the image's own ratio, so the column reads as a
/// column and a wide window does not turn every card into a billboard.
pub(crate) const BANNER_HEIGHT: f32 = 310.0;
/// A changelog row's height: the square image and the copy centred beside it.
pub(crate) const CHANGELOG_HEIGHT: f32 = 96.0;

/// A viewport shorter than this is treated as this tall, so a panel that has not
/// reported its size yet still fills its first screen.
const MIN_VIEWPORT: f32 = 600.0;

/// The news flow: the feeds, the cards built from them, and the images they
/// asked for.
#[derive(Default)]
pub struct News {
    /// `NewsState.visible`: the overlay is up.
    visible: bool,
    session: NewsSession,
    /// The active feed's filtered entries as cards, geometry included.
    cards: Vec<NewsCard>,
    scroll_offset: f32,
    viewport_height: f32,
    /// The flow's own height, padding included.
    list_height: f32,
    /// The pictures already decoded, by URL. A failed download is kept as `None`
    /// so a rebuild does not queue the same dead URL again; the feeds carry a
    /// few dozen images, which is bound enough that nothing evicts.
    images: HashMap<String, Option<Handle>>,
    /// URLs whose fetch has been queued and whose answer has not arrived. A
    /// rebuild runs on every scroll tick, so without this the same picture is
    /// requested again before the first response lands.
    in_flight: HashSet<String>,
    /// `NewsSearch.query`.
    query: String,
    /// The three filter rows, rebuilt whenever the filter can have moved.
    chips: NewsChips,
}

/// The three filter rows the list's search panel draws.
#[derive(Debug, Default, Clone)]
pub struct NewsChips {
    pub type_chips: Vec<NewsChip>,
    pub year_chips: Vec<NewsChip>,
    pub month_chips: Vec<NewsChip>,
}

fn chip(value: String, text: String, selected: bool) -> NewsChip {
    NewsChip {
        value,
        text,
        selected,
    }
}

impl News {
    /// `NewsState.visible`.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// `NewsState.cards`: the whole flow, in the feed's own newest-first order,
    /// with the ones outside the window flagged rather than dropped.
    pub fn cards(&self) -> &[NewsCard] {
        &self.cards
    }

    /// `NewsState.list-height`: the flow's height, padding included.
    /// `NewsSearch.query`: the search field's text, which is also what the
    /// session filters on.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// `NewsSearch.type-chips`, `year-chips`, `month-chips`, in that order.
    ///
    /// The chips' measured geometry is not here: iced publishes no measured width,
    /// so the rows size themselves.
    pub fn chips(&self) -> &NewsChips {
        &self.chips
    }

    /// The three rows as the session's filter now stands.
    fn build_chips(&self) -> NewsChips {
        let type_chips = [NewsKind::News, NewsKind::Changelog]
            .into_iter()
            .map(|kind| NewsChip {
                value: kind.key().to_owned(),
                text: String::new(),
                selected: kind == self.session.kind(),
            })
            .collect();

        let selected_year = self.session.year();
        let mut year_chips = vec![chip(String::new(), String::new(), selected_year.is_none())];
        year_chips.extend(self.session.years().into_iter().map(|year| {
            let value = year.to_string();
            chip(value.clone(), value, selected_year == Some(year))
        }));

        let selected_month = self.session.month();
        let mut month_chips = vec![chip(String::new(), String::new(), selected_month.is_none())];
        month_chips.extend((1..=12u8).map(|month| {
            let value = month.to_string();
            chip(value.clone(), value, selected_month == Some(month))
        }));

        NewsChips {
            type_chips,
            year_chips,
            month_chips,
        }
    }

    pub fn list_height(&self) -> f32 {
        self.list_height
    }

    /// The changelog an id names, for a card press that opens its detail.
    /// The first changelog in the feed, for the audit hook that photographs the
    /// detail panel without a pointer to press the card with.
    pub fn first_changelog(&self) -> Option<ChangelogEntry> {
        self.session.filtered_changelogs().next().cloned()
    }

    pub fn changelog(&self, id: &str) -> Option<&ChangelogEntry> {
        self.session.changelog(id)
    }

    /// The news item an id names, whose link a card press opens.
    pub fn news_item(&self, id: &str) -> Option<&NewsItem> {
        self.session.news_item(id)
    }

    /// `NewsState.loading`: whether the one fetch is still out. A feed that has
    /// landed is never refetched, so this stays false once it is true.
    pub fn loading(&self) -> bool {
        !self.session.is_loaded()
    }

    /// Which of the two feeds the panel is showing, for its title and its
    /// changelog pills.
    pub fn kind(&self) -> NewsKind {
        self.session.kind()
    }

    /// `News` / `Changelogs`: the header bar's title for the feed
    /// on screen.
    pub fn title<'a>(&self, catalog: Lang) -> &'a str {
        match self.session.kind() {
            // The news title has no explicit context, so it resolves in the panel's
            // own: `NewsText` carries the pair with an empty translation, which
            // would print English in every language.
            NewsKind::News => crate::i18n::news::news_list_panel::news_in(catalog),
            NewsKind::Changelog => crate::i18n::news::news_text::changelogs_in(catalog),
        }
    }

    /// One of the flow's calls, or a beat it was waiting for. The list half only
    /// reads `Shared` — its catalogue — so a write here would be a sign the
    /// detail half's state had drifted into this one.
    pub fn update(&mut self, message: Message, shared: &Shared) -> Task<Message> {
        let task = self.apply(message, shared.i18n);
        self.chips = self.build_chips();

        task
    }

    fn apply(&mut self, message: Message, catalog: Lang) -> Task<Message> {
        match message {
            // Opening the overlay is the whole of this: the fetch is claimed
            // once, and a reopened panel draws what it already has.
            Message::Opened => {
                self.visible = true;
                self.scrolled(0.0, 0.0);
                Task::batch([self.relayout(catalog), self.load()])
            }
            // Closing keeps whatever is in flight: a spinner that comes back on
            // the reopen is the honest thing to draw.
            Message::Closed => {
                self.visible = false;

                Task::none()
            }
            Message::Resized(height) => {
                self.viewport_height = height;
                self.relayout(catalog)
            }
            Message::Scrolled { offset, viewport } => {
                self.scrolled(offset, viewport);
                self.relayout(catalog)
            }
            Message::SetKind(kind) => {
                self.session.set_kind(kind);
                self.relayout(catalog)
            }
            Message::SetYear(year) => {
                self.session.set_year(year);
                self.relayout(catalog)
            }
            Message::SetMonth(month) => {
                self.session.set_month(month);
                self.relayout(catalog)
            }
            Message::InputQuery(query) => {
                self.query = query;
                Task::none()
            }
            Message::SetQuery(query) => {
                self.query = query.clone();
                self.session.set_query(query);
                self.relayout(catalog)
            }
            Message::Search => {
                let query = self.query.clone();
                self.session.set_query(query);
                self.relayout(catalog)
            }
            Message::FeedsArrived { news, changelogs } => {
                self.session.finish_load(news, changelogs);
                self.relayout(catalog)
            }
            Message::ImageArrived { url, image } => {
                self.in_flight.remove(&url);
                self.images.insert(url, image);
                self.relayout(catalog)
            }
        }
    }

    /// The scroll the flow was told about. A viewport height of zero is the panel
    /// not having measured itself yet, which the cull already treats as a screen.
    fn scrolled(&mut self, offset: f32, viewport: f32) {
        self.scroll_offset = offset.max(0.0);
        if viewport > 0.0 {
            self.viewport_height = viewport;
        }
    }

    /// The one fetch of both feeds. Returns immediately when one is in flight or
    /// has landed, which is what makes a second open a no-op.
    fn load(&mut self) -> Task<Message> {
        if !self.session.begin_load() {
            return Task::none();
        }

        log::info!("Fetching the Mojang news feed and the Java changelog index");
        Task::perform(
            async {
                // Sequential: the two hosts are different, and a failure in one
                // must not cancel the other.
                let news = news::fetch_news().await.map_err(|error| error.to_string());
                let changelogs = news::fetch_changelogs()
                    .await
                    .map_err(|error| error.to_string());
                Message::FeedsArrived { news, changelogs }
            },
            |feeds| feeds,
        )
    }

    /// Rebuilds the flow from the session's current filter: the cards, their
    /// heights and `y`, and the range the viewport touches. The flow culls, so an
    /// off-screen card is neither drawn nor fetched.
    fn relayout(&mut self, catalog: Lang) -> Task<Message> {
        let mut built = self.build(catalog);
        let heights: Vec<f32> = built.iter().map(|(card, _)| card.height).collect();
        let positions = positions(&heights);
        let range = visible_range(
            &positions,
            &heights,
            self.scroll_offset,
            self.viewport_height,
            self.viewport_height.max(MIN_VIEWPORT),
        );

        let mut queue = ImageQueue::default();
        for (index, (card, url)) in built.iter_mut().enumerate() {
            card.y = positions.get(index).copied().unwrap_or_default();
            card.in_view = range.contains(&index);
            if card.in_view {
                let (image, loading) = self.image_for(url, &mut queue);
                card.image = image;
                card.image_loading = loading;
            } else {
                card.image_loading = false;
            }
        }

        self.list_height = total_height(&heights);
        self.cards = built.into_iter().map(|(card, _)| card).collect();

        self.load_images(queue.pending)
    }

    /// The active feed's filtered entries as `(card, image URL)`.
    fn build(&self, catalog: Lang) -> Vec<(NewsCard, String)> {
        match self.session.kind() {
            NewsKind::News => self
                .session
                .filtered_news()
                .map(|item| (banner_card(item, catalog), item.image_url.clone()))
                .collect(),
            NewsKind::Changelog => self
                .session
                .filtered_changelogs()
                .map(|entry| (changelog_card(entry, catalog), entry.image_url.clone()))
                .collect(),
        }
    }

    /// The image to draw now — the decoded picture, or nothing while a fetch is
    /// queued — and whether it is still on its way. `queue` folds the rebuild's
    /// URLs so a repeated image is fetched once.
    fn image_for(&self, url: &str, queue: &mut ImageQueue) -> (Option<Handle>, bool) {
        if url.is_empty() {
            return (None, false);
        }
        if let Some(decoded) = self.images.get(url) {
            return (decoded.clone(), false);
        }
        if self.in_flight.contains(url) {
            return (None, true);
        }
        if queue.seen.insert(url.to_string()) {
            queue.pending.push(url.to_string());
        }
        (None, true)
    }

    /// Fetches and decodes the URLs a rebuild queued, dropping each picture in as
    /// it arrives so the flow is on screen before a single image has landed.
    fn load_images(&mut self, pending: Vec<String>) -> Task<Message> {
        if pending.is_empty() {
            return Task::none();
        }
        self.in_flight.extend(pending.iter().cloned());

        Task::stream(
            stream::iter(pending)
                .map(|url| async move {
                    let image = fetch_image(&url).await;
                    Message::ImageArrived { url, image }
                })
                .buffer_unordered(IMAGE_FETCH_CONCURRENCY),
        )
    }
}

/// `NewsState.cards`, `NewsSearch` and the flow's own measurements, as the
/// messages [`News::update`] answers.
#[derive(Debug, Clone)]
pub enum Message {
    /// The overlay was opened: claim the one fetch of both feeds and draw
    /// whatever the session already has. The panel's scroll reset is the
    /// caller's, because the `scrollable` is.
    Opened,
    /// The overlay was closed. Nothing is cancelled: a feed that lands while the
    /// panel is shut is still drawn on the next open.
    Closed,
    /// `list-resized(height)`: the flow's visible height, which is the window the
    /// culling pass uses.
    Resized(f32),
    /// `list-scrolled`: the scroller's offset and height, from
    /// `news_panel::NewsListPanel`'s `on_scroll`.
    Scrolled { offset: f32, viewport: f32 },
    /// A press on the feed's type chip.
    SetKind(NewsKind),
    /// A press on a year chip; `None` is "all years".
    SetYear(Option<u16>),
    /// A press on a month chip; `None` is "all months".
    SetMonth(Option<u8>),
    /// The search field's text as typed, not yet committed.
    InputQuery(String),
    /// The search field's text, committed (the accepted value or a search
    /// action).
    SetQuery(String),
    /// `NewsSearch.search`: commit the field's current text.
    Search,
    /// Both feeds are back. Either may be absent if its request failed; the
    /// other still shows, and a failed one is not retried.
    FeedsArrived {
        news: Result<Vec<NewsItem>, String>,
        changelogs: Result<Vec<ChangelogEntry>, String>,
    },
    /// One card's picture was fetched and decoded, or could not be. A failure is
    /// remembered so the same URL is not asked for again.
    ImageArrived { url: String, image: Option<Handle> },
}

/// One news entry as the flow's banner.
fn banner_card(item: &NewsItem, catalog: Lang) -> NewsCard {
    NewsCard {
        y: 0.0,
        height: BANNER_HEIGHT,
        in_view: false,
        kind: NewsKind::News.key().to_string(),
        id: item.id.clone(),
        title: item.title.clone(),
        subtitle: item.category.clone(),
        tag: String::new(),
        date: format_date(catalog, item.year, item.month, item.day),
        description: item.text.clone(),
        image: None,
        image_ratio: image_ratio(item.image_width, item.image_height),
        image_loading: false,
        link: item.read_more.clone(),
    }
}

/// One changelog entry as the flow's row. Its tag is the kind's machine key, so
/// the view resolves the translated label.
fn changelog_card(entry: &ChangelogEntry, catalog: Lang) -> NewsCard {
    NewsCard {
        y: 0.0,
        height: CHANGELOG_HEIGHT,
        in_view: false,
        kind: NewsKind::Changelog.key().to_string(),
        id: entry.id.clone(),
        title: entry.title.clone(),
        subtitle: entry.version.clone(),
        tag: entry.kind.key().to_string(),
        date: format_date(catalog, entry.year, entry.month, entry.day),
        description: entry.short_text.clone(),
        image: None,
        image_ratio: image_ratio(entry.image_width, entry.image_height),
        image_loading: false,
        link: String::new(),
    }
}

/// `GameTime.year-month-day`: the parts in the order the active catalogue writes
/// them, which is why this is not a `chrono` format string.
fn format_date(catalog: Lang, year: u16, month: u8, day: u8) -> String {
    crate::i18n::fill(
        crate::i18n::game::game_time::month_day_year_in(catalog),
        &[&month, &day, &year],
    )
}

/// The width-over-height of an image, with a missing height treated as square
/// rather than as a division by zero.
fn image_ratio(width: u32, height: u32) -> f32 {
    width as f32 / height.max(1) as f32
}

/// The images a rebuild still has to fetch, folded by URL.
#[derive(Default)]
struct ImageQueue {
    seen: HashSet<String>,
    pending: Vec<String>,
}

/// Each card's top edge inside the flow, in order.
fn positions(heights: &[f32]) -> Vec<f32> {
    let mut y = FLOW_PAD_TOP;
    heights
        .iter()
        .map(|height| {
            let at = y;
            y += height + FLOW_GAP;
            at
        })
        .collect()
}

/// The flow's height, padding included. An empty flow keeps just the padding.
fn total_height(heights: &[f32]) -> f32 {
    if heights.is_empty() {
        return FLOW_PAD_TOP + FLOW_PAD_BOTTOM;
    }

    let cards: f32 = heights.iter().sum();
    FLOW_PAD_TOP + cards + FLOW_GAP * (heights.len() - 1) as f32 + FLOW_PAD_BOTTOM
}

/// The cards a viewport touches, as an index range: `offset` is the distance from
/// the flow's top to the viewport's, and `margin` fetches a card before it is
/// scrolled to. An empty range means nothing is visible, not the whole list.
fn visible_range(
    positions: &[f32],
    heights: &[f32],
    offset: f32,
    viewport: f32,
    margin: f32,
) -> Range<usize> {
    let top = offset - margin;
    let bottom = offset + viewport + margin;
    let mut start = positions.len();
    let mut end = 0;
    for (index, (&y, &height)) in positions.iter().zip(heights).enumerate() {
        if y + height >= top && y <= bottom {
            start = start.min(index);
            end = index + 1;
        }
    }
    start..end.max(start)
}

/// Fetches and decodes one picture. `shared::http_cache::fetch` is the disk
/// cache every icon in the app goes through, so a card that was on screen once
/// is decoded off the disk the next time rather than off the network.
async fn fetch_image(url: &str) -> Option<Handle> {
    let bytes = shared::http_cache::fetch(url).await?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = decoded.dimensions();
    Some(Handle::from_rgba(width, height, decoded.into_raw()))
}

/// The controller message for one filter-chip press in the news panel.
pub fn chip_filter(row: &str, value: &str) -> Message {
    match row {
        "type" => Message::SetKind(crate::overlays::news::session::NewsKind::from_key(value)),
        "year" => Message::SetYear(value.parse().ok()),
        "month" => Message::SetMonth(value.parse().ok()),
        _ => Message::SetQuery(String::new()),
    }
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// A card in the flow was pressed: a changelog opens over the list, a news
    /// card opens its link in the browser.
    pub(crate) fn open_news_card(
        &mut self,
        id: &str,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let Some(entry) = self.news.changelog(id).cloned() else {
            return match self.news.news_item(id) {
                Some(item) => open_external_url(&item.read_more),
                None => Task::none(),
            };
        };

        self.news_detail_visible = true;
        let open = self
            .news_detail
            .update(crate::overlays::news::detail::Message::open(&entry))
            .map(|inner| ShellMessage::Overlays(OverlayMessage::NewsDetail(inner)));
        let reset = iced::widget::operation::scroll_to(
            iced::widget::Id::new("news-detail"),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        );

        Task::batch([open, reset])
    }

    /// The news overlay's component messages, translated to its controller.
    pub(crate) fn news_overlay_message(
        &mut self,
        news: crate::overlays::news::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::news::Message as NewsUi;

        match news {
            NewsUi::Close => {
                self.news_detail_visible = false;

                Task::done(ShellMessage::Overlays(OverlayMessage::News(
                    crate::overlays::news::controller::Message::Closed,
                )))
            }
            NewsUi::Query(query) => Task::done(ShellMessage::Overlays(OverlayMessage::News(
                crate::overlays::news::controller::Message::InputQuery(query),
            ))),
            NewsUi::Search => Task::done(ShellMessage::Overlays(OverlayMessage::News(
                crate::overlays::news::controller::Message::Search,
            ))),
            NewsUi::ListScrolled { offset, viewport } => {
                Task::done(ShellMessage::Overlays(OverlayMessage::News(
                    crate::overlays::news::controller::Message::Scrolled { offset, viewport },
                )))
            }
            NewsUi::ChipClicked { row, value } => Task::done(ShellMessage::Overlays(
                OverlayMessage::News(crate::overlays::news::controller::chip_filter(&row, &value)),
            )),
            NewsUi::CardClicked(id) => self.open_news_card(&id, cx),
            NewsUi::CloseDetail | NewsUi::DetailHidden => {
                self.news_detail_visible = false;

                Task::none()
            }
            NewsUi::DetailScrolled(viewport) => self
                .news_detail
                .update(crate::overlays::news::detail::Message::Scrolled(viewport))
                .map(|inner| ShellMessage::Overlays(OverlayMessage::NewsDetail(inner))),
            NewsUi::DetailLink(url) => Task::done(ShellMessage::Overlays(
                OverlayMessage::NewsDetail(crate::overlays::news::detail::Message::Link(url)),
            )),
            NewsUi::DetailSection(index) => self
                .news_detail
                .update(crate::overlays::news::detail::Message::SectionToggled(
                    index,
                ))
                .map(|inner| ShellMessage::Overlays(OverlayMessage::NewsDetail(inner))),
        }
    }

    pub(crate) fn news_message(
        &mut self,
        inner: crate::overlays::news::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.news
            .update(inner, &*cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::News(inner)))
    }

    pub(crate) fn news_detail_message(
        &mut self,
        inner: crate::overlays::news::detail::Message,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.news_detail
            .update(inner)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::NewsDetail(inner)))
    }
}

fn open_external_url(url: &str) -> Task<ShellMessage> {
    if url.is_empty() {
        return Task::none();
    }
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open '{url}': {error}");
    }

    Task::none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, title: &str, year: u16, month: u8, day: u8) -> NewsItem {
        NewsItem {
            id: id.to_string(),
            title: title.to_string(),
            category: "Java Edition".to_string(),
            news_type: Vec::new(),
            date: String::new(),
            year,
            month,
            day,
            text: format!("{title} body"),
            image_url: format!("https://example.invalid/{id}.png"),
            image_width: 772,
            image_height: 350,
            read_more: format!("https://example.invalid/{id}"),
        }
    }

    fn changelog(id: &str, version: &str) -> ChangelogEntry {
        ChangelogEntry {
            id: id.to_string(),
            title: format!("{version} is here"),
            version: version.to_string(),
            kind: news::ChangelogKind::Snapshot,
            date: String::new(),
            year: 2026,
            month: 3,
            day: 14,
            image_url: format!("https://example.invalid/{id}.png"),
            image_width: 540,
            image_height: 540,
            short_text: "the short version".to_string(),
            content_path: format!("javaPatchNotes/{id}.json"),
        }
    }

    /// The same stacking with no gap and no top padding, so these tests exercise
    /// the range's arithmetic and nothing else.
    fn positions_of(heights: &[f32]) -> Vec<f32> {
        let mut y = 0.0;
        heights
            .iter()
            .map(|height| {
                let at = y;
                y += height;
                at
            })
            .collect()
    }

    /// A flow with both feeds landed and no viewport yet, which is what the
    /// panel draws on its first open.
    fn loaded() -> News {
        let mut news = News::default();
        news.session.finish_load(
            Ok(vec![
                item("a", "First", 2026, 3, 14),
                item("b", "Second", 2025, 1, 2),
            ]),
            Ok(vec![changelog("c", "26.4-snapshot-2")]),
        );
        let _ = news.relayout(Lang::default());
        news
    }

    #[test]
    fn the_two_feeds_draw_their_own_card_heights() {
        assert_eq!(BANNER_HEIGHT, 310.0);
        let mut news = loaded();
        assert_eq!(news.cards().len(), 2);
        let banner = &news.cards()[0];
        assert_eq!(banner.kind, "news");
        assert_eq!(banner.height, BANNER_HEIGHT);
        // 772 / 350, kept for a view that wants the picture's own ratio.
        assert!((banner.image_ratio - 2.2057).abs() < 0.001);

        news.session.set_kind(NewsKind::Changelog);
        let _ = news.relayout(Lang::default());
        assert_eq!(news.cards().len(), 1);
        let row = &news.cards()[0];
        assert_eq!(row.kind, "changelog");
        assert_eq!(row.height, CHANGELOG_HEIGHT);
        assert_eq!(row.tag, "snapshot");
        assert_eq!(row.subtitle, "26.4-snapshot-2");
        assert!(row.link.is_empty());
    }

    #[test]
    fn a_card_carries_its_date_in_the_catalogues_order() {
        let news = loaded();
        // The default catalogue falls back to the msgid, so the parts are in the
        // source's order: month, day, year.
        assert_eq!(news.cards()[0].date, "3/14/2026");
    }

    /// The panel's title is the catalogue's, and the context is the panel's own:
    /// `NewsText` carries the same sentence with an empty translation, so asking
    /// there printed English inside a Chinese window.
    #[test]
    fn the_panel_title_is_translated() {
        use crate::i18n::Lang;

        let catalog = Lang::ZhCn;
        let news = News::default();

        assert_eq!(news.title(catalog), "新闻");
    }

    #[test]
    fn the_flow_stacks_its_cards_with_the_gap_between_them() {
        assert_eq!(positions(&[310.0, 310.0]), [16.0, 338.0]);
        assert_eq!(positions(&[]), Vec::<f32>::new());
        assert_eq!(total_height(&[310.0, 310.0]), 16.0 + 620.0 + 12.0 + 32.0);
        assert_eq!(total_height(&[]), 48.0);

        let news = loaded();
        assert_eq!(news.cards()[0].y, FLOW_PAD_TOP);
        assert_eq!(news.cards()[1].y, FLOW_PAD_TOP + BANNER_HEIGHT + FLOW_GAP);
        let heights: Vec<f32> = news.cards().iter().map(|card| card.height).collect();
        assert_eq!(news.list_height(), total_height(&heights));
    }

    #[test]
    fn the_viewport_range_covers_what_it_touches() {
        let heights = [100.0; 10];
        let positions = positions_of(&heights);
        // A 250px viewport at the top touches cards 0, 1 and 2; no margin.
        assert_eq!(visible_range(&positions, &heights, 0.0, 250.0, 0.0), 0..3);
        // Scrolled to 500 it covers y in 500..750, which cards 4 to 7 touch.
        assert_eq!(visible_range(&positions, &heights, 500.0, 250.0, 0.0), 4..8);
        // A 100px margin widens the window to 400..850: cards 3 to 8.
        assert_eq!(
            visible_range(&positions, &heights, 500.0, 250.0, 100.0),
            3..9
        );
    }

    #[test]
    fn nothing_visible_is_an_empty_range_not_the_whole_list() {
        let heights = [100.0; 4];
        let positions = positions_of(&heights);
        assert_eq!(
            visible_range(&positions, &heights, 1000.0, 100.0, 0.0),
            4..4
        );
    }

    #[test]
    fn a_scroll_draws_only_the_cards_the_window_reaches() {
        let mut news = News::default();
        let items: Vec<NewsItem> = (0..20)
            .map(|index| item(&format!("n{index}"), "Row", 2026, 3, 14))
            .collect();
        news.session.finish_load(Ok(items), Ok(Vec::new()));

        news.scrolled(0.0, MIN_VIEWPORT);
        let _ = news.relayout(Lang::default());
        let visible = news.cards().iter().filter(|card| card.in_view).count();
        // A 600px window plus its own height of margin reaches four of the
        // 310px banners, not all twenty.
        assert_eq!(visible, 4);
        assert!(news.cards().iter().skip(visible).all(|card| !card.in_view));

        news.scrolled(MIN_VIEWPORT, MIN_VIEWPORT);
        let _ = news.relayout(Lang::default());
        assert!(news.cards()[0].in_view);
    }

    #[test]
    fn only_the_cards_in_view_queue_an_image() {
        let mut news = News::default();
        let items: Vec<NewsItem> = (0..20)
            .map(|index| item(&format!("n{index}"), "Row", 2026, 3, 14))
            .collect();
        news.session.finish_load(Ok(items), Ok(Vec::new()));

        let _ = news.relayout(Lang::default());
        news.in_flight.clear();
        let url = "https://example.invalid/n1.png".to_string();

        let mut queue = ImageQueue::default();
        assert_eq!(news.image_for(&url, &mut queue), (None, true));
        assert_eq!(queue.pending.len(), 1);
        // The same URL twice in one rebuild is one fetch.
        let _ = news.image_for(&url, &mut queue);
        assert_eq!(queue.pending.len(), 1);
        // A card with no artwork has nothing to wait for.
        assert_eq!(news.image_for("", &mut queue), (None, false));
    }

    #[test]
    fn a_picture_already_in_flight_is_not_queued_again() {
        let mut news = News::default();
        let first = item("a", "First", 2026, 3, 14);
        let url = first.image_url.clone();
        news.session.finish_load(Ok(vec![first]), Ok(Vec::new()));

        let _ = news.relayout(Lang::default());
        assert!(news.in_flight.contains(&url));

        let _ = news.relayout(Lang::default());
        assert_eq!(news.in_flight.len(), 1);

        let mut queue = ImageQueue::default();
        assert_eq!(news.image_for(&url, &mut queue), (None, true));
        assert!(queue.pending.is_empty());

        let _ = news.apply(
            Message::ImageArrived {
                url: url.clone(),
                image: None,
            },
            Lang::default(),
        );
        assert!(!news.in_flight.contains(&url));

        let mut queue = ImageQueue::default();
        assert_eq!(news.image_for(&url, &mut queue), (None, false));
        assert!(queue.pending.is_empty());
    }

    #[test]
    fn a_decoded_image_is_reused_rather_than_fetched_again() {
        let mut news = News::default();
        let first = item("a", "First", 2026, 3, 14);
        let url = first.image_url.clone();
        news.session.finish_load(Ok(vec![first]), Ok(Vec::new()));
        let handle = Handle::from_rgba(1, 1, vec![0, 0, 0, 255]);
        news.images.insert(url, Some(handle.clone()));
        let _ = news.relayout(Lang::default());

        let mut queue = ImageQueue::default();
        assert_eq!(
            news.image_for("https://example.invalid/a.png", &mut queue),
            (Some(handle), false)
        );
        assert!(queue.pending.is_empty());
        assert!(news.cards()[0].image.is_some());
        assert!(!news.cards()[0].image_loading);
    }

    #[test]
    fn a_failed_image_is_not_queued_twice() {
        let mut news = loaded();
        let url = "https://example.invalid/a.png".to_string();
        news.images.insert(url.clone(), None);

        let mut queue = ImageQueue::default();
        assert_eq!(news.image_for(&url, &mut queue), (None, false));
        assert!(queue.pending.is_empty());
    }

    #[test]
    fn the_filter_narrows_the_flow_and_the_kind_clears_the_year() {
        let mut news = loaded();
        news.session.set_year(Some(2025));
        let _ = news.relayout(Lang::default());
        assert_eq!(news.cards().len(), 1);
        assert_eq!(news.cards()[0].id, "b");

        news.session.set_kind(NewsKind::Changelog);
        let _ = news.relayout(Lang::default());
        // The changelog feed has 2026 only, and the year was cleared with the
        // kind, so its single entry shows.
        assert_eq!(news.cards().len(), 1);
        assert_eq!(news.cards()[0].id, "c");

        news.session.set_query("snapshot".to_string());
        let _ = news.relayout(Lang::default());
        assert_eq!(news.cards().len(), 1);
        news.session.set_query("nothing matches this".to_string());
        let _ = news.relayout(Lang::default());
        assert!(news.cards().is_empty());
        assert_eq!(news.list_height(), FLOW_PAD_TOP + FLOW_PAD_BOTTOM);
    }

    #[test]
    fn a_feed_that_failed_still_leaves_the_other_one() {
        let mut news = News::default();
        news.session
            .finish_load(Ok(Vec::new()), Err("network is down".to_string()));
        let _ = news.relayout(Lang::default());
        assert!(news.cards().is_empty());
        // A landed load is not retried, whatever it carried.
        assert!(!news.loading());
    }

    #[test]
    fn a_fit_screen_is_the_floor_before_the_panel_reports_its_size() {
        let mut news = News::default();
        news.session.finish_load(
            Ok((0..20)
                .map(|index| item(&format!("n{index}"), "Row", 2026, 3, 14))
                .collect()),
            Ok(Vec::new()),
        );
        // No `Resized` yet: the cull still fills the first screen rather than
        // drawing nothing.
        let _ = news.relayout(Lang::default());
        assert_eq!(news.viewport_height, 0.0);
        assert!(news.cards().iter().any(|card| card.in_view));
    }
}
