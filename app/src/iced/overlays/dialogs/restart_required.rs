// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/restart-required.slint`: the prompt raised after a storage location
//! change, since the roots resolve only at startup.
//!
//! Confirm spawns the next run and quits this one — the app root's work, not this
//! widget's — and closes the prompt on the way out, so both of its callbacks report
//! the close as well as what the root does next.
//!
//! The body is [`ConfirmWarningBody`] on the shared dialog shell; see
//! `super::panel` for what the shell's enter and leave cost the port.

use crate::iced_frontend::i18n::tr;

use iced::Element;
use iced::widget::space;

use crate::iced_frontend::graphics::theme::Tokens;

use super::confirm_warning::ConfirmWarningBody;
use super::panel;

/// `@tr("Restart required")`. The iced frontend has no message catalogue yet, so
/// the source string stands in for the translation.
fn title() -> &'static str {
    tr("RestartRequired", "Restart required")
}

/// `@tr("The launcher must restart before the new storage location is used.")`.
fn detail() -> &'static str {
    tr(
        "RestartRequired",
        "The launcher must restart before the new storage location is used.",
    )
}

/// `@tr("Later")`.
fn cancel() -> &'static str {
    tr("RestartRequired", "Later")
}

/// `@tr("Restart now")`.
fn confirm() -> &'static str {
    tr("RestartRequired", "Restart now")
}

/// A "restart the launcher?" prompt.
#[derive(Default)]
pub struct RestartRequired {
    visible: bool,
}

impl RestartRequired {
    /// The `.slint` default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.restart-required-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        if !self.visible {
            return space().into();
        }

        let body = ConfirmWarningBody::new()
            .title_text(title())
            .detail_text(detail())
            .cancel_text(cancel())
            .confirm_text(confirm())
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm);

        panel(tokens, body.view(tokens))
    }
}

/// `RestartRequired`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The flag only goes down; the launcher stays on the old location.
    Cancel,
    /// The flag goes down and the app root re-execs the binary.
    Confirm,
}
