// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-theme.slint`: the appearance step — the theme group
//! without a title, at full width.
//!
//! The `.slint` shows the follow-system row and then `ThemeRow`, the four
//! flavour swatches. `ThemeRow` is the same overlay component the appearance
//! settings draw, and it sits in the group as its last child so it rounds the
//! two bottom corners.
//!
//! `Theme.active` — the flavour the swatches are checked against — is
//! `Tokens.flavor` while follow-system is on and the configured value otherwise,
//! which the caller resolves. A chosen tile arms
//! [`Tokens::transitions_enabled`], the same way the follow-system switch does.

use iced::widget::column;
use iced::{Element, Length, Padding};

use crate::graphics::Tokens;
use crate::graphics::widgets::{SettingGroup, SettingItem, Switch};

use crate::overlays::settings::theme_row::{self, ThemeRow};

use super::wizard_text::{WizardMessage, WizardTitle};

/// The inner `VerticalLayout`'s `padding-top`, the gap between the paragraph and
/// the group.
const GROUP_TOP: f32 = 16.0;

/// This step's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `AppConfig.theme-follow-system`, with the value the switch moved to.
    FollowSystem(bool),
    /// `ThemeRow.chosen`: the new `AppConfig.theme`.
    Theme(&'static str),
}

/// The appearance step.
pub struct SetupTheme<'a> {
    follow_system: bool,
    selected_theme: &'a str,
    previews: [Option<iced::widget::image::Handle>; 4],
}

impl<'a> SetupTheme<'a> {
    pub fn new() -> Self {
        Self {
            // `AppConfig.theme-follow-system`'s default.
            follow_system: true,
            selected_theme: "",
            previews: [None, None, None, None],
        }
    }

    /// `AppConfig.theme-follow-system`.
    pub fn follow_system(mut self, follow_system: bool) -> Self {
        self.follow_system = follow_system;
        self
    }

    /// `Theme.active`: the flavour the tiles outline.
    pub fn selected_theme(mut self, selected_theme: &'a str) -> Self {
        self.selected_theme = selected_theme;
        self
    }

    /// The four theme previews, in `theme_row::THEMES` order.
    pub fn previews(mut self, previews: [Option<iced::widget::image::Handle>; 4]) -> Self {
        self.previews = previews;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let follow_system = SettingItem::new(
            tokens,
            crate::i18n::setup::setup_theme::follow_system_dark_mode(),
        )
        .description(
            crate::i18n::setup::setup_theme::uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha(),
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
            .previews(self.previews);

        let tile_view: Element<'a, Message> = tiles.view(tokens).map(|message| match message {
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
            WizardTitle::new(crate::i18n::setup::setup_theme::choose_a_color_scheme()).view(tokens),
            WizardMessage::new(crate::i18n::setup::setup_theme::conic_launcher_supports_multiple_color_schemes_pick_one_that_suits_your_style())
            .view(tokens),
            inner,
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for SetupTheme<'_> {
    fn default() -> Self {
        Self::new()
    }
}
