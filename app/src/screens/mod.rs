// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/screens.slint`: the dispatcher that maps the navigation's screen
//! name to a component, and the only thing the shell knows about the screens.
//!
//! Each screen owns its state and its messages. The shell hands a screen
//! `&mut self` plus `&mut Shared` and nothing else, so one screen cannot reach
//! another's state — the compiler refuses it.
//!
//! A screen playing its exit stays mounted while `leaving-screen` is set, which
//! is why the dispatcher checks a disjunction rather than `current` alone.

pub mod game;
pub mod launch;
pub mod setup;

use iced::{Element, Length, Task};

use super::app::{Message, Screen};
use super::shared::Shared;

pub struct Screens {
    pub game: game::GameScreen,
    pub launch: launch::LaunchScreen,
    pub setup: setup::SetupScreen,
    /// The screen being left while a swap plays, kept mounted for its exit.
    pub leaving: Option<Screen>,
}

impl Screens {
    pub fn new(shared: &Shared) -> Self {
        Self {
            game: game::GameScreen::new(shared),
            launch: launch::LaunchScreen::new(shared),
            setup: setup::SetupScreen::new(shared),
            leaving: None,
        }
    }

    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Game(inner) => self.game.update(inner, shared),
            Message::Launch(inner) => self.launch.update(inner, shared),
            Message::Setup(inner) => self.setup.update(inner, shared),
            _ => Task::none(),
        }
    }

    pub fn view<'v>(&'v self, shared: &'v Shared) -> Element<'v, Message> {
        // Two screens are mounted during a swap: the outgoing one below, the
        // incoming one above.
        if let Some(leaving) = self.leaving {
            // The outgoing screen is drawn under the incoming one. `Stack` keeps its
            // children's tree between frames, so the count has to be the same every
            // time: a swap with nothing to leave draws an empty box in that slot.
            let outgoing: Element<'_, Message> = match leaving {
                Screen::Game => self.game.view(shared),
                Screen::Launch => self.launch.view(shared),
                Screen::Setup => self.setup.view(shared),
            };

            return iced::widget::stack![outgoing, self.current(shared)]
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        }

        self.current(shared)
    }

    fn current<'v>(&'v self, shared: &'v Shared) -> Element<'v, Message> {
        match shared.navigation.current {
            Screen::Game => self.game.view(shared),
            Screen::Launch => self.launch.view(shared),
            Screen::Setup => self.setup.view(shared),
        }
    }
}
