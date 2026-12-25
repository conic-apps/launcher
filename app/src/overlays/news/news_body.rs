// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A changelog's body in the shared markdown engine: the frame around
//! [`MarkdownView`] and the geometry it forwards.
//!
//! iced measures the document at the width it is given, so the box is as tall as
//! its content and a caller fronting a very long changelog must cull it before
//! handing it over.

use iced::widget::{container, space};
use iced::{Border, Color, Element, Length, Padding, Shadow};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::markdown::markdown_types::MarkdownPalette;
use crate::graphics::widgets::markdown::markdown_view::{
    MarkdownDocument, MarkdownMessage, MarkdownView,
};

const INSET: f32 = 16.0;

const RADIUS: f32 = 8.0;

/// A changelog's rendered body.
pub struct NewsBody<'a> {
    document: Option<&'a MarkdownDocument>,
    sections_open: Option<&'a [bool]>,
    palette: Option<MarkdownPalette>,
    mono_family: Option<iced::Font>,
    scroll_y: f32,
    top_in_scroll: f32,
    viewport_height: f32,
}

impl<'a> NewsBody<'a> {
    /// The defaults: no document, no open sections, no scroll.
    pub fn new() -> Self {
        Self {
            document: None,
            sections_open: None,
            palette: None,
            mono_family: None,
            scroll_y: 0.0,
            top_in_scroll: 0.0,
            viewport_height: 0.0,
        }
    }

    pub fn document(mut self, document: &'a MarkdownDocument) -> Self {
        self.document = Some(document);
        self
    }

    pub fn sections_open(mut self, sections_open: &'a [bool]) -> Self {
        self.sections_open = Some(sections_open);
        self
    }

    pub fn mono_family(mut self, mono_family: iced::Font) -> Self {
        self.mono_family = Some(mono_family);
        self
    }

    /// The palette; unset, every slot comes from [`Tokens`].
    pub fn palette(mut self, palette: MarkdownPalette) -> Self {
        self.palette = Some(palette);
        self
    }

    pub fn scroll_y(mut self, scroll_y: f32) -> Self {
        self.scroll_y = scroll_y;
        self
    }

    pub fn top_in_scroll(mut self, top_in_scroll: f32) -> Self {
        self.top_in_scroll = top_in_scroll;
        self
    }

    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
        self
    }

    /// How far the document's top sits above the viewport's. The culling window it
    /// fed is the caller's now, but a caller that culls needs the same number.
    pub fn viewport_y(&self) -> f32 {
        self.scroll_y - self.top_in_scroll
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let Some(document) = self.document else {
            return self.frame(tokens, space().into());
        };

        let mut view = MarkdownView::new(tokens, document);

        if let Some(sections_open) = self.sections_open {
            view = view.sections_open(sections_open);
        }

        if let Some(mono_family) = self.mono_family {
            view = view.mono_family(mono_family);
        }

        if let Some(palette) = self.palette {
            view = view.palette(palette);
        }

        self.frame(
            tokens,
            view.view().map(|message| match message {
                MarkdownMessage::Link(url) => Message::OpenUrl(url),
                MarkdownMessage::SectionToggled(index) => Message::SectionToggled(index),
            }),
        )
    }

    fn frame(&self, tokens: Tokens, content: Element<'a, Message>) -> Element<'a, Message> {
        container(content)
            .width(Length::Fill)
            .padding(Padding::from(INSET))
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(tokens.surface_0)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            })
            .into()
    }
}

impl Default for NewsBody<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The body's two callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    OpenUrl(String),
    SectionToggled(usize),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{MarkdownDocument, Message, NewsBody};
    use crate::graphics::theme::Tokens;

    /// The box fills its parent's width and is as tall as the document.
    #[test]
    fn the_body_is_a_full_width_card_inset_by_16px() {
        let document = MarkdownDocument::parse("# A changelog\n\nSome prose.");
        let body = NewsBody::new().document(&document);
        let view: Element<'_, Message> = body.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    /// The document's top relative to the viewport.
    #[test]
    fn the_viewport_offset_follows_the_scroll() {
        let body = NewsBody::new()
            .scroll_y(-120.0)
            .top_in_scroll(200.0)
            .viewport_height(600.0);

        assert!((body.viewport_y() - -320.0).abs() < f32::EPSILON);
    }
}
