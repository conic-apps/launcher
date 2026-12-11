// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `news/news-panel.slint`: the news list — a header bar, the search panel and a
//! vertical flow of cards.
//!
//! The `.slint` stacked the cards absolutely and drew only the ones inside the
//! scroll window, so a long changelog neither drew nor fetched every image at
//! once. iced lays a column out itself, so [`NewsListPanel`] stacks the cards it
//! is given and the caller decides which of them exist: filtering on
//! `NewsCard::in_view` before building the flow is the same culling, one layer up.
//!
//! The `.slint` reported four measurements back to Rust, and each has a different
//! home now:
//!
//! * `list-resized` and `list-scrolled` fed the card geometry and the cull. iced
//!   measures text itself, so `on_scroll` is the only one left, and the caller
//!   keeps the viewport it reports.
//! * The panel-open scroll reset needs the scroller's [`iced::widget::Id`], which
//!   belongs to the caller; `iced::widget::scrollable::scroll_to` performs it.
//! * `loading-fade` — one float driving the dim, the spinner's opacity and its
//!   `transform-scale` — has no iced counterpart at all. [`NewsListPanel`] draws
//!   the dim at full strength while it is asked to, so a caller that wants the
//!   150ms in and 300ms out keeps the element mounted for the track's length and
//!   drops it after.

use crate::iced_frontend::i18n::tr;

use iced::widget::scrollable::Viewport;
use iced::widget::{Space, column, container, stack};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, alignment};

use crate::iced_frontend::graphics::components::empty_state::EmptyState;
use crate::iced_frontend::graphics::components::header_bar::HeaderBar;
use crate::iced_frontend::graphics::components::loading::Loading;
use crate::iced_frontend::graphics::components::scroll_view::ScrollView;
use crate::iced_frontend::graphics::theme::Tokens;

use super::NewsCard;
use super::news_card::NewsCardView;
use super::news_search_panel::NewsSearchPanel;

/// The flow's `x: 32px` and the same on the right.
const FLOW_INSET: f32 = 32.0;

/// `#000000.with-alpha(0.45)`: black, because a palette token would brighten
/// Latte's light `base`.
const DIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.45);

/// The loading mark's 64px box: `Theme.mantle`, 8px rounded, a 32px spinner.
const MARK: f32 = 64.0;
const MARK_RADIUS: f32 = 8.0;
const MARK_SIZE: f32 = 32.0;
const MARK_STROKE: f32 = 4.0;
const MARK_GAP: f32 = 8.0;

/// The empty state's `block-height: content-height + 80px`; 200px is the content
/// the placeholder draws around its own copy.
const EMPTY_BLOCK_BELOW: f32 = 80.0;
const EMPTY_CONTENT: f32 = 200.0;

/// What a card's press reports: `NewsState.open-card(card.id)`.
type OnCardClicked<'a, Message> = Box<dyn Fn(&NewsCard) -> Message + 'a>;

/// What the scroller reports: `list-scrolled`.
type OnScroll<'a, Message> = Box<dyn Fn(Viewport) -> Message + 'a>;

/// The news list: header, search, cards.
pub struct NewsListPanel<'a, Message> {
    tokens: Tokens,
    panel_width: f32,
    panel_height: f32,
    title: String,
    search: Option<NewsSearchPanel<'a, Message>>,
    cards: &'a [NewsCard],
    kind_label: Option<String>,
    view_in_browser: Option<String>,
    empty_description: Option<String>,
    loading: bool,
    on_card_clicked: Option<OnCardClicked<'a, Message>>,
    on_scroll: Option<OnScroll<'a, Message>>,
}

impl<'a, Message> NewsListPanel<'a, Message> {
    /// The `.slint` defaults: no cards, loading, and nothing measured yet.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: 0.0,
            panel_height: 0.0,
            title: String::new(),
            search: None,
            cards: &[],
            kind_label: None,
            view_in_browser: None,
            empty_description: None,
            loading: true,
            on_card_clicked: None,
            on_scroll: None,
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

    /// The header bar's title, `@tr("News")`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// The search panel, which sits directly under the header.
    pub fn search(mut self, search: NewsSearchPanel<'a, Message>) -> Self {
        self.search = Some(search);
        self
    }

    /// `NewsState.cards`: the flow, in the order the caller sorted it.
    pub fn cards(mut self, cards: &'a [NewsCard]) -> Self {
        self.cards = cards;
        self
    }

