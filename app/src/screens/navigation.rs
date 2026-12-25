// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The navigation destinations: the screen the app shows, the swap between them
//! and the work each change carries.

use std::time::Duration;

use iced::Task;

use crate::overlays::state::{OverlayContext, Overlays};
use crate::services::Services;
use crate::shared::Shared;
use crate::shell::Message as ShellMessage;

use super::{Message, ScreenContext, Screens};

/// The screens the shell navigates between.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    Setup,
    #[default]
    Game,
    Launch,
}

/// The navigation state.
#[derive(Debug, Clone, Default)]
pub struct Navigation {
    pub current: Screen,
    /// The screen being left while a swap plays; `None` at rest.
    pub leaving: Option<Screen>,
    /// Whether the in-flight move is a `back`, for the directional animations.
    pub back: bool,
    /// `transition-stage`: `"starting"` holds a screen at its start values for one
    /// frame, `"running"` plays the swap, `"idle"` is at rest.
    pub stage: TransitionStage,
}

impl Navigation {
    /// `navigate`: leaving `launch` keeps `previous` alone, so back returns to
    /// wherever the launch was started from.
    pub fn navigate(&mut self, screen: Screen) {
        if self.current == screen {
            return;
        }

        self.leaving = Some(self.current);
        self.back = false;
        self.current = screen;
        self.stage = TransitionStage::Starting;
    }

    /// `escape`: back to the game screen when no transient surface wants the key.
    pub fn escape(&mut self) {
        // Set after `navigate`, which clears it: the flag describes the move it
        // just made.
        self.navigate(Screen::Game);
        self.back = self.leaving.is_some();
    }
}

/// `Navigation.transition-stage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransitionStage {
    /// `"starting"`: the arriving screen is at its start values and has not moved.
    Starting,
    /// `"running"`: the swap is playing.
    Running,
    /// `"idle"`: at rest, and a screen that is only kept mounted may unmount.
    #[default]
    Idle,
}

/// The two beats after a navigation: a 16ms frame so the arriving screen is drawn
/// once at its start, then the 250ms the exit is allowed.
pub const SETTLE: Duration = Duration::from_millis(16);
/// …and the second.
pub const SWAP: Duration = Duration::from_millis(250);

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
        cx.shared.navigation.stage = TransitionStage::Running;

        Task::none()
    }

    /// The swap's exit finished; the outgoing screen unmounts.
    pub(crate) fn settled(&mut self, cx: &mut ScreenContext<'_>) -> Task<ShellMessage> {
        cx.shared.navigation.leaving = None;
        cx.shared.navigation.stage = TransitionStage::Idle;
        self.leaving = None;

        Task::none()
    }

    /// Answers a screen change, whether it came through [`Message::Navigate`],
    /// Escape, or a controller that wrote `Shared::navigation` itself.
    ///
    /// The swap's timers, the outgoing slot, the launched game's refresh and the
    /// game-screen intro all belong to the shell, so they follow the screen that
    /// actually changed rather than whichever call site asked for it.
    pub(crate) fn reconcile_navigation(
        &mut self,
        shared: &mut Shared,
        overlays: &mut Overlays,
        services: &mut Services,
        before: &Navigation,
    ) -> Task<ShellMessage> {
        let from = before.current;
        let to = shared.navigation.current;

        if from == to {
            return Task::none();
        }

        if to != Screen::Game && overlays.settings.is_open() {
            overlays.settings.close();
        }

        self.leaving = shared.navigation.leaving;

        let mut tasks = Vec::new();

        if from == Screen::Launch {
            if self.launch_binding.cancel(&mut *shared) {
                log::info!(
                    target: "launch",
                    "the launch screen was left; the launch was cancelled"
                );
            }
            if shared.dialogs.open == Some(crate::shared::Dialog::LaunchErrors) {
                shared.dialogs.close();
            }
            tasks.push(self.reload_instances());
        }

        if to == Screen::Game {
            self.game_binding.restart_intro();
        }

        if from == Screen::Setup || to == Screen::Setup {
            if let Some(message) = self.setup_binding.screen_changed(from, to)
                && matches!(
                    message,
                    crate::screens::setup::controller::Message::Abandoned
                )
            {
                tasks.push(self.push_setup_reminder(services));
            }
            if to == Screen::Setup {
                let data = self.setup_binding.data(&*shared);
                self.setup.restart(data);
            } else {
                self.sync_setup_screen(&*shared);
            }
        }

        if to != Screen::Game && overlays.content_open {
            let mut cx = OverlayContext {
                shared: &mut *shared,
                screens: self,
                services: &mut *services,
            };
            tasks.push(overlays.content_message(
                crate::overlays::content::controller::Message::Close,
                &mut cx,
            ));
        }

        // The arriving screen is held one 16ms frame at its start values, then the
        // outgoing screen plays its exit over the 250ms it is allowed before it is
        // unmounted.
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(SETTLE).await;
            },
            |()| ShellMessage::Screens(Message::SwapRunning),
        ));
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(SETTLE + SWAP).await;
            },
            |()| ShellMessage::Screens(Message::Settled),
        ));

        Task::batch(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::{Navigation, Screen, TransitionStage};

    #[test]
    fn navigating_marks_a_starting_swap_and_remembers_the_one_being_left() {
        let mut navigation = Navigation {
            current: Screen::Setup,
            ..Navigation::default()
        };

        navigation.navigate(Screen::Game);

        assert_eq!(navigation.current, Screen::Game);
        assert_eq!(navigation.leaving, Some(Screen::Setup));
        assert_eq!(navigation.stage, TransitionStage::Starting);
    }

    #[test]
    fn navigating_to_the_screen_already_shown_leaves_the_swap_alone() {
        let mut navigation = Navigation::default();
        navigation.navigate(Screen::Game);

        assert_eq!(navigation.leaving, None);
        assert_eq!(navigation.stage, TransitionStage::Idle);
    }

    #[test]
    fn escape_returns_home_and_marks_the_move_as_a_back() {
        let mut navigation = Navigation {
            current: Screen::Launch,
            ..Navigation::default()
        };

        navigation.escape();

        assert_eq!(navigation.current, Screen::Game);
        assert!(navigation.back);
    }
}
