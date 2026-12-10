// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use conic_iced_ui::Tokens;
use iced::widget::column;
use iced::{Element, Task, Theme};

use super::screens::{self, Screens};
use super::shared::Shared;
use super::window::title_bar::{self, TitleBar};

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
    title_bar: TitleBar,
    screens: Screens,
}

/// The shell's messages: its own navigation, and each screen's.
///
/// `Navigate`/`Escape` are `Navigation`'s two actions; the ports of the screens
/// are what will publish them, and `tools/check-iced-parity.py` counts those
/// screens as missing until they do.
#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    Escape,
    /// The window chrome's own, which `window/title-bar.slint` raised.
    TitleBar(title_bar::Message),
    Game(screens::game::Message),
    Launch(screens::launch::Message),
    Setup(screens::setup::Message),
}

impl App {
    pub fn new(tokens: Tokens) -> Self {
        let shared = Shared::new(tokens);
        let title_bar = TitleBar::new();
        let screens = Screens::new(&shared);

        Self {
            shared,
            title_bar,
            screens,
        }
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
            // The bar's own presses on its platform controls are window
            // operations, which iced runs against the window it is given.
            Message::TitleBar(title_bar::Message::Minimize) => {
                iced::window::latest().and_then(|id| iced::window::minimize(id, true))
            }
            Message::TitleBar(title_bar::Message::ToggleMaximize) => {
                iced::window::latest().and_then(iced::window::toggle_maximize)
            }
            Message::TitleBar(title_bar::Message::Close) => {
                iced::window::latest().and_then(iced::window::close)
            }
            Message::TitleBar(inner) => {
                let inner = inner.clone();

                self.title_bar.update(inner, &mut self.shared)
            }
            Message::Game(_) | Message::Launch(_) | Message::Setup(_) => {
                self.screens.update(message, &mut self.shared)
            }
        }
    }

    /// `app.slint`: the title bar over the screen stack, both inside the window's
    /// own background.
    pub fn view(&self) -> Element<'_, Message> {
        let background = super::window::WindowBackground::new(
            self.shared.tokens,
            super::window::BackgroundData::default(),
        )
        .view()
        .map(|()| Message::Escape);

        let content: Element<'_, Message> = column![
            self.title_bar.view(&self.shared),
            self.screens.view(&self.shared),
        ]
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        iced::widget::stack![background, content].into()
    }
}
