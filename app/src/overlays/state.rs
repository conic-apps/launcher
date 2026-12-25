// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The app-root overlays: the controllers and shell-side state behind every
//! layer the shell mounts over the screens.

use iced::{Subscription, Task};

use crate::services::music::MusicBinding;
use crate::shared::Shared;
use crate::shell::Message as AppMessage;

/// The app-root overlays' messages: every controller and surface they own.
#[derive(Clone)]
pub enum Message {
    /// A layered surface's own message.
    Overlay(crate::overlays::Message),
    /// The music player's binding.
    Music(crate::services::music::Message),
    /// The settings drawer's binding.
    Settings(crate::overlays::settings::controller::Message),
    /// The crash prompt's binding.
    Crash(crate::overlays::crash::controller::Message),
    /// The dialog layer's binding.
    Dialogs(crate::overlays::dialogs::controller::Message),
    /// Escape: closes the topmost overlay layer, or leaves the current screen.
    Escape,
    /// Enter, or the `1` shortcut: press the confirmation's affirmative action.
    DialogConfirm,
    /// A numbered shortcut, `1` through `9`, on the confirmation's buttons.
    DialogShortcut(usize),
    /// A confirmation's leave animation finished and its layer may unmount.
    DialogLeaveSettled(u64),
    /// The per-instance settings drawer's binding.
    InstanceSettings(crate::overlays::instance_settings::controller::Message),
    /// The news browser's binding.
    News(crate::overlays::news::controller::Message),
    /// The changelog detail's binding.
    NewsDetail(crate::overlays::news::detail::Message),
    /// The create-instance dialog's binding.
    CreateInstance(crate::overlays::create_instance::controller::Message),
    /// The Conic Nexus dialog's binding.
    Multiplayer(crate::overlays::multiplayer::controller::Message),
    /// The content manager's binding.
    Content(crate::overlays::content::controller::Message),
    /// The world map's tile queue and its renders.
    WorldMap(crate::overlays::content::world_map_data::Message),
    /// A content panel press with no binding counterpart.
    ContentIgnored,
    /// The command palette's binding.
    Palette(crate::overlays::command_palette::controller::Message),
    /// The add-account flow's asynchronous replies.
    AccountAdd(crate::overlays::account_add::controller::Message),
    /// The account page's binding.
    Details(crate::overlays::account_details::controller::Message),
    /// The instance menu's reveal finished.
    InstanceMenuSettled,
    /// An overlay layer's leave track finished.
    OverlaySettled(OverlaySlot, u64),
    /// The instance the delete prompt is about.
    OpenDeleteInstance(Option<Box<instance::Instance>>),
    /// The instance whose picture just changed.
    ReopenInstanceSettings(String),
}

/// The add-account overlay, the account page and the account chip's menu.
pub(crate) struct AccountPanels {
    pub(crate) summary_open: bool,
    pub(crate) details_open: bool,
    pub(crate) pending_selection: Option<String>,
    pub(crate) add_open: bool,
    pub(crate) add: crate::overlays::account_add::controller::AccountAddFlow,
    pub(crate) details: crate::overlays::account_details::controller::AccountDetailsPage,
}

impl AccountPanels {
    pub(crate) fn new() -> Self {
        Self {
            summary_open: false,
            details_open: false,
            pending_selection: None,
            add_open: false,
            add: crate::overlays::account_add::controller::AccountAddFlow::new(),
            details: crate::overlays::account_details::controller::AccountDetailsPage::default(),
        }
    }
}

/// The instance list's context menu.
#[derive(Default)]
pub(crate) struct InstanceMenu {
    pub(crate) open: bool,
    pub(crate) closing: bool,
    pub(crate) anchor: (f32, f32),
    pub(crate) key: Option<String>,
}

impl InstanceMenu {
    pub(crate) fn open_at(&mut self, key: String, x: f32, y: f32) {
        self.open = true;
        self.closing = false;
        self.key = Some(key);
        self.anchor = (x, y);
    }

    pub(crate) fn begin_close(&mut self) {
        self.open = false;
        self.closing = true;
    }

    pub(crate) fn settled(&mut self) {
        self.closing = false;
    }
}

/// The palette's transient UI state: the pointer's row and the result list's
/// scroll position, neither of which belongs in `Shared`.
#[derive(Default)]
pub(crate) struct PaletteShell {
    pub(crate) hover: Option<usize>,
    /// The result list's offset from the top of its content, as the scrollable
    /// reports it.
    pub(crate) scroll: f32,
    pub(crate) seen_items_seq: u64,
    pub(crate) seen_selected_seq: u64,
}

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

pub(crate) const OVERLAY_SLOTS: usize = 12;

