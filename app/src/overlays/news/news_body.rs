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
use crate::graphics::widgets::markdown::markdown_view::{
    MarkdownDocument, MarkdownMessage, MarkdownView,
};

const INSET: f32 = 16.0;

const RADIUS: f32 = 8.0;

/// A changelog's rendered body.
pub struct NewsBody<'a> {
    document: Option<&'a MarkdownDocument>,
    sections_open: Option<&'a [bool]>,
}

impl<'a> NewsBody<'a> {
    /// The defaults: no document, no open sections.
    pub fn new() -> Self {
        Self {
            document: None,
            sections_open: None,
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

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let Some(document) = self.document else {
            return self.frame(tokens, space().into());
        };

        let mut view = MarkdownView::new(tokens, document);

        if let Some(sections_open) = self.sections_open {
            view = view.sections_open(sections_open);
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
