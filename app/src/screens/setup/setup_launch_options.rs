// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-launch-options.slint`: the launch options step, which is
//! the settings launch section under the wizard's title and gap.
//!
//! The section itself is the settings drawer's own
//! [`SettingsGame`] with
//! `group-inset: 0px`, because the wizard's column already carries the body's
//! 36px inset.

use iced::widget::{Space, column};
use iced::{Element, Length};

use crate::graphics::Tokens;
use crate::overlays::settings::settings_game::{GameConfig, Message as GameMessage, SettingsGame};

use super::wizard_text::{WizardMessage, WizardTitle};

/// The transparent `Rectangle` between the paragraph and the section.
const GAP: f32 = 16.0;

/// This step's messages: the launch section's own.
#[derive(Debug, Clone)]
pub enum Message {
    /// The section's own message.
    Game(GameMessage),
}

/// The launch options step.
pub struct SetupLaunchOptions<'a> {
    config: GameConfig<'a>,
}

impl<'a> SetupLaunchOptions<'a> {
    pub fn new(config: GameConfig<'a>) -> Self {
        Self { config }
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let section = SettingsGame::new(self.config)
            .group_inset(0.0)
            .view(tokens)
            .map(Message::Game);

        column![
            WizardTitle::new(crate::i18n::setup::setup_launch_options::game_launch_options()).view(tokens),
            WizardMessage::new(
                crate::i18n::setup::setup_launch_options::here_are_some_basic_launch_options_you_can_change_more_options_later_in_settings_and_instance_specific_settings()
            )
            .view(tokens),
            Space::new().height(Length::Fixed(GAP)),
            section,
        ]
        .width(Length::Fill)
        .into()
    }
}
