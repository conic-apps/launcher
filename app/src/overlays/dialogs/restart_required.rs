// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The prompt raised after a storage location change, since the roots resolve
//! only at startup. Confirming spawns the next run and quits this one, which is
//! the app root's work, not this widget's.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;

fn title() -> &'static str {
    crate::i18n::dialogs::restart_required::restart_required()
}

fn detail() -> &'static str {
    crate::i18n::dialogs::restart_required::the_launcher_must_restart_before_the_new_storage_location_is_used()
}

fn cancel() -> &'static str {
    crate::i18n::dialogs::restart_required::later()
}

fn confirm() -> &'static str {
    crate::i18n::dialogs::restart_required::restart_now()
}

/// A "restart the launcher?" prompt.
#[derive(Default)]
pub struct RestartRequired {
    visible: bool,
}

impl RestartRequired {
    /// Closed.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        ConfirmDialog::confirm()
            .visible(self.visible)
            .header(title())
            .body(detail())
            .cancel_text(cancel())
            .confirm_text(confirm())
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm)
            .view(tokens)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The launcher stays on the old location.
    Cancel,
    /// The app root re-execs the binary.
    Confirm,
}
