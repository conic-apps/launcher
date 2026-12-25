// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The window-level key shortcuts, which belong to no screen or overlay.

use super::controller::Message;
use iced::Subscription;
use iced::keyboard::Key;

pub fn subscription() -> Subscription<Message> {
    iced::keyboard::listen().filter_map(|event| {
        let iced::keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
            return None;
        };

        if !modifiers.command() {
            return None;
        }

        match key.as_ref() {
            Key::Character("w" | "W" | "q" | "Q") => Some(Message::QuitRequested),
            _ => None,
        }
    })
}
