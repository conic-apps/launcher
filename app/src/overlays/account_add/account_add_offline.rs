// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/account-add-offline.slint`: "Create an offline
//! profile", the add-account dialog's third screen.
//!
//! The UUID is derived or validated in Rust — Slint has no regular expressions —
//! so the field is an ordinary one here: [`Message::Username`] and
//! [`Message::Uuid`] carry the edits, and recomputing the derived UUID is the
//! caller's reaction to the same message, because a Slint `edited` fires on every
//! change the write-back reports. The `init` block that empties the form when the
//! screen is built has no home in a `view`, so the caller resets the form when it
//! mounts this service.
//!
//! Three parts of the `.slint` do not survive:
//!
//! * The whole UUID row's `opacity: advanced ? 1.0 : 0.4`, and its 200ms fade.
//!   iced has no per-element opacity and [`Input`] fixes its colours when it is
//!   built, so the two labels are dimmed by the factor and the field keeps its
//!   strength; the fade snaps with it.
//! * `Button`'s `horizontal-stretch: 1`, which the `stretched` helper stands in
//!   for.
//! * The wizard's screen is the same component without a Cancel button —
//!   `app/src/screens/setup/setup_account_add_offline.rs` is the other copy,
//!   and the same module minus that row.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, row, text};
use iced::{Color, Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::controls::button::Button;
use crate::graphics::widgets::controls::input::Input;
use crate::graphics::widgets::controls::switch::Switch;

/// The description's `font-size` and `line-height-factor`.
const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_LINE_FACTOR: f32 = 1.3;
/// `default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;
/// The sub-label's `font-size` and its `.transparentize(0.5)`.
const HINT_SIZE: f32 = 12.0;
const HINT_ALPHA: f32 = 0.5;
/// The row labels' `font-size`.
const ROW_LABEL_SIZE: f32 = 13.0;
/// The fields' `input-width`.
const INPUT_WIDTH: f32 = 260.0;
/// The description's 8px bottom margin, and the form's own `spacing`.
const FORM_TOP: f32 = 8.0;
const FORM_SPACING: f32 = 8.0;
/// The label column's `spacing`.
const LABEL_SPACING: f32 = 2.0;
/// The buttons' `padding-top`, and the gap between the two of them.
const BUTTON_TOP: f32 = 12.0;
const BUTTON_GAP: f32 = 8.0;
/// `opacity: advanced ? 1.0 : 0.4`.
const DERIVED_ALPHA: f32 = 0.4;

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `offline-username`, with the text the field now holds.
    Username(String),
    /// `offline-uuid`, with the text the field now holds.
    Uuid(String),
    /// `toggle-offline-advanced`: the switch moved, so the derived UUID goes.
    Advanced(bool),
    /// `add-offline-account`.
    Submit,
    /// `close`, from the Cancel button.
    Close,
}

/// "Create an offline profile".
pub struct AccountAddOffline<'a> {
    username: &'a str,
    uuid: &'a str,
    advanced: bool,
    uuid_invalid: bool,
    can_submit: bool,
}

impl<'a> AccountAddOffline<'a> {
    /// The `.slint` component's defaults: an empty form, no advanced settings
    /// and nothing to submit.
    pub fn new() -> Self {
        Self {
            username: "",
            uuid: "",
            advanced: false,
            uuid_invalid: false,
            can_submit: false,
        }
    }

    /// `offline-username`.
    pub fn username(mut self, username: &'a str) -> Self {
        self.username = username;
        self
    }

    /// `offline-uuid`.
    pub fn uuid(mut self, uuid: &'a str) -> Self {
        self.uuid = uuid;
        self
    }

    /// `offline-advanced`.
    pub fn advanced(mut self, advanced: bool) -> Self {
        self.advanced = advanced;
        self
    }

    /// `offline-uuid-invalid`: only true in advanced mode, since the field
    /// otherwise holds the UUID the launcher derived.
    pub fn uuid_invalid(mut self, uuid_invalid: bool) -> Self {
        self.uuid_invalid = uuid_invalid;
        self
    }

    /// `offline-can-submit`.
    pub fn can_submit(mut self, can_submit: bool) -> Self {
        self.can_submit = can_submit;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let alpha = if self.advanced { 1.0 } else { DERIVED_ALPHA };
        let label = fade(tokens.default_text_color, LABEL_ALPHA);

        let form = column![
            row![
                row_label(tokens, crate::i18n::account::account_add_offline::username()),
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .placeholder(crate::i18n::account::account_add_offline::username())
                    .value(self.username)
                    .on_input(Message::Username)
                    .view(),
            ]
            .align_y(iced::alignment::Vertical::Center)
            .width(Length::Fill),
            // The switch handles the toggle because the caller empties the UUID
            // field with it.
            row![
                row_label(tokens, crate::i18n::account::account_add_offline::enable_advanced_settings()),
                Space::new().width(Length::Fill),
                Switch::new(tokens)
                    .checked(self.advanced)
                    .on_toggle(Message::Advanced(!self.advanced)),
            ]
            .align_y(iced::alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                column![
                    text(crate::i18n::account::account_add_offline::uuid())
                        .size(ROW_LABEL_SIZE)
                        .font(tokens.body_font())
                        .color(fade(label, alpha)),
                    text(if self.uuid_invalid {
                        crate::i18n::account::account_add_offline::the_uuid_you_entered_is_not_valid()
                    } else {
                        crate::i18n::account::account_add_offline::the_unique_identifier_of_a_minecraft_player()
                    })
                    .size(HINT_SIZE)
                    .font(tokens.body_font())
                    .color(if self.uuid_invalid {
                        tokens.red
                    } else {
                        fade(fade(tokens.default_text_color, HINT_ALPHA), alpha)
                    }),
                ]
                .spacing(LABEL_SPACING)
                .align_x(iced::alignment::Horizontal::Left),
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .placeholder(crate::i18n::account::account_add_offline::uuid())
                    .input_enabled(self.advanced)
                    .error(self.uuid_invalid)
                    .value(self.uuid)
                    .on_input(Message::Uuid)
                    .view(),
            ]
            .align_y(iced::alignment::Vertical::Center)
            .width(Length::Fill),
        ]
        .spacing(FORM_SPACING)
        .padding(Padding {
            top: FORM_TOP,
            ..Padding::ZERO
        })
        .width(Length::Fill);

        column![
            text(crate::i18n::account::account_add_offline::log_in_without_any_auth_service_skins_are_usually_invisible_in_multiplayer_and_servers_with_online_mode_enabled_will_not_let_you_join())
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(label)
                .wrapping(Wrapping::Word)
                .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
                .width(Length::Fill),
            form,
            row![
                super::stretched(Button::new(tokens, crate::i18n::account::account_add_offline::cancel()).on_press(Message::Close).into()),
                Space::new().width(Length::Fixed(BUTTON_GAP)),
                super::stretched(
                    Button::new(tokens, crate::i18n::account::account_add_offline::create_offline_profile())
                        .background(tokens.latte_lavender)
                        .text_color(Color::BLACK)
                        .enabled(self.can_submit)
                        .on_press(Message::Submit)
                        .into()
                ),
            ]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for AccountAddOffline<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn row_label<'a>(tokens: Tokens, label: &'a str) -> Element<'a, Message> {
    text(label)
        .size(ROW_LABEL_SIZE)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, LABEL_ALPHA))
        .into()
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
