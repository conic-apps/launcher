use super::*;
use iced::Task;
impl App {
    pub(super) fn multiplayer_message(
        &mut self,
        inner: crate::overlays::multiplayer::controller::Message,
    ) -> Task<Message> {
        let mut dialog = std::mem::take(&mut self.overlays.multiplayer);
        let task = dialog.update(inner, &mut self.shared, &self.centre);
        self.overlays.multiplayer = dialog;

        task.map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner)))
    }
}
