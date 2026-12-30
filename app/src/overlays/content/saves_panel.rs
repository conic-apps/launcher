// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The saves list panel: a header and the worlds on disk.

use iced::widget::{column, container, stack};
use iced::{Element, Length};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::{ScrollView, content_height, content_y};
use crate::graphics::widgets::display::empty_state::{EmptyState, loading_state};
use crate::graphics::widgets::display::header_bar::HeaderBar;
use crate::graphics::widgets::{BackToTop, ScrollBackState};
use crate::overlays::content::card::ContentCard;
use crate::overlays::content::card::SubtitleStyle;
use crate::overlays::content::card_grid::{CardGrid, Message as CardMessage};
use crate::overlays::content::controller::Panel;

const TITLE_GAP: f32 = 16.0;

const ICON_SIZE: f32 = 64.0;

const HEADER_ICON: &str = "save-outline";

/// The saves panel.
pub struct ContentSavesPanel<'a> {
    tokens: Tokens,
    panel_width: Option<f32>,
    panel_height: Option<f32>,
    empty_height: f32,
    cards: &'a [ContentCard],
    loading: bool,
    grid_height: f32,
    scroll_back: ScrollBackState,
}

impl<'a> ContentSavesPanel<'a> {
    /// The defaults: no worlds, nothing loading.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: None,
            panel_height: None,
            empty_height: 0.0,
            cards: &[],
            loading: false,
            grid_height: 0.0,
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

    pub fn cards(mut self, cards: &'a [ContentCard]) -> Self {
        self.cards = cards;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn grid_height(mut self, grid_height: f32) -> Self {
        self.grid_height = grid_height;
        self
    }

    pub fn scroll_back(mut self, scroll_back: ScrollBackState) -> Self {
        self.scroll_back = scroll_back;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let empty_height = self.panel_height.unwrap_or(self.empty_height);

        let header = HeaderBar::new(
            tokens,
            crate::localization::content::content_saves_panel::saves(),
        )
        .icon(HEADER_ICON)
        .title_gap(TITLE_GAP)
        .view();

        let mut sections: Vec<Element<'a, Message>> = vec![header];

        if self.loading {
            sections.push(loading_state(tokens));
        } else if !self.cards.is_empty() {
            sections.push(
                CardGrid::new()
                    .cards(self.cards)
                    .icon_size(ICON_SIZE)
                    .subtitle_style(SubtitleStyle::Folder)
                    .grid_height(self.grid_height)
                    .view(tokens)
                    .map(grid_message),
            );
        }

        let content = column(sections).spacing(0.0).width(Length::Fill);

        let scroll_back = self.scroll_back;
        let list: Element<'a, Message> = container(
            ScrollView::new(tokens, content)
                .id(crate::overlays::content::panel_scroll_id(Panel::Saves))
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

        // Outside the scroller and over the whole panel: an empty list says so in
        // the middle of the window, not the middle of the header's remainder.
        let empty: Element<'a, Message> = EmptyState::new(
            tokens,
            false,
            crate::localization::common::empty_state::no_results_match_the_current_filter(),
            crate::localization::content::content_saves_panel::consider_launching_the_game_and_creating_some_saves(),
        )
            .show(!self.loading && self.cards.is_empty())
            .block_height(empty_height)
            .into();

        stack![panel, back_to_top, empty]
            .width(self.panel_width.map_or(Length::Fill, Length::Fixed))
            .height(self.panel_height.map_or(Length::Fill, Length::Fixed))
            .into()
    }
}

/// A card's own five callbacks, as the panel's messages.
fn grid_message(message: CardMessage) -> Message {
    match message {
        CardMessage::Select(id) => Message::OpenSave(id),
        CardMessage::OpenPath(id) => Message::OpenPath(id),
        CardMessage::Delete(id, title) => Message::RequestDeleteSave(id, title),
        CardMessage::ToggleFavorite(id) => Message::ToggleFavorite(id),
        CardMessage::OpenLink(url) => Message::OpenLink(url),
    }
}

/// The panel's callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    OpenSave(String),
    OpenPath(String),
    RequestDeleteSave(String, String),
    ToggleFavorite(String),
    /// A link in the save details was clicked.
    OpenLink(String),
    Scrolled {
        offset: f32,
        viewport: f32,
        content: f32,
    },
    ScrollToTop,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{ContentSavesPanel, Message};
    use crate::graphics::Tokens;
    use crate::overlays::content::card::ContentCard;

    #[test]
    fn the_panel_draws_at_the_size_it_was_given() {
        let panel = ContentSavesPanel::new(Tokens::default())
            .panel_width(640.0)
            .panel_height(480.0);
        let view: Element<'_, Message, Theme> = panel.view();
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fixed(640.0));
        assert_eq!(size.height, Length::Fixed(480.0));
    }

    #[test]
    fn a_world_in_the_grid_leaves_the_placeholder_out_of_the_way() {
        let mut world = ContentCard::new("World", 260.0, 64.0);
        world.id = "world".into();
        let cards = [world];
        let panel = ContentSavesPanel::new(Tokens::default())
            .panel_width(800.0)
            .panel_height(600.0)
            .cards(&cards)
            .grid_height(72.0);
        let view: Element<'_, Message, Theme> = panel.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(600.0));
    }
}
