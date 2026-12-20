// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! "Create an offline profile", the add-account overlay's offline screen.

use iced::widget::{column, text};
use iced::{Element, Length, Pixels};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::controls::input::Input;
use crate::overlays::account_add::action_button::{Action, action_button};

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `offline-username`, with the text the field now holds.
    Username(String),
    /// `add-offline-account`.
    Submit,
}

/// "Create an offline profile".
pub struct AccountAddOffline<'a> {
    username: &'a str,
    can_submit: bool,
}

impl<'a> AccountAddOffline<'a> {
    /// The `.slint` component's defaults: an empty form and nothing to submit.
    pub fn new() -> Self {
        Self {
            username: "",
            can_submit: false,
        }
    }

    /// `offline-username`.
    pub fn username(mut self, username: &'a str) -> Self {
        self.username = username;
        self
    }

    /// `offline-can-submit`.
    pub fn can_submit(mut self, can_submit: bool) -> Self {
        self.can_submit = can_submit;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let mut field = column![
            Input::new(tokens)
                .input_width(Length::Fill)
                .placeholder(crate::i18n::account::account_add_offline::username())
                .value(self.username)
                .on_input(Message::Username)
                .on_edited(Message::Submit)
                .view()
        ]
        .spacing(4)
        .width(Length::Fill);
        if username_has_unsupported_characters(self.username) {
            field = field.push(
                text(
                    crate::i18n::account::account_add_offline::username_has_unsupported_characters(
                    ),
                )
                .size(Pixels(11.0))
                .font(tokens.body_font())
                .color(tokens.yellow),
            );
        }

        // TODO: move the offline profile's advanced settings (custom UUID and skin) to the account details page.
        column![
            field,
            action_button(
                tokens,
                crate::i18n::account::account_add_offline::create_offline_profile(),
                Action::Primary,
                Some("user-add"),
                self.can_submit,
                Message::Submit,
            ),
        ]
        .spacing(10)
        .width(Length::Fill)
        .into()
    }
}

/// Minecraft names conventionally use only ASCII letters, digits and `_`;
/// other characters are accepted locally but many servers reject them.
pub(crate) fn username_has_unsupported_characters(username: &str) -> bool {
    username
        .chars()
        .any(|character| !(character.is_ascii_alphanumeric() || character == '_'))
}

impl Default for AccountAddOffline<'_> {
    fn default() -> Self {
        Self::new()
    }
}