    /// `NewsText.kind-label`, for the changelog pills.
    pub fn kind_label(mut self, kind_label: impl Into<String>) -> Self {
        self.kind_label = Some(kind_label.into());
        self
    }

    /// `@tr(tr("NewsBannerCard", "View in browser"))`, which only the banners carry.
    pub fn view_in_browser(mut self, view_in_browser: impl Into<String>) -> Self {
        self.view_in_browser = Some(view_in_browser.into());
        self
    }

    /// `NewsState.loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `@tr(tr("NewsListPanel", "Try adjusting the filters or search again"))`: the placeholder's
    /// hint, drawn when the flow is empty and nothing is loading.
    pub fn empty_description(mut self, empty_description: impl Into<String>) -> Self {
        self.empty_description = Some(empty_description.into());
        self
    }

    /// `NewsState.open-card(card.id)`: the card that was clicked.
    pub fn on_card_clicked(mut self, on_card_clicked: impl Fn(&NewsCard) -> Message + 'a) -> Self {
        self.on_card_clicked = Some(Box::new(on_card_clicked));
        self
    }

    /// `list-scrolled`: the scroller's viewport, whose offset is the caller's to
    /// keep.
    pub fn on_scroll(mut self, on_scroll: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'static,
    {
        let tokens = self.tokens;
        let (panel_width, panel_height, loading) =
            (self.panel_width, self.panel_height, self.loading);
        let on_scroll = self.on_scroll;

        let header = HeaderBar::new(tokens, self.title.clone())
            .icon("newspaper")
            .view();

        let mut flow: Vec<Element<'a, Message>> = Vec::with_capacity(self.cards.len());

        for card in self.cards.iter().filter(|card| card.in_view) {
            let mut view = NewsCardView::new(card.clone());

            if let Some(kind_label) = &self.kind_label {
                view = view.kind_label(kind_label.clone());
            }

            if let Some(view_in_browser) = &self.view_in_browser {
                view = view.view_in_browser(view_in_browser.clone());
            }

            view = match &self.on_card_clicked {
                Some(on_card_clicked) => view.on_clicked(on_card_clicked(card)),
                // Without a callback the card has nothing to report; the flow
                // still draws it.
                None => view,
            };

            flow.push(view.view(tokens));
        }

        let grid = column(flow)
            .spacing(0)
            .padding(Padding::from([0.0, FLOW_INSET]))
            .width(Length::Fill);

        let mut sections: Vec<Element<'a, Message>> = vec![header];

        if let Some(search) = self.search {
            sections.push(search.view());
        }

        sections.push(grid.into());

        if !self.loading && self.cards.is_empty() {
            sections.push(
                EmptyState::new(
                    tokens,
                    Space::new(),
                    false,
                    self.empty_description.clone().unwrap_or_default(),
                )
                .show(true)
                .block_height(EMPTY_CONTENT + EMPTY_BLOCK_BELOW)
                .into(),
            );
        }

        let content = column(sections).width(Length::Fill);

        let mut scroller = ScrollView::new(tokens, content);

        if let Some(on_scroll) = on_scroll {
            scroller = scroller.on_scroll(on_scroll);
        }

        let list: Element<'a, Message> = container(scroller.view())
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        // The dim covers only the panel; the scrim behind it keeps its own
        // clicks, so a press here must not close the overlay.
        let list = if loading {
            let mark = container(
                Loading::new(tokens)
                    .size(MARK_SIZE)
                    .stroke_width(MARK_STROKE)
                    .gap(MARK_GAP),
            )
            .width(Length::Fixed(MARK))
            .height(Length::Fixed(MARK))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.mantle)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: MARK_RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            });

            stack![
                list,
                container(
                    container(mark)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_x(alignment::Horizontal::Center)
                        .align_y(alignment::Vertical::Center),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_| container::Style {
                    background: Some(Background::Color(DIM)),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    ..container::Style::default()
                }),
            ]
            .into()
        } else {
            list
        };

        container(list)
            .width(Length::Fixed(panel_width))
            .height(Length::Fixed(panel_height))
            .into()
    }
}

/// The panel's messages, plus the text sizes it sets its own copy in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A card was clicked; the caller maps it to `open-card(card.id)`.
    CardClicked(String),
}
