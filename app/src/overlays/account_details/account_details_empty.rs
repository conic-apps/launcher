// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What the overlay shows before any account exists: a card whose only way out
//! is the add-account dialog.

use iced::widget::{column, container, text};
use iced::{Alignment, Background, Border, Element, Length, Padding, Pixels};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Button, SettingGroup};

const CARD_HEIGHT: f32 = 220.0;
const CARD_RADIUS: f32 = 8.0;

const PADDING: Padding = Padding {
    top: 16.0,
    right: 24.0,
    bottom: 0.0,
    left: 24.0,
};

const SPACING: f32 = 12.0;

const ICON: &str = "person-circle-outline";
const ICON_SIZE: f32 = 48.0;
const ICON_ALPHA: f32 = 0.4;
const LABEL_ALPHA: f32 = 0.8;
const LABEL_SIZE: f32 = 15.0;
const BUTTON_WIDTH: f32 = 160.0;

fn label() -> &'static str {
    crate::i18n::account::account_details::no_account_selected()
}

fn add_account() -> &'static str {
    crate::i18n::account::account_details::add_account()
}

/// The overlay's "no account" card.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccountDetailsEmpty;

impl AccountDetailsEmpty {
    /// A fresh panel.
    pub fn new() -> Self {
        Self
    }

    /// The card holds no borrowed data, so the element it returns is `'static`.
    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let body = column![
            AppIcon::new(tokens, ICON)
                .size(ICON_SIZE)
                .color(fade(tokens.default_text_color, ICON_ALPHA)),
            text(label())
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA)),
            Button::new(tokens, add_account())
                .width(BUTTON_WIDTH)
                .on_press(Message::AddAccount),
        ]
        .spacing(SPACING)
        .align_x(Alignment::Center);

        let card = container(body)
            .width(Length::Fill)
            .height(Length::Fixed(CARD_HEIGHT))
            .center_x(Length::Fill)
            .center_y(Length::Fixed(CARD_HEIGHT))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.setting_item_background)),
                border: Border {
                    color: iced::Color::TRANSPARENT,
                    width: 0.0,
                    radius: CARD_RADIUS.into(),
                },
                ..container::Style::default()
            });

        container(SettingGroup::new(tokens, [card]))
            .width(Length::Fill)
            .padding(PADDING)
            .into()
    }
}

/// The empty account-details card's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// Opens the add-account dialog.
    AddAccount,
}

fn fade(mut color: iced::Color, factor: f32) -> iced::Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{AccountDetailsEmpty, Message};
    use crate::graphics::Tokens;

    #[test]
    fn the_empty_card_builds() {
        let card = AccountDetailsEmpty::new();
        let element: Element<'_, Message, Theme> = card.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }
}
