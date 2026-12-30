// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use iced::Task;
impl App {
    pub(crate) fn config_changed(&mut self) -> Task<Message> {
        self.overlays.music.config_changed(&mut self.shared);
        let task = self
            .services
            .config
            .changed(&mut self.shared)
            .map(Message::Config);
        self.screens.reproject_quick_join();

        Task::batch([
            task,
            Task::done(Message::Background(
                crate::services::background::Message::SettingsChanged,
            )),
        ])
    }

    pub(crate) fn config_message(
        &mut self,
        inner: crate::services::config::Message,
    ) -> Task<Message> {
        let task = self
            .services
            .config
            .update(inner, &mut self.shared)
            .map(Message::Config);

        Task::batch([
            task,
            Task::done(Message::Background(
                crate::services::background::Message::SettingsChanged,
            )),
        ])
    }
}