impl OverlaySlot {
    const fn index(self) -> usize {
        self as usize
    }

    /// How long the layer's own leave track runs before the shell may drop it.
    const fn leave(self) -> std::time::Duration {
        use std::time::Duration;

        match self {
            Self::Settings => Duration::from_millis(600),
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
pub(crate) struct Layers {
    closing: [Option<u64>; OVERLAY_SLOTS],
    generation: [u64; OVERLAY_SLOTS],
}

impl Layers {
    /// Starts a settle timer when a layer closes, and keeps the layer mounted
    /// until it fires. A reopen invalidates the old timer through the generation.
    pub(crate) fn track_closes(
        &mut self,
        before: [bool; OVERLAY_SLOTS],
        after: [bool; OVERLAY_SLOTS],
    ) -> Task<AppMessage> {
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
                    move |()| AppMessage::Overlays(Message::OverlaySettled(slot, generation)),
                ));
            } else {
                self.closing[index] = None;
            }
        }

        Task::batch(tasks)
    }

    /// Whether `slot` is open or still playing its exit.
    pub(crate) fn active(&self, slot: OverlaySlot, open: bool) -> bool {
        open || self.closing[slot.index()].is_some()
    }

    /// Drops a finished leave when its generation still matches.
    pub(crate) fn settled(&mut self, slot: OverlaySlot, generation: u64) -> bool {
        if self.closing[slot.index()] == Some(generation) {
            self.closing[slot.index()] = None;
            return true;
        }

        false
    }
}

/// Every app-root overlay's controller and shell-side state.
pub struct Overlays {
    pub(crate) music: MusicBinding,
    pub(crate) settings: crate::overlays::settings::controller::SettingsBinding,
    pub(crate) crash: crate::overlays::crash::controller::CrashBinding,
    pub(crate) dialogs: crate::overlays::dialogs::controller::DialogState,
    pub(crate) instance_settings: crate::overlays::instance_settings::controller::InstanceSettings,
    pub(crate) news: crate::overlays::news::controller::News,
    pub(crate) news_detail: crate::overlays::news::detail::NewsDetail,
    pub(crate) news_detail_visible: bool,
    pub(crate) create_instance: crate::overlays::create_instance::controller::CreateInstance,
    pub(crate) multiplayer: crate::overlays::multiplayer::controller::Multiplayer,
    pub(crate) account_panels: AccountPanels,
    pub(crate) instance_menu: InstanceMenu,
    pub(crate) dropdown: crate::overlays::dropdown_overlay::Dropdown,
    pub(crate) palette: crate::overlays::command_palette::controller::CommandPalette,
    pub(crate) palette_shell: PaletteShell,
    pub(crate) layers: Layers,
    pub(crate) content: crate::overlays::content::controller::Content,
    pub(crate) world_map: crate::overlays::content::world_map_data::WorldMapBinding,
    pub(crate) content_open: bool,
}

impl Overlays {
    /// One overlay message, answered by the overlay it belongs to.
    pub(crate) fn route(
        &mut self,
        message: Message,
        cx: &mut crate::shell::OverlayContext<'_>,
    ) -> Task<AppMessage> {
        match message {
            Message::Overlay(crate::overlays::Message::AppScrim) => self.app_scrim(cx),
            Message::Overlay(crate::overlays::Message::PaletteScrim) => self.palette_scrim(cx),
            Message::Overlay(inner) => self.route_surface(inner, cx),
            Message::Escape => self.escape(cx),
            Message::Music(inner) => self.music_message(inner, cx),
            Message::Settings(inner) => self.settings_message(inner, cx),
            Message::Crash(inner) => self.crash_message(inner, cx),
            Message::Dialogs(inner) => self.dialogs_message(inner, cx),
            Message::DialogConfirm => self.dialog_confirm(cx),
            Message::DialogShortcut(index) => self.dialog_shortcut(index, cx),
            Message::DialogLeaveSettled(generation) => self.dialog_leave_settled(generation, cx),
            Message::InstanceSettings(inner) => self.instance_settings_message(inner, cx),
            Message::News(inner) => self.news_message(inner, cx),
            Message::NewsDetail(inner) => self.news_detail_message(inner, cx),
            Message::CreateInstance(inner) => self.create_instance_message(inner, cx),
            Message::Multiplayer(inner) => self.multiplayer_message(inner, cx),
            Message::Content(inner) => self.content_message(inner, cx),
            Message::WorldMap(inner) => self.world_map_message(inner, cx),
            Message::ContentIgnored => self.content_ignored(cx),
            Message::Palette(inner) => self.palette_message(inner, cx),
            Message::AccountAdd(inner) => self.account_add_flow(inner, cx),
            Message::Details(inner) => self.details_message(inner, cx),
            Message::InstanceMenuSettled => self.instance_menu_settled(cx),
            Message::OverlaySettled(slot, generation) => self.overlay_settled(slot, generation, cx),
            Message::OpenDeleteInstance(instance) => self.open_delete_instance(instance, cx),
            Message::ReopenInstanceSettings(id) => self.reopen_instance_settings(id, cx),
        }
    }

