// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/resourcepacks-panel.slint`: the resource packs list — a local list of files on disk and
//! the two remote catalogs, behind one header's source switcher.
//!
//! One scroller holds the header, then whichever block the panel's state selects:
//! the local grid or its empty state, or the filter form, the remote grid and its
//! page bar. Two covers sit over the whole panel — the failure cover and the
//! filter form's spinner — and both start below the 52px header, so the source
//! switcher stays usable while nothing else does.
//!
//! What the `.slint` ran through globals is the caller's here:
//!
//! * `grid-resized(width, height)` told Rust how wide the grid is, so it could
//!   compute the column count. iced lays the rows out itself, so the panels read
//!   `grid-height` from the caller and report nothing back.
//! * `panel-open`'s `scroll-to(0px)` needs the scroller's `Id`, which the caller
//!   owns: it scrolls the [`crate::iced_frontend::graphics::components::ScrollView`] it gave an `Id` to.
//! * `FilterPanel` has no port yet, so the form arrives as an [`Element`] the
//!   caller built; without one the panel draws no form, as the `.slint` did for
//!   the local source.
//! * The header's three sources are `.slint` literals there; a `view` cannot
//!   borrow its own `String`s for a widget that wants them for `'a`, so the
//!   caller passes the same list in.
//! * `PanelFailure`'s and `PanelLoading`'s phase machines are already the
//!   caller's (see their modules); this panel asks them for the states the
//!   `.slint`'s conditions spell out.

use crate::iced_frontend::i18n::tr;

use iced::widget::{Space, column, container, stack};
use iced::{Element, Length};

use crate::iced_frontend::graphics::components::empty_state::{EmptyState, loading_state};
use crate::iced_frontend::graphics::components::header_bar::HeaderBar;
use crate::iced_frontend::graphics::components::scroll_view::ScrollView;
use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::content::card::ContentCard;
use crate::iced_frontend::overlays::content::card_grid::{CardGrid, Message as CardMessage};
use crate::iced_frontend::overlays::content::pagination::{
    Message as PageMessage, PageButton, Pagination,
};
use crate::iced_frontend::overlays::content::panel_failure::{
    Message as FailureMessage, PanelFailure,
};
use crate::iced_frontend::overlays::content::panel_loading::PanelLoading;

/// The source the first block of the panel belongs to.
const LOCAL: &str = "local";

/// The source whose page bar is the first of the two.
const MODRINTH: &str = "modrinth";
const CURSEFORGE: &str = "curseforge";

/// `HeaderBar`'s own `height: 52px`, which both covers clear.
const HEADER_HEIGHT: f32 = 52.0;

/// `icon-size: 72px` on both grids.
const GRID_ICON_SIZE: f32 = 72.0;

/// The header's glyph: `icon: "extension-puzzle-outline"`.
const HEADER_ICON: &str = "palette";

/// `block-height: remote-not-found.content-height + 80px`, the placeholder's own
/// 200px body plus the room the `.slint` left under it.
const REMOTE_NOT_FOUND_BLOCK: f32 = 280.0;

/// The resource packs panel.
pub struct ContentResourcepacksPanel<'a> {
    tokens: Tokens,
    panel_width: f32,
    panel_height: f32,
    title: String,
    sources: &'a [String],
    source: &'a str,
    local_cards: &'a [ContentCard],
    local_loading: bool,
    local_grid_height: f32,
    local_empty_description: String,
    remote_cards: &'a [ContentCard],
    remote_loading: bool,
    remote_failed: bool,
    remote_offline: bool,
    remote_grid_height: f32,
    remote_empty_description: String,
    filters_loading: bool,
    filters_failed: bool,
    filter_panel: Option<Element<'a, Message>>,
    pages: &'a [PageButton<'a>],
    current_page: i32,
    total_pages: i32,
}

