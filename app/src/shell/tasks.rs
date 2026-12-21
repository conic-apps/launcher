use super::*;
use iced::Task;

impl App {
    /// Queues the installer for `instance` through the task centre.
    pub(super) fn start_install(&mut self, instance: instance::Instance) -> Task<Message> {
        let id = instance.id.clone();
        if self
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &id)
            .is_some()
        {
            return Task::none();
        }

        crate::screens::game::install::start(&self.centre, self.shared.config.clone(), instance);

        Task::none()
    }

    /// Opens what a finished or running task's card points at.
    pub(super) fn activate_task_target(
        &mut self,
        target: shared::task::TaskTarget,
    ) -> Task<Message> {
        self.notifications.close();

        match target {
            shared::task::TaskTarget::Content {
                instance_id,
                kind,
                platform,
                project_id,
            } => {
                let select = self.select_task_instance(&instance_id);
                let mut content = std::mem::take(&mut self.content);
                let open = content.open_task_target(
                    &mut self.shared,
                    &instance_id,
                    &kind,
                    &platform,
                    &project_id,
                );
                self.content = content;
                self.content_open = true;

                Task::batch([select, open.map(Message::Content)])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let select = self.select_task_instance(&instance_id);

                Task::batch([select, Task::done(Message::Navigate(Screen::Game))])
            }
            shared::task::TaskTarget::MultiplayerLibrary => {
                self.multiplayer.open().map(Message::Multiplayer)
            }
            shared::task::TaskTarget::None => Task::none(),
        }
    }

    /// Makes a task target's instance current, re-reading the listing when it
    /// has not landed yet.
    pub(super) fn select_task_instance(&mut self, instance_id: &str) -> Task<Message> {
        let listed = self
            .game
            .list
            .instances()
            .iter()
            .any(|instance| instance.id == instance_id);

        if listed {
            self.game.list.select(instance_id);
            self.game.list.center();

            Task::batch([self.push_background_instance(), self.refresh_quick_join()])
        } else {
            self.reload_selecting(instance_id.to_owned())
        }
    }

    /// Asks the task centre to stop `id`, raising the confirmation after the
    /// centre's grace period.
    pub(super) fn cancel_task(&mut self, id: shared::task::TaskId) -> Task<Message> {
        match self.centre.request_cancel(id) {
            crate::usecases::tasks::CancelDecision::Immediate => {
                self.centre.cancel_now(id);
            }
            crate::usecases::tasks::CancelDecision::NeedsConfirm(_) => {
                self.dialogs.raise_cancel_task(&mut self.shared, id);
            }
            crate::usecases::tasks::CancelDecision::Unknown => {}
        }

        Task::none()
    }

    /// One event off the centre, and the follow-ups it triggers.
    pub(super) fn tasks_event(&mut self, event: shared::task::TaskEvent) -> Task<Message> {
        let removed = matches!(&event, shared::task::TaskEvent::Removed { .. });
        self.tasks.apply(&mut self.shared, false, event);

        let mut follow = Vec::new();
        if self.launch.phase() == crate::screens::launch::controller::Phase::Waiting {
            follow.push(Task::done(Message::LaunchFlow(
                crate::screens::launch::controller::Message::TryStart,
            )));
        }
        if removed {
            follow.push(self.reload_instances());
        }

        Task::batch(follow)
    }

    pub(super) fn task_notice(&mut self, target: shared::task::TaskTarget) -> Task<Message> {
        self.activate_task_target(target)
    }
}
