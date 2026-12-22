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

use iced::animation::Easing;
use iced::widget::scrollable::Viewport;
use iced::widget::{Animate, Space, column, container, opaque, stack};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::controls::loading::Loading;
use crate::graphics::widgets::display::empty_state::EmptyState;
use crate::graphics::widgets::display::header_bar::HeaderBar;

use super::NewsCard;
use super::news_card::NewsCardView;
use super::news_search_panel::NewsSearchPanel;

/// The flow's `x: 32px` and the same on the right.
const FLOW_INSET: f32 = 32.0;

/// `HeaderBar`'s own 52px height, above the search panel and the flow.
pub const HEADER_HEIGHT: f32 = 52.0;

/// The list scroller's id, for the panel-open scroll reset.
pub(crate) const SCROLL_ID: &str = "news-list";

/// `#000000.with-alpha(0.45)`: black, because a palette token would brighten
/// Latte's light `base`.
const DIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.45);

/// The loading mark's 64px box: `Theme.mantle`, 8px rounded, a 32px spinner.
const MARK: f32 = 64.0;
const MARK_RADIUS: f32 = 8.0;
const MARK_SIZE: f32 = 32.0;
const MARK_STROKE: f32 = 4.0;
const MARK_GAP: f32 = 8.0;

/// The empty state's `block-height: content-height + 80px`: the 120px body over
/// 80px of padding.
const EMPTY_BLOCK: f32 = 200.0;

/// The flow's gap between cards, and its top/bottom padding.
const FLOW_GAP: f32 = 12.0;
const FLOW_PAD_TOP: f32 = 16.0;
const FLOW_PAD_BOTTOM: f32 = 32.0;

/// What a card's press reports: `NewsState.open-card(card.id)`.
type OnCardClicked<'a, Message> = Box<dyn Fn(&NewsCard) -> Message + 'a>;

/// The changelog pill's label for one card, resolved through `NewsText`.
type KindLabelOf<'a> = Box<dyn Fn(&NewsCard) -> String + 'a>;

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
    kind_label_of: Option<KindLabelOf<'a>>,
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
            kind_label_of: None,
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

    /// `NewsText.kind-label(card.tag)`, per changelog card.
    pub fn kind_label_of(mut self, label_of: impl Fn(&NewsCard) -> String + 'a) -> Self {
        self.kind_label_of = Some(Box::new(label_of));
        self
    }

    /// `@tr(crate::i18n::news::news_banner_card::view_in_browser())`, which only the banners carry.
    pub fn view_in_browser(mut self, view_in_browser: impl Into<String>) -> Self {
        self.view_in_browser = Some(view_in_browser.into());
        self
    }

    /// `NewsState.loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `@tr(crate::i18n::news::news_list_panel::try_adjusting_the_filters_or_search_again())`: the placeholder's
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

        for card in self.cards.iter() {
            let mut view = NewsCardView::new(card.clone());

            if let Some(kind_label_of) = &self.kind_label_of {
                view = view.kind_label(kind_label_of(card));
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
            .spacing(FLOW_GAP)
            .padding(Padding {
                top: FLOW_PAD_TOP,
                right: FLOW_INSET,
                bottom: FLOW_PAD_BOTTOM,
                left: FLOW_INSET,
            })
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
                    false,
                    self.empty_description.clone().unwrap_or_default(),
                )
                .show(true)
                .block_height(EMPTY_BLOCK)
                .into(),
            );
        }

        let content = column(sections).width(Length::Fill);

        let mut scroller = ScrollView::new(tokens, content).id(SCROLL_ID);

        if let Some(on_scroll) = on_scroll {
            scroller = scroller.on_scroll(on_scroll);
        }

        let list: Element<'a, Message> = container(scroller.view())
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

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

        let cover: Element<'a, Message> = opaque(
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
        );
        let cover: Element<'a, Message> = Animate::new(cover, f32::from(loading))
            .opacity(0.0, 1.0)
            .scale(0.6, 1.0)
            .enter_duration(std::time::Duration::from_millis(150))
            .leave_duration(std::time::Duration::from_millis(300))
            .easing(Easing::EaseOut)
            .gate(true)
            .into();

        let list: Element<'a, Message> = stack![list, cover]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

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
