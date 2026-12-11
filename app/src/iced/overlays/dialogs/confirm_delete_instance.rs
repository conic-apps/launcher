// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-delete-instance.slint`: the instance settings' "delete
//! instance" confirmation. The body is a paragraph, the instance's own card, and
//! the blue/red pair; the card is [`InstanceCard`], so this dialog and the instance
//! list cannot drift apart.
//!
//! The Chinese source text is kept inside `@tr`, so an untranslated locale still
//! reads it; the iced frontend has no message catalogue yet, so the source string
//! is also what stands in for the translation.
//!
//! What a `view` cannot express:
//!
//! * `content-width`, for the reason
//!   [`ConfirmWarningBody`](super::confirm_warning::ConfirmWarningBody) gives: iced
//!   lays the body out inside the panel's padding, so it fills the width it is
//!   given.
//! * `playtime: GameTime.play-time(DeleteInstanceState.playtime-kind,
//!   DeleteInstanceState.playtime-value)`. `GameTime` has no port yet — its home is
//!   the game screen — so the body takes the formatted line, which is also what
//!   [`InstanceCard`] asks for.
//! * The card's picture is an [`image::Handle`] here where the `.slint` property is
//!   an `image`, so a caller without a decoded picture leaves `background` off and
//!   clears `has_background` with it.

use crate::iced_frontend::i18n::tr;

use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, image, space, text};
use iced::{Element, Length, Pixels, alignment};

use crate::iced_frontend::graphics::components::InstanceCard;
use crate::iced_frontend::graphics::theme::Tokens;

use super::{BUTTON_GAP, dialog_button, panel, with_alpha};

/// The paragraph's `font-size`.
const WARNING_SIZE: f32 = 16.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const LABEL: f32 = 0.9;

/// The body's `spacing` and `padding`.
const SPACING: f32 = 16.0;
const PADDING: f32 = 12.0;

/// `@tr("ConfirmDeleteInstance" => "取消")`.
fn cancel() -> &'static str {
    tr("ConfirmDeleteInstance", "取消")
}

/// `@tr("ConfirmDeleteInstance" => "确认删除")`.
fn confirm() -> &'static str {
    tr("ConfirmDeleteInstance", "确认删除")
}

/// The paragraph, the instance's card and the pair that answers.
pub struct ConfirmDeleteBody<'a, Message> {
    warning: &'a str,
    name: &'a str,
    loader: &'a str,
    minecraft_version: &'a str,
    has_background: bool,
    background: Option<image::Handle>,
    playtime: &'a str,
    playtime_label: &'a str,
    deleting: bool,
    on_cancel: Option<Message>,
    on_confirm: Option<Message>,
}

impl<'a, Message> ConfirmDeleteBody<'a, Message> {
    /// The `.slint` defaults: nothing named, no picture, nothing in flight.
    pub fn new() -> Self {
        Self {
            warning: "",
            name: "",
            loader: "",
            minecraft_version: "",
            has_background: false,
            background: None,
            playtime: "",
            playtime_label: "",
            deleting: false,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// `DeleteInstanceState.warning`: the paragraph above the card.
    pub fn warning(mut self, warning: &'a str) -> Self {
        self.warning = warning;
        self
    }

    /// `DeleteInstanceState.name`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// `DeleteInstanceState.loader`.
    pub fn loader(mut self, loader: &'a str) -> Self {
        self.loader = loader;
        self
    }

    /// `DeleteInstanceState.minecraft-version`.
    pub fn minecraft_version(mut self, minecraft_version: &'a str) -> Self {
        self.minecraft_version = minecraft_version;
        self
    }

    /// `DeleteInstanceState.has-background`.
    pub fn has_background(mut self, has_background: bool) -> Self {
        self.has_background = has_background;
        self
    }

    /// `DeleteInstanceState.background`: the decoded picture on the card.
    pub fn background(mut self, background: image::Handle) -> Self {
        self.background = Some(background);
        self
    }

    /// `GameTime.play-time(…)`: the line the card prints as `playtime`.
    pub fn playtime(mut self, playtime: &'a str) -> Self {
        self.playtime = playtime;
        self
    }

    /// `DeleteInstanceState.playtime-label`.
    pub fn playtime_label(mut self, playtime_label: &'a str) -> Self {
        self.playtime_label = playtime_label;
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

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let warning = text(self.warning)
            .size(Pixels(WARNING_SIZE))
            .font(tokens.body_font())
            .color(with_alpha(tokens.default_text_color, LABEL))
            .wrapping(Wrapping::Word);

        // The delete dialog's copy of the card always shows the version.
        let mut card = InstanceCard::new(tokens)
            .name(self.name)
            .loader(self.loader)
            .minecraft_version(self.minecraft_version)
            .version_always(true)
            .has_background(self.has_background)
            .playtime(self.playtime)
            .playtime_label(self.playtime_label);

        if let Some(background) = self.background.clone() {
            card = card.card_background(background);
        }

        let on_confirm = self.on_confirm.clone().filter(|_| !self.deleting);

        let buttons = Row::new()
            .width(Length::Fill)
            .spacing(BUTTON_GAP)
            .push(dialog_button::<Message>(
                tokens,
                cancel(),
                tokens.blue,
                true,
                self.on_cancel.clone(),
            ))
            .push(dialog_button(
                tokens,
                confirm(),
                tokens.red,
                !self.deleting,
                self.on_confirm.clone(),
            ));

        Column::new()
            .width(Length::Fill)
            .spacing(SPACING)
            .padding(PADDING)
            .align_x(alignment::Horizontal::Left)
            .push(warning)
            .push(card.view())
            .push(buttons)
            .into()
    }
}

impl<Message> Default for ConfirmDeleteBody<'_, Message> {
    fn default() -> Self {
        Self::new()
    }
}

/// The dialog: the shared shell around a [`ConfirmDeleteBody`].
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
        if !self.visible {
            return space().into();
        }

        panel(tokens, self.body.view(tokens))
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
