// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game`: not ported yet.
//!
//! **Composition is still owed**: the modules below are ported, but `view` does
//! not assemble them yet, so this screen still draws its placeholder.
//!
//! The port covers game-screen.slint, game/*.slint (7 files). Until then this screen draws the list of what it
//! owes, so a half-migrated build says which part is half-migrated instead of
//! showing an empty window. `tools/check-iced-parity.py` counts the same files.

#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod audio_visualizer;
#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod footer;
#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod instance_list_dropdown;
#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod instance_list_tool_bar;
#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod instance_summary;
#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod instances_list;
#[allow(dead_code)] // awaiting composition in GameScreen::view
pub mod quick_join;

use conic_iced_ui::ContainerClass;
use iced::widget::{column, container, text};
use iced::{Element, Length, Task};

use crate::iced_frontend::app::Message as AppMessage;
use crate::iced_frontend::shared::Shared;

/// This screen's messages. Empty until its port starts; the shell routes
/// `AppMessage::Game` here.
#[derive(Debug, Clone)]
pub enum Message {}

pub struct GameScreen {
    /// The `.slint` files this screen still owes, one line each.
    missing: &'static [&'static str],
}

impl GameScreen {
    pub fn new(_shared: &Shared) -> Self {
        Self { missing: &[] }
    }

    pub fn update(&mut self, _message: Message, _shared: &mut Shared) -> Task<AppMessage> {
        Task::none()
    }

    pub fn view(&self, shared: &Shared) -> Element<'_, AppMessage> {
        let tokens = shared.tokens;

        let lines: Vec<Element<'_, Message>> = self
            .missing
            .iter()
            .map(|file| text(*file).size(11).into())
            .collect();

        let body: Element<'_, Message> = container(column(lines).spacing(2))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(12)
            .style(move |_| tokens.container(ContainerClass::Transparent))
            .into();

        body.map(AppMessage::Game)
    }
}
