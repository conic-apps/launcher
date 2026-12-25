use super::*;
use iced::Task;

impl Overlays {
    /// The settings drawer's press.
    ///
    /// The component and the binding name their messages apart: the drawer's own
    /// two — which section is showing, and the outside press that closes it — are
    /// the shell's, and the eight sections' are the binding's, which is why this
    /// is a mapping and not a `map` on the element.
    pub(crate) fn drawer(
        &mut self,
        message: iced_ui_settings::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        self.settings
            .update(
                crate::overlays::settings::controller::Message::Drawer(message),
                &mut *cx.shared,
                &mut self.dropdown,
            )
            .map(|inner| Message::Overlays(OverlayMessage::Settings(inner)))
    }

    pub(crate) fn settings_message(
        &mut self,
        inner: crate::overlays::settings::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let config_changed = matches!(
            inner,
            crate::overlays::settings::controller::Message::ConfigChanged
        );
        let task = self
            .settings
            .update(inner, &mut *cx.shared, &mut self.dropdown)
            .map(|inner| Message::Overlays(OverlayMessage::Settings(inner)));

        if config_changed {
            self.music.config_changed(&mut *cx.shared);
            let background = cx
                .services
                .background
                .update(
                    crate::services::background::Message::SettingsChanged,
                    &mut *cx.shared,
                )
                .map(Message::Background);

            Task::batch([task, background])
        } else {
            task
        }
    }
}
