use super::*;
use iced::Task;

impl Overlays {
    /// Queues the installer for `instance` through the task centre.
    pub(crate) fn start_install(
        &mut self,
        instance: instance::Instance,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let id = instance.id.clone();
        if cx
            .services
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &id)
            .is_some()
        {
            return Task::none();
        }

        crate::screens::game::install::start(
            &cx.services.centre,
            crate::usecases::install::settings(&cx.shared.config),
            instance,
        );

        Task::none()
    }

    /// Opens what a finished or running task's card points at.
    pub(crate) fn activate_task_target(
        &mut self,
        target: shared::task::TaskTarget,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        cx.services.notifications.close();

        match target {
            shared::task::TaskTarget::Content {
                instance_id,
                kind,
                platform,
                project_id,
            } => {
                let select = cx.screens.select_task_instance(&instance_id);
                let mut content = std::mem::take(&mut self.content);
                let panel = crate::overlays::content::controller::Panel::from_key(&kind)
                    .map(|panel| panel.key())
                    .unwrap_or(&kind);
                let open = content.open_task_target(
                    cx.shared,
                    &instance_id,
                    &kind,
                    &platform,
                    &project_id,
                );
                self.content = content;
                self.content_open = true;

                Task::batch([
                    select,
                    open.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll(panel),
                ])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let select = cx.screens.select_task_instance(&instance_id);

                Task::batch([
                    select,
                    Task::done(Message::Screens(ScreenMessage::Navigate(Screen::Game))),
                ])
            }
            shared::task::TaskTarget::MultiplayerLibrary => self
                .multiplayer
                .open()
                .map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner))),
            shared::task::TaskTarget::None => Task::none(),
        }
    }

    /// Asks the task centre to stop `id`, raising the confirmation after the
    /// centre's grace period.
    pub(crate) fn cancel_task(
        &mut self,
        id: shared::task::TaskId,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        match cx.services.centre.request_cancel(id) {
            crate::usecases::tasks::CancelDecision::Immediate => {
                cx.services.centre.cancel_now(id);
            }
            crate::usecases::tasks::CancelDecision::NeedsConfirm(_) => {
                self.dialogs.raise_cancel_task(cx.shared, id);
            }
            crate::usecases::tasks::CancelDecision::Unknown => {}
        }

        Task::none()
    }
}

impl Screens {
    /// Makes a task target's instance current, re-reading the listing when it
    /// has not landed yet.
    pub(crate) fn select_task_instance(&mut self, instance_id: &str) -> Task<Message> {
        let listed = self
            .game_binding
            .list
            .instances()
            .iter()
            .any(|instance| instance.id == instance_id);

        if listed {
            self.game_binding.list.select(instance_id);
            self.game_binding.list.center();

            Task::batch([self.push_background_instance(), self.refresh_quick_join()])
        } else {
            self.reload_selecting(instance_id.to_owned())
        }
    }
}

impl App {
    /// One event off the centre, and the follow-ups it triggers.
    pub(crate) fn tasks_event(&mut self, event: shared::task::TaskEvent) -> Task<Message> {
        use shared::task::{TaskEvent, TaskOutcome, TaskTarget};

        let removed = matches!(&event, TaskEvent::Removed { .. });
        let completed = match &event {
            TaskEvent::Removed {
                id,
                outcome: TaskOutcome::Completed,
            } => self
                .services
                .tasks
                .activate(u64::try_from(*id).unwrap_or_default()),
            _ => None,
        };
        self.services.tasks.apply(&mut self.shared, false, event);

        let mut follow = Vec::new();
        if self.screens.launch_binding.phase() == crate::screens::launch::controller::Phase::Waiting
        {
            follow.push(Task::done(Message::Screens(ScreenMessage::LaunchFlow(
                crate::screens::launch::controller::Message::TryStart,
            ))));
        }
        if removed {
            follow.push(self.screens.reload_instances());
        }
        if let Some(TaskTarget::Content {
            instance_id, kind, ..
        }) = completed
        {
            let content = crate::usecases::content::RemoteKind::from_key(&kind);
            let mut content_state = std::mem::take(&mut self.overlays.content);
            let refresh = content_state.refresh_installed();
            self.overlays.content = content_state;
            follow.push(refresh.map(|inner| Message::Overlays(OverlayMessage::Content(inner))));
            follow.push(self.overlays.reload_content_kind(&instance_id, content));
        }

        Task::batch(follow)
    }

    pub(crate) fn task_notice(&mut self, target: shared::task::TaskTarget) -> Task<Message> {
        let mut cx = OverlayContext {
            shared: &mut self.shared,
            screens: &mut self.screens,
            services: &mut self.services,
        };

        self.overlays.activate_task_target(target, &mut cx)
    }
}
