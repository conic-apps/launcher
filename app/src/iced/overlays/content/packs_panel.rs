// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/packs-panel.slint`: the modpack list — two remote catalogs behind one
//! header's source switcher, and no local list at all.
//!
//! The same blocks as [`super::mods_panel`] minus the local ones: the filter form
//! is always drawn, its spinner and the failure cover are the two covers, and the
//! page bar under the grid is the only one this panel can show. `grid-resized`,
//! `panel-open`'s scroll reset and the unported `FilterPanel` are the caller's, as
//! there.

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

/// The source whose page bar is the first of the two.
const MODRINTH: &str = "modrinth";
const CURSEFORGE: &str = "curseforge";

/// `HeaderBar`'s own `height: 52px`, which both covers clear.
const HEADER_HEIGHT: f32 = 52.0;

/// `icon-size: 72px` on the grid.
const GRID_ICON_SIZE: f32 = 72.0;

/// `icon: "package"`, the glyph a pack is drawn with everywhere.
const HEADER_ICON: &str = "package";

/// `block-height: remote-not-found.content-height + 80px`.
const REMOTE_NOT_FOUND_BLOCK: f32 = 280.0;

/// The modpacks panel.
pub struct ContentPacksPanel<'a> {
    tokens: Tokens,
    panel_width: f32,
    panel_height: f32,
    title: String,
    sources: &'a [String],
    source: &'a str,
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

impl<'a> ContentPacksPanel<'a> {
    /// The `.slint` defaults: no results, nothing loading, no pages.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: 0.0,
            panel_height: 0.0,
            title: String::new(),
            sources: &[],
            source: "",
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

    /// The header's title, `@tr("Modpacks")`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `sources: ["modrinth", "curseforge"]`.
    pub fn sources(mut self, sources: &'a [String]) -> Self {
        self.sources = sources;
        self
    }

    /// `ContentState.source`.
    pub fn source(mut self, source: &'a str) -> Self {
        self.source = source;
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

    /// `@tr(tr("ContentPacksPanel", "Try adjusting keywords or filters and search again"))`.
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

    /// The panel's `FilterPanel`, which this list always draws above its grid.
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
        let panel_height = self.panel_height;
        let (current_page, total_pages, pages) = (self.current_page, self.total_pages, self.pages);

        let header = HeaderBar::new(tokens, self.title)
            .icon(HEADER_ICON)
            .sources(self.sources)
            .active_source(self.source)
            .on_source_selected(Message::SourceSelected)
            .view();

        let mut sections: Vec<Element<'a, Message>> = vec![header];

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

        let failure = PanelFailure::new()
            .show(self.remote_offline || self.filters_failed)
            .bar_height(HEADER_HEIGHT)
            .on_retry(FailureMessage::Retry);
        let failure: Element<'a, Message> = failure.view(tokens).map(|message| match message {
            FailureMessage::Retry => Message::Retry,
        });

        let loading: Element<'a, Message> =
            PanelLoading::new().show(self.filters_loading).view(tokens);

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
        CardMessage::Delete(id, title) => Message::DeleteFile(id, title),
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
    /// `open-path(id)`. No pack card draws a file action, so nothing produces it
    /// on this panel; the panel passes it through rather than dropping a click.
    OpenPath(String),
    /// `delete(id, title)`. Equally unwired here: a remote card's action column
    /// is the heart and the link.
    DeleteFile(String, String),
    /// `open-link(url)`: `ContentState.open-url`.
    OpenUrl(String),
    /// `toggle-favorite(id)`: `ContentState.toggle-favorite`.
    ToggleFavorite(String),
    /// The not-found placeholder's `retry`: `ContentSearch.search`.
    Search,
    /// The failure cover's `retry`: `ContentSearch.retry`.
    Retry,
    /// `page-change(page)`: `ContentSearch.go-to-page`.
    PageChange(i32),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{ContentPacksPanel, Message};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_panel_draws_at_the_size_it_was_given() {
        let panel = ContentPacksPanel::new(Tokens::default())
            .panel_width(640.0)
            .panel_height(480.0)
            .title("Modpacks")
            .source("modrinth");
        let view: Element<'_, Message, Theme> = panel.view();
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fixed(640.0));
        assert_eq!(size.height, Length::Fixed(480.0));
    }

    #[test]
    fn a_failed_filter_form_covers_the_list_it_could_not_filter() {
        let panel = ContentPacksPanel::new(Tokens::default())
            .panel_width(800.0)
            .panel_height(600.0)
            .source("curseforge")
            .filters_failed(true)
            .total_pages(4);
        let view: Element<'_, Message, Theme> = panel.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(600.0));
    }
}
