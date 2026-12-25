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

        crate::screens::game::install::start(
            &self.centre,
            crate::usecases::install::settings(&self.shared.config),
            instance,
        );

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
                let mut content = std::mem::take(&mut self.overlays.content);
                let panel = crate::overlays::content::controller::Panel::from_key(&kind)
                    .map(|panel| panel.key())
                    .unwrap_or(&kind);
                let open = content.open_task_target(
                    &mut self.shared,
                    &instance_id,
                    &kind,
                    &platform,
                    &project_id,
                );
                self.overlays.content = content;
                self.overlays.content_open = true;

                Task::batch([
                    select,
                    open.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    App::reset_content_scroll(panel),
                ])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let select = self.select_task_instance(&instance_id);

                Task::batch([select, Task::done(Message::Navigate(Screen::Game))])
            }
            shared::task::TaskTarget::MultiplayerLibrary => self
                .overlays
                .multiplayer
                .open()
                .map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner))),
            shared::task::TaskTarget::None => Task::none(),
        }
    }

    /// Makes a task target's instance current, re-reading the listing when it
    /// has not landed yet.
    pub(super) fn select_task_instance(&mut self, instance_id: &str) -> Task<Message> {
        let listed = self
            .screens
            .game_binding
            .list
            .instances()
            .iter()
            .any(|instance| instance.id == instance_id);

        if listed {
            self.screens.game_binding.list.select(instance_id);
            self.screens.game_binding.list.center();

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
                self.overlays
                    .dialogs
                    .raise_cancel_task(&mut self.shared, id);
            }
            crate::usecases::tasks::CancelDecision::Unknown => {}
        }

        Task::none()
    }

    /// One event off the centre, and the follow-ups it triggers.
    pub(super) fn tasks_event(&mut self, event: shared::task::TaskEvent) -> Task<Message> {
        use shared::task::{TaskEvent, TaskOutcome, TaskTarget};

        let removed = matches!(&event, TaskEvent::Removed { .. });
        let completed = match &event {
            TaskEvent::Removed {
                id,
                outcome: TaskOutcome::Completed,
            } => self.tasks.activate(u64::try_from(*id).unwrap_or_default()),
            _ => None,
        };
        self.tasks.apply(&mut self.shared, false, event);

        let mut follow = Vec::new();
        if self.screens.launch_binding.phase() == crate::screens::launch::controller::Phase::Waiting
        {
            follow.push(Task::done(Message::Screens(ScreenMessage::LaunchFlow(
                crate::screens::launch::controller::Message::TryStart,
            ))));
        }
        if removed {
            follow.push(self.reload_instances());
        }
        if let Some(TaskTarget::Content {
            instance_id, kind, ..
        }) = completed
        {
            let content = crate::usecases::content::RemoteKind::from_key(&kind);
            follow.push(self.reload_content_kind(&instance_id, content));
            let mut content_state = std::mem::take(&mut self.overlays.content);
            let refresh = content_state.refresh_installed();
            self.overlays.content = content_state;
            follow.push(refresh.map(|inner| Message::Overlays(OverlayMessage::Content(inner))));
        }

        Task::batch(follow)
    }

    pub(super) fn task_notice(&mut self, target: shared::task::TaskTarget) -> Task<Message> {
        self.activate_task_target(target)
    }
}
