// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-account-add.slint`: the wizard's add-account step — the
//! "Sign in" heading, the auth-service selector, and the three service screens
//! that swap below them.
//!
//! The `.slint` file is deliberately a copy of
//! `ui/overlays/dialogs/account-add/account-add.slint`: the wizard's step and the
//! modal are free to diverge in styling, so each owns its body, and only the
//! `AccountAddState` global they both drive keeps them in step. The port keeps the
//! copy — this module is not the dialog's — and what it shares with the dialog is
//! [`StepSwap`], the out-in beat, which is a value rather than a global.
//!
//! The outgoing service decides the direction: the `.slint` reads `shown` before
//! it changes, which is why [`direction_for`] takes both ends. `switch-disabled`
//! freezes the selector while a Microsoft login runs; the `.slint` derives it from
//! the login's own view, so it arrives here as a property.

use iced::advanced::text::Wrapping;
use iced::widget::{column, row, text};
use iced::{Color, Element, Length, Padding, alignment};

use crate::graphics::Tokens;
use crate::graphics::widgets::SlideTransition;
use crate::graphics::widgets::containers::slide_transition::{Direction, Phase};

use super::setup_account_add_microsoft::SetupAccountAddMicrosoft;
use super::setup_account_add_offline::SetupAccountAddOffline;
use super::setup_account_add_select::SetupAccountAddSelect;
use super::setup_account_add_yggdrasil::SetupAccountAddYggdrasil;
use super::step_swap::StepSwap;

/// The heading's `font-size`, and the selector's `padding-bottom`.
const HEADING_SIZE: f32 = 22.0;
const HEADING_GAP: f32 = 16.0;
/// `default-text-color.transparentize(0.1)`.
const HEADING_ALPHA: f32 = 0.9;

/// The direction a swap from `shown` to `wanted` takes: the old service decides,
/// so it is read before it changes.
pub fn direction_for(shown: &str, wanted: &str) -> Direction {
    match shown {
        "microsoft" => Direction::Left,
        "offline" => Direction::Right,
        _ if wanted == "microsoft" => Direction::Right,
        _ => Direction::Left,
    }
}

/// This step's messages: the selector's, and each service screen's.
#[derive(Debug, Clone)]
pub enum Message {
    /// `select-auth-service`.
    Select(&'static str),
    /// The Microsoft screen's.
    Microsoft(super::setup_account_add_microsoft::Message),
    /// The Yggdrasil screen's.
    Yggdrasil(super::setup_account_add_yggdrasil::Message),
    /// The offline screen's.
    Offline(super::setup_account_add_offline::Message),
}

/// The wizard's add-account step.
pub struct SetupAccountAdd<'a> {
    service: &'a str,
    select_enabled: bool,
    swap: Option<&'a StepSwap>,
    microsoft: SetupAccountAddMicrosoft<'a>,
    yggdrasil: SetupAccountAddYggdrasil<'a>,
    offline: SetupAccountAddOffline<'a>,
}

impl<'a> SetupAccountAdd<'a> {
    pub fn new(service: &'a str) -> Self {
        Self {
            service,
            select_enabled: true,
            swap: None,
            microsoft: SetupAccountAddMicrosoft::new("auth-code"),
            yggdrasil: SetupAccountAddYggdrasil::new(),
            offline: SetupAccountAddOffline::new(),
        }
    }

    /// `AccountAddState.auth-service`: `"microsoft"`, `"yggdrasil"` or
    /// `"offline"`.
    pub fn service(mut self, service: &'a str) -> Self {
        self.service = service;
        self
    }

    /// `select-enabled`, the inverse of `AccountAddState.switch-disabled`.
    pub fn select_enabled(mut self, select_enabled: bool) -> Self {
        self.select_enabled = select_enabled;
        self
    }

    /// The mounted service and the half of the slide it plays.
    pub fn swap(mut self, swap: &'a StepSwap) -> Self {
        self.swap = Some(swap);
        self
    }

    /// The Microsoft screen's properties.
    pub fn microsoft(mut self, microsoft: SetupAccountAddMicrosoft<'a>) -> Self {
        self.microsoft = microsoft;
        self
    }

    /// The Yggdrasil screen's properties.
    pub fn yggdrasil(mut self, yggdrasil: SetupAccountAddYggdrasil<'a>) -> Self {
        self.yggdrasil = yggdrasil;
        self
    }

    /// The offline screen's properties.
    pub fn offline(mut self, offline: SetupAccountAddOffline<'a>) -> Self {
        self.offline = offline;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        // Without a swap the requested service is the mounted one, at rest.
        let resting = self.swap.is_none().then(|| StepSwap::new(self.service));
        let swap = self.swap.or(resting.as_ref());

        let (shown, phase, direction) = match swap {
            Some(swap) => (swap.shown(), swap.phase(), swap.direction()),
            None => (self.service, Phase::Shown, Direction::Left),
        };

        // A stretching title pins the selector to the right; it still wraps, so a
        // long translation cannot push the selector out.
        let heading = row![
            text(crate::i18n::account::account_add::sign_in())
                .size(HEADING_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HEADING_ALPHA))
                .wrapping(Wrapping::Word)
                .width(Length::Fill),
            SetupAccountAddSelect::new(self.service)
                .select_enabled(self.select_enabled)
                .view(tokens)
                .map(|message| match message {
                    super::setup_account_add_select::Message::Selected(service) => {
                        Message::Select(service)
                    }
                }),
        ]
        .align_y(alignment::Vertical::Center)
        .padding(Padding {
            bottom: HEADING_GAP,
            ..Padding::ZERO
        })
        .width(Length::Fill);

        let body = match shown {
            "yggdrasil" => self.yggdrasil.view(tokens).map(Message::Yggdrasil),
            "offline" => self.offline.view(tokens).map(Message::Offline),
            _ => self.microsoft.view(tokens).map(Message::Microsoft),
        };

        let key = match shown {
            "microsoft" => 1,
            "yggdrasil" => 2,
            "offline" => 3,
            _ => 0,
        };
        let body = SlideTransition::new(body)
            .phase(phase)
            .direction(direction)
            .key(key);

        column![heading, body].width(Length::Fill).into()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
