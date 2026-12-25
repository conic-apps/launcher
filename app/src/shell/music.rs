use super::*;
use iced::Task;

impl App {
    /// The music player's press, which the binding takes almost verbatim: the
    /// component draws the card and the transport, and the binding owns the player
    /// behind them.
    pub(super) fn player(&mut self, message: iced_ui_music::Message) -> Task<Message> {
        let converted = crate::overlays::music_player::binding_message(message);

        self.overlays
            .music
            .update(converted, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Music(inner)))
    }

    pub(super) fn music_message(
        &mut self,
        inner: crate::services::music::Message,
    ) -> Task<Message> {
        self.overlays
            .music
            .update(inner, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Music(inner)))
    }
}
