// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-cancel-task.slint`: the prompt raised before a task that has
//! run for more than ten seconds is stopped. Shorter tasks are stopped at once by
//! the task service, which is where that threshold lives.
//!
//! The body is [`ConfirmWarningBody`] on the shared dialog shell; see
//! `super::panel` for what the shell's enter and leave cost the port.

use crate::iced_frontend::i18n::tr;

use iced::Element;
use iced::widget::space;

use crate::iced_frontend::graphics::theme::Tokens;

use super::confirm_warning::ConfirmWarningBody;
use super::panel;

/// `@tr("ConfirmCancelTask" => "It has been running for a while. Stopping it may
/// leave unfinished files or a half-created instance.")`. The iced frontend has no
/// message catalogue yet, so the source string stands in for the translation.
fn detail() -> &'static str {
    tr(
        "ConfirmCancelTask",
        tr(
            "ConfirmCancelTask",
            "It has been running for a while. Stopping it may leave unfinished files or a half-created instance.",
        ),
    )
}

/// `@tr("ConfirmCancelTask" => "Keep waiting")`.
fn cancel() -> &'static str {
    tr("ConfirmCancelTask", tr("ConfirmCancelTask", "Keep waiting"))
}

/// `@tr("ConfirmCancelTask" => "Stop task")`.
fn confirm() -> &'static str {
    tr("ConfirmCancelTask", tr("ConfirmCancelTask", "Stop task"))
}

/// A "stop the task?" confirmation.
#[derive(Default)]
pub struct ConfirmCancelTask<'a> {
    visible: bool,
    subject: &'a str,
}

impl<'a> ConfirmCancelTask<'a> {
    /// The `.slint` defaults: closed, and no subject to name.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.confirm-cancel-task-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `TaskState.pending-cancel-subject`: the task being stopped, interpolated
    /// into the title as Slint interpolates it.
    pub fn subject(mut self, subject: &'a str) -> Self {
        self.subject = subject;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        if !self.visible {
            return space().into();
        }

        let body = ConfirmWarningBody::new()
            .title_text(title(self.subject))
            .detail_text(detail())
            .cancel_text(cancel())
            .confirm_text(confirm())
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm);

        panel(tokens, body.view(tokens))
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

/// `@tr("ConfirmCancelTask" => "Stop the task「{}」?", …)`, with the subject
/// interpolated into the source string for the reason [`detail()`] gives.
fn title(subject: &str) -> String {
    tr("ConfirmCancelTask", "Stop the task「{}」?").replace("{}", &subject)
}
