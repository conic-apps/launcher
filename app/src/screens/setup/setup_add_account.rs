// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The add-account body while there is no account, or the new profile's card
//! once there is.
//!
//! The card's fill is raw `surface_0` rather than a token: the setting-item
//! background is remapped to mantle in Latte, and the card should not move with
//! it.

use iced::widget::{Space, column, container, text};
use iced::{Color, Element, Length, alignment};

use crate::graphics::Tokens;
use crate::graphics::widgets::{AccountAvatar, AccountKind};

use super::setup_account_add::SetupAccountAdd;
use super::wizard_text::{WizardMessage, WizardTitle};

const CARD_WIDTH: f32 = 320.0;
const CARD_RADIUS: f32 = 12.0;
const CARD_PADDING: f32 = 24.0;
const HEAD_BOX: f32 = 56.0;
const HEAD_GAP: f32 = 16.0;
const NAME_SIZE: f32 = 16.0;
const KIND_GAP: f32 = 8.0;
const KIND_SIZE: f32 = 13.0;
const LABEL_ALPHA: f32 = 0.9;
const CARD_GAP: f32 = 24.0;

/// This step's messages: the embedded service screens'.
#[derive(Debug, Clone)]
pub enum Message {
    /// The add-account body's.
    AccountAdd(super::setup_account_add::Message),
}

/// The add-account step.
pub struct SetupAddAccount<'a> {
    has_account: bool,
    name: &'a str,
    kind: AccountKind,
    avatar: Option<iced::widget::image::Handle>,
    account_add: SetupAccountAdd<'a>,
}

impl<'a> SetupAddAccount<'a> {
    pub fn new(account_add: SetupAccountAdd<'a>) -> Self {
        Self {
            has_account: false,
            name: "",
            kind: AccountKind::default(),
            avatar: None,
            account_add,
        }
    }

    pub fn has_account(mut self, has_account: bool) -> Self {
        self.has_account = has_account;
        self
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// The current account kind.
    pub fn kind(mut self, kind: AccountKind) -> Self {
        self.kind = kind;
        self
    }

    /// The head cut out of the skin.
    pub fn avatar(mut self, avatar: Option<iced::widget::image::Handle>) -> Self {
        self.avatar = avatar;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        if !self.has_account {
            return self.account_add.view(tokens).map(Message::AccountAdd);
        }

        let head = container(
            AccountAvatar::new(tokens)
                .size(HEAD_BOX)
                .kind(self.kind)
                .skin(self.avatar.clone())
                .view(),
        )
        .width(Length::Fill)
        .height(Length::Fixed(HEAD_BOX))
        .align_x(alignment::Horizontal::Center);

        // Matches the ring colours `AccountAvatar` uses.
        let kind = match self.kind {
            AccountKind::Microsoft => (
                crate::localization::setup::setup_add_account::microsoft_official_account(),
                tokens.green,
            ),
            AccountKind::Yggdrasil => (
                crate::localization::setup::setup_add_account::yggdrasil_external_login(),
                tokens.yellow,
            ),
            AccountKind::Offline => (
                crate::localization::setup::setup_add_account::no_auth_service_offline_account(),
                tokens.red,
            ),
        };

        let card = container(
            column![
                head,
                Space::new().height(Length::Fixed(HEAD_GAP)),
                text(self.name)
                    .size(NAME_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
                Space::new().height(Length::Fixed(KIND_GAP)),
                text(kind.0)
                    .size(KIND_SIZE)
                    .font(tokens.body_font())
                    .color(kind.1)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
            ]
            .align_x(alignment::Horizontal::Left)
            .width(Length::Fill),
        )
        .width(Length::Fixed(CARD_WIDTH))
        .padding(CARD_PADDING)
        .style(move |_| iced::widget::container::Style {
            background: Some(tokens.surface_0.into()),
            border: iced::Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: CARD_RADIUS.into(),
            },
            ..iced::widget::container::Style::default()
        });

        column![
            WizardTitle::new(crate::localization::setup::setup_add_account::account_added()).view(tokens),
            WizardMessage::new(crate::localization::setup::setup_add_account::the_following_profile_has_been_set_as_default_the_launcher_will_use_this_profile_to_log_in_to_the_game_when_no_profile_is_assigned_to_an_instance())
            .view(tokens),
            container(card).center_x(Length::Fill),
            Space::new().height(Length::Fixed(CARD_GAP)),
        ]
        .align_x(alignment::Horizontal::Center)
        .width(Length::Fill)
        .into()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
