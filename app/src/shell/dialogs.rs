use super::*;
use iced::Task;
impl App {
    pub(super) fn crash_message(
        &mut self,
        inner: crate::overlays::crash::controller::Message,
    ) -> Task<Message> {
        self.overlays
            .crash
            .update(inner)
            .map(|inner| Message::Overlays(OverlayMessage::Crash(inner)))
    }

    pub(super) fn dialogs_message(
        &mut self,
        inner: crate::overlays::dialogs::controller::Message,
    ) -> Task<Message> {
        let deleted = matches!(
            &inner,
            crate::overlays::dialogs::controller::Message::InstanceDeleted(Ok(()))
        );
        let stop_task = match &inner {
            crate::overlays::dialogs::controller::Message::StopTask(id) => Some(*id),
            _ => None,
        };
        let save_deleted = matches!(
            &inner,
            crate::overlays::dialogs::controller::Message::SaveDeleted(Ok(()))
        );
        let task = self
            .overlays
            .dialogs
            .update(inner, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)));
        if let Some(id) = stop_task {
            self.centre.cancel_now(id);
        }

        let mut follow = Vec::new();
        if deleted {
            follow.push(self.reload_instances());
        }
        if save_deleted {
            let instance = self.overlays.content.current_instance().to_owned();
            let mut content = std::mem::take(&mut self.overlays.content);
            let refresh =
                content.refresh(&instance, crate::overlays::content::controller::Grid::Saves);
            self.overlays.content = content;
            follow.push(refresh.map(|inner| Message::Overlays(OverlayMessage::Content(inner))));
            self.screens.game_shell.quick_join_for = None;
            follow.push(self.refresh_quick_join());
        }

        if follow.is_empty() {
            task
        } else {
            follow.push(task);
            Task::batch(follow)
        }
    }

    pub(super) fn dialog_confirm(&mut self) -> Task<Message> {
        self.overlays
            .dialogs
            .confirm_current(&mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(super) fn dialog_shortcut(&mut self, index: usize) -> Task<Message> {
        self.overlays
            .dialogs
            .shortcut(index, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(super) fn dialog_leave_settled(&mut self, generation: u64) -> Task<Message> {
        self.overlays.dialogs.settle_leave(generation);

        Task::none()
    }

    pub(super) fn open_delete_instance(
        &mut self,
        instance: Option<Box<instance::Instance>>,
    ) -> Task<Message> {
        match instance {
            Some(instance) => self
                .overlays
                .dialogs
                .open_delete_instance(&mut self.shared, &instance)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner))),
            None => Task::none(),
        }
    }
}
