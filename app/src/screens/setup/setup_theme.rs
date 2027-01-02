// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The appearance step: the follow-system row and the four flavour swatches,
//! using the same theme row as the appearance settings.

use iced::widget::column;
use iced::{Element, Length, Padding};

use crate::graphics::Tokens;
use crate::graphics::geometric_background::GeometricSpec;
use crate::graphics::theme::Flavor;
use crate::graphics::widgets::{SettingGroup, SettingItem, Switch};

use crate::overlays::settings::theme_row::{self, ThemeRow};

use super::wizard_text::{WizardMessage, WizardTitle};

const GROUP_TOP: f32 = 16.0;

/// This step's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The follow-system switch moved.
    FollowSystem(bool),
    /// A theme tile was chosen.
    Theme(Flavor),
}

/// The appearance step.
pub struct SetupTheme {
    follow_system: bool,
    selected_theme: Flavor,
    geometric: GeometricSpec,
}

impl SetupTheme {
    pub fn new() -> Self {
        Self {
            follow_system: true,
            selected_theme: Flavor::default(),
            geometric: GeometricSpec::default(),
        }
    }

    pub fn follow_system(mut self, follow_system: bool) -> Self {
        self.follow_system = follow_system;
        self
    }

    /// The flavour the tiles outline.
    pub fn selected_theme(mut self, selected_theme: Flavor) -> Self {
        self.selected_theme = selected_theme;
        self
    }

    /// The active session's geometric background preset shown inside the theme
    /// preview tiles.
    pub fn geometric(mut self, geometric: GeometricSpec) -> Self {
        self.geometric = geometric;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let follow_system = SettingItem::new(
            tokens,
            crate::localization::setup::setup_theme::follow_system_dark_mode(),
        )
        .description(
            crate::localization::setup::setup_theme::uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha(),
        )
        .icon("moon")
        .icon_outline(true)
        .group_first(true)
        .trailing(
            Switch::new(tokens)
                .checked(self.follow_system)
                .on_toggle(Message::FollowSystem(!self.follow_system)),
        );

        let tiles = ThemeRow::new()
            .selected(self.selected_theme)
            .swatches_disabled(self.follow_system)
            .geometric(self.geometric);

        let tile_view: Element<'static, Message> =
            tiles.view(tokens).map(|message| match message {
                theme_row::Message::Chosen(theme) => Message::Theme(theme),
            });

        let group = SettingGroup::new(tokens, [follow_system.into(), tile_view]);

        let inner = iced::widget::container(group)
            .padding(Padding {
                top: GROUP_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill);

        column![
            WizardTitle::new(crate::localization::setup::setup_theme::choose_a_color_scheme()).view(tokens),
            WizardMessage::new(crate::localization::setup::setup_theme::conic_launcher_supports_multiple_color_schemes_pick_one_that_suits_your_style())
            .view(tokens),
            inner,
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
