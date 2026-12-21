use super::*;
use iced::Task;
impl App {
    pub(super) fn config_changed(&mut self) -> Task<Message> {
        let task = self.config.changed(&mut self.shared).map(Message::Config);

        Task::batch([
            task,
            Task::done(Message::Background(
                crate::services::background::Message::SettingsChanged,
            )),
        ])
    }

    pub(super) fn config_message(
        &mut self,
        inner: crate::services::config::Message,
    ) -> Task<Message> {
        let task = self
            .config
            .update(inner, &mut self.shared)
            .map(Message::Config);

        Task::batch([
            task,
            Task::done(Message::Background(
                crate::services::background::Message::SettingsChanged,
            )),
        ])
    }
}
