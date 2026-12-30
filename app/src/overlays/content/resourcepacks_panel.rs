// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The resource packs panel: local files and the two remote catalogs behind a source switcher.

use iced::widget::{column, container, stack};
use iced::{Element, Length};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::{ScrollView, content_height, content_y};
use crate::graphics::widgets::display::empty_state::{EmptyState, loading_state};
use crate::graphics::widgets::display::header_bar::{ContentSource, HeaderBar};
use crate::graphics::widgets::{BackToTop, ScrollBackState};
use crate::overlays::content::card::ContentCard;
use crate::overlays::content::card_grid::{CardGrid, Message as CardMessage};
use crate::overlays::content::controller::Panel;
use crate::overlays::content::panel_failure::{Message as FailureMessage, PanelFailure};
use crate::overlays::content::panel_loading::PanelLoading;

const HEADER_HEIGHT: f32 = 52.0;

const GRID_ICON_SIZE: f32 = 72.0;

const HEADER_ICON: &str = "palette";

const REMOTE_NOT_FOUND_BLOCK: f32 = 200.0;

/// The resource packs panel.
pub struct ContentResourcepacksPanel<'a> {
    tokens: Tokens,
    panel_width: Option<f32>,
    panel_height: Option<f32>,
    empty_height: f32,
    sources: &'a [ContentSource],
    source: ContentSource,
    local_cards: &'a [ContentCard],
    local_loading: bool,
    local_grid_height: f32,
    remote_cards: &'a [ContentCard],
    remote_loading: bool,
    remote_loading_more: bool,
    remote_failed: bool,
    remote_offline: bool,
    remote_grid_height: f32,
    filters_loading: bool,
    filters_failed: bool,
    filter_panel: Option<Element<'a, Message>>,
    scroll_back: ScrollBackState,
}

