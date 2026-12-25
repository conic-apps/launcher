// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use iced::{Task, Theme};

use crate::overlays::account_add as iced_ui_account_add;
use crate::overlays::account_add::controller as account_add_controller;
use crate::overlays::account_details as iced_ui_account_details;
use crate::overlays::account_summary as iced_ui_account_summary;
use crate::overlays::command_palette as iced_ui_palette;
use crate::overlays::instance_menu as iced_ui_instance_menu;
use crate::overlays::music_player as iced_ui_music;
use crate::overlays::notifications as iced_ui_notifications;
use crate::overlays::settings as iced_ui_settings;

use super::overlays;
use super::screens::{self, Screens};
use super::shared::Shared;
use super::window::title_bar::{self, TitleBar};

// Feature-owned shell slices.
mod accounts;
mod chrome;
mod config_events;
mod content;
mod create_instance;
mod dialogs;
mod dropdown;
mod game;
mod instance_menu;
mod launch;
mod layers;
mod multiplayer;
mod music;
mod navigation;
mod news;
mod notifications;
mod palette;
mod settings;
mod setup;
mod tasks;
mod view;
mod window;

pub use crate::overlays::state::OverlaySlot;
use crate::overlays::state::{Message as OverlayMessage, Overlays};
use crate::screens::Message as ScreenMessage;

/// The screens the shell navigates between.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    Setup,
    #[default]
    Game,
    Launch,
}

impl Screen {
    /// The name `Navigation.navigate` takes. Unused until a screen or the
    /// settings surface publishes a navigation.
    #[allow(dead_code)]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Game => "game",
            Self::Launch => "launch",
        }
    }

    #[allow(dead_code)]
    pub fn from_name(name: &str) -> Self {
        match name {
            "setup" => Self::Setup,
            "launch" => Self::Launch,
            _ => Self::Game,
        }
    }
}

pub struct App {
    shared: Shared,
    /// The app-root overlays and their controllers.
    overlays: Overlays,
    /// The screens and their controllers.
    screens: Screens,
    /// The notification centre, whose notices and previews several surfaces share.
    notifications: crate::services::notifications::Notifications,
    background: crate::services::background::Background,
    /// The task centre: the one registry of downloads and installs. The launch
    /// binding takes its exclusive lane.
    #[allow(dead_code)]
    centre: std::sync::Arc<crate::usecases::tasks::TaskCenter>,
    /// What the centre reports, projected into `Shared::tasks`.
    tasks: crate::services::tasks::Tasks,
    /// `AppConfig.changed`: re-resolves the theme and the catalogue, then writes
    /// the config back after a delay. The drawer and every other surface that
    /// edits a setting publish [`Message::ConfigChanged`].
    config: crate::services::config::ConfigBinding,
    title_bar: TitleBar,
}

/// The shell's messages: its own navigation, and each screen's.
///
/// `Navigate`/`Escape` are `Navigation`'s two actions; the ports of the screens
/// are what will publish them once wired.
///
/// Every domain's variant is routed below. Several have no surface raising them
/// yet — the screens publish their own messages through their controllers once
/// they are wired — so the enum carries an allow with that reason.
#[allow(dead_code)]
#[derive(Clone)]
pub enum Message {
    /// `Navigation.navigate`. The shell answers a screen's own request with it
    /// once the screens' controllers publish one.
    #[allow(dead_code)]
    Navigate(Screen),
    Escape,
    /// The window chrome's own.
    TitleBar(title_bar::Message),
    /// A setting was written: `AppConfig.changed`'s handler re-resolves what the
    /// config decides and arms the write-back. The settings drawer's own binding
    /// is what will publish it, once it is wired.
    #[allow(dead_code)]
    ConfigChanged,
    /// The write-back window elapsed.
    Config(crate::services::config::Message),
    /// The account store's own.
    Accounts(crate::services::accounts::Message),
    /// The notification centre's own.
    Notifications(crate::services::notifications::Message),
    /// A clicked task notice asked to open its finished task's target.
    TaskNotice(shared::task::TaskTarget),
    /// The window background's own.
    Background(crate::services::background::Message),
    /// The window's size, which the background renders at and the layers that
    /// size themselves to it need.
    Resized(iced::Size),
    /// iced handed the shell its native window, so the platform hooks that need
    /// the event loop can be installed.
    WindowAttached,
    /// The macOS window entered or left fullscreen, which hides the traffic
    /// lights.
    Fullscreen(bool),
    /// The task centre's own.
    Tasks(crate::services::tasks::Message),
    /// The platform asked the app to quit: `⌘Q`, the application menu, a logout.
    QuitRequested,
    /// A later launch was handed over; bring the window forward.
    FocusRequested,
    /// `move-selection`: Up and Down walk the instance list.
    MoveSelection(i32),
    /// The app-root overlays' own messages.
    Overlays(OverlayMessage),
    /// The screens' own messages.
    Screens(ScreenMessage),
}

