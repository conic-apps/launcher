// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The padded box around a project README rendered by the markdown widget.

use iced::widget::container;
use iced::{Background, Border, Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{MarkdownDocument, MarkdownMessage, MarkdownPalette, MarkdownView};

const INSET: f32 = 16.0;

const RADIUS: f32 = 8.0;

pub struct MarkdownBody<'a> {
    document: &'a MarkdownDocument,
    sections_open: Option<&'a [bool]>,
    images: Option<&'a std::collections::HashMap<String, iced::widget::image::Handle>>,
    loading_images: Option<&'a std::collections::HashSet<String>>,
    palette: MarkdownPalette,
    tokens: Tokens,
}

impl<'a> MarkdownBody<'a> {
    /// The document to draw, in the active theme's type and colors.
    pub fn new(tokens: Tokens, document: &'a MarkdownDocument) -> Self {
        Self {
            document,
            sections_open: None,
            images: None,
            loading_images: None,
            palette: MarkdownPalette::from_tokens(&tokens),
            tokens,
        }
    }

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

    /// Image URLs currently being fetched, drawn as loading spinners until resolved.
    pub fn loading_images(mut self, loading_images: &'a std::collections::HashSet<String>) -> Self {
        self.loading_images = Some(loading_images);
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
        if let Some(loading_images) = self.loading_images {
            view = view.loading_images(loading_images);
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
    LinkClicked(String),
    SectionToggled(usize),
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
