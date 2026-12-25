use super::*;
use iced::Task;
impl Overlays {
    pub(crate) fn multiplayer_message(
        &mut self,
        inner: crate::overlays::multiplayer::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let mut dialog = std::mem::take(&mut self.multiplayer);
        let task = dialog.update(inner, &mut *cx.shared, &cx.services.centre);
        self.multiplayer = dialog;

        task.map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner)))
    }
}
