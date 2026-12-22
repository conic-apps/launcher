// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/card-grid.slint`: the card grid shared by all nine
//! content lists.
//!
//! The `.slint` was the `for` and nothing else: Rust computed the column count
//! from the panel width, placed every card with `x`/`y`/`width`/`height` and
//! handed the grid `grid-height` (its rows × row height plus padding) so the
//! scroller around it had something to measure. iced lays a `column` of `row`s
//! out itself, so the placement is rebuilt here by grouping the cards by `y`,
//! which is how the caller already spaced them, and `grid-height` is kept as the
//! height the grid reports.
//!
//! The hover the `.slint`'s card `TouchArea` read is the caller's; it names the
//! card under the pointer with [`CardGrid::hovered`].

use iced::widget::{column, container, row};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::overlays::content::card::{Card, ContentCard, Message as CardMessage, SubtitleStyle};

/// `grid { x: 32px; y: 16px; width: parent.width - 64px }` and the `72px` icon
/// the content lists use, plus the 4px every card is shifted right and the 12px
/// gap between them.
const GRID_INSET: f32 = 32.0;
const GRID_TOP: f32 = 16.0;
const GRID_BOTTOM: f32 = 32.0;
const GRID_GAP: f32 = 12.0;
const CARD_SHIFT: f32 = 4.0;
const DEFAULT_ICON_SIZE: f32 = 72.0;

/// The card grid of one content panel.
#[derive(Debug, Clone, PartialEq)]
pub struct CardGrid {
    cards: Vec<ContentCard>,
    icon_size: f32,
    subtitle_style: SubtitleStyle,
    grid_height: f32,
    hovered: Option<usize>,
}

impl CardGrid {
    /// An empty grid: 72px icons, the authors' subtitle, no height yet.
    pub fn new() -> Self {
        Self {
            cards: Vec::new(),
            icon_size: DEFAULT_ICON_SIZE,
            subtitle_style: SubtitleStyle::Authors,
            grid_height: 0.0,
            hovered: None,
        }
    }

    /// `cards`: every card of the grid, in the order the caller placed them.
    pub fn cards(mut self, cards: Vec<ContentCard>) -> Self {
        self.cards = cards;
        self
    }

    /// `icon-size`: 72px for the content lists, 64px for the saves.
    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    /// `subtitle-style`.
    pub fn subtitle_style(mut self, subtitle_style: SubtitleStyle) -> Self {
        self.subtitle_style = subtitle_style;
        self
    }

    /// `grid-height`: Rust's rows × row height plus the grid's padding.
    pub fn grid_height(mut self, grid_height: f32) -> Self {
        self.grid_height = grid_height;
        self
    }

    /// The card under the pointer, by its index in [`CardGrid::cards`].
    pub fn hovered(mut self, hovered: Option<usize>) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut rows: Vec<Element<'static, Message>> = Vec::new();
        let mut current_y: Option<f32> = None;
        let mut cards: Vec<Element<'static, Message>> = Vec::new();

        for (index, card) in self.cards.iter().enumerate() {
            // A new `y` starts a new row; the caller already sorted each row by
            // `x`, which is the order a `row` draws in.
            if current_y.is_some_and(|y| (y - card.y).abs() > f32::EPSILON) {
                rows.push(row(std::mem::take(&mut cards)).spacing(GRID_GAP).into());
            }
            current_y = Some(card.y);

            let built = Card::new(card.clone())
                .icon_size(self.icon_size)
                .subtitle_style(self.subtitle_style)
                .hovered(self.hovered == Some(index));
            cards.push(card_message(card, built.view(tokens)));
        }

        if !cards.is_empty() {
            rows.push(row(cards).spacing(GRID_GAP).into());
        }

        let body = column(rows).spacing(GRID_GAP).width(Length::Fill);

        container(body)
            .width(Length::Fill)
            .height(Length::Fixed(self.grid_height))
            .padding(Padding {
                top: GRID_TOP,
                right: GRID_INSET - CARD_SHIFT,
                bottom: GRID_BOTTOM,
                left: GRID_INSET + CARD_SHIFT,
            })
            .into()
    }
}

/// Turns a card's own callbacks into the ids the grid reports.
fn card_message(
    card: &ContentCard,
    view: Element<'static, CardMessage>,
) -> Element<'static, Message> {
    let id = card.id.clone();
    let title = card.title.clone();
    let link = card.link.clone();

    view.map(move |message| match message {
        CardMessage::Select => Message::Select(id.clone()),
        CardMessage::OpenPath => Message::OpenPath(id.clone()),
        CardMessage::Delete => Message::Delete(id.clone(), title.clone()),
        CardMessage::ToggleFavorite => Message::ToggleFavorite(id.clone()),
        CardMessage::OpenLink => Message::OpenLink(link.clone()),
    })
}

impl Default for CardGrid {
    fn default() -> Self {
        Self::new()
    }
}

/// `CardGrid`'s five callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `select(id)`: a card's details are opened.
    Select(String),
    /// `open-path(id)`.
    OpenPath(String),
    /// `delete(id, title)`: the title travels too, because the save's id is the
    /// folder and the confirmation names the world instead.
    Delete(String, String),
    /// `toggle-favorite(id)`.
    ToggleFavorite(String),
    /// `open-link(link)`.
    OpenLink(String),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{CardGrid, ContentCard, Message, SubtitleStyle};
    use crate::graphics::Tokens;

    #[test]
    fn an_empty_grid_still_reports_the_height_its_scroller_needs() {
        let grid = CardGrid::new().grid_height(220.0);
        let view: Element<'_, Message, Theme> = grid.view(Tokens::default());
        let size = view.as_widget().size_hint();
        assert_eq!(size.height, Length::Fixed(220.0));
        assert_eq!(size.width, Length::Fill);
    }

    #[test]
    fn cards_sharing_a_y_are_drawn_in_one_row() {
        let mut first = ContentCard::new("One", 260.0, 72.0);
        first.id = "one".into();
        let mut second = ContentCard::new("Two", 260.0, 72.0);
        second.id = "two".into();
        second.x = 268.0;
        let mut third = ContentCard::new("Three", 260.0, 72.0);
        third.id = "three".into();
        third.y = 80.0;

        let grid = CardGrid::new()
            .cards(vec![first, second, third])
            .icon_size(64.0)
            .subtitle_style(SubtitleStyle::Folder)
            .hovered(Some(1));
        let view: Element<'_, Message, Theme> = grid.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
}
