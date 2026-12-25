use super::*;
use crate::overlays::state::{OVERLAY_SLOTS, OverlaySlot};
use iced::Task;

impl Overlays {
    /// Which overlay layers are open right now.
    pub(crate) fn overlay_open_snapshot(&self) -> [bool; OVERLAY_SLOTS] {
        [
            self.settings.is_open(),
            self.news.visible(),
            self.news_detail_visible,
            self.account_panels.details_open,
            self.content_open,
            self.crash.is_visible(),
            self.account_panels.summary_open,
            self.account_panels.add_open,
            self.music.panel_open(),
            self.multiplayer.visible(),
            self.palette.visible(),
            self.dropdown.is_open(),
        ]
    }

    /// An overlay layer's leave track finished; drop it when the generation matches.
    pub(crate) fn overlay_settled(
        &mut self,
        slot: OverlaySlot,
        generation: u64,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        if !self.layers.settled(slot, generation) {
            return Task::none();
        }

        if slot == OverlaySlot::NewsDetail && !self.news_detail_visible {
            self.news_detail.hidden();
        }
        if slot == OverlaySlot::AccountSummary
            && !self.account_panels.summary_open
            && let Some(key) = self.account_panels.pending_selection.take()
        {
            return crate::services::accounts::select(&mut *cx.shared, &key).map(Message::Accounts);
        }

        Task::none()
    }

    /// A press on the app-level scrim closes what is above it.
    pub(crate) fn app_scrim(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        let mut tasks = Vec::new();
        self.settings.close();
        self.account_panels.details_open = false;

        if self.news.visible() {
            self.news_detail_visible = false;
            tasks.push(
                self.news
                    .update(
                        crate::overlays::news::controller::Message::Closed,
                        &*cx.shared,
                    )
                    .map(|inner| Message::Overlays(OverlayMessage::News(inner))),
            );
        }

        tasks.push(self.player(crate::overlays::music_player::Message::ClosePanel, cx));

        if cx.services.notifications.visible() {
            cx.services.notifications.close();
        }

        Task::batch(tasks)
    }

    /// A press on the palette scrim closes the palette.
    pub(crate) fn palette_scrim(&mut self, _cx: &mut OverlayContext<'_>) -> Task<Message> {
        self.palette.close();

        Task::none()
    }
}
