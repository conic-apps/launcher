// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-cancel-task.slint`: the prompt raised before a task that has
//! run for more than ten seconds is stopped. Shorter tasks are stopped at once by
//! the task service, which is where that threshold lives.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;

/// `@tr("ConfirmCancelTask" => "Keep waiting")`.
fn cancel() -> &'static str {
    crate::i18n::dialogs::confirm_cancel_task::keep_waiting()
}

/// `@tr("ConfirmCancelTask" => "Stop task")`.
fn confirm() -> &'static str {
    crate::i18n::dialogs::confirm_cancel_task::stop_task()
}

/// A "stop the task?" confirmation.
#[derive(Default)]
pub struct ConfirmCancelTask {
    visible: bool,
}

impl ConfirmCancelTask {
    /// The `.slint` defaults: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.confirm-cancel-task-visible`.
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

/// `ConfirmCancelTask`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `TaskState.dismiss-cancel()`: the task keeps running.
    Cancel,
    /// `TaskState.confirm-cancel()`: the task is stopped and the prompt closes.
    Confirm,
}

/// `@tr("ConfirmCancelTask" => "Stop the task?")`.
fn title() -> &'static str {
    crate::i18n::dialogs::confirm_cancel_task::stop_the_task()
}
