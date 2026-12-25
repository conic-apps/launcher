use super::*;
use iced::Task;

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
}
