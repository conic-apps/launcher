use super::*;
use iced::Task;

impl App {
    /// The command palette's press.
    ///
    /// The component reports three the palette's own state machine answers —
    /// which row the pointer is over, which one was pressed, and the submit that
    /// acts on it — and the binding, whose rows come from the modes, has no
    /// counterpart for them yet.
    pub(super) fn palette(&mut self, message: iced_ui_palette::Message) -> Task<Message> {
        match crate::overlays::command_palette::binding_message(message) {
            Some(message) => {
                crate::overlays::command_palette::controller::update(&mut self.shared, message)
                    .map(Message::Palette)
            }
            None => Task::none(),
        }
    }

    pub(super) fn palette_message(
        &mut self,
        inner: crate::overlays::command_palette::controller::Message,
    ) -> Task<Message> {
        let task = crate::overlays::command_palette::controller::update(&mut self.shared, inner)
            .map(Message::Palette);

        if self.shared.dialogs.open == Some(crate::shared::Dialog::AccountAdd) {
            self.shared.dialogs.close();

            Task::batch([task, self.open_account_add()])
        } else {
            task
        }
    }
}
