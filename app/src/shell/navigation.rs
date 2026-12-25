use super::*;
use iced::Task;

impl App {
    /// Answers a screen change, whether it came through [`Message::Navigate`],
    /// Escape, or a controller that wrote `Shared::navigation` itself.
    ///
    /// The swap's timers, the outgoing slot, the launched game's refresh and the
    /// game-screen intro all belong to the shell, so they follow the screen that
    /// actually changed rather than whichever call site asked for it.
    pub(super) fn reconcile_navigation(
        &mut self,
        before: &crate::shared::Navigation,
    ) -> Task<Message> {
        let from = before.current;
        let to = self.shared.navigation.current;

        if from == to {
            return Task::none();
        }

        if to != Screen::Game && self.overlays.settings.is_open() {
            self.overlays.settings.close();
        }

        self.screens.leaving = self.shared.navigation.leaving;

        let mut tasks = Vec::new();

        if from == Screen::Launch {
            if self.screens.launch_binding.cancel(&mut self.shared) {
                log::info!(
                    target: "launch",
                    "the launch screen was left; the launch was cancelled"
                );
            }
            if self.shared.dialogs.open == Some(crate::shared::Dialog::LaunchErrors) {
                self.shared.dialogs.close();
            }
            tasks.push(self.reload_instances());
        }

        if to == Screen::Game {
            self.screens.game_binding.restart_intro();
        }

        if from == Screen::Setup || to == Screen::Setup {
            if let Some(message) = self.screens.setup_binding.screen_changed(from, to)
                && matches!(
                    message,
                    crate::screens::setup::controller::Message::Abandoned
                )
            {
                tasks.push(self.push_setup_reminder());
            }
            if to == Screen::Setup {
                let data = self.screens.setup_binding.data(&self.shared);
                self.screens.setup.restart(data);
            } else {
                self.sync_setup_screen();
            }
        }

        if to != Screen::Game && self.overlays.content_open {
            let close = self.content_message(crate::overlays::content::controller::Message::Close);
            tasks.push(close);
        }

        // The arriving screen is held one 16ms frame at its start values, then the
        // outgoing screen plays its exit over the 250ms it is allowed before it is
        // unmounted.
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(crate::shared::SETTLE).await;
            },
            |()| Message::Screens(ScreenMessage::SwapRunning),
        ));
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(crate::shared::SETTLE + crate::shared::SWAP).await;
            },
            |()| Message::Screens(ScreenMessage::Settled),
        ));

        Task::batch(tasks)
    }

    /// `Navigation.navigate`.
    pub(super) fn navigate(&mut self, screen: Screen) -> Task<Message> {
        self.shared.navigation.navigate(screen);

        Task::none()
    }

    /// The start hold elapsed; the outgoing screen begins its exit.
    pub(super) fn swap_running(&mut self) -> Task<Message> {
        self.shared.navigation.stage = crate::shared::TransitionStage::Running;

        Task::none()
    }

    /// The swap's exit finished; the outgoing screen unmounts.
    pub(super) fn settled(&mut self) -> Task<Message> {
        self.shared.navigation.leaving = None;
        self.shared.navigation.stage = crate::shared::TransitionStage::Idle;
        self.screens.leaving = None;

        Task::none()
    }

    /// `Navigation.escape`: the app-wide shortcut.
    pub(super) fn escape(&mut self) -> Task<Message> {
        if self
            .shared
            .dialogs
            .open
            .is_some_and(crate::overlays::dialogs::controller::is_confirmation)
        {
            return self
                .overlays
                .dialogs
                .cancel_current(&mut self.shared)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)));
        }

        if self.overlays.dropdown.is_open() {
            self.overlays.dropdown.close();

            return Task::none();
        }

        if self.overlays.account_panels.add_open {
            self.close_account_add();

            return Task::none();
        }

        if self.overlays.palette.visible() {
            return self
                .palette_message(crate::overlays::command_palette::controller::Message::Escape);
        }

        let close_content = if self.overlays.content_open {
            self.content_message(crate::overlays::content::controller::Message::Close)
        } else {
            Task::none()
        };

        self.shared.navigation.escape();

        close_content
    }

    /// `move-selection`: Up and Down walk the instance list.
    pub(super) fn move_selection(&mut self, delta: i32) -> Task<Message> {
        if self.shared.navigation.current != Screen::Game || self.overlays.palette.visible() {
            return Task::none();
        }

        Task::done(Message::Screens(ScreenMessage::Game(
            screens::game::Message::MoveSelection(delta),
        )))
    }

    /// A terminate request asks before quitting when a task is running.
    pub(super) fn quit_requested(&mut self) -> Task<Message> {
        if self.shared.tasks.running() {
            self.shared.dialogs.confirm_quit();

            Task::none()
        } else {
            iced::exit()
        }
    }
}
