use super::*;
use iced::Task;
impl Overlays {
    pub(crate) fn crash_message(
        &mut self,
        inner: crate::overlays::crash::controller::Message,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        self.crash
            .update(inner)
            .map(|inner| Message::Overlays(OverlayMessage::Crash(inner)))
    }

    pub(crate) fn dialogs_message(
        &mut self,
        inner: crate::overlays::dialogs::controller::Message,
        cx: &mut OverlayContext<'_>,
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
            .dialogs
            .update(inner, &mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)));
        if let Some(id) = stop_task {
            cx.services.centre.cancel_now(id);
        }

        let mut follow = Vec::new();
        if deleted {
            follow.push(cx.screens.reload_instances());
        }
        if save_deleted {
            let instance = self.content.current_instance().to_owned();
            let mut content = std::mem::take(&mut self.content);
            let refresh =
                content.refresh(&instance, crate::overlays::content::controller::Grid::Saves);
            self.content = content;
            follow.push(refresh.map(|inner| Message::Overlays(OverlayMessage::Content(inner))));
            cx.screens.game_shell.quick_join_for = None;
            follow.push(cx.screens.refresh_quick_join());
        }

        if follow.is_empty() {
            task
        } else {
            follow.push(task);
            Task::batch(follow)
        }
    }

    pub(crate) fn dialog_confirm(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        self.dialogs
            .confirm_current(&mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(crate) fn dialog_shortcut(
        &mut self,
        index: usize,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        self.dialogs
            .shortcut(index, &mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(crate) fn dialog_leave_settled(
        &mut self,
        generation: u64,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        self.dialogs.settle_leave(generation);

        Task::none()
    }

    pub(crate) fn open_delete_instance(
        &mut self,
        instance: Option<Box<instance::Instance>>,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        match instance {
            Some(instance) => self
                .dialogs
                .open_delete_instance(&mut *cx.shared, &instance)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner))),
            None => Task::none(),
        }
    }
}