impl App {
    /// The shell over the loaded config, whose appearance decides the theme and
    /// whose language decides the catalogue.
    pub fn new(config: config::Config) -> Self {
        let mut shared = Shared::new(config);

        // The centre reports into the task binding's channel, which the shell
        // reads in its `subscription`: that is how a `Task`-less registry reaches
        // a `view`. A notice is logged until the notification centre's producer is
        // wired, and says so rather than disappearing.
        let sink: shared::task::TaskSink = crate::services::tasks::sink();
        let notice_sink: shared::notification::NoticeSink = crate::services::notifications::sink();
        let action = crate::services::notifications::task_action();

        let centre = crate::usecases::tasks::TaskCenter::new(sink, notice_sink, action);
        let title_bar = TitleBar::new();
        let overlays = Overlays::new(&mut shared);
        let screens = Screens::new(&shared);

        Self {
            shared,
            overlays,
            screens,
            notifications: crate::services::notifications::Notifications::new(),
            background: crate::services::background::Background::new(),
            centre,
            tasks: crate::services::tasks::Tasks::new(),
            config: crate::services::config::ConfigBinding::new(),
            title_bar,
        }
    }

    /// The shell with its first frames armed.
    ///
    /// A window reports its size only when it changes, so the first frame would
    /// otherwise draw a background one pixel wide: the size is asked for once,
    /// and what it answers is what everything that measures itself starts from.
    pub fn boot(config: config::Config) -> (Self, Task<Message>) {
        let mut app = Self::new(config);

        // The first run opens on the wizard; everything else starts on the game
        // screen. `config.setup_completed` is the only record of that choice.
        let first_run = !app.shared.config.setup_completed;
        if first_run {
            app.shared.navigation.current = Screen::Setup;
            app.shared.navigation.stage = crate::shared::TransitionStage::Starting;
            app.sync_setup_screen();
        }

        let size = iced::window::latest()
            .and_then(|window| iced::window::size(window).map(Message::Resized));

        // What the first frame draws with. A window that loads nothing shows the
        // chrome over an empty screen, which is not the interface.
        let accounts = crate::services::accounts::load(&mut app.shared).map(Message::Accounts);
        let refresh =
            crate::services::accounts::refresh_current(&mut app.shared).map(Message::Accounts);
        let instances = crate::screens::game::controller::instances::Listing::reload(
            app.screens.game_binding.list.sort(),
        )
        .map(|instances| {
            Message::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances)))
        });
        let attach = super::native::attach_window().map(|()| Message::WindowAttached);
        let favorites = app
            .overlays
            .content
            .load_favorites()
            .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
        let intro = if first_run {
            Task::batch([
                Task::perform(
                    async {
                        tokio::time::sleep(crate::shared::SETTLE).await;
                    },
                    |()| Message::Screens(ScreenMessage::SwapRunning),
                ),
                Task::perform(
                    async {
                        tokio::time::sleep(crate::shared::SETTLE + crate::shared::SWAP).await;
                    },
                    |()| Message::Screens(ScreenMessage::Settled),
                ),
            ])
        } else {
            Task::none()
        };

        (
            app,
            Task::batch([size, accounts, refresh, instances, attach, favorites, intro]),
        )
    }

    pub fn title(&self) -> String {
        "Conic Launcher".to_owned()
    }

    pub fn theme(&self) -> Theme {
        self.shared.tokens.theme()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let navigation_before = self.shared.navigation.clone();
        let open_before = self.overlay_open_snapshot();
        let dialog_before = self.shared.dialogs.open;
        let settings_open_before = self.overlays.settings.is_open();
        let notifications_visible_before = self.notifications.visible();
        let palette_visible_before = self.overlays.palette.visible();
        let content_open_before = self.overlays.content_open;
        let task = self.route(message);
        let navigation = self.reconcile_navigation(&navigation_before);
        let settle = self
            .overlays
            .layers
            .track_closes(open_before, self.overlay_open_snapshot());
        let dialog_settle = self.track_dialog_close(dialog_before, self.shared.dialogs.open);
        let settings_open = if !settings_open_before && self.overlays.settings.is_open() {
            self.overlays
                .settings
                .opened(&self.shared)
                .map(|inner| Message::Overlays(OverlayMessage::Settings(inner)))
        } else {
            Task::none()
        };
        let overlay_offset = if settings_open_before != self.overlays.settings.is_open()
            || notifications_visible_before != self.notifications.visible()
        {
            self.background
                .update(
                    crate::services::background::Message::Overlays {
                        settings: self.overlays.settings.is_open(),
                        notifications: self.notifications.visible(),
                    },
                    &mut self.shared,
                )
                .map(Message::Background)
        } else {
            Task::none()
        };
        let palette_visible = self.overlays.palette.visible();
        let palette_focus = if !palette_visible_before && palette_visible {
            palette::palette_focus()
        } else if palette_visible_before && !palette_visible {
            palette::palette_unfocus()
        } else {
            Task::none()
        };
        let palette_scroll = self.sync_palette();
        let content_sync = self.sync_content_instance();
        let content_resize = if !content_open_before && self.overlays.content_open {
            self.resize_content(self.shared.window_size)
        } else {
            Task::none()
        };
        self.sync_content_detail_task();

        // Everything a surface draws is projected after the message, not before
        // it: a listing that just landed, a setting that was just written and an
        // overlay that just opened are all in the frame that follows them.
        let install = self.screens.game_binding.list.current_id().and_then(|id| {
            self.centre
                .active_on(shared::task::TaskKind::GameInstall, id)
        });
        let mut data = self
            .screens
            .game_binding
            .data(&self.shared, install.as_ref());
        self.screens.game_shell.quick_join.apply(&mut data);
        self.shared.game = data;

        // The bar's own projection: the chip, the field's placeholder and the
        // hotkey, none of which the widget can read for itself.
        self.title_bar.set_data(self.title_bar_data());
        self.title_bar.set_fullscreen(self.shared.window.fullscreen);

        // The create dialog's flag is the shell's: when it asks for that dialog the
        // binding resets its form and starts the manifest fetch.
        if self.shared.dialogs.open == Some(super::shared::Dialog::CreateInstance)
            && !self.overlays.create_instance.is_open()
        {
            let opened = self
                .overlays
                .create_instance
                .opened()
                .map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner)));

            return Task::batch([
                task,
                navigation,
                opened,
                settle,
                dialog_settle,
                settings_open,
                overlay_offset,
                palette_focus,
                palette_scroll,
                content_sync,
                content_resize,
            ]);
        }

        Task::batch([
            task,
            navigation,
            settle,
            dialog_settle,
            settings_open,
            overlay_offset,
            palette_focus,
            palette_scroll,
            content_sync,
            content_resize,
        ])
    }

    /// Keeps a closed confirmation mounted for its leave animation and drops it
    /// once the animation's timer fires.
    fn track_dialog_close(
        &mut self,
        before: Option<super::shared::Dialog>,
        after: Option<super::shared::Dialog>,
    ) -> Task<Message> {
        if after.is_some() {
            self.overlays.dialogs.clear_leaving();

            return Task::none();
        }

        if let Some(dialog) = before
            && crate::overlays::dialogs::controller::is_confirmation(dialog)
        {
            let generation = self.overlays.dialogs.begin_leave(dialog);

            return Task::perform(
                async move {
                    tokio::time::sleep(
                        crate::graphics::widgets::containers::popup_dialog::EXIT_DURATION,
                    )
                    .await;
                },
                move |()| Message::Overlays(OverlayMessage::DialogLeaveSettled(generation)),
            );
        }

        Task::none()
    }

    /// One message, and what the shell does about it.
    fn route(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Navigate(screen) => self.navigate(screen),
            Message::Escape => self.escape(),
            Message::TitleBar(inner) => self.title_bar_message(inner),
            Message::ConfigChanged => self.config_changed(),
            Message::Config(inner) => self.config_message(inner),
            Message::Accounts(inner) => self.accounts_message(inner),
            Message::Notifications(inner) => {
                self.notifications.update(inner).map(Message::Notifications)
            }
            Message::TaskNotice(target) => self.task_notice(target),
            Message::Tasks(crate::services::tasks::Message::Event(event)) => {
                self.tasks_event(event)
            }
            Message::Background(inner) => self.background_message(inner),
            Message::Resized(size) => self.resized(size),
            Message::WindowAttached => self.window_attached(),
            Message::Fullscreen(fullscreen) => self.fullscreen(fullscreen),
            Message::QuitRequested => self.quit_requested(),
            Message::FocusRequested => iced::window::latest().and_then(iced::window::gain_focus),
            Message::MoveSelection(delta) => self.move_selection(delta),
            Message::Overlays(inner) => self.route_overlay(inner),
            Message::Screens(inner) => self.route_screen(inner),
        }
    }

    /// One overlay message, answered by the overlay it belongs to.
    fn route_overlay(&mut self, message: OverlayMessage) -> Task<Message> {
        match message {
            OverlayMessage::Overlay(overlays::Message::AppScrim) => self.app_scrim(),
            OverlayMessage::Overlay(overlays::Message::PaletteScrim) => self.palette_scrim(),
            OverlayMessage::Overlay(inner) => self.route_overlay_surface(inner),
            OverlayMessage::Music(inner) => self.music_message(inner),
            OverlayMessage::Settings(inner) => self.settings_message(inner),
            OverlayMessage::Crash(inner) => self.crash_message(inner),
            OverlayMessage::Dialogs(inner) => self.dialogs_message(inner),
            OverlayMessage::DialogConfirm => self.dialog_confirm(),
            OverlayMessage::DialogShortcut(index) => self.dialog_shortcut(index),
            OverlayMessage::DialogLeaveSettled(generation) => self.dialog_leave_settled(generation),
            OverlayMessage::InstanceSettings(inner) => self.instance_settings_message(inner),
            OverlayMessage::News(inner) => self.news_message(inner),
            OverlayMessage::NewsDetail(inner) => self.news_detail_message(inner),
            OverlayMessage::CreateInstance(inner) => self.create_instance_message(inner),
            OverlayMessage::Multiplayer(inner) => self.multiplayer_message(inner),
            OverlayMessage::Content(inner) => self.content_message(inner),
            OverlayMessage::WorldMap(inner) => self.world_map_message(inner),
            OverlayMessage::ContentIgnored => self.content_ignored(),
            OverlayMessage::Palette(inner) => self.palette_message(inner),
            OverlayMessage::AccountAdd(inner) => self.account_add_flow(inner),
            OverlayMessage::Details(inner) => self.details_message(inner),
            OverlayMessage::InstanceMenuSettled => self.instance_menu_settled(),
            OverlayMessage::OverlaySettled(slot, generation) => {
                self.overlay_settled(slot, generation)
            }
            OverlayMessage::OpenDeleteInstance(instance) => self.open_delete_instance(instance),
            OverlayMessage::ReopenInstanceSettings(id) => self.reopen_instance_settings(id),
        }
    }

    /// A layered surface's own message, translated to its binding.
    fn route_overlay_surface(&mut self, message: overlays::Message) -> Task<Message> {
        match message {
            overlays::Message::Settings(inner) => self.drawer(inner),
            overlays::Message::Palette(inner) => self.palette_overlay_message(inner),
            overlays::Message::Notifications(inner) => self.notice(inner),
            overlays::Message::Music(inner) => self.player(inner),
            overlays::Message::AccountSummary(inner) => self.account_summary(inner),
            overlays::Message::AccountAdd(inner) => self.account_add_ui(inner),
            overlays::Message::InstanceMenu(inner) => self.instance_menu_message(inner),
            overlays::Message::AccountDetails(inner) => self.account_details(inner),
            overlays::Message::Crash(inner) => self.crash_message(inner),
            overlays::Message::News(news) => self.news_overlay_message(news),
            overlays::Message::Dropdown(inner) => self.dropdown_overlay_message(inner),
            other => {
                log::debug!(target: "app", "an overlay reported {other:?}; its binding is not wired yet");

                Task::none()
            }
        }
    }

    /// One screen message, answered by the screen it belongs to.
    fn route_screen(&mut self, message: ScreenMessage) -> Task<Message> {
        match message {
            ScreenMessage::Game(inner) => self.game_message(inner),
            ScreenMessage::Launch(inner) => self.launch_screen_message(inner),
            ScreenMessage::Setup(inner) => self.wizard_message(inner),
            ScreenMessage::Wizard(inner) => self.setup_binding_message(inner),
            ScreenMessage::LaunchFlow(inner) => self.launch_flow(inner),
            ScreenMessage::OpenLaunch => self.open_launch(),
            ScreenMessage::InstancesSelecting(instances, id) => {
                self.instances_selecting(instances, id)
            }
            ScreenMessage::Instances(instances) => self.instances_landed(instances),
            ScreenMessage::QuickJoin(read) => self.quick_join_loaded(read),
            ScreenMessage::SwapRunning => self.swap_running(),
            ScreenMessage::Settled => self.settled(),
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch([
            crate::services::accounts::subscription().map(Message::Accounts),
            crate::overlays::command_palette::controller::subscription()
                .map(|inner| Message::Overlays(OverlayMessage::Palette(inner))),
            self.overlays
                .music
                .subscription()
                .map(|inner| Message::Overlays(OverlayMessage::Music(inner))),
            self.background
                .subscription(&self.shared)
                .map(Message::Background),
            crate::services::tasks::subscription().map(Message::Tasks),
            crate::services::notifications::subscription().map(Message::Notifications),
            crate::services::notifications::target_subscription().map(Message::TaskNotice),
            setup::reopen_subscription(),
            super::native::quit_requests().map(|()| Message::QuitRequested),
            super::native::focus_requests().map(|()| Message::FocusRequested),
            super::native::fullscreen_changes().map(Message::Fullscreen),
            // A close button on the frame runs the same flow as `⌘W`.
            iced::window::close_requests().map(|_| Message::QuitRequested),
            // The window's size drives the background, the overlays and the game
            // screen's right-aligned list.
            iced::window::resize_events().map(|(_window, size)| Message::Resized(size)),
            // The window's key shortcuts: `⌘W`, Escape and Up/Down. While the
            // palette owns the keyboard its own subscription answers Escape,
            // Enter and the arrows.
            iced::keyboard::listen()
                .with(self.overlays.palette.visible())
                .filter_map(|(palette_open, event)| match event {
                    iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                        if palette_open && palette_key(key.as_ref()) {
                            return None;
                        }
                        on_key(key, modifiers)
                    }
                    _ => None,
                }),
            // The pointer drives the background's parallax, and only while the
            // setting asks for it: a listener that wakes on every motion for a
            // feature that is off is a cost with no picture.
            if self.shared.config.appearance.background_parallax {
                iced::event::listen_with(on_pointer)
            } else {
                iced::Subscription::none()
            },
            // The Conic Nexus session's notices, its download's readings and its
            // peer clock: three streams the dialog cannot own.
            self.overlays
                .multiplayer
                .subscription()
                .map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner))),
        ])
    }
}

