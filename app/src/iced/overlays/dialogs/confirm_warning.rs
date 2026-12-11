// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/confirm-warning.slint`: the body every warning dialog mounts — a 50px
//! warning glyph beside a title and a detail line, and a blue/red pair of buttons
//! under them.
//!
//! The four strings are the caller's, so each dialog catalogues its own, exactly
//! as the `.slint` component takes them. One that interpolates a value arrives
//! already formatted: Slint interpolates inside `@tr`, and the iced frontend has no
//! catalogue to interpolate into.
//!
//! What a `view` cannot express:
//!
//! * `content-width`. The `.slint` property exists because a child written between
//!   `Dialog`'s braces has the whole window as its `parent`, so the body has to be
//!   told the panel's content width. iced lays a container's child out inside the
//!   panel's padding, so the body fills the width it is given and the property is
//!   that padding instead.
//! * The pair's `transform-scale`, which `super::dialog_button` explains.
//! * `FocusManager.clear()` on a click, since iced has no window-wide focus to
//!   clear.

use std::borrow::Cow;

use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, text};
use iced::{Alignment, Element, Length, Pixels, alignment};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

use super::{BUTTON_GAP, dialog_button, with_alpha};

/// `AppIcon { name: "warning"; size: 50px }`, and the height of the row it sets.
const WARNING_ICON: &str = "warning";
const ICON_SIZE: f32 = 50.0;

/// The icon row's `spacing`.
const ICON_SPACING: f32 = 16.0;

/// The message column's `spacing`.
const MESSAGE_SPACING: f32 = 8.0;

const TITLE_SIZE: f32 = 17.0;
const DETAIL_SIZE: f32 = 12.0;

/// `Theme.default-text-color.transparentize(0.1)`, the colour of both lines.
const LABEL: f32 = 0.9;

/// The body's `spacing` and `padding`.
const SPACING: f32 = 16.0;
const PADDING: f32 = 8.0;

/// The warning, its two lines, and the cancel/confirm pair under them.
pub struct ConfirmWarningBody<'a, Message> {
    title_text: Cow<'a, str>,
    detail_text: Cow<'a, str>,
    cancel_text: Cow<'a, str>,
    confirm_text: Cow<'a, str>,
    confirm_enabled: bool,
    on_cancel: Option<Message>,
    on_confirm: Option<Message>,
}

impl<'a, Message> ConfirmWarningBody<'a, Message> {
    /// The `.slint` component's defaults: four empty strings and an enabled
    /// confirm button.
    pub fn new() -> Self {
        Self {
            title_text: Cow::Borrowed(""),
            detail_text: Cow::Borrowed(""),
            cancel_text: Cow::Borrowed(""),
            confirm_text: Cow::Borrowed(""),
            confirm_enabled: true,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// `title-text`.
    pub fn title_text(mut self, title_text: impl Into<Cow<'a, str>>) -> Self {
        self.title_text = title_text.into();
        self
    }

    /// `detail-text`.
    pub fn detail_text(mut self, detail_text: impl Into<Cow<'a, str>>) -> Self {
        self.detail_text = detail_text.into();
        self
    }

    /// `cancel-text`.
    pub fn cancel_text(mut self, cancel_text: impl Into<Cow<'a, str>>) -> Self {
        self.cancel_text = cancel_text.into();
        self
    }

    /// `confirm-text`.
    pub fn confirm_text(mut self, confirm_text: impl Into<Cow<'a, str>>) -> Self {
        self.confirm_text = confirm_text.into();
        self
    }

    /// `confirm-enabled`: cleared while a delete runs, which greys the confirm
    /// button and stops it reporting.
    pub fn confirm_enabled(mut self, confirm_enabled: bool) -> Self {
        self.confirm_enabled = confirm_enabled;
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
        let message = Column::new()
            .width(Length::Fill)
            .spacing(MESSAGE_SPACING)
            .align_x(alignment::Horizontal::Left)
            .push(line::<Message>(tokens, self.title_text.clone(), TITLE_SIZE))
            .push(line::<Message>(
                tokens,
                self.detail_text.clone(),
                DETAIL_SIZE,
            ));

        // The 50px icon sets the row's height and the message centres in it.
        let icon_row = Row::new()
            .width(Length::Fill)
            .height(Length::Fixed(ICON_SIZE))
            .spacing(ICON_SPACING)
            .align_y(Alignment::Center)
            .push(AppIcon::new(tokens, WARNING_ICON).size(ICON_SIZE).view())
            .push(message);

        let confirm = self.on_confirm.clone().filter(|_| self.confirm_enabled);

        let buttons = Row::new()
            .width(Length::Fill)
            .spacing(BUTTON_GAP)
            .push(dialog_button::<Message>(
                tokens,
                self.cancel_text.clone(),
                tokens.blue,
                true,
                self.on_cancel.clone(),
            ))
            .push(dialog_button(
                tokens,
                self.confirm_text.clone(),
                tokens.red,
                self.confirm_enabled,
                confirm,
            ));

        Column::new()
            .width(Length::Fill)
            .spacing(SPACING)
            .padding(PADDING)
            .push(icon_row)
            .push(buttons)
            .into()
    }
}

impl<Message> Default for ConfirmWarningBody<'_, Message> {
    fn default() -> Self {
        Self::new()
    }
}

/// One line of the message: `font-size`, the default label colour, and
/// `wrap: word-wrap`.
fn line<'a, Message: 'a>(tokens: Tokens, content: Cow<'a, str>, size: f32) -> Element<'a, Message> {
    text(content)
        .size(Pixels(size))
        .font(tokens.body_font())
        .color(with_alpha(tokens.default_text_color, LABEL))
        .wrapping(Wrapping::Word)
        .into()
}