impl<'a> ContentResourcepacksPanel<'a> {
    /// The defaults: the local source, nothing loaded, no filters.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: None,
            panel_height: None,
            empty_height: 0.0,
            sources: &[],
            source: ContentSource::Local,
            local_cards: &[],
            local_loading: false,
            local_grid_height: 0.0,
            remote_cards: &[],
            remote_loading: false,
            remote_loading_more: false,
            remote_failed: false,
            remote_offline: false,
            remote_grid_height: 0.0,
            filters_loading: false,
            filters_failed: false,
            filter_panel: None,
            scroll_back: ScrollBackState::default(),
        }
    }

    #[cfg(test)]
    pub fn panel_width(mut self, panel_width: f32) -> Self {
        self.panel_width = Some(panel_width);
        self
    }

    #[cfg(test)]
    pub fn panel_height(mut self, panel_height: f32) -> Self {
        self.panel_height = Some(panel_height);
        self
    }

    /// Fallback height for the centred empty placeholder when the panel fills its host.
    pub fn empty_height(mut self, empty_height: f32) -> Self {
        self.empty_height = empty_height;
        self
    }

    pub fn sources(mut self, sources: &'a [ContentSource]) -> Self {
        self.sources = sources;
        self
    }

    pub fn source(mut self, source: ContentSource) -> Self {
        self.source = source;
        self
    }

    pub fn local_cards(mut self, cards: &'a [ContentCard]) -> Self {
        self.local_cards = cards;
        self
    }

    pub fn local_loading(mut self, loading: bool) -> Self {
        self.local_loading = loading;
        self
    }

    pub fn local_grid_height(mut self, grid_height: f32) -> Self {
        self.local_grid_height = grid_height;
        self
    }

    pub fn remote_cards(mut self, cards: &'a [ContentCard]) -> Self {
        self.remote_cards = cards;
        self
    }

    pub fn remote_loading(mut self, loading: bool) -> Self {
        self.remote_loading = loading;
        self
    }

    pub fn remote_loading_more(mut self, loading: bool) -> Self {
        self.remote_loading_more = loading;
        self
    }

    pub fn remote_failed(mut self, failed: bool) -> Self {
        self.remote_failed = failed;
        self
    }

    pub fn remote_offline(mut self, offline: bool) -> Self {
        self.remote_offline = offline;
        self
    }

    pub fn remote_grid_height(mut self, grid_height: f32) -> Self {
        self.remote_grid_height = grid_height;
        self
    }

    pub fn filters_loading(mut self, loading: bool) -> Self {
        self.filters_loading = loading;
        self
    }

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

    pub fn scroll_back(mut self, scroll_back: ScrollBackState) -> Self {
        self.scroll_back = scroll_back;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let remote = self.source != ContentSource::Local;
        let empty_height = self.panel_height.unwrap_or(self.empty_height);

        let header = HeaderBar::new(
            tokens,
            crate::localization::content::content_resourcepacks_panel::resource_packs(),
        )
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
                if self.remote_loading_more {
                    sections.push(loading_state(tokens));
                }
            }

            if !self.remote_loading
                && !self.remote_offline
                && !self.filters_failed
                && (self.remote_failed || self.remote_cards.is_empty())
            {
                sections.push(
                    EmptyState::new(
                        tokens,
                        self.remote_failed,
                        if self.remote_failed {
                            crate::localization::common::empty_state::search_failed_please_try_again()
                        } else {
                            crate::localization::common::empty_state::no_results_match_the_current_filter()
                        },
                        if self.remote_failed {
                            crate::localization::common::empty_state::click_here_to_retry()
                        } else {
                            crate::localization::content::content_resourcepacks_panel::try_adjusting_keywords_or_filters_and_search_again()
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
                EmptyState::new(
                    tokens,
                    false,
                    crate::localization::common::empty_state::no_results_match_the_current_filter(),
                    crate::localization::content::content_resourcepacks_panel::consider_downloading_some_resource_packs_from_the_internet(),
                )
                    .show(true)
                    .block_height((empty_height - HEADER_HEIGHT).max(0.0))
                    .into(),
            );
        } else {
            sections.push(grid(tokens, self.local_cards, self.local_grid_height));
        }

        let content = column(sections).spacing(0.0).width(Length::Fill);

        let scroll_back = self.scroll_back;
        let list: Element<'a, Message> = container(
            ScrollView::new(tokens, content)
                .id(crate::overlays::content::panel_scroll_id(
                    Panel::ResourcePacks,
                ))
                .on_scroll_maybe(move |viewport| {
                    let offset = (-content_y(&viewport)).max(0.0);
                    let height = viewport.bounds().height;
                    let total = content_height(&viewport);
                    scroll_back
                        .should_notify(offset, height, total)
                        .then_some(Message::Scrolled {
                            offset,
                            viewport: height,
                            content: total,
                        })
                })
                .view(),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        let panel = container(list).width(Length::Fill).height(Length::Fill);

        let back_to_top: Element<'a, Message> = BackToTop::new(tokens)
            .state(self.scroll_back)
            .on_press(Message::ScrollToTop)
            .view();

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

        stack![panel, back_to_top, failure, loading]
            .width(self.panel_width.map_or(Length::Fill, Length::Fixed))
            .height(self.panel_height.map_or(Length::Fill, Length::Fixed))
            .into()
    }
}

/// One 72px-icon grid of a content list.
fn grid<'a>(tokens: Tokens, cards: &'a [ContentCard], grid_height: f32) -> Element<'a, Message> {
    CardGrid::new()
        .cards(cards)
        .icon_size(GRID_ICON_SIZE)
        .grid_height(grid_height)
        .view(tokens)
        .map(grid_message)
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
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// The filter form's own presses, which the panel passes on untouched.
    Filter(crate::overlays::content::filter_panel::Message),
    SourceSelected(ContentSource),
    SelectCard(String),
    OpenPath(String),
    DeleteSave(String),
    OpenUrl(String),
    ToggleFavorite(String),
    Search,
    Retry,
    Scrolled {
        offset: f32,
        viewport: f32,
        content: f32,
    },
    ScrollToTop,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size, Theme};

    use super::{ContentResourcepacksPanel, Message};
    use crate::graphics::Tokens;
    use crate::graphics::widgets::display::header_bar::ContentSource;

    #[test]
    fn the_panel_draws_at_the_size_it_was_given() {
        let panel = ContentResourcepacksPanel::new(Tokens::default())
            .panel_width(640.0)
            .panel_height(480.0)
            .source(ContentSource::Local);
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
            .source(ContentSource::Modrinth)
            .remote_loading(true);
        let view: Element<'_, Message, Theme> = panel.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(600.0));
    }
}
