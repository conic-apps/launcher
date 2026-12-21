use super::*;
use iced::Task;
impl App {
    pub(super) fn crash_message(
        &mut self,
        inner: crate::overlays::crash::controller::Message,
    ) -> Task<Message> {
        self.crash
            .update(&mut self.shared, inner)
            .map(Message::Crash)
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
        let task = self
            .dialogs
            .update(inner, &mut self.shared)
            .map(Message::Dialogs);
        if let Some(id) = stop_task {
            self.centre.cancel_now(id);
        }

        if deleted {
            Task::batch([task, self.reload_instances()])
        } else {
            task
        }
    }

    pub(super) fn dialog_confirm(&mut self) -> Task<Message> {
        self.dialogs
            .confirm_current(&mut self.shared)
            .map(Message::Dialogs)
    }

    pub(super) fn dialog_shortcut(&mut self, index: usize) -> Task<Message> {
        self.dialogs
            .shortcut(index, &mut self.shared)
            .map(Message::Dialogs)
    }

    pub(super) fn dialog_leave_settled(&mut self, generation: u64) -> Task<Message> {
        self.dialogs.settle_leave(generation);

        Task::none()
    }

    pub(super) fn open_delete_instance(
        &mut self,
        instance: Option<Box<instance::Instance>>,
    ) -> Task<Message> {
        match instance {
            Some(instance) => self
                .dialogs
                .open_delete_instance(&mut self.shared, &instance)
                .map(Message::Dialogs),
            None => Task::none(),
        }
    }
}
