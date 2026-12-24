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

use accounts::AccountPanels;
use game::GameShell;
use instance_menu::InstanceMenu;
use layers::Layers;
pub use layers::OverlaySlot;

/// The screens `globals/navigation.slint` names, and the only values
/// `Navigation.current-screen` ever holds.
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
    /// The feature controllers: one state per area, each projecting a domain
    /// into `Shared` or into the surface it fills.
    music: crate::services::music::MusicBinding,
    settings: crate::overlays::settings::controller::SettingsBinding,
    crash: crate::overlays::crash::controller::CrashBinding,
    dialogs: crate::overlays::dialogs::controller::DialogState,
    instance_settings: crate::overlays::instance_settings::controller::InstanceSettings,
    setup: crate::screens::setup::controller::Setup,
    notifications: crate::services::notifications::Notifications,
    news: crate::overlays::news::controller::News,
    /// The changelog detail, which is the second half of the news browser.
    news_detail: crate::overlays::news::detail::NewsDetail,
    /// The detail panel's visibility, kept apart from the document so the panel
    /// can slide away before `detail-hidden` drops it.
    news_detail_visible: bool,
    /// The create-instance dialog: its form, its manifest and its loader lists.
    create_instance: crate::overlays::create_instance::controller::CreateInstance,
    /// The Conic Nexus dialog.
    multiplayer: crate::overlays::multiplayer::controller::Multiplayer,
    background: crate::services::background::Background,
    /// The task centre: the one registry of downloads and installs. The shell
    /// owns it, as `main` did on the Slint side, and the launch binding is what
    /// will take its exclusive lane.
    #[allow(dead_code)]
    centre: std::sync::Arc<crate::usecases::tasks::TaskCenter>,
    /// What the centre reports, projected into `Shared::tasks`.
    tasks: crate::services::tasks::Tasks,
    /// The account panels and the add-account overlay's own state.
    account_panels: AccountPanels,
    /// The instance list's context menu.
    instance_menu: InstanceMenu,
    /// The app-root floating dropdown list.
    dropdown: crate::overlays::dropdown_overlay::Dropdown,
    /// The command palette's own state.
    palette: crate::overlays::command_palette::controller::CommandPalette,
    /// The command palette's transient pointer and scroll state.
    palette_shell: palette::PaletteShell,
    /// Overlay layers still mounted for their exit animation.
    layers: Layers,
    /// The content manager: four grids, their filters and the two detail panels.
    content: crate::overlays::content::controller::Content,
    /// The save-detail world map's tile queue and renders.
    world_map: crate::overlays::content::world_map_data::WorldMapBinding,
    /// Whether the overlay is up, and which list it drew last.
    content_open: bool,
    /// `LaunchState`: the flow that takes the task centre's exclusive lane.
    launch: crate::screens::launch::controller::LaunchBinding,
    /// `GameState`, projected. Its `data` takes `&mut self` because it caches the
    /// rows it built, so the shell refreshes it once per update and the screen
    /// draws it from `Shared`.
    game: crate::screens::game::controller::Game,
    /// The game screen's shell-side state, including the quick-join read.
    game_shell: GameShell,
    /// `AppConfig.changed`: re-resolves the theme and the catalogue, then writes
    /// the config back after a delay. The drawer and every other surface that
    /// edits a setting publish [`Message::ConfigChanged`].
    config: crate::services::config::ConfigBinding,
    title_bar: TitleBar,
    screens: Screens,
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
    /// The window chrome's own, which `window/title-bar.slint` raised.
    TitleBar(title_bar::Message),
    /// An app-root layer's, which `app.slint` raised.
    Overlay(overlays::Message),
    /// A setting was written: `AppConfig.changed`'s handler re-resolves what the
    /// config decides and arms the write-back. The settings drawer's own binding
    /// is what will publish it, once it is wired.
    #[allow(dead_code)]
    ConfigChanged,
    /// The write-back window elapsed.
    Config(crate::services::config::Message),
    /// The account store's own.
    Accounts(crate::services::accounts::Message),
    /// The add-account overlay's asynchronous replies.
    AccountAdd(account_add_controller::Message),
    /// The account page's own.
    Details(crate::overlays::account_details::controller::Message),
    /// The command palette's own.
    Palette(crate::overlays::command_palette::controller::Message),
    /// The music player's own.
    Music(crate::services::music::Message),
    /// The settings drawer's own.
    Settings(crate::overlays::settings::controller::Message),
    /// The crash prompt's own.
    Crash(crate::overlays::crash::controller::Message),
    /// The dialog layer's own.
    Dialogs(crate::overlays::dialogs::controller::Message),
    /// Enter, or the `1` shortcut: press the confirmation's affirmative action.
    DialogConfirm,
    /// A numbered shortcut, `1` through `9`, on the confirmation's buttons.
    DialogShortcut(usize),
    /// A confirmation's leave animation finished and its layer may unmount.
    DialogLeaveSettled(u64),
    /// The create-instance dialog's own.
    InstanceSettings(crate::overlays::instance_settings::controller::Message),
    /// The first-run wizard's binding.
    Wizard(crate::screens::setup::controller::Message),
    /// The notification centre's own.
    Notifications(crate::services::notifications::Message),
    /// The news browser's own.
    News(crate::overlays::news::controller::Message),
    /// The changelog detail's own: its body and hero landing, its scroller, a link.
    NewsDetail(crate::overlays::news::detail::Message),
    /// The create-instance dialog's own.
    CreateInstance(crate::overlays::create_instance::controller::Message),
    /// The Conic Nexus dialog's own.
    Multiplayer(crate::overlays::multiplayer::controller::Message),
    /// The world map's tile queue and its renders.
    WorldMap(crate::overlays::content::world_map_data::Message),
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
    /// The screen swap's 16ms start hold elapsed: the outgoing screen begins its
    /// exit.
    SwapRunning,
    /// The screen swap's 250ms elapsed: the outgoing screen unmounts.
    Settled,
    /// The instance the delete prompt is about, read off the runtime.
    OpenDeleteInstance(Option<Box<instance::Instance>>),
    /// The instance whose picture just changed: the drawer re-reads it, because
    /// `has_background` is the file's existence.
    ReopenInstanceSettings(String),
    /// A listing that also selects one instance as it lands: what the create
    /// dialog asks for when the new instance is written.
    InstancesSelecting(std::sync::Arc<Vec<instance::Instance>>, String),
    /// The quick-join read for one instance came back, behind an `Arc` because a
    /// message is cloned per route and a view holds every world's icon.
    QuickJoin(std::sync::Arc<(String, crate::usecases::quick_join::QuickJoinView)>),
    /// The listing the game screen's reload produced.
    ///
    /// Behind an `Arc` because a message is cloned per route and an instance is
    /// not: the listing is read once and shared by every copy.
    Instances(std::sync::Arc<Vec<instance::Instance>>),
    /// The task centre's own.
    Tasks(crate::services::tasks::Message),
    /// A clicked task notice asked to open its finished task's target.
    TaskNotice(shared::task::TaskTarget),
    /// The content manager's own.
    Content(crate::overlays::content::controller::Message),
    /// A press the content manager's panels report that its binding has no
    /// counterpart for: deleting a modpack file, which the domain crate has no use
    /// case for either.
    ContentIgnored,
    /// The launch flow's own.
    LaunchFlow(crate::screens::launch::controller::Message),
    /// The instance read finished: open the launch screen when it produced one.
    OpenLaunch,
    /// The platform asked the app to quit: `⌘Q`, the application menu, a logout.
    QuitRequested,
    /// A later launch was handed over; bring the window forward.
    FocusRequested,
    /// The instance menu's 200ms reveal has run its course: the layer unmounts.
    InstanceMenuSettled,
    /// An overlay layer's leave track has finished and the shell may drop it.
    OverlaySettled(OverlaySlot, u64),
    /// `move-selection`: Up and Down walk the instance list.
    MoveSelection(i32),
    Game(screens::game::Message),
    Launch(screens::launch::Message),
    Setup(screens::setup::Message),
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
        let screens = Screens::new(&shared);

        let music = crate::services::music::MusicBinding::new(&mut shared);
        let settings = crate::overlays::settings::controller::SettingsBinding::new(&shared);

        Self {
            shared,
            music,
            settings,
            crash: crate::overlays::crash::controller::CrashBinding::new(),
            dialogs: crate::overlays::dialogs::controller::DialogState::new(),
            instance_settings:
                crate::overlays::instance_settings::controller::InstanceSettings::new(),
            setup: crate::screens::setup::controller::Setup::new(),
            notifications: crate::services::notifications::Notifications::new(),
            news: crate::overlays::news::controller::News::default(),
            news_detail: crate::overlays::news::detail::NewsDetail::default(),
            news_detail_visible: false,
            create_instance: crate::overlays::create_instance::controller::CreateInstance::new(),
            multiplayer: crate::overlays::multiplayer::controller::Multiplayer::new(),
            background: crate::services::background::Background::new(),
            game: crate::screens::game::controller::Game::new(),
            game_shell: GameShell::new(),
            launch: crate::screens::launch::controller::LaunchBinding::new(),
            content: crate::overlays::content::controller::Content::default(),
            world_map: crate::overlays::content::world_map_data::WorldMapBinding::new(),
            content_open: false,
            account_panels: AccountPanels::new(),
            instance_menu: InstanceMenu::default(),
            dropdown: crate::overlays::dropdown_overlay::Dropdown::default(),
            palette: crate::overlays::command_palette::controller::CommandPalette::default(),
            palette_shell: palette::PaletteShell::default(),
            layers: Layers::default(),
            centre,
            tasks: crate::services::tasks::Tasks::new(),
            config: crate::services::config::ConfigBinding::new(),
            title_bar,
            screens,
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
        let instances =
            crate::screens::game::controller::instances::Listing::reload(app.game.list.sort())
                .map(|instances| Message::Instances(std::sync::Arc::new(instances)));
        let attach = super::native::attach_window().map(|()| Message::WindowAttached);
        let favorites = app.content.load_favorites().map(Message::Content);
        let intro = if first_run {
            Task::batch([
                Task::perform(
                    async {
                        tokio::time::sleep(crate::shared::SETTLE).await;
                    },
                    |()| Message::SwapRunning,
                ),
                Task::perform(
                    async {
                        tokio::time::sleep(crate::shared::SETTLE + crate::shared::SWAP).await;
                    },
                    |()| Message::Settled,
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
        let settings_open_before = self.settings.is_open();
        let notifications_visible_before = self.notifications.visible();
        let palette_visible_before = self.palette.visible();
        let content_open_before = self.content_open;
        let task = self.route(message);
        let navigation = self.reconcile_navigation(&navigation_before);
        let settle = self
            .layers
            .track_closes(open_before, self.overlay_open_snapshot());
        let dialog_settle = self.track_dialog_close(dialog_before, self.shared.dialogs.open);
        let settings_open = if !settings_open_before && self.settings.is_open() {
            self.settings.opened(&self.shared).map(Message::Settings)
        } else {
            Task::none()
        };
        let overlay_offset = if settings_open_before != self.settings.is_open()
            || notifications_visible_before != self.notifications.visible()
        {
            self.background
                .update(
                    crate::services::background::Message::Overlays {
                        settings: self.settings.is_open(),
                        notifications: self.notifications.visible(),
                    },
                    &mut self.shared,
                )
                .map(Message::Background)
        } else {
            Task::none()
        };
        let palette_visible = self.palette.visible();
        let palette_focus = if !palette_visible_before && palette_visible {
            palette::palette_focus()
        } else if palette_visible_before && !palette_visible {
            palette::palette_unfocus()
        } else {
            Task::none()
        };
        let palette_scroll = self.sync_palette();
        let content_sync = self.sync_content_instance();
        let content_resize = if !content_open_before && self.content_open {
            self.resize_content(self.shared.window_size)
        } else {
            Task::none()
        };
        self.sync_content_detail_task();

        // Everything a surface draws is projected after the message, not before
        // it: a listing that just landed, a setting that was just written and an
        // overlay that just opened are all in the frame that follows them.
        let install = self.game.list.current_id().and_then(|id| {
            self.centre
                .active_on(shared::task::TaskKind::GameInstall, id)
        });
        let mut data = self.game.data(&self.shared, install.as_ref());
        self.game_shell.quick_join.apply(&mut data);
        self.shared.game = data;

        // The bar's own projection: the chip, the field's placeholder and the
        // hotkey, none of which the widget can read for itself.
        self.title_bar.set_data(self.title_bar_data());
        self.title_bar.set_fullscreen(self.shared.window.fullscreen);

        // The create dialog's flag is the shell's: when it asks for that dialog the
        // binding resets its form and starts the manifest fetch.
        if self.shared.dialogs.open == Some(super::shared::Dialog::CreateInstance)
            && !self.create_instance.is_open()
        {
            let opened = self.create_instance.opened().map(Message::CreateInstance);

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
            self.dialogs.clear_leaving();

            return Task::none();
        }

        if let Some(dialog) = before
            && crate::overlays::dialogs::controller::is_confirmation(dialog)
        {
            let generation = self.dialogs.begin_leave(dialog);

            return Task::perform(
                async move {
                    tokio::time::sleep(
                        crate::graphics::widgets::containers::popup_dialog::EXIT_DURATION,
                    )
                    .await;
                },
                move |()| Message::DialogLeaveSettled(generation),
            );
        }

        Task::none()
    }

    /// One message, and what the shell does about it.
    fn route(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Navigate(screen) => self.navigate(screen),
            Message::SwapRunning => self.swap_running(),
            Message::Settled => self.settled(),
            Message::Escape => self.escape(),
            Message::InstanceMenuSettled => self.instance_menu_settled(),
            Message::OverlaySettled(slot, generation) => self.overlay_settled(slot, generation),
            Message::MoveSelection(delta) => self.move_selection(delta),
            Message::TitleBar(inner) => self.title_bar_message(inner),
            Message::Overlay(overlays::Message::AppScrim) => self.app_scrim(),
            Message::Overlay(overlays::Message::PaletteScrim) => self.palette_scrim(),
            Message::QuitRequested => self.quit_requested(),
            Message::FocusRequested => iced::window::latest().and_then(iced::window::gain_focus),
            Message::LaunchFlow(inner) => self.launch_flow(inner),
            Message::OpenLaunch => self.open_launch(),
            Message::ContentIgnored => self.content_ignored(),
            Message::Content(inner) => self.content_message(inner),
            Message::Tasks(crate::services::tasks::Message::Event(event)) => {
                self.tasks_event(event)
            }
            Message::TaskNotice(target) => self.task_notice(target),
            Message::Overlay(inner) => match inner {
                overlays::Message::Settings(inner) => self.drawer(inner),
                overlays::Message::Palette(inner) => self.palette(inner),
                overlays::Message::Notifications(inner) => self.notice(inner),
                overlays::Message::Music(inner) => self.player(inner),
                overlays::Message::AccountSummary(inner) => self.account_summary(inner),
                overlays::Message::AccountAdd(inner) => self.account_add_ui(inner),
                overlays::Message::InstanceMenu(inner) => self.instance_menu(inner),
                overlays::Message::AccountDetails(inner) => self.account_details(inner),
                overlays::Message::Crash(inner) => self.crash_message(inner),
                overlays::Message::News(news) => self.news_overlay_message(news),
                overlays::Message::Dropdown(inner) => self.dropdown_overlay_message(inner),
                other => {
                    log::debug!(target: "app", "an overlay reported {other:?}; its binding is not wired yet");

                    Task::none()
                }
            },
            Message::ConfigChanged => self.config_changed(),
            Message::Config(inner) => self.config_message(inner),
            Message::Details(inner) => self.details_message(inner),
            Message::Accounts(inner) => self.accounts_message(inner),
            Message::AccountAdd(inner) => self.account_add_flow(inner),
            Message::Palette(inner) => self.palette_message(inner),
            Message::Music(inner) => self.music_message(inner),
            Message::Settings(inner) => self.settings_message(inner),
            Message::Crash(inner) => self.crash_message(inner),
            Message::Dialogs(inner) => self.dialogs_message(inner),
            Message::DialogConfirm => self.dialog_confirm(),
            Message::DialogShortcut(index) => self.dialog_shortcut(index),
            Message::DialogLeaveSettled(generation) => self.dialog_leave_settled(generation),
            Message::InstanceSettings(inner) => self.instance_settings_message(inner),
            Message::Wizard(inner) => self.setup_binding_message(inner),
            Message::Notifications(inner) => {
                self.notifications.update(inner).map(Message::Notifications)
            }
            Message::News(inner) => self.news_message(inner),
            Message::NewsDetail(inner) => self.news_detail_message(inner),
            Message::WorldMap(inner) => self.world_map_message(inner),
            Message::CreateInstance(inner) => self.create_instance_message(inner),
            Message::Multiplayer(inner) => self.multiplayer_message(inner),
            Message::Background(inner) => self.background_message(inner),
            Message::ReopenInstanceSettings(id) => self.reopen_instance_settings(id),
            Message::OpenDeleteInstance(instance) => self.open_delete_instance(instance),
            Message::QuickJoin(read) => self.quick_join_loaded(read),
            Message::InstancesSelecting(instances, id) => self.instances_selecting(instances, id),
            Message::Instances(instances) => self.instances_landed(instances),
            Message::WindowAttached => self.window_attached(),
            Message::Fullscreen(fullscreen) => self.fullscreen(fullscreen),
            Message::Resized(size) => self.resized(size),
            Message::Game(inner) => self.game_message(inner),
            Message::Setup(inner) => self.wizard_message(inner),
            Message::Launch(inner) => self.launch_screen_message(inner),
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch([
            crate::services::accounts::subscription().map(Message::Accounts),
            crate::overlays::command_palette::controller::subscription().map(Message::Palette),
            self.music.subscription().map(Message::Music),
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
            // `app.slint`'s `FocusScope`: `⌘W`, Escape and Up/Down. While the
            // palette owns the keyboard its own subscription answers Escape,
            // Enter and the arrows.
            iced::keyboard::listen()
                .with(self.palette.visible())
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
            self.multiplayer.subscription().map(Message::Multiplayer),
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

/// The window's key shortcuts, which `app.slint`'s `FocusScope` binds.
///
/// Slint's `Control` is the command key on macOS and the control key everywhere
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
