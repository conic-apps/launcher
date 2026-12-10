// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use conic_iced_ui::{ContainerClass, Tokens};

use super::shared::Shared;
use iced::widget::{column, container, text};
use iced::{Element, Length, Theme};

/// The screens `globals/navigation.slint` names, and the only values
/// `Navigation.current-screen` ever holds.
///
/// Nothing publishes a navigation yet — the screen that would (the game screen's
/// list) is not ported, and `tools/check-iced-parity.py` counts it as missing.
/// The enum carries all three values anyway so the shell does not have to be
/// reshaped when the screens land.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    Setup,
    #[default]
    Game,
    Launch,
}

impl Screen {
    /// The name `Navigation.navigate` takes.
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
    screen: Screen,
}

/// `Navigation`'s two actions, as messages. Nothing sends them yet; see [`Screen`].
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    Escape,
}

impl App {
    pub fn new(tokens: Tokens) -> Self {
        let shared = Shared::new(tokens);

        Self {
            screen: shared.navigation.current,
            shared,
        }
    }

    pub fn title(&self) -> String {
        "Conic Launcher".to_owned()
    }

    pub fn theme(&self) -> Theme {
        self.shared.tokens.theme()
    }

    #[allow(dead_code)]
    pub fn update(&mut self, message: Message) {
        match message {
            // `Navigation.navigate`: leaving `launch` keeps the previous screen.
            Message::Navigate(screen) => {
                self.shared.navigation.navigate(screen);
                self.screen = self.shared.navigation.current;
            }
            // `Navigation.escape` is the app-wide shortcut; the screens decide
            // what it closes once they exist.
            Message::Escape => {
                self.shared.navigation.navigate(Screen::Game);
                self.screen = self.shared.navigation.current;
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
            .style(move |_| tokens.container(ContainerClass::Transparent));

        let title_bar = container(title_bar).style(move |_| {
            let mut style = tokens.container(ContainerClass::Transparent);
            style.background = Some(tokens.titlebar_background.into());
            style
        });

        // `screens/screens.slint` is the dispatcher: the window body is whatever
        // the current screen draws. The three screens are the next wave, so the
        // body names the one that is missing instead of drawing nothing.
        let body = container(column![
            text(self.screen.name()).size(13),
            text("screen not ported yet").size(11),
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| tokens.container(ContainerClass::Panel));

        column![title_bar, body].into()
    }
}
