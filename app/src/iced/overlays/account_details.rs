// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/account-details.slint`: one account's details, as a panel over the
//! screen.
//!
//! The cards live in `account_details/`, one module per `.slint` file.
//!
//! `AccountDetailsState` is not a type of its own: every field of it is a
//! property of the card that draws it, and its callbacks are each card's own
//! `Message`.

//! The overlay itself — the title band, the head, the launch graph and the
//! three cards — and [`AccountDetailsRoot`], which seats it in an
//! [`OverlayPanel`].
//!
//! `AccountDetailsState` is not a type of its own: every field of it is a
//! property of the card that draws it, and its callbacks are each card's own
//! message. What the `.slint` reaches for globally, [`AccountDetails`] takes as
//! a field, so the overlay reads no application state.
//!
//! `OverlayPanel`'s phase machine stays with the caller: it keeps the element
//! mounted through the entrance and the leave, and [`AccountDetailsRoot`] only
//! hands the panel's visibility and its `close` to it.

pub mod account_details_activity;
pub mod account_details_capes;
pub mod account_details_danger;
pub mod account_details_empty;
pub mod account_details_graph;
pub mod account_details_summary;

use crate::iced_frontend::i18n::tr;

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Size};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::overlay_panel::OverlayPanel;

pub use account_details_activity::{AccountActivity, AccountDetailsActivity};
pub use account_details_capes::{AccountDetailsCapes, CapeItem};
pub use account_details_danger::AccountDetailsDanger;
pub use account_details_empty::AccountDetailsEmpty;
pub use account_details_graph::{AccountDay, AccountDetailsGraph, AccountMonthLabel};
pub use account_details_summary::{AccountDetailsSummary, DetailItem};

/// The title band's `height: 52px`, with its lavender mix and its inset.
const BAND_HEIGHT: f32 = 52.0;
const BAND_TINT: f32 = 0.82;
const BAND_SPACING: f32 = 8.0;
const BAND_INSET: f32 = 32.0;
const BAND_ICON: f32 = 20.0;
const BAND_TEXT: f32 = 16.0;
/// `transparentize(0.1)` on the title.
const BAND_ALPHA: f32 = 0.9;

/// The cards' inset: `padding-left/right: 24px`, `padding-top: 16px`,
/// `spacing: 16px`.
const CARDS_PADDING: Padding = Padding {
    top: 16.0,
    right: 24.0,
    bottom: 0.0,
    left: 24.0,
};
const CARDS_SPACING: f32 = 16.0;

/// The trailing 16px spacer.
const TRAILING: f32 = 16.0;

/// `@tr("AccountDetails" => "Account details")`.
fn title() -> &'static str {
    tr("AccountDetails", "Account details")
}

/// The account details overlay: the head and the launch graph on one edge-to-edge
/// band, then the activity, cape and danger cards.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountDetails<'a> {
    /// `panel-width` / `panel-height`: the box the overlay fills.
    panel_width: f32,
    panel_height: f32,
    /// `AccountDetailsState.has-account`: nothing but the empty card otherwise.
    has_account: bool,
    summary: AccountDetailsSummary<'a>,
    graph: AccountDetailsGraph<'a>,
    activity: AccountDetailsActivity<'a>,
    capes: AccountDetailsCapes<'a>,
}

impl<'a> AccountDetails<'a> {
    /// The `.slint` defaults: no panel, no account.
    pub fn new() -> Self {
        Self {
            panel_width: 0.0,
            panel_height: 0.0,
            has_account: false,
            summary: AccountDetailsSummary::new(),
            graph: AccountDetailsGraph::new(),
            activity: AccountDetailsActivity::new(),
            capes: AccountDetailsCapes::new(),
        }
    }

    /// `panel-width` / `panel-height`.
    pub fn panel_size(mut self, width: f32, height: f32) -> Self {
        self.panel_width = width;
        self.panel_height = height;
        self
    }

    /// `AccountDetailsState.has-account`.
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

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        self.view_in(tokens, Size::new(self.panel_width, self.panel_height))
    }

    /// The overlay drawn at `panel_size`, for a caller that measures the panel
    /// itself — [`AccountDetailsRoot`] takes the size from [`OverlayPanel`].
    pub fn view_in(&self, tokens: Tokens, panel_size: Size) -> Element<'_, Message> {
        let band = container(
            row![
                AppIcon::new(tokens, "person-circle-outline").size(BAND_ICON),
                text(title())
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
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(BAND_HEIGHT))
        .style(move |_| container::Style {
            background: Some(Background::Color(mix(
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
                .push(self.summary.view(tokens).map(Message::Summary))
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

        let scroll =
            crate::iced_frontend::graphics::components::ScrollView::new(tokens, body).view();

        container(scroll)
            .width(Length::Fixed(panel_size.width))
            .height(Length::Fixed(panel_size.height))
            .into()
    }
}

impl Default for AccountDetails<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The overlay in its `OverlayPanel`: the panel takes the window's width less its
/// 150px margins, and everything but the panel closes the overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountDetailsRoot<'a> {
    /// `AccountDetailsState.visible`.
    panel_visible: bool,
    /// The window the panel is sized against.
    window_size: Size,
    details: AccountDetails<'a>,
}

impl<'a> AccountDetailsRoot<'a> {
    /// The `.slint` defaults: closed, in no window.
    pub fn new() -> Self {
        Self {
            panel_visible: false,
            window_size: Size::ZERO,
            details: AccountDetails::new(),
        }
    }

    /// `AccountDetailsState.visible`.
    pub fn panel_visible(mut self, panel_visible: bool) -> Self {
        self.panel_visible = panel_visible;
        self
    }

    /// The window's size, which is what the panel's own width and height are
    /// measured from.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// The overlay's data, which [`AccountDetails`] carries.
    pub fn details(mut self, details: AccountDetails<'a>) -> Self {
        self.details = details;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        // The panel is its box before its content: `panel-width` and
        // `panel-height` are the overlay's own size, and a `view` cannot ask the
        // finished widget for them.
        let probe: OverlayPanel<'_, Message> =
            OverlayPanel::new(tokens, Space::new()).window_size(self.window_size);
        let (width, height) = (probe.panel_width(), probe.panel_height());

        let content = self.details.view_in(tokens, Size::new(width, height));

        OverlayPanel::new(tokens, content)
            .window_size(self.window_size)
            .panel_visible(self.panel_visible)
            // `Theme.base.mix(Theme.lavender, 0.9)`, the body's weaker ratio.
            .panel_background(mix(tokens.base, tokens.lavender, 0.9))
            .on_closed(Message::Close)
            .view()
    }
}

impl Default for AccountDetailsRoot<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The overlay's callbacks, and the panel's own dismissal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `AccountDetailsState.close()`: the backdrop was pressed.
    Close,
    /// The head band's switcher.
    Summary(account_details_summary::Message),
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

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Size, Theme};

    use super::{AccountDetails, AccountDetailsRoot, Message};
    use crate::iced_frontend::graphics::Tokens;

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

    #[test]
    fn the_root_seats_the_panel_in_the_window() {
        let root = AccountDetailsRoot::new()
            .panel_visible(true)
            .window_size(Size::new(1280.0, 720.0));

        let element: Element<'_, Message, Theme> = root.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }
}
