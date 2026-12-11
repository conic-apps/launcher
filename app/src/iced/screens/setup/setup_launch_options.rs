// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-launch-options.slint`: the launch options step, which is
//! the settings launch section under the wizard's title and gap.
//!
//! `SettingsGame` (`ui/overlays/settings/settings-game.slint`) is an overlay
//! component and is not ported yet, so the step draws the title, its paragraph
//! and the 16px `Rectangle` that separated them from the section. The section is
//! owed by the overlays wave and lands here with `group-inset: 0px`, the wizard
//! dropping the settings body's inset.
//!
//! The step has no properties of its own — the `.slint` passes none down — so it
//! needs no state and reports nothing.

use crate::iced_frontend::i18n::tr;

use iced::widget::{Space, column};
use iced::{Element, Length};

use crate::iced_frontend::graphics::Tokens;

use super::wizard_text::{WizardMessage, WizardTitle};

/// The transparent `Rectangle` between the paragraph and the section.
const GAP: f32 = 16.0;

/// This step's messages: the launch options are the settings overlay's, so this
/// step raises none of its own.
#[derive(Debug, Clone)]
pub enum Message {}

/// The launch options step.
#[derive(Debug, Default, Clone, Copy)]
pub struct SetupLaunchOptions;

impl SetupLaunchOptions {
    pub fn new() -> Self {
        Self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        column![
            WizardTitle::new(tr("SetupLaunchOptions", "Game launch options")).view(tokens),
            WizardMessage::new(
                tr("SetupLaunchOptions", "Here are some basic launch options. You can change more options later in Settings and instance-specific settings.")
            )
            .view(tokens),
            Space::new().height(Length::Fixed(GAP)),
        ]
        .width(Length::Fill)
        .into()
    }
}
