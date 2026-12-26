// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The overlay's danger card, with its only destructive action.
//!
//! A click opens the confirmation dialog; deleting is that dialog's business.

use iced::Element;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{SettingGroup, SettingItem};

fn group() -> &'static str {
    crate::localization::account::account_details::delete_account()
}

fn title() -> &'static str {
    crate::localization::account::account_details::delete_from_conic_launcher()
}

const DESCRIPTION: &str =
    "Removes the locally stored credentials. The account itself is not affected";

/// The overlay's danger card.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccountDetailsDanger;

impl AccountDetailsDanger {
    /// A fresh panel.
    pub fn new() -> Self {
        Self
    }

    /// The card holds no borrowed data, so the element it returns is `'static`.
    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        SettingGroup::new(
            tokens,
            [SettingItem::new(tokens, title())
                .description(DESCRIPTION)
                .icon("trash")
                .navigable(true)
                .group_first(true)
                .group_last(true)
                .on_press(Message::Delete)],
        )
        .danger(true)
        .title(group())
        .into()
    }
}

/// The delete card's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// Raises the confirmation dialog.
    Delete,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{AccountDetailsDanger, Message};
    use crate::graphics::Tokens;

    #[test]
    fn the_danger_card_builds() {
        let card = AccountDetailsDanger::new();
        let element: Element<'_, Message, Theme> = card.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }
}
