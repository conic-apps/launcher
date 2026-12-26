// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The wizard's add-account step: the "Sign in" heading, the auth-service
//! selector, and the three service screens that swap below them.
//!
//! The outgoing service decides the slide direction, which is why [`direction_for`]
//! takes both ends. The selector is frozen while a Microsoft login runs.

use iced::advanced::text::Wrapping;
use iced::widget::{column, row, text};
use iced::{Color, Element, Length, Padding, alignment};

use crate::graphics::Tokens;
use crate::graphics::widgets::SlideTransition;
use crate::graphics::widgets::containers::slide_transition::{Direction, Phase};
use crate::overlays::account_add::{MicrosoftView, Service};

use super::setup_account_add_microsoft::SetupAccountAddMicrosoft;
use super::setup_account_add_offline::SetupAccountAddOffline;
use super::setup_account_add_select::SetupAccountAddSelect;
use super::setup_account_add_yggdrasil::SetupAccountAddYggdrasil;
use super::step_swap::StepSwap;

const HEADING_SIZE: f32 = 22.0;
const HEADING_GAP: f32 = 16.0;
const HEADING_ALPHA: f32 = 0.9;

/// The direction a swap from `shown` to `wanted` takes; the outgoing service
/// decides, so read it before it changes.
pub fn direction_for(shown: Service, wanted: Service) -> Direction {
    match shown {
        Service::Microsoft => Direction::Left,
        Service::Offline => Direction::Right,
        Service::Yggdrasil if wanted == Service::Microsoft => Direction::Right,
        Service::Yggdrasil => Direction::Left,
    }
}

/// This step's messages: the selector's, and each service screen's.
#[derive(Debug, Clone)]
pub enum Message {
    /// The auth-service selector changed.
    Select(Service),
    /// The Microsoft screen's.
    Microsoft(super::setup_account_add_microsoft::Message),
    /// The Yggdrasil screen's.
    Yggdrasil(super::setup_account_add_yggdrasil::Message),
    /// The offline screen's.
    Offline(super::setup_account_add_offline::Message),
}

/// The wizard's add-account step.
pub struct SetupAccountAdd<'a> {
    service: Service,
    select_enabled: bool,
    swap: Option<&'a StepSwap<Service>>,
    microsoft: SetupAccountAddMicrosoft<'a>,
    yggdrasil: SetupAccountAddYggdrasil<'a>,
    offline: SetupAccountAddOffline<'a>,
}

impl<'a> SetupAccountAdd<'a> {
    pub fn new(service: Service) -> Self {
        Self {
            service,
            select_enabled: true,
            swap: None,
            microsoft: SetupAccountAddMicrosoft::new(MicrosoftView::AuthCode),
            yggdrasil: SetupAccountAddYggdrasil::new(),
            offline: SetupAccountAddOffline::new(),
        }
    }

    pub fn service(mut self, service: Service) -> Self {
        self.service = service;
        self
    }

    pub fn select_enabled(mut self, select_enabled: bool) -> Self {
        self.select_enabled = select_enabled;
        self
    }

    /// The mounted service and the half of the slide it plays.
    pub fn swap(mut self, swap: &'a StepSwap<Service>) -> Self {
        self.swap = Some(swap);
        self
    }

    /// The Microsoft screen.
    pub fn microsoft(mut self, microsoft: SetupAccountAddMicrosoft<'a>) -> Self {
        self.microsoft = microsoft;
        self
    }

    /// The Yggdrasil screen.
    pub fn yggdrasil(mut self, yggdrasil: SetupAccountAddYggdrasil<'a>) -> Self {
        self.yggdrasil = yggdrasil;
        self
    }

    /// The offline screen.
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
            text(crate::localization::account::account_add::sign_in())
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
            Service::Yggdrasil => self.yggdrasil.view(tokens).map(Message::Yggdrasil),
            Service::Offline => self.offline.view(tokens).map(Message::Offline),
            Service::Microsoft => self.microsoft.view(tokens).map(Message::Microsoft),
        };

        let key = match shown {
            Service::Microsoft => 1,
            Service::Yggdrasil => 2,
            Service::Offline => 3,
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
