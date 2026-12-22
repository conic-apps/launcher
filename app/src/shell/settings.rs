use super::*;
use iced::Task;

impl App {
    /// The settings drawer's press.
    ///
    /// The component and the binding name their messages apart: the drawer's own
    /// two — which section is showing, and the outside press that closes it — are
    /// the shell's, and the eight sections' are the binding's, which is why this
    /// is a mapping and not a `map` on the element.
    pub(super) fn drawer(&mut self, message: iced_ui_settings::Message) -> Task<Message> {
        self.settings
            .update(
                crate::overlays::settings::controller::Message::Drawer(message),
                &mut self.shared,
                &mut self.dropdown,
            )
            .map(Message::Settings)
    }

    pub(super) fn settings_message(
        &mut self,
        inner: crate::overlays::settings::controller::Message,
    ) -> Task<Message> {
        let config_changed = matches!(
            inner,
            crate::overlays::settings::controller::Message::ConfigChanged
        );
        let task = self
            .settings
            .update(inner, &mut self.shared, &mut self.dropdown)
            .map(Message::Settings);

        if config_changed {
            self.music.config_changed(&mut self.shared);
            let background = self
                .background
                .update(
                    crate::services::background::Message::SettingsChanged,
                    &mut self.shared,
                )
                .map(Message::Background);

            Task::batch([task, background])
        } else {
            task
        }
    }
}
