// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The prompt raised before a task that has run for more than ten seconds is
//! stopped. Shorter tasks are stopped at once by the task service, which owns
//! that threshold.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;

fn cancel() -> &'static str {
    crate::i18n::dialogs::confirm_cancel_task::keep_waiting()
}

fn confirm() -> &'static str {
    crate::i18n::dialogs::confirm_cancel_task::stop_task()
}

/// A "stop the task?" confirmation.
#[derive(Default)]
pub struct ConfirmCancelTask {
    visible: bool,
}

impl ConfirmCancelTask {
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
            .cancel_text(cancel())
            .confirm_text(confirm())
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm)
            .view(tokens)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The task keeps running.
    Cancel,
    /// The task is stopped and the prompt closes.
    Confirm,
}

fn title() -> &'static str {
    crate::i18n::dialogs::confirm_cancel_task::stop_the_task()
}
