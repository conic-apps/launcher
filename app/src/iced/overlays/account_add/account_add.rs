// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/account-add.slint`: the add-account body — a
//! header with the title and the service selector, and the three service screens
//! swapping below them.
//!
//! The `.slint` file is a deliberate copy of the wizard's
//! `setup-account-add.slint`, and `app/src/iced/screens/setup/setup_account_add.rs`
//! is the other port of it: the modal and the wizard's step are free to diverge in
//! styling, so each owns its body, and only the `AccountAddState` both drive keeps
//! them in step. The two `.slint` bodies are the same component, so the wizard's
//! copy is the one to retire when its screen can name this module.
//!
//! The outgoing service decides the slide's direction: the `.slint` reads `shown`
//! before it changes, which is why [`direction_for`] takes both ends. The five
//! private properties and two `Timer`s that stage the swap are the caller's, on
//! the same terms as the service screens' — it hands in the mounted service and
//! the half of the slide it plays, and the wizard's `StepSwap` is already that
//! value. `select-enabled` is the inverse of `switch-disabled`, which freezes the
//! selector while a Microsoft login runs.
//!
//! The root is `content-width` wide — 540px by default — with 8px of padding, and
//! the dialog's panel is `content-width + 32px`. The height comes from the
//! measured body, which iced has no counterpart for: a caller that sizes the panel
//! measures the body's `size_hint`, or lets the panel shrink-wrap it.

use crate::iced_frontend::i18n::tr;

use iced::advanced::text::Wrapping;
use iced::widget::{column, row, text};
use iced::{Color, Element, Length, Padding, alignment};

use crate::iced_frontend::graphics::components::slide_transition::{
    Direction, Phase, SlideTransition,
};
use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::account_add::account_add_microsoft::{
    self, AccountAddMicrosoft,
};
use crate::iced_frontend::overlays::account_add::account_add_offline::{self, AccountAddOffline};
use crate::iced_frontend::overlays::account_add::account_add_select::{self, AccountAddSelect};
use crate::iced_frontend::overlays::account_add::account_add_yggdrasil::{
    self, AccountAddYggdrasil,
};

/// `content-width`: the dialog's inner width, 16px narrower each side than the
/// panel.
const CONTENT_WIDTH: f32 = 540.0;
/// The root's `padding: 8px`.
const PADDING: f32 = 8.0;
/// The header's `font-size` and the selector's `padding-bottom`.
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

/// The body's messages: the selector's, and each service screen's.
#[derive(Debug, Clone)]
pub enum Message {
    /// `select-auth-service`.
    Select(&'static str),
    /// The Microsoft screen's.
    Microsoft(account_add_microsoft::Message),
    /// The Yggdrasil screen's.
    Yggdrasil(account_add_yggdrasil::Message),
    /// The offline screen's.
    Offline(account_add_offline::Message),
}

/// The add-account body.
pub struct AccountAdd<'a> {
    content_width: f32,
    service: &'a str,
    select_enabled: bool,
    shown: &'a str,
    phase: Phase,
    direction: Direction,
    microsoft: AccountAddMicrosoft<'a>,
    yggdrasil: AccountAddYggdrasil<'a>,
    offline: AccountAddOffline<'a>,
}

impl<'a> AccountAdd<'a> {
    /// The `.slint` component's defaults: 540px wide, the Microsoft screen
    /// mounted and at rest, the selector enabled.
    pub fn new() -> Self {
        Self {
            content_width: CONTENT_WIDTH,
            service: "microsoft",
            select_enabled: true,
            shown: "microsoft",
            phase: Phase::Shown,
            direction: Direction::Left,
            microsoft: AccountAddMicrosoft::new(),
            yggdrasil: AccountAddYggdrasil::new(),
            offline: AccountAddOffline::new(),
        }
    }

    /// `content-width`.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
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

    /// The service actually mounted, rather than the one `service` asks for.
    pub fn shown(mut self, shown: &'a str) -> Self {
        self.shown = shown;
        self
    }

    /// `phase: leaving ? "leave" : arrive-phase`.
    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`, fixed when the swap starts.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// The Microsoft screen's properties.
    pub fn microsoft(mut self, microsoft: AccountAddMicrosoft<'a>) -> Self {
        self.microsoft = microsoft;
        self
    }

    /// The Yggdrasil screen's properties.
    pub fn yggdrasil(mut self, yggdrasil: AccountAddYggdrasil<'a>) -> Self {
        self.yggdrasil = yggdrasil;
        self
    }

    /// The offline screen's properties.
    pub fn offline(mut self, offline: AccountAddOffline<'a>) -> Self {
        self.offline = offline;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        // The stretching title pins the selector to the right; it still wraps, so
        // a long translation cannot push the selector out.
        let heading = row![
            text(tr("AccountAdd", "Sign in"))
                .size(HEADING_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HEADING_ALPHA))
                .wrapping(Wrapping::Word)
                .width(Length::Fill),
            AccountAddSelect::new()
                .value(self.service)
                .select_enabled(self.select_enabled)
                .view(tokens)
                .map(|message| match message {
                    account_add_select::Message::Selected(service) => Message::Select(service),
                }),
        ]
        .align_y(alignment::Vertical::Center)
        .padding(Padding {
            bottom: HEADING_GAP,
            ..Padding::ZERO
        })
        .width(Length::Fill);

        let body = match self.shown {
            "yggdrasil" => self.yggdrasil.view(tokens).map(Message::Yggdrasil),
            "offline" => self.offline.view(tokens).map(Message::Offline),
            _ => self.microsoft.view(tokens).map(Message::Microsoft),
        };

        let body = SlideTransition::new(body)
            .phase(self.phase)
            .direction(self.direction);

        column![heading, body]
            .spacing(0)
            .padding(PADDING)
            .width(Length::Fixed(self.content_width))
            .into()
    }
}

impl Default for AccountAdd<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AccountAdd, CONTENT_WIDTH, direction_for};
    use crate::iced_frontend::graphics::components::slide_transition::Direction;
    use crate::iced_frontend::graphics::theme::Tokens;

    /// `width: root.content-width`, which the dialog's 572px panel is 32px wider
    /// than: 16px of padding each side.
    #[test]
    fn the_body_is_the_content_width() {
        let element: Element<'_, _, iced::Theme, iced::Renderer> =
            AccountAdd::new().view(Tokens::default());

        assert_eq!(
            element.as_widget().size_hint().width,
            Length::Fixed(CONTENT_WIDTH)
        );
    }

    /// The outgoing service decides: Microsoft leaves left, offline right, and
    /// anything else depends on where it is heading.
    #[test]
    fn the_outgoing_service_decides_the_direction() {
        assert_eq!(direction_for("microsoft", "offline"), Direction::Left);
        assert_eq!(direction_for("offline", "microsoft"), Direction::Right);
        assert_eq!(direction_for("yggdrasil", "microsoft"), Direction::Right);
        assert_eq!(direction_for("yggdrasil", "offline"), Direction::Left);
    }
}
