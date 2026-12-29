// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! One account's details as a panel over the screen: the title band, the head,
//! the launch graph and the three cards.
//!
//! Every value is passed to the card that draws it, and its callbacks are each
//! card's own message. [`AccountDetails`] reads no application state. The caller
//! keeps the panel mounted through its entrance and leave.

pub mod account_details_activity;
pub mod account_details_capes;
pub mod account_details_danger;
pub mod account_details_empty;
pub mod account_details_graph;
pub mod account_details_summary;
pub mod controller;

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Size};

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::localization::account::account_details;

pub use account_details_activity::{AccountActivity, AccountDetailsActivity, ActivityKind};
pub use account_details_capes::{AccountDetailsCapes, CapeItem};
pub use account_details_danger::AccountDetailsDanger;
pub use account_details_empty::AccountDetailsEmpty;
pub use account_details_graph::{AccountDay, AccountDetailsGraph, AccountMonthLabel};
pub use account_details_summary::{AccountDetailsSummary, DetailItem};

const BAND_HEIGHT: f32 = 52.0;
const BAND_TINT: f32 = 0.82;
const BAND_SPACING: f32 = 8.0;
const BAND_INSET: f32 = 32.0;
const BAND_ICON: f32 = 20.0;
const BAND_TEXT: f32 = 16.0;
const BAND_ALPHA: f32 = 0.9;

const CARDS_PADDING: Padding = Padding {
    top: 16.0,
    right: 24.0,
    bottom: 0.0,
    left: 24.0,
};
const CARDS_SPACING: f32 = 16.0;

/// The trailing 16px spacer.
const TRAILING: f32 = 16.0;

/// The account details overlay: the head and the launch graph on one edge-to-edge
/// band, then the activity, cape and danger cards.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountDetails<'a> {
    /// The box the overlay fills when fixed explicitly; otherwise fills its host panel.
    panel_size: Option<Size>,
    /// Nothing but the empty card otherwise.
    has_account: bool,
    summary: AccountDetailsSummary<'a>,
    graph: AccountDetailsGraph<'a>,
    activity: AccountDetailsActivity<'a>,
    capes: AccountDetailsCapes<'a>,
}

impl<'a> AccountDetails<'a> {
    /// The defaults: no panel, no account.
    pub fn new() -> Self {
        Self {
            panel_size: None,
            has_account: false,
            summary: AccountDetailsSummary::new(),
            graph: AccountDetailsGraph::new(),
            activity: AccountDetailsActivity::new(),
            capes: AccountDetailsCapes::new(),
        }
    }

    pub fn panel_size(mut self, width: f32, height: f32) -> Self {
        self.panel_size = Some(Size::new(width, height));
        self
    }

    pub fn has_account(mut self, has_account: bool) -> Self {
        self.has_account = has_account;
        self
    }

    /// The head band's data.
    pub fn summary(mut self, summary: AccountDetailsSummary<'a>) -> Self {
        self.summary = summary;
        self
    }

    /// The launch graph's data.
    pub fn graph(mut self, graph: AccountDetailsGraph<'a>) -> Self {
        self.graph = graph;
        self
    }

    /// The activity card's data.
    pub fn activity(mut self, activity: AccountDetailsActivity<'a>) -> Self {
        self.activity = activity;
        self
    }

    /// The cape picker's data.
    pub fn capes(mut self, capes: AccountDetailsCapes<'a>) -> Self {
        self.capes = capes;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        self.build_view(tokens, self.panel_size)
    }

    /// The overlay drawn at `panel_size`, for a caller that measures the panel
    /// itself.
    pub fn view_in(&self, tokens: Tokens, panel_size: Size) -> Element<'static, Message> {
        self.build_view(tokens, Some(panel_size))
    }

    fn build_view(&self, tokens: Tokens, panel_size: Option<Size>) -> Element<'static, Message> {
        let band = container(
            row![
                AppIcon::new(tokens, "person-circle-outline").size(BAND_ICON),
                text(account_details::account_details())
                    .size(Pixels(BAND_TEXT))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, BAND_ALPHA)),
            ]
            .spacing(BAND_SPACING)
            .padding(Padding {
                top: 0.0,
                right: BAND_INSET,
                bottom: 0.0,
                left: BAND_INSET,
            })
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(BAND_HEIGHT))
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(color_mix(
                tokens.mantle,
                tokens.lavender,
                BAND_TINT,
            ))),
            border: Border::default(),
            ..container::Style::default()
        });

        let mut body = column![band].width(Length::Fill).spacing(0.0);

        if self.has_account {
            let cards = column![
                self.activity.view(tokens).map(Message::Activity),
                self.capes.view(tokens).map(Message::Capes),
                AccountDetailsDanger::new()
                    .view(tokens)
                    .map(Message::Danger),
            ]
            .width(Length::Fill)
            .spacing(CARDS_SPACING)
            .align_x(Alignment::Start)
            .padding(CARDS_PADDING);

            body = body
                .push(
                    self.summary
                        .view::<std::convert::Infallible>(tokens)
                        .map(|never| match never {}),
                )
                .push(self.graph.view(tokens).map(Message::Graph))
                .push(cards);
        } else {
            body = body.push(AccountDetailsEmpty::new().view(tokens).map(Message::Empty));
        }

        // The trailing spacer: `spacing` does not cover the last group.
        body = body.push(
            Space::new()
                .width(Length::Fill)
                .height(Length::Fixed(TRAILING)),
        );

        let scroll = crate::graphics::widgets::ScrollView::new(tokens, body).view();

        container(scroll)
            .width(panel_size.map_or(Length::Fill, |size| Length::Fixed(size.width)))
            .height(panel_size.map_or(Length::Fill, |size| Length::Fixed(size.height)))
            .into()
    }
}

impl Default for AccountDetails<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The overlay's callbacks, and the panel's own dismissal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The backdrop was pressed.
    Close,
    /// The launch graph has no callbacks; the variant keeps one message type.
    Graph(account_details_graph::Message),
    /// The activity card has no callbacks.
    Activity(account_details_activity::Message),
    /// A cape was picked.
    Capes(account_details_capes::Message),
    /// "Delete from Conic Launcher" was pressed.
    Danger(account_details_danger::Message),
    /// "Add account" was pressed in the empty card.
    Empty(account_details_empty::Message),
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{AccountDetails, Message};
    use crate::graphics::Tokens;

    #[test]
    fn the_overlay_builds_with_and_without_an_account() {
        let empty = AccountDetails::new().panel_size(900.0, 700.0);
        let element: Element<'_, Message, Theme> = empty.view(Tokens::default());
        assert_eq!(
            element.as_widget().size_hint().width,
            iced::Length::Fixed(900.0)
        );

        let filled = AccountDetails::new()
            .panel_size(900.0, 700.0)
            .has_account(true);
        let _: Element<'_, Message, Theme> = filled.view(Tokens::default());
    }
}
