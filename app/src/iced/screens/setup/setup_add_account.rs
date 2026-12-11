// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-add-account.slint`: two states — the add-account body
//! while there is no account, or the new profile's card once there is.
//!
//! `GameState` is reloaded by Rust once sign-in writes the config, which is why
//! the card's four properties arrive from outside rather than being filled in
//! here.
//!
//! The card is `card-rows.preferred-height + 48px` tall in the `.slint`, which is
//! its 24px inset above and below the rows; iced lays a container's padding out
//! the same way, so the card asks for [`CARD_PADDING`] and lets the height follow.
//! Its fill is raw `surface-0` rather than a token: the setting-item background is
//! remapped to mantle in Latte, and the card is not meant to move with it.

use crate::iced_frontend::i18n::tr;

use iced::widget::{Space, column, container, text};
use iced::{Color, Element, Length, alignment};

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::AccountAvatar;

use super::setup_account_add::SetupAccountAdd;
use super::wizard_text::{WizardMessage, WizardTitle};

/// The card: its width, its `border-radius` and its 24px inset.
const CARD_WIDTH: f32 = 320.0;
const CARD_RADIUS: f32 = 12.0;
const CARD_PADDING: f32 = 24.0;
/// The head's box, the gap under it, the name's size, and the kind's gap.
const HEAD_BOX: f32 = 56.0;
const HEAD_GAP: f32 = 16.0;
const NAME_SIZE: f32 = 16.0;
const KIND_GAP: f32 = 8.0;
const KIND_SIZE: f32 = 13.0;
/// `default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;
/// The gap between the card and whatever follows it.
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
    kind: &'a str,
    avatar: Option<iced::widget::image::Handle>,
    account_add: SetupAccountAdd<'a>,
}

impl<'a> SetupAddAccount<'a> {
    pub fn new(account_add: SetupAccountAdd<'a>) -> Self {
        Self {
            has_account: false,
            name: "",
            kind: "",
            avatar: None,
            account_add,
        }
    }

    /// `GameState.has-account`.
    pub fn has_account(mut self, has_account: bool) -> Self {
        self.has_account = has_account;
        self
    }

    /// `GameState.current-account-name`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// `GameState.current-account-kind`: `"Microsoft"`, `"Yggdrasil"` or
    /// anything else for an offline profile.
    pub fn kind(mut self, kind: &'a str) -> Self {
        self.kind = kind;
        self
    }

    /// `GameState.current-account-avatar`, the head Rust cut out of the skin.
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
            "Microsoft" => (
                tr("AccountAddSelect", "Microsoft (Official account)"),
                tokens.green,
            ),
            "Yggdrasil" => (
                tr("AccountAddSelect", "Yggdrasil (External login)"),
                tokens.yellow,
            ),
            _ => (
                tr("AccountAddSelect", "No auth service (Offline account)"),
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
            WizardTitle::new(tr("SetupAddAccount", "Account added!")).view(tokens),
            WizardMessage::new(tr(
                "SetupAddAccount",
                "The following profile has been set as default. The launcher will use this profile to log in to the game when no profile is assigned to an instance",
            ))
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
