// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/markdown-body.slint`: the README body of a project's
//! detail panel.
//!
//! The `.slint` box only pads and paints: a Rust engine in `app/src/ui/` measured
//! the runs and the `MarkdownView` drew them.
//! iced's markdown widget does both, so this is the box around it — a `surface-0`
//! panel with an 8px radius and 16px of padding.
//!
//! What the `.slint` took from `ContentState` and the scroller is the caller's
//! here, and two of those inputs have no iced counterpart:
//!
//! * `scroll-y`, `top-in-scroll` and `viewport-height` only existed so the engine
//!   could cull off-screen runs and so a wheel scroll could clear a stale hovered
//!   link. iced's widget builds its whole document and drops hover on its own, so
//!   the three are kept as fields for a caller that still tracks them and go
//!   unread.
//! * `resized(width)` told the engine to re-wrap. iced re-lays out every run at
//!   the width it is given, so [`Message::Resized`] is never produced.
//!
//! The links and section rows come back as the returned element's own
//! [`MarkdownMessage`], mapped onto [`Message`].

use iced::widget::container;
use iced::{Background, Border, Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{MarkdownDocument, MarkdownMessage, MarkdownPalette, MarkdownView};

/// The box's `inset: 16px`, applied here because the `.slint` applied it.
const INSET: f32 = 16.0;

/// `border-radius: 8px`.
const RADIUS: f32 = 8.0;

/// The `.slint` box's `surface-0`, padding and radius. The document is the
/// caller's: parsing is the expensive part and a theme change must be a repaint.
pub struct MarkdownBody<'a> {
    document: &'a MarkdownDocument,
    sections_open: Option<&'a [bool]>,
    images: Option<&'a std::collections::HashMap<String, iced::widget::image::Handle>>,
    palette: MarkdownPalette,
    /// Unread by [`MarkdownBody::view`]; see the module documentation.
    pub scroll_y: f32,
    /// Unread by [`MarkdownBody::view`]; see the module documentation.
    pub top_in_scroll: f32,
    /// Unread by [`MarkdownBody::view`]; see the module documentation.
    pub viewport_height: f32,
    tokens: Tokens,
}

impl<'a> MarkdownBody<'a> {
    /// The document to draw, in the active theme's type and colors.
    pub fn new(tokens: Tokens, document: &'a MarkdownDocument) -> Self {
        Self {
            document,
            // `section-open` belongs to the caller: a re-layout must not lose what
            // the reader opened.
            sections_open: None,
            images: None,
            palette: MarkdownPalette::from_tokens(&tokens),
            scroll_y: 0.0,
            top_in_scroll: 0.0,
            viewport_height: 0.0,
            tokens,
        }
    }

    /// `section-open`, index-aligned with the document's sections.
    pub fn sections_open(mut self, sections_open: &'a [bool]) -> Self {
        self.sections_open = Some(sections_open);
        self
    }

    /// The decoded images the document's image URLs draw.
    pub fn images(
        mut self,
        images: &'a std::collections::HashMap<String, iced::widget::image::Handle>,
    ) -> Self {
        self.images = Some(images);
        self
    }

    /// `palette`. The `.slint` bound every slot from `Theme`; this is the same
    /// binding resolved up front, and a caller may override it.
    pub fn palette(mut self, palette: MarkdownPalette) -> Self {
        self.palette = palette;
        self
    }

    /// `scroll-y`, kept for the caller that tracks the scroller. Unread: iced's
    /// widget draws its whole document.
    pub fn scroll_y(mut self, scroll_y: f32) -> Self {
        self.scroll_y = scroll_y;
        self
    }

    /// `top-in-scroll`, this box's position in the scrolled content. Unread, for
    /// the same reason as [`MarkdownBody::scroll_y`].
    pub fn top_in_scroll(mut self, top_in_scroll: f32) -> Self {
        self.top_in_scroll = top_in_scroll;
        self
    }

    /// `viewport-height`, the scroller's height. Unread, for the same reason as
    /// [`MarkdownBody::scroll_y`].
    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
        self
    }

    /// The README body as one padded, rounded box.
    pub fn view(self) -> Element<'a, Message> {
        let mut view = MarkdownView::new(self.tokens, self.document)
            .palette(self.palette)
            .family(self.tokens.body_font())
            .mono_family(self.tokens.mono_font());

        if let Some(sections_open) = self.sections_open {
            view = view.sections_open(sections_open);
        }
        if let Some(images) = self.images {
            view = view.images(images);
        }

        container(view.view().map(|message| match message {
            MarkdownMessage::Link(url) => Message::LinkClicked(url.to_string()),
            MarkdownMessage::SectionToggled(index) => Message::SectionToggled(index),
        }))
        .width(Length::Fill)
        .padding(Padding::from(INSET))
        .style(move |_| container::Style {
            background: Some(Background::Color(self.tokens.surface_0)),
            border: Border {
                radius: RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
    }
}

/// `MarkdownBody`'s callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `link-clicked(url)`: the href a reader clicked.
    LinkClicked(String),
    /// `section-toggled(id)`: a `<details>` row was pressed.
    SectionToggled(usize),
    /// `resized(width)`: the width the document must re-wrap to. iced relays a
    /// document out itself, so nothing produces this variant.
    Resized(u32),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{MarkdownBody, Message};
    use crate::graphics::Tokens;
    use crate::graphics::widgets::MarkdownDocument;

    #[test]
    fn the_body_pads_the_document_and_fills_the_panel() {
        let document = MarkdownDocument::parse("# Conic\n\nA body.");
        let body = MarkdownBody::new(Tokens::default(), &document);
        let view: Element<'_, Message, Theme> = body.view();
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
}
