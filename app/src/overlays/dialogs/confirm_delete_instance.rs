// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-delete-instance.slint`: the instance settings' "delete
//! instance" confirmation. The body is the warning, the instance's name, and the
//! hold-to-confirm deletion pair.

use iced::advanced::text::Wrapping;
use iced::widget::text;
use iced::{Element, Length, Pixels, alignment};

use crate::graphics::theme::Tokens;

use super::confirm_dialog::ConfirmDialog;

const NAME_SIZE: f32 = 13.0;

/// `@tr("ConfirmDeleteInstance" => "取消")`.
fn cancel() -> &'static str {
    crate::i18n::dialogs::confirm_delete_instance::cancel()
}

/// `@tr("ConfirmDeleteInstance" => "确认删除")`.
fn confirm() -> &'static str {
    crate::i18n::dialogs::confirm_delete_instance::confirm_delete()
}

/// The warning, the instance's name and the pair that answers.
pub struct ConfirmDeleteBody<'a, Message> {
    warning: &'a str,
    name: &'a str,
    deleting: bool,
    on_cancel: Option<Message>,
    on_confirm: Option<Message>,
}

impl<'a, Message> ConfirmDeleteBody<'a, Message> {
    /// The `.slint` defaults: nothing named and nothing in flight.
    pub fn new() -> Self {
        Self {
            warning: "",
            name: "",
            deleting: false,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// `DeleteInstanceState.warning`: the paragraph above the name.
    pub fn warning(mut self, warning: &'a str) -> Self {
        self.warning = warning;
        self
    }

    /// `DeleteInstanceState.name`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// `DeleteInstanceState.deleting`: while the delete runs, the confirm button
    /// greys out and stops reporting.
    pub fn deleting(mut self, deleting: bool) -> Self {
        self.deleting = deleting;
        self
    }

    /// `cancel`.
    pub fn on_cancel(mut self, message: Message) -> Self {
        self.on_cancel = Some(message);
        self
    }

    /// `confirm`.
    pub fn on_confirm(mut self, message: Message) -> Self {
        self.on_confirm = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> ConfirmDeleteBody<'a, Message> {
    fn content(&self, tokens: Tokens) -> Element<'a, Message> {
        text(self.name)
            .size(Pixels(NAME_SIZE))
            .font(tokens.body_font())
            .color(tokens.default_text_color)
            .align_x(alignment::Horizontal::Center)
            .wrapping(Wrapping::Word)
            .width(Length::Fill)
            .into()
    }
}

impl<Message> Default for ConfirmDeleteBody<'_, Message> {
    fn default() -> Self {
        Self::new()
    }
}

/// The deletion dialog around a [`ConfirmDeleteBody`].
pub struct ConfirmDeleteInstance<'a, Message> {
    visible: bool,
    body: ConfirmDeleteBody<'a, Message>,
}

impl<'a, Message: Clone + 'a> ConfirmDeleteInstance<'a, Message> {
    /// The `.slint` defaults: closed, and an empty body.
    pub fn new() -> Self {
        Self {
            visible: false,
            body: ConfirmDeleteBody::new(),
        }
    }

    /// `dialog-visible: Dialogs.confirm-delete-instance-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The body the shell wraps.
    pub fn body(mut self, body: ConfirmDeleteBody<'a, Message>) -> Self {
        self.body = body;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let body = &self.body;

        ConfirmDialog::deletion()
            .visible(self.visible)
            .header(body.warning)
            .content(body.content(tokens))
            .cancel_text(cancel())
            .confirm_text(confirm())
            .confirm_enabled(!body.deleting)
            .on_cancel_maybe(body.on_cancel.clone())
            .on_confirm_maybe(body.on_confirm.clone())
            .view(tokens)
    }
}

impl<'a, Message: Clone + 'a> Default for ConfirmDeleteInstance<'a, Message> {
    fn default() -> Self {
        Self::new()
    }
}

/// `ConfirmDeleteInstance`'s two callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `DeleteInstanceState.cancel()`: the instance stays.
    Cancel,
    /// `DeleteInstanceState.confirm()`: the instance is deleted.
    Confirm,
}
