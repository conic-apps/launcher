// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The confirmation for dropping the locally stored credentials. The account
//! itself is untouched.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;
use crate::localization::dialogs::confirm_delete_account;

/// A "delete the account?" confirmation.
#[derive(Default)]
pub struct ConfirmDeleteAccount<'a> {
    visible: bool,
    name: &'a str,
    deleting: bool,
}

impl<'a> ConfirmDeleteAccount<'a> {
    /// Closed, no name, and nothing in flight.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The account being dropped, interpolated into the title.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// While the delete runs, the confirm button greys out and stops reporting.
    pub fn deleting(mut self, deleting: bool) -> Self {
        self.deleting = deleting;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        ConfirmDialog::confirm()
            .visible(self.visible)
            .header(title(self.name))
            .body(confirm_delete_account::the_locally_stored_credentials_will_be_removed_the_account_itself_is_not_affected())
            .cancel_text(confirm_delete_account::wait_a_moment())
            .confirm_text(confirm_delete_account::confirm_delete())
            .confirm_enabled(!self.deleting)
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm)
            .view(tokens)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The credentials are kept.
    Cancel,
    /// The credentials are removed.
    Confirm,
}

fn title(name: &str) -> String {
    crate::localization::dialogs::confirm_delete_account::delete_the_account().replace("{}", name)
}
