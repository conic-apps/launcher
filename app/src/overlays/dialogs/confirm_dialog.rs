// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The three confirmation presets, after osu's `ConfirmDialog`,
//! `DangerousActionDialog` and `DeletionDialog`.
//!
//! * [`ConfirmDialog::confirm`] is the ordinary question: a warning badge, the
//!   affirmative button and the cancel button.
//! * [`ConfirmDialog::dangerous`] is for actions with a permanent consequence:
//!   the affirmative button must be held until its sweep fills.
//! * [`ConfirmDialog::deletion`] is [`ConfirmDialog::dangerous`] wearing the
//!   trash badge.
//!
//! All three mount the same [`PopupDialog`], so the layout, entrance and leave
//! stay in one place while a confirmation only chooses its wording.

use std::borrow::Cow;

use iced::Element;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{DialogButton, DialogButtonKind};
use crate::overlays::dialogs::popup_dialog::PopupDialog;

/// Which confirmation preset a [`ConfirmDialog`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmDialogKind {
    /// A clickable affirmative action.
    Confirm,
    /// A dangerous action whose affirmative button is hold-to-confirm.
    Dangerous,
    /// A deletion, with the trash badge and a hold-to-confirm button.
    Deletion,
}

/// A confirmation dialog built on the shared [`PopupDialog`] shell.
pub struct ConfirmDialog<'a, Message> {
    kind: ConfirmDialogKind,
    visible: bool,
    header: Cow<'a, str>,
    body: Cow<'a, str>,
    content: Option<Element<'a, Message>>,
    cancel_text: Cow<'a, str>,
    confirm_text: Cow<'a, str>,
    confirm_enabled: bool,
    on_cancel: Option<Message>,
    on_confirm: Option<Message>,
}

impl<'a, Message> ConfirmDialog<'a, Message> {
    fn new(kind: ConfirmDialogKind) -> Self {
        Self {
            kind,
            visible: false,
            header: Cow::Borrowed(""),
            body: Cow::Borrowed(""),
            content: None,
            cancel_text: Cow::Borrowed(""),
            confirm_text: Cow::Borrowed(""),
            confirm_enabled: true,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// An ordinary confirmation: click once to confirm.
    pub fn confirm() -> Self {
        Self::new(ConfirmDialogKind::Confirm)
    }

    /// A dangerous action: hold the confirm button to act.
    pub fn dangerous() -> Self {
        Self::new(ConfirmDialogKind::Dangerous)
    }

    /// A deletion: the trash badge and a hold-to-confirm button.
    pub fn deletion() -> Self {
        Self::new(ConfirmDialogKind::Deletion)
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn header(mut self, header: impl Into<Cow<'a, str>>) -> Self {
        self.header = header.into();
        self
    }

    pub fn body(mut self, body: impl Into<Cow<'a, str>>) -> Self {
        self.body = body.into();
        self
    }

    pub fn content(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn cancel_text(mut self, cancel_text: impl Into<Cow<'a, str>>) -> Self {
        self.cancel_text = cancel_text.into();
        self
    }

    pub fn confirm_text(mut self, confirm_text: impl Into<Cow<'a, str>>) -> Self {
        self.confirm_text = confirm_text.into();
        self
    }

    pub fn confirm_enabled(mut self, confirm_enabled: bool) -> Self {
        self.confirm_enabled = confirm_enabled;
        self
    }

    pub fn on_cancel(mut self, message: Message) -> Self {
        self.on_cancel = Some(message);
        self
    }

    pub fn on_cancel_maybe(mut self, message: Option<Message>) -> Self {
        self.on_cancel = message;
        self
    }

    pub fn on_confirm(mut self, message: Message) -> Self {
        self.on_confirm = Some(message);
        self
    }

    pub fn on_confirm_maybe(mut self, message: Option<Message>) -> Self {
        self.on_confirm = message;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let (icon, kind) = match self.kind {
            ConfirmDialogKind::Confirm => ("warning", DialogButtonKind::Ok),
            ConfirmDialogKind::Dangerous => ("warning", DialogButtonKind::Dangerous),
            ConfirmDialogKind::Deletion => ("trash", DialogButtonKind::Dangerous),
        };

        let mut confirm = DialogButton::new(tokens, self.confirm_text)
            .kind(kind)
            .enabled(self.confirm_enabled);
        if let Some(message) = self.on_confirm {
            confirm = confirm.on_press(message);
        }

        let mut cancel = DialogButton::new(tokens, self.cancel_text).kind(DialogButtonKind::Cancel);
        if let Some(message) = self.on_cancel {
            cancel = cancel.on_press(message);
        }

        let mut dialog = PopupDialog::new(tokens)
            .visible(self.visible)
            .icon(icon)
            .header(self.header)
            .body(self.body)
            .button(confirm)
            .button(cancel);

        if let Some(content) = self.content {
            dialog = dialog.content(content);
        }

        dialog.view()
    }
}
