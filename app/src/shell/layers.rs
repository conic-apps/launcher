use super::{App, Message};
use iced::Task;

/// The overlay layers whose exit animations need the element kept mounted
/// after its open flag drops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlaySlot {
    Settings,
    News,
    NewsDetail,
    AccountDetails,
    Content,
    Crash,
    AccountSummary,
    AccountAdd,
    Music,
    Multiplayer,
    Palette,
    Dropdown,
}

const OVERLAY_SLOTS: usize = 12;

impl OverlaySlot {
    const fn index(self) -> usize {
        self as usize
    }

    /// How long the layer's own leave track runs before the shell may drop it.
    const fn leave(self) -> std::time::Duration {
        use std::time::Duration;

        match self {
            Self::Settings => Duration::from_millis(280),
            Self::News | Self::NewsDetail | Self::AccountDetails | Self::Content | Self::Crash => {
                Duration::from_millis(520)
            }
            Self::AccountSummary | Self::AccountAdd => Duration::from_millis(200),
            Self::Music | Self::Multiplayer => Duration::from_millis(300),
            Self::Palette => Duration::from_millis(210),
            Self::Dropdown => Duration::from_millis(200),
        }
    }
}

fn overlay_slot(index: usize) -> OverlaySlot {
    match index {
        0 => OverlaySlot::Settings,
        1 => OverlaySlot::News,
        2 => OverlaySlot::NewsDetail,
        3 => OverlaySlot::AccountDetails,
        4 => OverlaySlot::Content,
        5 => OverlaySlot::Crash,
        6 => OverlaySlot::AccountSummary,
        7 => OverlaySlot::AccountAdd,
        8 => OverlaySlot::Music,
        9 => OverlaySlot::Multiplayer,
        10 => OverlaySlot::Palette,
        _ => OverlaySlot::Dropdown,
    }
}

/// The shell's overlay lifecycle: which layers stay mounted for their leave.
#[derive(Default)]
pub(super) struct Layers {
    closing: [Option<u64>; OVERLAY_SLOTS],
    generation: [u64; OVERLAY_SLOTS],
}

impl Layers {
    /// Starts a settle timer when a layer closes, and keeps the layer mounted
    /// until it fires. A reopen invalidates the old timer through the generation.
    pub(super) fn track_closes(
        &mut self,
        before: [bool; OVERLAY_SLOTS],
        after: [bool; OVERLAY_SLOTS],
    ) -> Task<Message> {
        let mut tasks = Vec::new();

        for (index, (&before, &after)) in before.iter().zip(after.iter()).enumerate() {
            if before == after {
                continue;
            }

            self.generation[index] = self.generation[index].wrapping_add(1);
            let generation = self.generation[index];

            if before && !after {
                self.closing[index] = Some(generation);
                let slot = overlay_slot(index);
                let duration = slot.leave();
                tasks.push(Task::perform(
                    async move {
                        tokio::time::sleep(duration).await;
                    },
                    move |()| Message::OverlaySettled(slot, generation),
                ));
            } else {
                self.closing[index] = None;
            }
        }

        Task::batch(tasks)
    }

    /// Whether `slot` is open or still playing its exit.
    pub(super) fn active(&self, slot: OverlaySlot, open: bool) -> bool {
        open || self.closing[slot.index()].is_some()
    }

    /// Drops a finished leave when its generation still matches.
    pub(super) fn settled(&mut self, slot: OverlaySlot, generation: u64) -> bool {
        if self.closing[slot.index()] == Some(generation) {
            self.closing[slot.index()] = None;
            return true;
        }

        false
    }
}

impl App {
    /// Which overlay layers are open right now.
    pub(super) fn overlay_open_snapshot(&self) -> [bool; OVERLAY_SLOTS] {
        [
            self.shared.shell.open,
            self.news.visible(),
            self.news_detail_visible,
            self.account_panels.details_open,
            self.content_open,
            self.shared.crash.visible,
            self.account_panels.summary_open,
            self.account_panels.add_open,
            self.shared.music.panel_open,
            self.multiplayer.visible(),
            self.shared.palette.visible(),
            self.shared.dropdown.open,
        ]
    }

    /// An overlay layer's leave track finished; drop it when the generation matches.
    pub(super) fn overlay_settled(&mut self, slot: OverlaySlot, generation: u64) -> Task<Message> {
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
            return crate::services::accounts::select(&mut self.shared, &key)
                .map(Message::Accounts);
        }

        Task::none()
    }

    /// A press on the app-level scrim closes what is above it.
    pub(super) fn app_scrim(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        self.shared.shell.close();
        self.account_panels.details_open = false;

        if self.news.visible() {
            self.news_detail_visible = false;
            tasks.push(
                self.news
                    .update(
                        crate::overlays::news::controller::Message::Closed,
                        &self.shared,
                    )
                    .map(Message::News),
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
        self.shared.palette.close();

        Task::none()
    }
}
