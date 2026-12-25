use super::{App, Message, OverlayMessage};
use crate::overlays::state::{OVERLAY_SLOTS, OverlaySlot};
use iced::Task;

impl App {
    /// Which overlay layers are open right now.
    pub(super) fn overlay_open_snapshot(&self) -> [bool; OVERLAY_SLOTS] {
        [
            self.overlays.settings.is_open(),
            self.overlays.news.visible(),
            self.overlays.news_detail_visible,
            self.overlays.account_panels.details_open,
            self.overlays.content_open,
            self.overlays.crash.is_visible(),
            self.overlays.account_panels.summary_open,
            self.overlays.account_panels.add_open,
            self.overlays.music.panel_open(),
            self.overlays.multiplayer.visible(),
            self.overlays.palette.visible(),
            self.overlays.dropdown.is_open(),
        ]
    }

    /// An overlay layer's leave track finished; drop it when the generation matches.
    pub(super) fn overlay_settled(&mut self, slot: OverlaySlot, generation: u64) -> Task<Message> {
        if !self.overlays.layers.settled(slot, generation) {
            return Task::none();
        }

        if slot == OverlaySlot::NewsDetail && !self.overlays.news_detail_visible {
            self.overlays.news_detail.hidden();
        }
        if slot == OverlaySlot::AccountSummary
            && !self.overlays.account_panels.summary_open
            && let Some(key) = self.overlays.account_panels.pending_selection.take()
        {
            return crate::services::accounts::select(&mut self.shared, &key)
                .map(Message::Accounts);
        }

        Task::none()
    }

    /// A press on the app-level scrim closes what is above it.
    pub(super) fn app_scrim(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        self.overlays.settings.close();
        self.overlays.account_panels.details_open = false;

        if self.overlays.news.visible() {
            self.overlays.news_detail_visible = false;
            tasks.push(
                self.overlays
                    .news
                    .update(
                        crate::overlays::news::controller::Message::Closed,
                        &self.shared,
                    )
                    .map(|inner| Message::Overlays(OverlayMessage::News(inner))),
            );
        }

        tasks.push(self.player(crate::overlays::music_player::Message::ClosePanel));

        if self.notifications.visible() {
            self.notifications.close();
        }

        Task::batch(tasks)
    }

    /// A press on the palette scrim closes the palette.
    pub(super) fn palette_scrim(&mut self) -> Task<Message> {
        self.overlays.palette.close();

        Task::none()
    }
}
