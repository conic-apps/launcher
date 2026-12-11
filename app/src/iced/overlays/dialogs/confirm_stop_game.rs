// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-stop-game.slint`: the warning before the launch button's Stop
//! kills a live game. The launch screen's own cancel does not ask — there the
//! player is taking back a launch they just started, not stopping a game they have
//! been playing.
//!
//! The body is [`ConfirmWarningBody`] on the shared dialog shell; see
//! `super::panel` for what the shell's enter and leave cost the port.

use crate::iced_frontend::i18n::tr;

use iced::Element;
use iced::widget::space;

use crate::iced_frontend::graphics::theme::Tokens;

use super::confirm_warning::ConfirmWarningBody;
use super::panel;

/// `@tr("ConfirmStopGame" => "This may corrupt your game data. Only use it when
/// Minecraft is stuck.")`. The iced frontend has no message catalogue yet, so the
/// source string stands in for the translation.
fn detail() -> &'static str {
    tr(
        "ConfirmStopGame",
        "This may corrupt your game data. Only use it when Minecraft is stuck.",
    )
}

/// `@tr("ConfirmStopGame" => "Keep playing")`.
fn cancel() -> &'static str {
    tr("ConfirmStopGame", "Keep playing")
}

/// `@tr("ConfirmStopGame" => "Stop game")`.
fn confirm() -> &'static str {
    tr("ConfirmStopGame", "Stop game")
}

/// `@tr("ConfirmStopGame" => "Stop the running game?")`.
fn title() -> &'static str {
    tr("ConfirmStopGame", "Stop the running game?")
}

/// A "stop the game?" confirmation.
#[derive(Default)]
pub struct ConfirmStopGame {
    visible: bool,
}

impl ConfirmStopGame {
    /// The `.slint` default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.confirm-stop-game-visible`.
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

/// `ConfirmStopGame`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The flag only goes down; the game keeps running.
    Cancel,
    /// `GameState.stop-game(Dialogs.stop-game-id)`: it closes the dialog itself,
    /// after reading the id it acts on, so closing it here too would be a second
    /// owner of the flag.
    Confirm,
}
