// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup`: not ported yet.
//!
//! The port covers setup-screen.slint, setup/*.slint (11 files). Until then this screen draws the list of what it
//! owes, so a half-migrated build says which part is half-migrated instead of
//! showing an empty window. `tools/check-iced-parity.py` counts the same files.

use conic_iced_ui::ContainerClass;
use iced::widget::{column, container, text};
use iced::{Element, Length, Task};

use crate::iced_frontend::app::Message as AppMessage;
use crate::iced_frontend::shared::Shared;

/// This screen's messages. Empty until its port starts; the shell routes
/// `AppMessage::Setup` here.
#[derive(Debug, Clone)]
pub enum Message {}

pub struct SetupScreen {
    /// The `.slint` files this screen still owes, one line each.
    missing: &'static [&'static str],
}

impl SetupScreen {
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

        body.map(AppMessage::Setup)
    }
}
