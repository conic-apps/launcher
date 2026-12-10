// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use conic_iced_ui::{ContainerClass, Tokens};
use iced::widget::{column, container, text};
use iced::{Element, Length, Task, Theme};

use super::screens::{self, Screens};
use super::shared::Shared;

/// The screens `globals/navigation.slint` names, and the only values
/// `Navigation.current-screen` ever holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    Setup,
    #[default]
    Game,
    Launch,
}

impl Screen {
    /// The name `Navigation.navigate` takes. Unused until a screen or the
    /// settings surface publishes a navigation.
    #[allow(dead_code)]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Game => "game",
            Self::Launch => "launch",
        }
    }

    #[allow(dead_code)]
    pub fn from_name(name: &str) -> Self {
        match name {
            "setup" => Self::Setup,
            "launch" => Self::Launch,
            _ => Self::Game,
        }
    }
}

pub struct App {
    shared: Shared,
    screens: Screens,
}

/// The shell's messages: its own navigation, and each screen's.
///
/// `Navigate`/`Escape` are `Navigation`'s two actions; the ports of the screens
/// are what will publish them, and `tools/check-iced-parity.py` counts those
/// screens as missing until they do.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    Escape,
    Game(screens::game::Message),
    Launch(screens::launch::Message),
    Setup(screens::setup::Message),
}

impl App {
    pub fn new(tokens: Tokens) -> Self {
        let shared = Shared::new(tokens);
        let screens = Screens::new(&shared);

        Self { shared, screens }
    }

    pub fn title(&self) -> String {
        "Conic Launcher".to_owned()
    }

    pub fn theme(&self) -> Theme {
        self.shared.tokens.theme()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match &message {
            // `Navigation.navigate`: leaving `launch` keeps the previous screen,
            // so back returns to wherever the launch was started from.
            Message::Navigate(screen) => {
                let screen = *screen;
                self.shared.navigation.navigate(screen);
                self.screens.leaving = self.shared.navigation.leaving;

                Task::none()
            }
            // `Navigation.escape` is the app-wide shortcut; the screens decide
            // what it closes once they exist.
            Message::Escape => {
                self.shared.navigation.navigate(Screen::Game);
                self.screens.leaving = self.shared.navigation.leaving;

                Task::none()
            }
            Message::Game(_) | Message::Launch(_) | Message::Setup(_) => {
                self.screens.update(message, &mut self.shared)
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let tokens = self.shared.tokens;

        // `app.slint` gives the title bar 44px of `Theme.titlebar-background`,
        // and the body sits under it.
        let title_bar = container(text("").size(11))
            .width(Length::Fill)
            .height(Length::Fixed(44.0))
            .style(move |_| {
                let mut style = tokens.container(ContainerClass::Transparent);
                style.background = Some(tokens.titlebar_background.into());
                style
            });

        let body = container(self.screens.view(&self.shared))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| tokens.container(ContainerClass::Panel));

        column![title_bar, body].into()
    }
}
