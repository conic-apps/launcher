// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The warning before the launch button's Stop kills a live game. The launch
//! screen's own cancel does not ask: there the player is taking back a launch
//! they just started, not stopping a game they have been playing.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;
use crate::localization::dialogs::confirm_stop_game;

/// A "stop the game?" confirmation.
#[derive(Default)]
pub struct ConfirmStopGame {
    visible: bool,
}

impl ConfirmStopGame {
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
            .header(confirm_stop_game::stop_the_running_game())
            .body(confirm_stop_game::this_may_corrupt_your_game_data_only_use_it_when_minecraft_is_stuck())
            .cancel_text(confirm_stop_game::keep_playing())
            .confirm_text(confirm_stop_game::stop_game())
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm)
            .view(tokens)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The game keeps running.
    Cancel,
    /// The caller closes the dialog after reading the id it acts on, so closing
    /// it here too would be a second owner of the flag.
    Confirm,
}