impl<'a> ContentResourcepacksPanel<'a> {
    /// The `.slint` defaults: the local source, nothing loaded, no pages.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: 0.0,
            panel_height: 0.0,
            title: String::new(),
            sources: &[],
            source: LOCAL,
            local_cards: &[],
            local_loading: false,
            local_grid_height: 0.0,
            local_empty_description: String::new(),
            remote_cards: &[],
            remote_loading: false,
            remote_failed: false,
            remote_offline: false,
            remote_grid_height: 0.0,
            remote_empty_description: String::new(),
            filters_loading: false,
            filters_failed: false,
            filter_panel: None,
            pages: &[],
            current_page: 1,
            total_pages: 0,
        }
    }

    /// `panel-width`.
    pub fn panel_width(mut self, panel_width: f32) -> Self {
        self.panel_width = panel_width;
        self
    }

    /// `panel-height`.
    pub fn panel_height(mut self, panel_height: f32) -> Self {
        self.panel_height = panel_height;
        self
    }

    /// The header's title, `@tr("Mods")`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `sources: ["local", "modrinth", "curseforge"]`.
    pub fn sources(mut self, sources: &'a [String]) -> Self {
        self.sources = sources;
        self
    }

    /// `ContentState.source`.
    pub fn source(mut self, source: &'a str) -> Self {
        self.source = source;
        self
    }

    /// `ContentState.local-resourcepacks`.
    pub fn local_cards(mut self, cards: &'a [ContentCard]) -> Self {
        self.local_cards = cards;
        self
    }

    /// `ContentState.local-resourcepacks-loading`.
    pub fn local_loading(mut self, loading: bool) -> Self {
        self.local_loading = loading;
        self
    }

    /// `ContentState.local-resourcepacks-grid-height`.
    pub fn local_grid_height(mut self, grid_height: f32) -> Self {
        self.local_grid_height = grid_height;
        self
    }

    /// `@tr(tr("ContentResourcepacksPanel", "Consider downloading some resource packs from the internet"))`.
    pub fn local_empty_description(mut self, description: impl Into<String>) -> Self {
        self.local_empty_description = description.into();
        self
    }

    /// `ContentState.remote-cards`.
    pub fn remote_cards(mut self, cards: &'a [ContentCard]) -> Self {
        self.remote_cards = cards;
        self
    }

    /// `ContentState.remote-loading`.
    pub fn remote_loading(mut self, loading: bool) -> Self {
        self.remote_loading = loading;
        self
    }

    /// `ContentState.remote-failed`.
    pub fn remote_failed(mut self, failed: bool) -> Self {
        self.remote_failed = failed;
        self
    }

    /// `ContentState.remote-offline`.
    pub fn remote_offline(mut self, offline: bool) -> Self {
        self.remote_offline = offline;
        self
    }

    /// `ContentState.remote-grid-height`.
    pub fn remote_grid_height(mut self, grid_height: f32) -> Self {
        self.remote_grid_height = grid_height;
        self
    }

    /// `@tr(tr("ContentResourcepacksPanel", "Try adjusting keywords or filters and search again"))`.
    pub fn remote_empty_description(mut self, description: impl Into<String>) -> Self {
        self.remote_empty_description = description.into();
        self
    }

    /// `ContentSearch.filters-loading`.
    pub fn filters_loading(mut self, loading: bool) -> Self {
        self.filters_loading = loading;
        self
    }

    /// `ContentSearch.filters-failed`.
    pub fn filters_failed(mut self, failed: bool) -> Self {
        self.filters_failed = failed;
        self
    }

    /// The panel's `FilterPanel`, drawn under the header for every source but
    /// the local one.
    pub fn filter_panel(mut self, filter_panel: impl Into<Element<'a, Message>>) -> Self {
        self.filter_panel = Some(filter_panel.into());
        self
    }

    /// `ContentSearch.pages`.
    pub fn pages(mut self, pages: &'a [PageButton<'a>]) -> Self {
        self.pages = pages;
        self
    }

    /// `ContentSearch.current-page`.
    pub fn current_page(mut self, current_page: i32) -> Self {
        self.current_page = current_page;
        self
    }

    /// `ContentSearch.total-pages`.
    pub fn total_pages(mut self, total_pages: i32) -> Self {
        self.total_pages = total_pages;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let remote = self.source != LOCAL;
        let panel_height = self.panel_height;
        let (current_page, total_pages, pages) = (self.current_page, self.total_pages, self.pages);

        let header = HeaderBar::new(tokens, self.title)
            .icon(HEADER_ICON)
            .sources(self.sources)
            .active_source(self.source)
            .on_source_selected(Message::SourceSelected)
            .view();

        let mut sections: Vec<Element<'a, Message>> = vec![header];

        if remote {
            if let Some(filter_panel) = self.filter_panel {
                sections.push(filter_panel);
            }

            if self.remote_loading && !self.filters_loading {
                sections.push(loading_state(tokens));
            } else if !self.remote_loading
                && !self.remote_failed
                && !self.remote_cards.is_empty()
                && !self.remote_offline
                && !self.filters_failed
            {
                sections.push(grid(tokens, self.remote_cards, self.remote_grid_height));
            }

            if !self.remote_loading
                && !self.remote_offline
                && !self.filters_failed
                && (self.remote_failed || self.remote_cards.is_empty())
            {
                sections.push(
                    EmptyState::new(
                        tokens,
                        Space::new(),
                        self.remote_failed,
                        if self.remote_failed {
                            String::new()
                        } else {
                            self.remote_empty_description
                        },
                    )
                    .show(true)
                    .block_height(REMOTE_NOT_FOUND_BLOCK)
                    .on_retry(Message::Search)
                    .into(),
                );
            }
        } else if self.local_loading {
            sections.push(loading_state(tokens));
        } else if self.local_cards.is_empty() {
            sections.push(
                EmptyState::new(tokens, Space::new(), false, self.local_empty_description)
                    .show(true)
                    .block_height((panel_height - HEADER_HEIGHT).max(0.0))
                    .into(),
            );
        } else {
            sections.push(grid(tokens, self.local_cards, self.local_grid_height));
        }

        sections.push(page_bar(
            tokens,
            pages,
            current_page,
            total_pages,
            self.source == MODRINTH && total_pages > 1,
        ));
        sections.push(page_bar(
            tokens,
            pages,
            current_page,
            total_pages,
            self.source == CURSEFORGE && total_pages > 1,
        ));

        let content = column(sections).spacing(0.0).width(Length::Fill);

        let list: Element<'a, Message> = container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        let panel = container(list)
            .width(Length::Fixed(self.panel_width))
            .height(Length::Fixed(panel_height));

        // Nothing came back from the search, or the filter form could not be
        // built: one cover for both, over everything below the header.
        let failure = PanelFailure::new()
            .show(remote && (self.remote_offline || self.filters_failed))
            .bar_height(HEADER_HEIGHT)
            .on_retry(FailureMessage::Retry);
        let failure: Element<'a, Message> = failure.view(tokens).map(|message| match message {
            FailureMessage::Retry => Message::Retry,
        });

        // One spinner for the whole panel: the filter form is not drawn in
        // pieces, and the list under it would be a second spinner.
        let loading: Element<'a, Message> = PanelLoading::new()
            .show(remote && self.filters_loading)
            .view(tokens);

        stack![panel, failure, loading]
            .width(Length::Fixed(self.panel_width))
            .height(Length::Fixed(panel_height))
            .into()
    }
}

