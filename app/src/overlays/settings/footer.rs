// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The app's name, version, copyright and the Mojang disclaimer, below the
//! drawer's last section.
//!
//! The inline SVG logo is tinted by the footer; the disclaimer is one rich-text
//! paragraph with its link inline.

use iced::advanced::text::Wrapping;
use iced::widget::text::Span;
use iced::widget::{Column, Space, container, rich_text, svg, text};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;

const PADDING_TOP: f32 = 16.0;

const SPACER_LOGO: f32 = 8.0;
const SPACER_VERSION: f32 = 2.0;
const SPACER_COPYRIGHT: f32 = 6.0;

const LOGO_WIDTH: f32 = 24.0;

const NAME_SIZE: f32 = 12.0;
const FINE_SIZE: f32 = 9.0;

const LABEL_ALPHA: f32 = 0.9;

const DISCLAIMER_INSET: f32 = 96.0;

fn name() -> &'static str {
    crate::i18n::app::app::conic_launcher()
}

const COPYRIGHT: &str = "Copyright 2022-2026 ConicMC developers. All rights reserved.";

/// The disclaimer link's target.
pub const GUIDELINES_URL: &str = "https://www.minecraft.net/en-us/usage-guidelines";

/// The settings drawer's footer.
pub struct Footer {}

impl Footer {
    pub fn new() -> Self {
        Self {}
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let ink = {
            let mut color = tokens.default_text_color;
            color.a = LABEL_ALPHA;
            color
        };
        let logo_ink = tokens.text;
        let name_font = iced::Font {
            weight: iced::font::Weight::Semibold,
            ..tokens.body_font()
        };
        let fine_font = tokens.body_font();

        let mut column = Column::new()
            .width(Length::Fill)
            .align_x(iced::Center)
            .padding(Padding {
                top: PADDING_TOP,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            });

        column = column.push(
            svg(svg::Handle::from_memory(crate::assets::LOGO_FLAT_SVG))
                .width(Length::Fixed(LOGO_WIDTH))
                .content_fit(iced::ContentFit::Contain)
                .style(move |_, _| svg::Style {
                    color: Some(logo_ink),
                }),
        );
        column = column.push(
            Space::new()
                .width(Length::Fill)
                .height(Length::Fixed(SPACER_LOGO)),
        );

        let disclaimer_spans = [
            Span::new(crate::i18n::settings::about::disclaimer()).color(ink),
            Span::new(crate::i18n::settings::about::disclaimer_link())
                .color(tokens.blue)
                .link(GUIDELINES_URL),
            Span::new(crate::i18n::settings::about::disclaimer_end()).color(ink),
        ];
        let disclaimer = rich_text(disclaimer_spans)
            .size(FINE_SIZE)
            .font(tokens.body_font())
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .wrapping(Wrapping::Word)
            .on_link_click(Message::OpenUrl);

        column = column
            .push(
                text(name())
                    .size(NAME_SIZE)
                    .font(name_font)
                    .color(ink)
                    .width(Length::Fill)
                    .align_x(iced::Center),
            )
            .push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_VERSION)),
            )
            .push(
                text(shared::app_version())
                    .size(FINE_SIZE)
                    .font(fine_font)
                    .color(ink)
                    .width(Length::Fill)
                    .align_x(iced::Center),
            )
            .push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_COPYRIGHT)),
            )
            .push(
                text(COPYRIGHT)
                    .size(FINE_SIZE)
                    .font(fine_font)
                    .color(ink)
                    .width(Length::Fill)
                    .align_x(iced::Center),
            )
            .push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_COPYRIGHT)),
            )
            .push(container(disclaimer).width(Length::Fill).padding(Padding {
                top: 0.0,
                right: DISCLAIMER_INSET / 2.0,
                bottom: 0.0,
                left: DISCLAIMER_INSET / 2.0,
            }));

        column.into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    OpenUrl(&'static str),
}
