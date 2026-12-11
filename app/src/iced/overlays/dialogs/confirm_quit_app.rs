// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-quit-app.slint`: the close-button prompt raised while on the
//! launch screen, where closing would abandon an install, launch or download.
//!
//! The Chinese source text is kept inside `@tr`, so an untranslated locale still
//! reads it; the iced frontend has no message catalogue yet, so the source string
//! is also what stands in for the translation.
//!
//! The body is [`ConfirmWarningBody`] on the shared dialog shell; see
//! `super::panel` for what the shell's enter and leave cost the port.

use crate::iced_frontend::i18n::tr;

use iced::Element;
use iced::widget::space;

use crate::iced_frontend::graphics::theme::Tokens;

use super::confirm_warning::ConfirmWarningBody;
use super::panel;

/// `@tr("ConfirmQuitApp" => "正在进行的任务将被中止，你确定要退出吗？")`.
fn title() -> &'static str {
    tr("ConfirmQuitApp", "正在进行的任务将被中止，你确定要退出吗？")
}

/// `@tr("ConfirmQuitApp" => "最后的反悔机会")`.
fn detail() -> &'static str {
    tr("ConfirmQuitApp", "最后的反悔机会")
}

/// `@tr("ConfirmQuitApp" => "稍等一下...")`.
fn cancel() -> &'static str {
    tr("ConfirmQuitApp", "稍等一下...")
}

/// `@tr("ConfirmQuitApp" => "让我出去！")`.
fn confirm() -> &'static str {
    tr("ConfirmQuitApp", "让我出去！")
}

/// A "quit the app?" confirmation.
#[derive(Default)]
pub struct ConfirmQuitApp {
    visible: bool,
}

impl ConfirmQuitApp {
    /// The `.slint` default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `dialog-visible: Dialogs.confirm-quit-app-visible`.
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

/// `ConfirmQuitApp`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The flag only goes down; the launch keeps running.
    Cancel,
    /// `confirm`, the app root's: it owns the exit animation and the window close.
    Confirm,
}