/// The keys the open palette owns, which the app-wide shortcuts must leave alone.
fn palette_key(key: iced::keyboard::Key<&str>) -> bool {
    use iced::keyboard::{Key, key::Named};

    matches!(
        key,
        Key::Named(Named::Escape | Named::Enter | Named::ArrowUp | Named::ArrowDown)
    )
}

/// The window's key shortcuts.
///
/// The command key is the command key on macOS and the control key everywhere
/// else, which is what iced's [`Modifiers::command`](iced::keyboard::Modifiers::command)
/// is too. `⌘Q` is bound here as well as on the platform's terminate hook: an
/// unpackaged run has no application menu, so AppKit never sees the key.
pub(super) fn on_key(
    key: iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Message> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    if modifiers.command() {
        // `⌘/` belongs to the command palette's own subscription, which also
        // sees it while its search field has focus.
        if let Key::Character("w" | "W" | "q" | "Q") = key.as_ref() {
            return Some(Message::QuitRequested);
        }
    }

    match key.as_ref() {
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::Enter) => Some(Message::Overlays(OverlayMessage::DialogConfirm)),
        Key::Character(c) if !modifiers.command() && !modifiers.control() && !modifiers.alt() => {
            let mut chars = c.chars();
            match (chars.next(), chars.next()) {
                (Some(digit @ '1'..='9'), None) => Some(Message::Overlays(
                    OverlayMessage::DialogShortcut((digit as u8 - b'0') as usize),
                )),
                _ => None,
            }
        }
        Key::Named(Named::ArrowUp) => Some(Message::MoveSelection(-1)),
        Key::Named(Named::ArrowDown) => Some(Message::MoveSelection(1)),
        _ => None,
    }
}

/// The pointer, for the background's parallax: its position while it is inside the
/// window, and `None` once it leaves — leaving is a target of zero, not a position,
/// so the picture eases back rather than snapping.
pub(super) fn on_pointer(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use crate::services::background::Message as Background;

    match event {
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => Some(
            Message::Background(Background::Pointer(Some((position.x, position.y)))),
        ),
        iced::Event::Mouse(iced::mouse::Event::CursorLeft) => {
            Some(Message::Background(Background::Pointer(None)))
        }
        _ => None,
    }
}
