use super::*;
use iced::Task;
impl Overlays {
    pub(crate) fn create_instance_message(
        &mut self,
        inner: crate::overlays::create_instance::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::overlays::create_instance::controller::Message as Create;

        match inner {
            Create::Created(ref id) => {
                let written = id.clone();
                if cx.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    cx.shared.dialogs.close();
                }
                let task = self.create_instance.update(inner, &mut *cx.shared);

                Task::batch([
                    task.map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner))),
                    match written {
                        Some(id) => cx.screens.reload_selecting(id),
                        None => cx.screens.reload_instances(),
                    },
                ])
            }
            Create::Close => {
                if cx.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    cx.shared.dialogs.close();
                }

                self.create_instance
                    .update(inner, &mut *cx.shared)
                    .map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner)))
            }
            inner => self
                .create_instance
                .update(inner, &mut *cx.shared)
                .map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner))),
        }
    }
}
