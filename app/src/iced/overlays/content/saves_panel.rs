// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/saves-panel.slint`: the saves list — one header and a 64px-icon grid
//! of the worlds on disk.
//!
//! The placeholder sits outside the scroller and over the whole panel, so an
//! empty list is centred against the window rather than against the content it
//! does not have; the `.slint` said so with `block-height: panel-height`.
//!
//! What the `.slint` reported to Rust is the caller's here, as in
//! [`super::mods_panel`]: `grid-resized` became iced's own layout, and
//! `panel-open`'s `scroll-to(0px)` needs the scroller's [`iced::widget::Id`],
//! which the caller owns.

use iced::widget::{Space, column, container, stack};
use iced::{Element, Length};

use crate::iced_frontend::graphics::components::empty_state::{EmptyState, loading_state};
use crate::iced_frontend::graphics::components::header_bar::HeaderBar;
use crate::iced_frontend::graphics::components::scroll_view::ScrollView;
use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::content::card::ContentCard;
use crate::iced_frontend::overlays::content::card::SubtitleStyle;
use crate::iced_frontend::overlays::content::card_grid::{CardGrid, Message as CardMessage};

/// The header's `title-gap: 16px`, which this panel alone sets.
const TITLE_GAP: f32 = 16.0;

/// `icon-size: 64px`.
const ICON_SIZE: f32 = 64.0;

/// `icon: "save-outline"`.
const HEADER_ICON: &str = "save-outline";

/// The saves panel.
pub struct ContentSavesPanel<'a> {
    tokens: Tokens,
    panel_width: f32,
    panel_height: f32,
    title: String,
    cards: &'a [ContentCard],
    loading: bool,
    grid_height: f32,
    empty_description: String,
}

impl<'a> ContentSavesPanel<'a> {
    /// The `.slint` defaults: no worlds, nothing loading.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: 0.0,
            panel_height: 0.0,
            title: String::new(),
            cards: &[],
            loading: false,
            grid_height: 0.0,
            empty_description: String::new(),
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

    /// The header's title, `@tr("Saves")`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `ContentState.saves`.
    pub fn cards(mut self, cards: &'a [ContentCard]) -> Self {
        self.cards = cards;
        self
    }

    /// `ContentState.saves-loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `ContentState.saves-grid-height`.
    pub fn grid_height(mut self, grid_height: f32) -> Self {
        self.grid_height = grid_height;
        self
    }

    /// `@tr("Consider launching the game and creating some saves")`.
    pub fn empty_description(mut self, description: impl Into<String>) -> Self {
        self.empty_description = description.into();
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let panel_height = self.panel_height;

        let header = HeaderBar::new(tokens, self.title)
            .icon(HEADER_ICON)
            .title_gap(TITLE_GAP)
            .view();

        let mut sections: Vec<Element<'a, Message>> = vec![header];

        if self.loading {
            sections.push(loading_state(tokens));
        } else if !self.cards.is_empty() {
            sections.push(
                CardGrid::new()
                    .cards(self.cards.to_vec())
                    .icon_size(ICON_SIZE)
                    .subtitle_style(SubtitleStyle::Folder)
                    .grid_height(self.grid_height)
                    .view(tokens)
                    .map(grid_message),
            );
        }

        let content = column(sections).spacing(0.0).width(Length::Fill);

        let list: Element<'a, Message> = container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        let panel = container(list)
            .width(Length::Fixed(self.panel_width))
            .height(Length::Fixed(panel_height));

        // Outside the scroller and over the whole panel: an empty list says so in
        // the middle of the window, not the middle of the header's remainder.
        let empty: Element<'a, Message> =
            EmptyState::new(tokens, Space::new(), false, self.empty_description)
                .show(!self.loading && self.cards.is_empty())
                .block_height(panel_height)
                .into();

        stack![panel, empty]
            .width(Length::Fixed(self.panel_width))
            .height(Length::Fixed(panel_height))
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `select(id)`: `ContentState.open-save`, which opens the details overlay.
    OpenSave(String),
    /// `open-path(id)`: `ContentState.open-path`.
    OpenPath(String),
    /// `delete(id, title)`: `ContentState.request-delete-save`, which opens the
    /// confirmation the title names.
    RequestDeleteSave(String, String),
    /// `toggle-favorite(id)`. The saves grid wires no such column, so a save card
    /// never reports it; the panel passes it through rather than dropping a
    /// click the card did report.
    ToggleFavorite(String),
    /// `open-link(url)`, equally unwired on this panel.
    OpenLink(String),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{ContentSavesPanel, Message};
    use crate::iced_frontend::graphics::Tokens;
    use crate::iced_frontend::overlays::content::card::ContentCard;

    #[test]
    fn the_panel_draws_at_the_size_it_was_given() {
        let panel = ContentSavesPanel::new(Tokens::default())
            .panel_width(640.0)
            .panel_height(480.0)
            .title("Saves");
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
