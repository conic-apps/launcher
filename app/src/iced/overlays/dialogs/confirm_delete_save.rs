// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-delete-save.slint`: the confirmation for deleting a save.
//!
//! The Chinese source text is kept inside `@tr`, so an untranslated locale still
//! reads it; the iced frontend has no message catalogue yet, so the source string
//! is also what stands in for the translation.
//!
//! The body is [`ConfirmWarningBody`] on the shared dialog shell; see
//! `super::panel` for the shell's height, which comes from the body there for
//! the reason the `.slint` gives: `Dialog` has no `fit-content`.

use crate::iced_frontend::i18n::tr;

use iced::Element;
use iced::widget::space;

use crate::iced_frontend::graphics::theme::Tokens;

use super::confirm_warning::ConfirmWarningBody;
use super::panel;

/// `@tr("ConfirmDeleteSave" => "存档文件夹将永久删除，这是最后的反悔机会")`.
fn detail() -> &'static str {
    tr(
        "ConfirmDeleteSave",
        tr(
            "ConfirmDeleteSave",
            "存档文件夹将永久删除，这是最后的反悔机会",
        ),
    )
}

/// `@tr("ConfirmDeleteSave" => "稍等一下...")`.
const CANCEL: &str = "稍等一下...";

/// `@tr("ConfirmDeleteSave" => "确认删除")`.
fn confirm() -> &'static str {
    tr("ConfirmDeleteSave", "确认删除")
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
    /// The `.slint` defaults: closed, no name, no folder, and nothing in flight.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.confirm-delete-save-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `DeleteSaveState.level-name`: the name in `level.dat`.
    pub fn level_name(mut self, level_name: &'a str) -> Self {
        self.level_name = level_name;
        self
    }

    /// `DeleteSaveState.folder`: the fallback name, and the folder being deleted.
    pub fn folder(mut self, folder: &'a str) -> Self {
        self.folder = folder;
        self
    }

    /// `DeleteSaveState.deleting`: while the delete runs, the confirm button greys
    /// out and stops reporting.
    pub fn deleting(mut self, deleting: bool) -> Self {
        self.deleting = deleting;
        self
    }

    /// `save-name`: a save with no name in `level.dat` uses its folder.
    fn save_name(&self) -> &'a str {
        if self.level_name.is_empty() {
            self.folder
        } else {
            self.level_name
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        if !self.visible {
            return space().into();
        }

        let body = ConfirmWarningBody::new()
            .title_text(title(self.save_name()))
            .detail_text(detail())
            .cancel_text(CANCEL)
            .confirm_text(confirm())
            .confirm_enabled(!self.deleting)
            .on_cancel(Message::Cancel)
            .on_confirm(Message::Confirm);

        panel(tokens, body.view(tokens))
    }
}

/// `ConfirmDeleteSave`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `DeleteSaveState.cancel()`: the folder is kept.
    Cancel,
    /// `DeleteSaveState.confirm()`: the folder is deleted.
    Confirm,
}

/// `@tr("ConfirmDeleteSave" => "是否确认删除存档「{}」？", root.save-name)`, the
/// `「`/`」` being CJK quotation marks and not braces.
fn title(save_name: &str) -> String {
    tr("ConfirmDeleteSave", "是否确认删除存档「{}」？").replace("{}", &save_name)
}
