use super::*;
use iced::Task;

impl Overlays {
    /// The notification centre's press.
    ///
    /// A task's cancel is the task binding's — it owns the confirmation — so the
    /// centre reports it and the shell does not answer it here.
    pub(crate) fn notice(
        &mut self,
        message: iced_ui_notifications::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::services::notifications::Message as Binding;
        use iced_ui_notifications::Message as Centre;

        match message {
            Centre::TaskActivate(id) => {
                crate::services::tasks::expire_preview(&mut *cx.shared, id);

                match cx.services.tasks.activate(id) {
                    Some(target) => self.activate_task_target(target, cx),
                    None => Task::none(),
                }
            }
            Centre::TaskDeadline(id) => {
                crate::services::tasks::close_preview(&mut *cx.shared, id);

                Task::none()
            }
            Centre::TaskExpireToast(id) => {
                crate::services::tasks::expire_preview(&mut *cx.shared, id);

                Task::none()
            }
            Centre::NotificationDeadline(id) => cx
                .services
                .notifications
                .update(Binding::Deadline(id))
                .map(Message::Notifications),
            Centre::TaskCancel(id) => match shared::task::TaskId::try_from(id) {
                Ok(task_id) => self.cancel_task(task_id, cx),
                Err(_) => Task::none(),
            },
            Centre::NotificationActivate(id) => {
                let activated = cx
                    .services
                    .notifications
                    .update(Binding::Activate(id))
                    .map(Message::Notifications);
                let expired = cx
                    .services
                    .notifications
                    .update(Binding::Expire(id))
                    .map(Message::Notifications);
                self.crash.activated();

                Task::batch([activated, expired])
            }
            other => {
                let converted = match other {
                    Centre::Close => Some(Binding::Close),
                    Centre::ClearAll => Some(Binding::ClearAll),
                    Centre::NotificationExpire(id) => Some(Binding::Expire(id)),
                    Centre::NotificationDismiss(id) => Some(Binding::Dismiss(id)),
                    Centre::NotificationFall(id) => Some(Binding::Fall(id)),
                    Centre::NotificationFallDone(id) => Some(Binding::FallDone(id)),
                    Centre::NotificationActivate(_)
                    | Centre::TaskActivate(_)
                    | Centre::TaskCancel(_)
                    | Centre::TaskDeadline(_)
                    | Centre::TaskExpireToast(_)
                    | Centre::NotificationDeadline(_) => None,
                };

                match converted {
                    Some(message) => cx
                        .services
                        .notifications
                        .update(message)
                        .map(Message::Notifications),
                    None => Task::none(),
                }
            }
        }
    }
}
