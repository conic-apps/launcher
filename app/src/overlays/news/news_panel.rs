// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The news list: a header bar, the search panel and a vertical flow of cards.
//!
//! [`NewsListPanel`] stacks the cards it is given; the caller filters on
//! `NewsCard::in_view` before building the flow. iced's `scrollable` owns its
//! offset, so the caller keeps the scroll [`iced::widget::Id`] and resets it.
//! The loading dim is drawn at full strength while asked to, so the caller keeps
//! it mounted for the fade's length.

use iced::animation::Easing;
use iced::widget::scrollable::Viewport;
use iced::widget::{Animate, Space, column, container, opaque, stack};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::controls::loading::Loading;
use crate::graphics::widgets::display::empty_state::EmptyState;
use crate::graphics::widgets::display::header_bar::HeaderBar;
use crate::graphics::widgets::{BackToTop, ScrollBackState};

use super::NewsCard;
use super::news_card::NewsCardView;
use super::news_search_panel::NewsSearchPanel;
use super::session::NewsKind;

const FLOW_INSET: f32 = 32.0;

pub const HEADER_HEIGHT: f32 = 52.0;

/// The list scroller's id, for the panel-open scroll reset.
pub(crate) const SCROLL_ID: &str = "news-list";

const DIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.45);

const MARK: f32 = 64.0;
const MARK_RADIUS: f32 = 8.0;
const MARK_SIZE: f32 = 32.0;
const MARK_STROKE: f32 = 4.0;
const MARK_GAP: f32 = 8.0;

const EMPTY_BLOCK: f32 = 200.0;

/// The flow's gap between cards, and its top/bottom padding.
const FLOW_GAP: f32 = 12.0;
const FLOW_PAD_TOP: f32 = 16.0;
const FLOW_PAD_BOTTOM: f32 = 32.0;

type OnCardClicked<'a, Message> = Box<dyn Fn(&NewsCard) -> Message + 'a>;

/// What the scroller reports.
type OnScroll<'a, Message> = Box<dyn Fn(Viewport) -> Option<Message> + 'a>;

/// The news list: header, search, cards.
pub struct NewsListPanel<'a, Message> {
    tokens: Tokens,
    panel_width: Option<f32>,
    panel_height: Option<f32>,
    kind: NewsKind,
    search: Option<NewsSearchPanel<'a, Message>>,
    cards: &'a [NewsCard],
    loading: bool,
    scroll_back: ScrollBackState,
    on_card_clicked: Option<OnCardClicked<'a, Message>>,
    on_scroll: Option<OnScroll<'a, Message>>,
    on_scroll_to_top: Option<Message>,
}

impl<'a, Message> NewsListPanel<'a, Message> {
    /// The defaults: no cards, loading, and nothing measured yet.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            panel_width: None,
            panel_height: None,
            kind: NewsKind::default(),
            search: None,
            cards: &[],
            loading: true,
            scroll_back: ScrollBackState::default(),
            on_card_clicked: None,
            on_scroll: None,
            on_scroll_to_top: None,
        }
    }

    pub fn panel_width(mut self, panel_width: f32) -> Self {
        self.panel_width = Some(panel_width);
        self
    }

    pub fn panel_height(mut self, panel_height: f32) -> Self {
        self.panel_height = Some(panel_height);
        self
    }

    /// Which feed's title the header carries.
    pub fn kind(mut self, kind: NewsKind) -> Self {
        self.kind = kind;
        self
    }

    /// The search panel, which sits directly under the header.
    pub fn search(mut self, search: NewsSearchPanel<'a, Message>) -> Self {
        self.search = Some(search);
        self
    }

    pub fn cards(mut self, cards: &'a [NewsCard]) -> Self {
        self.cards = cards;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn on_card_clicked(mut self, on_card_clicked: impl Fn(&NewsCard) -> Message + 'a) -> Self {
        self.on_card_clicked = Some(Box::new(on_card_clicked));
        self
    }

    pub fn on_scroll(mut self, on_scroll: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(move |viewport| Some(on_scroll(viewport))));
        self
    }

    pub fn on_scroll_maybe(mut self, on_scroll: impl Fn(Viewport) -> Option<Message> + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    pub fn scroll_back(mut self, scroll_back: ScrollBackState) -> Self {
        self.scroll_back = scroll_back;
        self
    }

    pub fn on_scroll_to_top(mut self, message: Message) -> Self {
        self.on_scroll_to_top = Some(message);
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'static,
    {
        let tokens = self.tokens;
        let (loading, scroll_back) = (self.loading, self.scroll_back);
        let on_scroll = self.on_scroll;
        let on_scroll_to_top = self.on_scroll_to_top;

        let title = match self.kind {
            NewsKind::News => crate::localization::news::news_list_panel::news(),
            NewsKind::Changelog => crate::localization::news::news_list_panel::changelogs(),
        };
        let header = HeaderBar::new(tokens, title).icon("newspaper").view();

        let mut flow: Vec<Element<'a, Message>> = Vec::with_capacity(self.cards.len());

        for card in self.cards.iter() {
            let mut view = NewsCardView::new(card.clone());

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
                    crate::localization::news::news_list_panel::try_adjusting_the_filters_or_search_again(),
                )
                .show(true)
                .block_height(EMPTY_BLOCK)
                .into(),
            );
        }

        let content = column(sections).width(Length::Fill);

        let mut scroller = ScrollView::new(tokens, content).id(SCROLL_ID);

        if let Some(on_scroll) = on_scroll {
            scroller = scroller.on_scroll_maybe(on_scroll);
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

        let mut back_to_top = BackToTop::new(tokens).state(scroll_back);
        if let Some(message) = on_scroll_to_top {
            back_to_top = back_to_top.on_press(message);
        }

        let list: Element<'a, Message> = stack![list, back_to_top.view(), cover]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        container(list)
            .width(self.panel_width.map_or(Length::Fill, Length::Fixed))
            .height(self.panel_height.map_or(Length::Fill, Length::Fixed))
            .into()
    }
}

/// The panel's messages, plus the text sizes it sets its own copy in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A card was clicked.
    CardClicked(String),
}
