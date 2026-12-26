// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! "Create an offline profile", the add-account step's third screen.
//!
//! The UUID is derived or validated by the controller. iced has no per-element
//! opacity and the input fixes its colours when built, so while advanced options
//! are off the labels dim and the field keeps its strength.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Animate, Space, column, row, text};
use iced::{Color, Element, Length, Padding};

use crate::graphics::motion::EASE;

use crate::graphics::Tokens;
use crate::graphics::widgets::{Button, Input, Switch};

const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_LINE_FACTOR: f32 = 1.3;
const LABEL_ALPHA: f32 = 0.9;
const HINT_SIZE: f32 = 12.0;
const HINT_ALPHA: f32 = 0.5;
const ROW_LABEL_SIZE: f32 = 13.0;
const INPUT_WIDTH: f32 = 260.0;
const FORM_TOP: f32 = 8.0;
const FORM_SPACING: f32 = 8.0;
const LABEL_SPACING: f32 = 2.0;
const BUTTON_TOP: f32 = 12.0;
const DERIVED_ALPHA: f32 = 0.4;

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The username field changed.
    Username(String),
    /// The UUID field changed.
    Uuid(String),
    /// The advanced switch moved, so the derived UUID goes.
    Advanced(bool),
    /// The create button was pressed.
    Submit,
}

/// "Create an offline profile".
pub struct SetupAccountAddOffline<'a> {
    username: &'a str,
    uuid: &'a str,
    advanced: bool,
    uuid_invalid: bool,
    can_submit: bool,
}

impl<'a> SetupAccountAddOffline<'a> {
    pub fn new() -> Self {
        Self {
            username: "",
            uuid: "",
            advanced: false,
            uuid_invalid: false,
            can_submit: false,
        }
    }

    pub fn username(mut self, username: &'a str) -> Self {
        self.username = username;
        self
    }

    pub fn uuid(mut self, uuid: &'a str) -> Self {
        self.uuid = uuid;
        self
    }

    pub fn advanced(mut self, advanced: bool) -> Self {
        self.advanced = advanced;
        self
    }

    /// Only true in advanced mode; otherwise the field holds the derived UUID.
    pub fn uuid_invalid(mut self, invalid: bool) -> Self {
        self.uuid_invalid = invalid;
        self
    }

    pub fn can_submit(mut self, can_submit: bool) -> Self {
        self.can_submit = can_submit;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let label = fade(tokens.default_text_color, LABEL_ALPHA);

        let mut username_field = column![
            Input::new(tokens)
                .input_width(Length::Fixed(INPUT_WIDTH))
                .placeholder(crate::localization::account::account_add_offline::username())
                .value(self.username)
                .on_input(Message::Username)
                .view()
        ]
        .spacing(4)
        .width(Length::Fixed(INPUT_WIDTH));
        if crate::overlays::account_add::account_add_offline::username_has_unsupported_characters(
            self.username,
        ) {
            username_field = username_field.push(
                text(
                    crate::localization::account::account_add_offline::username_has_unsupported_characters(
                    ),
                )
                .size(HINT_SIZE)
                .font(tokens.body_font())
                .color(tokens.yellow)
                .wrapping(Wrapping::Word),
            );
        }

        let form = column![
            row![
                row_label(tokens, crate::localization::account::account_add_offline::username()),
                Space::new().width(Length::Fill),
                username_field,
            ]
            .align_y(iced::alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                row_label(tokens, crate::localization::account::account_add_offline::enable_advanced_settings()),
                Space::new().width(Length::Fill),
                Switch::new(tokens)
                    .checked(self.advanced)
                    .on_toggle(Message::Advanced(!self.advanced)),
            ]
            .align_y(iced::alignment::Vertical::Center)
            .width(Length::Fill),
            Animate::new(
                row![
                    column![
                        text(crate::localization::account::account_add_offline::uuid())
                            .size(ROW_LABEL_SIZE)
                            .font(tokens.body_font())
                            .color(label),
                        text(if self.uuid_invalid {
                            crate::localization::account::account_add_offline::the_uuid_you_entered_is_not_valid()
                        } else {
                            crate::localization::account::account_add_offline::the_unique_identifier_of_a_minecraft_player()
                        })
                        .size(HINT_SIZE)
                        .font(tokens.body_font())
                        .color(if self.uuid_invalid {
                            tokens.red
                        } else {
                            fade(tokens.default_text_color, HINT_ALPHA)
                        }),
                    ]
                    .spacing(LABEL_SPACING)
                    .align_x(iced::alignment::Horizontal::Left),
                    Space::new().width(Length::Fill),
                    Input::new(tokens)
                        .input_width(Length::Fixed(INPUT_WIDTH))
                        .placeholder(crate::localization::account::account_add_offline::uuid())
                        .input_enabled(self.advanced)
                        .error(self.uuid_invalid)
                        .value(self.uuid)
                        .on_input(Message::Uuid)
                        .view(),
                ]
                .align_y(iced::alignment::Vertical::Center)
                .width(Length::Fill),
                f32::from(self.advanced),
            )
            .opacity(DERIVED_ALPHA, 1.0)
            .duration(std::time::Duration::from_millis(200))
            .easing(EASE),
        ]
        .spacing(FORM_SPACING)
        .padding(Padding {
            top: FORM_TOP,
            ..Padding::ZERO
        })
        .width(Length::Fill);

        column![
            text(crate::localization::account::account_add_offline::log_in_without_any_auth_service_skins_are_usually_invisible_in_multiplayer_and_servers_with_online_mode_enabled_will_not_let_you_join())
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(label)
                .wrapping(Wrapping::Word)
                .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
                .width(Length::Fill),
            form,
            row![Button::new(tokens, crate::localization::account::account_add_offline::create_offline_profile())
                .fill_width()
                .background(tokens.latte_lavender)
                .text_color(Color::BLACK)
                .enabled(self.can_submit)
                .on_press(Message::Submit)]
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

impl Default for SetupAccountAddOffline<'_> {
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
