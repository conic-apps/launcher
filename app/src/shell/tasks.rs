// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use iced::Task;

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
            let content = crate::overlays::content::model::RemoteKind::from_target(kind);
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
