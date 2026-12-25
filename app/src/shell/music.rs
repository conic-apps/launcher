use super::*;
use iced::Task;

impl Overlays {
    /// The music player's press, which the binding takes almost verbatim: the
    /// component draws the card and the transport, and the binding owns the player
    /// behind them.
    pub(crate) fn player(
        &mut self,
        message: iced_ui_music::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let converted = crate::overlays::music_player::binding_message(message);

        self.music
            .update(converted, &mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Music(inner)))
    }

    pub(crate) fn music_message(
        &mut self,
        inner: crate::services::music::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        self.music
            .update(inner, &mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Music(inner)))
    }
}
