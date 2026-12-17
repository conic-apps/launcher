// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-storage.slint`: the storage step.
//!
//! Three navigable rows, one per root the bootstrap file chooses. Picking a
//! folder only updates the row: Rust applies the choice at `finish`, since a
//! launcher-data change moves `config.toml` and needs a restart. So the rows
//! report [`Message::Pick`] and nothing here changes.
//!
//! The `.slint` opens the OS picker from `SetupWizardState.pick-storage`; that
//! callback belongs to the wizard's Rust side, which is why this step only names
//! the root that was asked for.

use iced::widget::column;
use iced::{Element, Length};

use crate::graphics::Tokens;
use crate::graphics::components::{SettingGroup, SettingItem};

use super::wizard_text::{WizardMessage, WizardTitle};

/// The step's `VerticalLayout` spacing: the title's own 8px margin, then the gap
/// above the group.
const SPACING: f32 = 16.0;

/// Which root the user asked to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickStorage {
    /// The launcher's own data directory.
    Launcher,
    /// Where game files are installed.
    Minecraft,
    /// Where instances and their saves live.
    Instances,
}

/// This step's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `pick-storage`: the row was clicked.
    Pick(PickStorage),
}

/// The storage step.
pub struct SetupStorage<'a> {
    launcher_location: &'a str,
    minecraft_location: &'a str,
    instances_location: &'a str,
}

impl<'a> SetupStorage<'a> {
    pub fn new() -> Self {
        Self {
            launcher_location: "",
            minecraft_location: "",
            instances_location: "",
        }
    }

    /// `AppConfig.launcher-location`.
    pub fn launcher_location(mut self, location: &'a str) -> Self {
        self.launcher_location = location;
        self
    }

    /// `AppConfig.minecraft-location`.
    pub fn minecraft_location(mut self, location: &'a str) -> Self {
        self.minecraft_location = location;
        self
    }

    /// `AppConfig.instances-location`.
    pub fn instances_location(mut self, location: &'a str) -> Self {
        self.instances_location = location;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let rows: Vec<Element<'_, Message>> = vec![
            SettingItem::new(tokens, crate::i18n::setup::setup_storage::launcher_data())
                .description(self.launcher_location)
                .navigable(true)
                .description_lines(1)
                .group_first(true)
                .on_press(Message::Pick(PickStorage::Launcher))
                .into(),
            SettingItem::new(
                tokens,
                crate::i18n::setup::setup_storage::minecraft_install(),
            )
            .description(self.minecraft_location)
            .navigable(true)
            .description_lines(1)
            .on_press(Message::Pick(PickStorage::Minecraft))
            .into(),
            SettingItem::new(
                tokens,
                crate::i18n::setup::setup_storage::instances_and_game_data(),
            )
            .description(self.instances_location)
            .navigable(true)
            .description_lines(1)
            .group_last(true)
            .on_press(Message::Pick(PickStorage::Instances))
            .into(),
        ];

        column![
            WizardTitle::new(crate::i18n::setup::setup_storage::data_storage()).view(tokens),
            WizardMessage::new(crate::i18n::setup::setup_storage::choose_where_conic_launcher_keeps_its_data_you_can_change_this_later_in_settings())
            .view(tokens),
            SettingGroup::new(tokens, rows),
        ]
        .spacing(SPACING)
        .width(Length::Fill)
        .into()
    }
}

impl Default for SetupStorage<'_> {
    fn default() -> Self {
        Self::new()
    }
}
