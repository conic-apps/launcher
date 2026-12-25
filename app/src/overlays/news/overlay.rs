// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The news overlay layer: the list and the changelog detail stacked in two
//! [`OverlayPanel`]s, with the detail covering the list.

use iced::widget::stack;
use iced::{Element, Length, Size};

use crate::graphics::theme::Tokens;
use crate::overlays::news::controller::News;
use crate::overlays::news::detail::NewsDetail;
use crate::overlays::news::news_panel::NewsListPanel;
use crate::overlays::news::news_search_panel::NewsSearchPanel;
use crate::overlays::overlay_panel::OverlayPanel;

/// The news panel's width: `OverlayPanel`'s `max(0px, root.width - 150px)`.
fn panel_width(window_width: f32) -> f32 {
    (window_width - 150.0).max(0.0)
}

/// The news overlay's own edge. The panels report theirs through the messages
/// the caller gives them.
#[derive(Debug, Clone)]
pub enum Message {
    /// The detail has finished leaving, so its body can be dropped; a `view` sees
    /// no time pass.
    DetailHidden,
    /// The list's close button, which the caller maps to `NewsState.close`.
    Close,
    /// A card was pressed, carrying the entry's own key.
    CardClicked(String),
    /// The detail's close button, which leaves the list open.
    CloseDetail,
    /// The search field's text, as the reader types it.
    Query(String),
    /// `NewsSearch.search`: the field's Enter, or the magnifier.
    Search,
    /// `list-scrolled`: the flow's visible window, already relative to its top.
    ListScrolled { offset: f32, viewport: f32 },
    /// A filter chip in one of the three rows: the row's key (`type`, `year` or
    /// `month`) and the chip's value, empty for "all".
    ChipClicked { row: String, value: String },
    /// The detail's body moved: the scroller's viewport.
    DetailScrolled(iced::widget::scrollable::Viewport),
    /// A link in the detail's body was pressed.
    DetailLink(String),
    /// A `<details>` row in the detail's body was toggled, by index.
    DetailSection(usize),
}

/// The news overlay, drawn from the list and detail bindings.
pub fn view<'a>(
    news: &'a News,
    detail: &'a NewsDetail,
    tokens: Tokens,
    window_size: Size,
    detail_visible: bool,
) -> Element<'a, Message> {
    let height = (window_size.height - crate::window::title_bar::HEIGHT).max(0.0);
    let panel_size = Size::new(window_size.width, height);
    let panel_width = panel_width(window_size.width);

    // The chips borrow from this projection, so it is kept alive for as long as
    // the elements built below.
    let chips = news.chips();
    let search_available = (panel_width - 2.0 * 24.0 - 2.0 * 8.0 - 52.0 - 10.0).max(0.0);
    let search = NewsSearchPanel::new(tokens)
        // The rows wrap inside the panel's padding and the rows' own inset,
        // less the 52px label column and the 10px after it.
        .available_width(search_available)
        .query(news.query().to_owned())
        .type_chips(&chips.type_chips)
        .year_chips(&chips.year_chips)
        .month_chips(&chips.month_chips)
        .on_chip_clicked(|row, value| Message::ChipClicked {
            row: row.to_owned(),
            value: value.to_owned(),
        })
        .on_input(Message::Query)
        .on_search(Message::Search);

    let flow_offset = crate::overlays::news::news_panel::HEADER_HEIGHT + search.preferred_height();

    let list = NewsListPanel::new(tokens)
        .panel_width(panel_width)
        .panel_height(height)
        .kind(news.kind())
        .search(search)
        .cards(news.cards())
        .loading(news.loading())
        .on_card_clicked(|card| Message::CardClicked(card.id.clone()))
        .on_scroll(move |viewport| {
            let offset = (-crate::graphics::widgets::containers::scroll_view::content_y(&viewport)
                - flow_offset)
                .max(0.0);
            Message::ListScrolled {
                offset,
                viewport: viewport.bounds().height,
            }
        })
        .view();

    let detail = detail
        .view(tokens, panel_width, height)
        .map(|inner| match inner {
            crate::overlays::news::detail::Message::Scrolled(viewport) => {
                Message::DetailScrolled(viewport)
            }
            crate::overlays::news::detail::Message::Link(url) => Message::DetailLink(url),
            crate::overlays::news::detail::Message::SectionToggled(index) => {
                Message::DetailSection(index)
            }
            // The rest are the panel's own replies, which its `Task` carries to
            // the binding rather than through the element.
            _ => Message::DetailSection(usize::MAX),
        });

    let list = OverlayPanel::new(tokens, list)
        .window_size(panel_size)
        .panel_visible(news.visible())
        .on_closed(Message::Close)
        .view();

    let detail = OverlayPanel::new(tokens, detail)
        .window_size(panel_size)
        .panel_background(tokens.base)
        .panel_visible(detail_visible)
        .on_closed(Message::CloseDetail)
        .view();

    stack![list, detail]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size};

    use super::view;
    use crate::graphics::theme::Tokens;
    use crate::overlays::news::controller::News;
    use crate::overlays::news::detail::NewsDetail;

    #[test]
    fn the_layer_fills_the_window() {
        let news = News::default();
        let detail = NewsDetail::default();
        let view: Element<'_, _> = view(
            &news,
            &detail,
            Tokens::default(),
            Size::new(1280.0, 720.0),
            false,
        );

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
        assert_eq!(view.as_widget().size_hint().height, Length::Fill);
    }
}
