// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `account-details/account-details-danger.slint`: the overlay's last card, and
//! the only destructive action it offers.
//!
//! The card is a `SettingGroup` around a single navigable row, so its danger
//! hairline and its hover fills come from the design system's own tokens rather
//! than from a second fill here. A click opens the confirmation dialog; deleting
//! is that dialog's business, not this card's.

use crate::iced_frontend::i18n::tr;

use iced::Element;

use crate::iced_frontend::graphics::components::{SettingGroup, SettingItem};
use crate::iced_frontend::graphics::theme::Tokens;

/// `@tr("AccountDetails" => "Delete account")`.
fn group() -> &'static str {
    tr("AccountDetails", "Delete account")
}

/// `@tr("AccountDetails" => "Delete from Conic Launcher")`.
fn title() -> &'static str {
    tr("AccountDetails", "Delete from Conic Launcher")
}

/// `@tr("AccountDetails" => "Removes the locally stored credentials. The account
/// itself is not affected")`.
const DESCRIPTION: &str =
    "Removes the locally stored credentials. The account itself is not affected";

/// The overlay's danger card.
#[derive(Debug, Clone, Copy, Default)]
pub struct AccountDetailsDanger;

impl AccountDetailsDanger {
    /// The `.slint` component takes no properties.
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

/// `AccountDetailsDanger`'s one callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `delete-account`: raises the confirmation dialog.
    Delete,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{AccountDetailsDanger, Message};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_danger_card_builds() {
        let card = AccountDetailsDanger::new();
        let element: Element<'_, Message, Theme> = card.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }
}
