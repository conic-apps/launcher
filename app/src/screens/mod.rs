// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The dispatcher that maps the navigation's screen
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
use iced::{Element, Length, Subscription, Task};

use crate::graphics::widgets::Scrim;

use super::shared::Shared;
use super::shell::Screen;

/// The parts a screen's message handlers can reach outside the screens.
pub(crate) struct ScreenContext<'a> {
    pub(crate) shared: &'a mut Shared,
    pub(crate) overlays: &'a mut crate::overlays::state::Overlays,
    pub(crate) services: &'a mut crate::services::Services,
}

/// The screens' messages: each screen's own, the screen bindings' replies and
/// the instance listings they reload.
#[derive(Clone)]
pub enum Message {
    /// `Navigation.navigate`: switch the screen the shell shows.
    Navigate(Screen),
    Game(game::Message),
    Launch(launch::Message),
    Setup(setup::Message),
    /// The first-run wizard's binding.
    Wizard(setup::controller::Message),
    /// The launch flow's binding.
    LaunchFlow(launch::controller::Message),
    /// The instance read finished: open the launch screen when it produced one.
    OpenLaunch,
    /// A listing that also selects one instance as it lands.
    InstancesSelecting(std::sync::Arc<Vec<instance::Instance>>, String),
    /// The bug listing the game screen's reload produced.
    Instances(std::sync::Arc<Vec<instance::Instance>>),
    /// The quick-join read for one instance came back.
    QuickJoin(std::sync::Arc<(String, crate::screens::game::quick_join_data::QuickJoinView)>),
    /// The screen swap's 16ms start hold elapsed.
    SwapRunning,
    /// The screen swap's 250ms elapsed.
    Settled,
}

pub struct Screens {
    pub game: game::GameScreen,
    pub launch: launch::LaunchScreen,
    pub setup: setup::SetupScreen,
    pub game_binding: game::controller::Game,
    pub game_shell: game::controller::GameShell,
    pub launch_binding: launch::controller::LaunchBinding,
    pub setup_binding: setup::controller::Setup,
    /// The screen being left while a swap plays, kept mounted for its exit.
    pub leaving: Option<Screen>,
}

impl Screens {
    /// One screen message, answered by the screen it belongs to.
    pub(crate) fn route(
        &mut self,
        message: Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<crate::shell::Message> {
        match message {
            Message::Navigate(screen) => self.navigate(screen, cx),
            Message::Game(inner) => self.game_message(inner, cx),
            Message::Launch(inner) => self.launch_screen_message(inner, cx),
            Message::Setup(inner) => self.wizard_message(inner, cx),
            Message::Wizard(inner) => self.setup_binding_message(inner, cx),
            Message::LaunchFlow(inner) => self.launch_flow(inner, cx),
            Message::OpenLaunch => self.open_launch(cx),
            Message::InstancesSelecting(instances, id) => {
                self.instances_selecting(instances, id, cx)
            }
            Message::Instances(instances) => self.instances_landed(instances, cx),
            Message::QuickJoin(read) => self.quick_join_loaded(read, cx),
            Message::SwapRunning => self.swap_running(cx),
            Message::Settled => self.settled(cx),
        }
    }

    pub fn subscription(
        &self,
        shared: &Shared,
        command_palette_open: bool,
    ) -> Subscription<Message> {
        let game_active = shared.navigation.current == Screen::Game;

        Subscription::batch([
            iced::keyboard::listen()
                .with((game_active, command_palette_open))
                .filter_map(|((game_active, command_palette_open), event)| {
                    screen_key(game_active, command_palette_open, event)
                }),
            setup::reopen_subscription(),
        ])
    }

    pub fn new(shared: &Shared) -> Self {
        Self {
            game: game::GameScreen::new(shared),
            launch: launch::LaunchScreen::new(shared),
            setup: setup::SetupScreen::new(shared),
            game_binding: game::controller::Game::new(),
            game_shell: game::controller::GameShell::new(),
            launch_binding: launch::controller::LaunchBinding::new(),
            setup_binding: setup::controller::Setup::new(),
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

    /// The screen stack, with `screen_shadow` mounting its scrim over the slots.
    pub fn view<'v>(
        &'v self,
        shared: &'v Shared,
        dropdown: &crate::overlays::dropdown_overlay::Dropdown,
        screen_shadow: bool,
    ) -> Element<'v, Message> {
        // The three slots keep their child trees across every swap, so an
        // outgoing screen's animation is the one that was already running and
        // the arriving screen does not restart when the swap settles. Declaration
        // order is the draw order: Setup below Game below Launch. Launch has no exit
        // and is only mounted while current.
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

        iced::widget::stack![
            setup,
            game,
            launch,
            Element::from(Scrim::new().wanted(screen_shadow))
        ]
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

/// The screen-owned keys: the game screen's up and down list navigation.
fn screen_key(
    game_active: bool,
    command_palette_open: bool,
    event: iced::keyboard::Event,
) -> Option<Message> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    if !game_active || command_palette_open {
        return None;
    }

    let iced::keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };

    if modifiers.command() || modifiers.control() || modifiers.alt() {
        return None;
    }

    match key.as_ref() {
        Key::Named(Named::ArrowUp) => Some(Message::Game(game::Message::MoveSelection(-1))),
        Key::Named(Named::ArrowDown) => Some(Message::Game(game::Message::MoveSelection(1))),
        _ => None,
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

use crate::shell::Message as ShellMessage;

impl Screens {
    /// `Navigation.navigate`.
    pub(crate) fn navigate(
        &mut self,
        screen: Screen,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        cx.shared.navigation.navigate(screen);

        Task::none()
    }

    /// The start hold elapsed; the outgoing screen begins its exit.
    pub(crate) fn swap_running(&mut self, cx: &mut ScreenContext<'_>) -> Task<ShellMessage> {
        cx.shared.navigation.stage = crate::shared::TransitionStage::Running;

        Task::none()
    }

    /// The swap's exit finished; the outgoing screen unmounts.
    pub(crate) fn settled(&mut self, cx: &mut ScreenContext<'_>) -> Task<ShellMessage> {
        cx.shared.navigation.leaving = None;
        cx.shared.navigation.stage = crate::shared::TransitionStage::Idle;
        self.leaving = None;

        Task::none()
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
