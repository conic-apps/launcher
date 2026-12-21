use super::*;
use iced::Task;
impl App {
    pub(super) fn create_instance_message(
        &mut self,
        inner: crate::overlays::create_instance::controller::Message,
    ) -> Task<Message> {
        use crate::overlays::create_instance::controller::Message as Create;

        match inner {
            Create::Created(ref id) => {
                let written = id.clone();
                if self.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    self.shared.dialogs.close();
                }
                let task = self.create_instance.update(inner, &mut self.shared);

                Task::batch([
                    task.map(Message::CreateInstance),
                    match written {
                        Some(id) => self.reload_selecting(id),
                        None => self.reload_instances(),
                    },
                ])
            }
            Create::Close => {
                if self.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    self.shared.dialogs.close();
                }

                self.create_instance
                    .update(inner, &mut self.shared)
                    .map(Message::CreateInstance)
            }
            inner => self
                .create_instance
                .update(inner, &mut self.shared)
                .map(Message::CreateInstance),
        }
    }
}
