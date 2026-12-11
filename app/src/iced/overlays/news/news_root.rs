// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `news/news-root.slint`: the news overlay layer — the list, and the changelog
//! detail drawn after it so the detail covers the list.
//!
//! The `.slint` wraps each panel in an `OverlayPanel` and drives it from
//! `NewsState.visible` and `NewsState.detail-visible`. The panel's phase machine,
//! its travel and the scrim live in [`OverlayPanel`], so what is left here is the
//! order they stack in and the routing of the two panels' callbacks:
//!
//! * `closed` on the list is `NewsState.close`; on the detail,
//!   `NewsState.close-detail`.
//! * `disappeared` on the detail is `NewsState.detail-hidden`, which is what
//!   releases the parsed body once the panel has slid away. [`NewsRoot`] cannot
//!   see that edge — it holds no state — so the caller reports it, and the
//!   [`Message::DetailHidden`] it needs is the same one the `.slint` sent.
//!
//! Both panels are handed in already built: they are the same two widgets the
//! `.slint` mounts, and iced elements cannot be rebuilt from their builder once a
//! message has moved out of it.

use iced::widget::stack;
use iced::{Element, Length, Size};

use crate::iced_frontend::graphics::theme::Tokens;

use crate::iced_frontend::overlays::overlay_panel::OverlayPanel;

/// The news overlay: the list under the changelog detail.
pub struct NewsRoot<'a, Message> {
    tokens: Tokens,
    window_size: Size,
    list: Option<Element<'a, Message>>,
    detail: Option<Element<'a, Message>>,
    list_visible: bool,
    detail_visible: bool,
    on_close: Option<Message>,
    on_close_detail: Option<Message>,
}

impl<'a, Message> NewsRoot<'a, Message> {
    /// The `.slint` defaults: both panels closed, and no window yet.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            window_size: Size::ZERO,
            list: None,
            detail: None,
            list_visible: false,
            detail_visible: false,
            on_close: None,
            on_close_detail: None,
        }
    }

    /// The window both panels are measured against; `OverlayPanel` reads
    /// `panel-width` and `panel-height` from it.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// The list panel, as `NewsListPanel::view` builds it.
    pub fn list(mut self, list: impl Into<Element<'a, Message>>) -> Self {
        self.list = Some(list.into());
        self
    }

    /// The changelog detail, as `NewsDetailPanel::view` builds it.
    pub fn detail(mut self, detail: impl Into<Element<'a, Message>>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// `list-overlay`'s `panel-visible: NewsState.visible`.
    pub fn list_visible(mut self, list_visible: bool) -> Self {
        self.list_visible = list_visible;
        self
    }

    /// `detail-overlay`'s `panel-visible: NewsState.detail-visible`.
    pub fn detail_visible(mut self, detail_visible: bool) -> Self {
        self.detail_visible = detail_visible;
        self
    }

    /// The list's `closed`: `NewsState.close`.
    pub fn on_close(mut self, on_close: Message) -> Self {
        self.on_close = Some(on_close);
        self
    }

    /// The detail's `closed`: `NewsState.close-detail`, which leaves the list
    /// open.
    pub fn on_close_detail(mut self, on_close_detail: Message) -> Self {
        self.on_close_detail = Some(on_close_detail);
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let window_size = self.window_size;

        let list = self.list.unwrap_or_else(|| iced::widget::space().into());

        let mut list_overlay = OverlayPanel::new(tokens, list)
            .window_size(window_size)
            .panel_visible(self.list_visible);

        if let Some(on_close) = self.on_close.clone() {
            list_overlay = list_overlay.on_closed(on_close);
        }

        let detail = self.detail.unwrap_or_else(|| iced::widget::space().into());

        // `panel-background: Theme.base` on the detail, so the list cannot show
        // through it as it slides.
        let mut detail_overlay = OverlayPanel::new(tokens, detail)
            .window_size(window_size)
            .panel_background(tokens.base)
            .panel_visible(self.detail_visible);

        if let Some(on_close_detail) = self.on_close_detail.clone() {
            detail_overlay = detail_overlay.on_closed(on_close_detail);
        }

        // Declared last, so the detail covers the list.
        stack![list_overlay.view(), detail_overlay.view()]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

/// The news overlay's own edge. The panels report theirs through the messages
/// the caller gives them.
#[derive(Debug, Clone)]
pub enum Message {
    /// `disappeared`: the detail has finished leaving, so its body can be
    /// dropped. The `.slint` sent this itself; a `view` sees no time pass.
    DetailHidden,
    /// The list's close button, which the caller maps to `NewsState.close`.
    Close,
    /// A card was pressed, carrying the entry's own key.
    CardClicked(String),
    /// The detail's close button, which leaves the list open.
    CloseDetail,
    /// The search field's text, as the reader types it.
    Query(String),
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

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size};

    use super::{Message, NewsRoot};
    use crate::iced_frontend::graphics::theme::Tokens;

    /// The layer fills the window whatever its panels are doing.
    #[test]
    fn the_root_fills_the_window_and_stacks_both_panels() {
        let root = NewsRoot::<Message>::new(Tokens::default())
            .window_size(Size::new(1280.0, 720.0))
            .list_visible(true)
            .detail_visible(false)
            .on_close(Message::DetailHidden);

        let view: Element<'_, Message> = root.view();

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
        assert_eq!(view.as_widget().size_hint().height, Length::Fill);
    }
}