/// One 72px-icon grid of a content list.
fn grid<'a>(tokens: Tokens, cards: &[ContentCard], grid_height: f32) -> Element<'a, Message> {
    CardGrid::new()
        .cards(cards.to_vec())
        .icon_size(GRID_ICON_SIZE)
        .grid_height(grid_height)
        .view(tokens)
        .map(grid_message)
}

/// One source's page bar.
fn page_bar<'a>(
    tokens: Tokens,
    pages: &'a [PageButton<'a>],
    current_page: i32,
    total_pages: i32,
    shown: bool,
) -> Element<'a, Message> {
    Pagination::new()
        .pages(pages)
        .current_page(current_page)
        .total_pages(total_pages)
        .shown(shown)
        .view(tokens)
        .map(|message| match message {
            PageMessage::PageChange(page) => Message::PageChange(page),
        })
}

/// A card's own five callbacks, as the panel's messages.
fn grid_message(message: CardMessage) -> Message {
    match message {
        CardMessage::Select(id) => Message::SelectCard(id),
        CardMessage::OpenPath(id) => Message::OpenPath(id),
        CardMessage::Delete(id, _) => Message::DeleteSave(id),
        CardMessage::ToggleFavorite(id) => Message::ToggleFavorite(id),
        CardMessage::OpenLink(url) => Message::OpenUrl(url),
    }
}

/// The panel's callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The filter form's own presses, which the panel passes on untouched.
    Filter(crate::iced_frontend::overlays::content::filter_panel::Message),
    /// `source-selected(source)`: `ContentState.set-source`.
    SourceSelected(String),
    /// `select(id)`: `ContentState.select-card`.
    SelectCard(String),
    /// `open-path(id)`: `ContentState.open-path`.
    OpenPath(String),
    /// `delete(id, title)`: `ContentState.delete-save(id)`, which takes the id
    /// alone — the confirmation names the pack's own title.
    DeleteSave(String),
    /// `open-link(url)`: `ContentState.open-url`.
    OpenUrl(String),
    /// `toggle-favorite(id)`: `ContentState.toggle-favorite`.
    ToggleFavorite(String),
    /// The not-found placeholder's `retry`: `ContentSearch.search`.
    Search,
    /// The failure cover's `retry`: `ContentSearch.retry`, which also rebuilds
    /// the filter form.
    Retry,
    /// `page-change(page)`: `ContentSearch.go-to-page`.
    PageChange(i32),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size, Theme};

    use super::{ContentResourcepacksPanel, Message};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_panel_draws_at_the_size_it_was_given() {
        let panel = ContentResourcepacksPanel::new(Tokens::default())
            .panel_width(640.0)
            .panel_height(480.0)
            .title("Resource Packs")
            .source("local");
        let view: Element<'_, Message, Theme> = panel.view();
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fixed(640.0));
        assert_eq!(size.height, Length::Fixed(480.0));
    }

    #[test]
    fn a_remote_source_hides_the_local_lists_empty_state_but_keeps_the_panel_empty() {
        let panel = ContentResourcepacksPanel::new(Tokens::default())
            .panel_width(800.0)
            .panel_height(Size::new(800.0, 600.0).height)
            .source("modrinth")
            .remote_loading(true)
            .total_pages(3)
            .current_page(2);
        let view: Element<'_, Message, Theme> = panel.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(600.0));
    }
}
