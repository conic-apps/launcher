// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The close-button prompt raised while on the launch screen, where closing
//! would abandon an install, launch or download.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;

fn title() -> &'static str {
    crate::i18n::dialogs::confirm_quit_app::confirm_quit()
}

fn detail() -> &'static str {
    crate::i18n::dialogs::confirm_quit_app::last_chance()
}

fn cancel() -> &'static str {
    crate::i18n::dialogs::confirm_quit_app::wait_a_moment()
}

fn confirm() -> &'static str {
    crate::i18n::dialogs::confirm_quit_app::let_me_out()
}

/// A "quit the app?" confirmation.
#[derive(Default)]
pub struct ConfirmQuitApp {
    visible: bool,
}

impl ConfirmQuitApp {
    /// Closed.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        ConfirmDialog::dangerous()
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
    /// The launch keeps running.
    Cancel,
    /// The app root owns the exit animation and the window close.
    Confirm,
}
