use super::*;
use iced::Task;

impl Screens {
    /// `Navigation.navigate`.
    pub(crate) fn navigate(&mut self, screen: Screen, cx: &mut ScreenContext<'_>) -> Task<Message> {
        cx.shared.navigation.navigate(screen);

        Task::none()
    }

    /// The start hold elapsed; the outgoing screen begins its exit.
    pub(crate) fn swap_running(&mut self, cx: &mut ScreenContext<'_>) -> Task<Message> {
        cx.shared.navigation.stage = crate::shared::TransitionStage::Running;

        Task::none()
    }

    /// The swap's exit finished; the outgoing screen unmounts.
    pub(crate) fn settled(&mut self, cx: &mut ScreenContext<'_>) -> Task<Message> {
        cx.shared.navigation.leaving = None;
        cx.shared.navigation.stage = crate::shared::TransitionStage::Idle;
        self.leaving = None;

        Task::none()
    }
}

impl Overlays {
    /// `Navigation.escape`: the app-wide shortcut.
    pub(crate) fn escape(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        if cx
            .shared
            .dialogs
            .open
            .is_some_and(crate::overlays::dialogs::controller::is_confirmation)
        {
            return self
                .dialogs
                .cancel_current(cx.shared)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)));
        }

        if self.dropdown.is_open() {
            self.dropdown.close();

            return Task::none();
        }

        if self.account_panels.add_open {
            self.close_account_add(cx);

            return Task::none();
        }

        if self.palette.visible() {
            return self.palette_message(
                crate::overlays::command_palette::controller::Message::Escape,
                cx,
            );
        }

        let close_content = if self.content_open {
            self.content_message(crate::overlays::content::controller::Message::Close, cx)
        } else {
            Task::none()
        };

        cx.shared.navigation.escape();

        close_content
    }
}

impl App {
    /// Answers a screen change, whether it came through [`crate::screens::Message::Navigate`],
    /// Escape, or a controller that wrote `Shared::navigation` itself.
    ///
    /// The swap's timers, the outgoing slot, the launched game's refresh and the
    /// game-screen intro all belong to the shell, so they follow the screen that
    /// actually changed rather than whichever call site asked for it.
    pub(crate) fn reconcile_navigation(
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
            tasks.push(self.screens.reload_instances());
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
                tasks.push(self.screens.push_setup_reminder(&mut self.services));
            }
            if to == Screen::Setup {
                let data = self.screens.setup_binding.data(&self.shared);
                self.screens.setup.restart(data);
            } else {
                self.screens.sync_setup_screen(&self.shared);
            }
        }

        if to != Screen::Game && self.overlays.content_open {
            let mut cx = OverlayContext {
                shared: &mut self.shared,
                screens: &mut self.screens,
                services: &mut self.services,
            };
            tasks.push(self.overlays.content_message(
                crate::overlays::content::controller::Message::Close,
                &mut cx,
            ));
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

    /// A terminate request asks before quitting when a task is running.
    pub(crate) fn quit_requested(&mut self) -> Task<Message> {
        if self.shared.tasks.running() {
            self.shared.dialogs.confirm_quit();

            Task::none()
        } else {
            iced::exit()
        }
    }
}
