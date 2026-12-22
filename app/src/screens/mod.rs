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
//! A screen playing its exit stays mounted while `leaving-screen` is set, which is
//! why the dispatcher checks a disjunction rather than `current` alone. Every
//! screen keeps its slot in the stack so its widget state, and therefore its
//! running animation, survives the swap.

pub mod game;
pub mod launch;
pub mod setup;

use iced::widget::Space;
use iced::{Element, Length, Task};

use super::shared::Shared;
use super::shell::{Message, Screen};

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

    pub fn update(
        &mut self,
        message: Message,
        shared: &mut Shared,
        dropdown: &mut crate::overlays::dropdown_overlay::Dropdown,
    ) -> Task<Message> {
        match message {
            Message::Game(inner) => self.game.update(inner, shared, dropdown),
            Message::Launch(inner) => self.launch.update(inner, shared),
            Message::Setup(inner) => self.setup.update(inner, shared),
            _ => Task::none(),
        }
    }

    pub fn view<'v>(
        &'v self,
        shared: &'v Shared,
        dropdown: &crate::overlays::dropdown_overlay::Dropdown,
    ) -> Element<'v, Message> {
        // The three slots keep their child trees across every swap, so an
        // outgoing screen's animation is the one that was already running and
        // the arriving screen does not restart when the swap settles. Declaration
        // order is the draw order: Setup below Game below Launch, which is the
        // order the `.slint` uses. Launch has no exit and is only mounted while
        // current, as in the `.slint`.
        let current = shared.navigation.current;
        let leaving = self.leaving;
        let slot = |screen: Screen| -> Element<'_, Message> {
            if active(screen, current, leaving) {
                self.screen(screen, shared, dropdown)
            } else {
                Space::new().into()
            }
        };

        let setup = slot(Screen::Setup);
        let game = slot(Screen::Game);
        let launch = slot(Screen::Launch);

        iced::widget::stack![setup, game, launch]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn screen<'v>(
        &'v self,
        screen: Screen,
        shared: &'v Shared,
        dropdown: &crate::overlays::dropdown_overlay::Dropdown,
    ) -> Element<'v, Message> {
        match screen {
            Screen::Game => self.game.view(shared, dropdown),
            Screen::Launch => self.launch.view(shared),
            Screen::Setup => self.setup.view(shared),
        }
    }
}

/// Whether `screen` occupies its slot: current or playing its exit. Launch has
/// no exit, so it is only mounted while current.
fn active(screen: Screen, current: Screen, leaving: Option<Screen>) -> bool {
    match screen {
        Screen::Launch => current == Screen::Launch,
        _ => current == screen || leaving == Some(screen),
    }
}

#[cfg(test)]
mod tests {
    use super::{Screen, active};

    #[test]
    fn a_leaving_screen_stays_mounted_but_launch_does_not() {
        assert!(active(Screen::Game, Screen::Launch, Some(Screen::Game)));
        assert!(active(Screen::Setup, Screen::Game, Some(Screen::Setup)));
        assert!(!active(Screen::Launch, Screen::Game, Some(Screen::Launch)));
    }

    #[test]
    fn a_current_screen_is_mounted_and_the_rest_are_not() {
        for current in [Screen::Game, Screen::Launch, Screen::Setup] {
            for screen in [Screen::Game, Screen::Launch, Screen::Setup] {
                assert_eq!(active(screen, current, None), screen == current);
            }
        }
    }
}
