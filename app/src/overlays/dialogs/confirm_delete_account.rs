// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-delete-account.slint`: the confirmation for dropping the
//! locally stored credentials. The account itself is untouched.
//!
//! The body is [`ConfirmWarningBody`] on the shared dialog shell; see
//! `super::panel` for what the shell's enter and leave cost the port.

use iced::Element;
use iced::widget::space;

use crate::graphics::theme::Tokens;

use super::confirm_warning::ConfirmWarningBody;
use super::panel;

/// `@tr("ConfirmDeleteAccount" => "The locally stored credentials will be
/// removed. The account itself is not affected")`. The iced frontend has no
/// message catalogue yet, so the source string stands in for the translation.
fn detail() -> &'static str {
    crate::i18n::dialogs::confirm_delete_account::the_locally_stored_credentials_will_be_removed_the_account_itself_is_not_affected()
}

/// `@tr("ConfirmDeleteAccount" => "Wait a moment…")`.
fn cancel() -> &'static str {
    crate::i18n::dialogs::confirm_delete_account::wait_a_moment()
}

/// `@tr("ConfirmDeleteAccount" => "Confirm delete")`.
fn confirm() -> &'static str {
    crate::i18n::dialogs::confirm_delete_account::confirm_delete()
}

/// A "delete the account?" confirmation.
#[derive(Default)]
pub struct ConfirmDeleteAccount<'a> {
    visible: bool,
    name: &'a str,
    deleting: bool,
}

impl<'a> ConfirmDeleteAccount<'a> {
    /// The `.slint` defaults: closed, no name, and nothing in flight.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.confirm-delete-account-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `DeleteAccountState.name`: the account being dropped, interpolated into
    /// the title as Slint interpolates it.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// `DeleteAccountState.deleting`: while the delete runs, the confirm button
    /// greys out and stops reporting.
    pub fn deleting(mut self, deleting: bool) -> Self {
        self.deleting = deleting;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        if !self.visible {
            return space().into();
        }

        let body = ConfirmWarningBody::new()
            .title_text(title(self.name))
            .detail_text(detail())
            .cancel_text(cancel())
            .confirm_text(confirm())
            .confirm_enabled(!self.deleting)
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm);

        panel(tokens, body.view(tokens))
    }
}

/// `ConfirmDeleteAccount`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `DeleteAccountState.cancel()`: the credentials are kept.
    Cancel,
    /// `DeleteAccountState.confirm()`: the credentials are removed.
    Confirm,
}

/// `@tr("ConfirmDeleteAccount" => "Delete the account「{}」?", …)`, the `「`/`」`
/// being CJK quotation marks, with the name interpolated into the source string
/// for the reason [`detail()`] gives.
fn title(name: &str) -> String {
    crate::i18n::dialogs::confirm_delete_account::delete_the_account().replace("{}", name)
}
