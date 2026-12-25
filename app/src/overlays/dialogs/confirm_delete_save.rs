// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The confirmation for deleting a save.

use iced::Element;

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;

fn detail() -> &'static str {
    crate::i18n::dialogs::confirm_delete_save::delete_save_warning()
}

fn cancel() -> &'static str {
    crate::i18n::dialogs::confirm_delete_save::wait_a_moment()
}

fn confirm() -> &'static str {
    crate::i18n::dialogs::confirm_delete_save::confirm_delete()
}

/// A "delete the save?" confirmation.
#[derive(Default)]
pub struct ConfirmDeleteSave<'a> {
    visible: bool,
    level_name: &'a str,
    folder: &'a str,
    deleting: bool,
}

impl<'a> ConfirmDeleteSave<'a> {
    /// Closed, no name, no folder, and nothing in flight.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The name in `level.dat`.
    pub fn level_name(mut self, level_name: &'a str) -> Self {
        self.level_name = level_name;
        self
    }

    /// The fallback name, and the folder being deleted.
    pub fn folder(mut self, folder: &'a str) -> Self {
        self.folder = folder;
        self
    }

    /// While the delete runs, the confirm button greys out and stops reporting.
    pub fn deleting(mut self, deleting: bool) -> Self {
        self.deleting = deleting;
        self
    }

    /// A save with no name in `level.dat` uses its folder.
    fn save_name(&self) -> &'a str {
        if self.level_name.is_empty() {
            self.folder
        } else {
            self.level_name
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        ConfirmDialog::deletion()
            .visible(self.visible)
            .header(title(self.save_name()))
            .body(detail())
            .cancel_text(cancel())
            .confirm_text(confirm())
            .confirm_enabled(!self.deleting)
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm)
            .view(tokens)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The folder is kept.
    Cancel,
    /// The folder is deleted.
    Confirm,
}

fn title(save_name: &str) -> String {
    crate::i18n::dialogs::confirm_delete_save::confirm_delete_save().replace("{}", save_name)
}