    /// A layered surface's own message, translated to its binding.
    fn route_surface(
        &mut self,
        message: crate::overlays::Message,
        cx: &mut crate::shell::OverlayContext<'_>,
    ) -> Task<AppMessage> {
        match message {
            crate::overlays::Message::Settings(inner) => self.drawer(inner, cx),
            crate::overlays::Message::Palette(inner) => self.palette_overlay_message(inner, cx),
            crate::overlays::Message::Notifications(inner) => self.notice(inner, cx),
            crate::overlays::Message::Music(inner) => self.player(inner, cx),
            crate::overlays::Message::AccountSummary(inner) => self.account_summary(inner, cx),
            crate::overlays::Message::AccountAdd(inner) => self.account_add_ui(inner, cx),
            crate::overlays::Message::InstanceMenu(inner) => self.instance_menu_message(inner, cx),
            crate::overlays::Message::AccountDetails(inner) => self.account_details(inner, cx),
            crate::overlays::Message::Crash(inner) => self.crash_message(inner, cx),
            crate::overlays::Message::News(news) => self.news_overlay_message(news, cx),
            crate::overlays::Message::Dropdown(inner) => self.dropdown_overlay_message(inner, cx),
            other => {
                log::debug!(target: "app", "an overlay reported {other:?}; its binding is not wired yet");

                Task::none()
            }
        }
    }

    /// The overlay-owned subscriptions: the palette's keys, the dialogs' keys,
    /// the music clock and the multiplayer session.
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            crate::overlays::command_palette::controller::subscription().map(Message::Palette),
            self.music.subscription().map(Message::Music),
            self.multiplayer.subscription().map(Message::Multiplayer),
            iced::keyboard::listen()
                .with(self.palette.visible())
                .filter_map(|(palette_open, event)| overlay_key(palette_open, event)),
        ])
    }
}

/// The keys the open palette owns, which the overlay shortcuts must leave alone.
fn palette_key(key: iced::keyboard::Key<&str>) -> bool {
    use iced::keyboard::{Key, key::Named};

    matches!(
        key,
        Key::Named(Named::Escape | Named::Enter | Named::ArrowUp | Named::ArrowDown)
    )
}

/// The dialog and navigation keys the overlay layer owns.
fn overlay_key(palette_open: bool, event: iced::keyboard::Event) -> Option<Message> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    let iced::keyboard::Event::KeyPressed { key, modifiers, .. } = event else {
        return None;
    };

    if palette_open && palette_key(key.as_ref()) {
        return None;
    }

    match key.as_ref() {
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::Enter) => Some(Message::DialogConfirm),
        Key::Character(c) if !modifiers.command() && !modifiers.control() && !modifiers.alt() => {
            let mut chars = c.chars();
            match (chars.next(), chars.next()) {
                (Some(digit @ '1'..='9'), None) => {
                    Some(Message::DialogShortcut((digit as u8 - b'0') as usize))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

impl Overlays {
    pub fn new(shared: &mut Shared) -> Self {
        let music = MusicBinding::new(shared);
        let settings = crate::overlays::settings::controller::SettingsBinding::new(shared);

        Self {
            music,
            settings,
            crash: crate::overlays::crash::controller::CrashBinding::new(),
            dialogs: crate::overlays::dialogs::controller::DialogState::new(),
            instance_settings:
                crate::overlays::instance_settings::controller::InstanceSettings::new(),
            news: crate::overlays::news::controller::News::default(),
            news_detail: crate::overlays::news::detail::NewsDetail::default(),
            news_detail_visible: false,
            create_instance: crate::overlays::create_instance::controller::CreateInstance::new(),
            multiplayer: crate::overlays::multiplayer::controller::Multiplayer::new(),
            account_panels: AccountPanels::new(),
            instance_menu: InstanceMenu::default(),
            dropdown: crate::overlays::dropdown_overlay::Dropdown::default(),
            palette: crate::overlays::command_palette::controller::CommandPalette::default(),
            palette_shell: PaletteShell::default(),
            layers: Layers::default(),
            content: crate::overlays::content::controller::Content::default(),
            world_map: crate::overlays::content::world_map_data::WorldMapBinding::new(),
            content_open: false,
        }
    }
}
