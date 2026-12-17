// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-theme.slint`: the appearance step — the theme group
//! without a title, at full width.
//!
//! What the `.slint` shows is the follow-system row and then `ThemeRow`, the four
//! flavour swatches. `ThemeRow` is an *overlay* component
//! (`ui/overlays/settings/theme-row.slint`) and is not ported yet, so this step
//! draws the group with its one row and the swatches are owed by the overlays
//! wave. Meanwhile the follow-system row takes `group-last`, so the group still
//! rounds its bottom corners; the swatch row takes that back when it lands.
//!
//! `Theme.active` — the flavour the swatches are checked against — is
//! `Tokens.flavor` once they land, and the palette transition the `.slint` arms
//! on a user change is [`Tokens::transitions_enabled`]: the switch reports the
//! change and the screen is what arms the fade, exactly as `AppConfig.changed`
//! is the screen's to raise.

use iced::widget::column;
use iced::{Element, Length, Padding};

use crate::graphics::Tokens;
use crate::graphics::components::{SettingGroup, SettingItem, Switch};

use super::wizard_text::{WizardMessage, WizardTitle};

/// The inner `VerticalLayout`'s `padding-top`, the gap between the paragraph and
/// the group.
const GROUP_TOP: f32 = 16.0;

/// This step's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `AppConfig.theme-follow-system`, with the value the switch moved to.
    FollowSystem(bool),
}

/// The appearance step.
pub struct SetupTheme {
    follow_system: bool,
}

impl SetupTheme {
    pub fn new() -> Self {
        Self {
            // `AppConfig.theme-follow-system`'s default.
            follow_system: true,
        }
    }

    /// `AppConfig.theme-follow-system`.
    pub fn follow_system(mut self, follow_system: bool) -> Self {
        self.follow_system = follow_system;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let row: Element<'_, Message> =
            SettingItem::new(tokens, crate::i18n::setup::setup_theme::follow_system_dark_mode())
                .description(crate::i18n::setup::setup_theme::uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha())
                .icon("moon")
                .icon_outline(true)
                .group_first(true)
                .group_last(true)
                .trailing(
                    Switch::new(tokens)
                        .checked(self.follow_system)
                        .on_toggle(Message::FollowSystem(!self.follow_system)),
                )
                .into();

        let group = iced::widget::container(SettingGroup::new(tokens, [row]))
            .padding(Padding {
                top: GROUP_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill);

        column![
            WizardTitle::new(crate::i18n::setup::setup_theme::choose_a_color_scheme()).view(tokens),
            WizardMessage::new(crate::i18n::setup::setup_theme::conic_launcher_supports_multiple_color_schemes_pick_one_that_suits_your_style())
            .view(tokens),
            group,
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for SetupTheme {
    fn default() -> Self {
        Self::new()
    }
}
