// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use iced::widget::column;
use iced::{Element, Task, Theme};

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
    /// The two account panels' open state, which the title bar's chip reaches from
    /// every screen.
    account_summary_open: bool,
    account_details_open: bool,
    /// The account chosen from the summary, applied once its leave finishes so
    /// the outgoing list keeps its order until it is gone.
    pending_account_selection: Option<String>,
    /// The add-account overlay's open state.
    account_add_open: bool,
    account_add: account_add_controller::AccountAddFlow,
    /// The instance list's context menu, which the game screen opens on a
    /// right-click and the app root draws above the bar.
    instance_menu_open: bool,
    /// Where that right-click landed, in window coordinates.
    instance_menu_anchor: (f32, f32),
    /// The instance the context menu was raised over: a right-click does not
    /// select it, so the menu cannot read the current one.
    instance_menu_key: Option<String>,
    /// The closing half of the menu's reveal: the layer stays mounted while the
    /// band shrinks back, since iced unmounts an element the moment its layer
    /// stops asking for it.
    instance_menu_closing: bool,
    /// Overlay layers still mounted for their exit animation, and the generation
    /// that lets a stale settle timer be ignored after a reopen.
    overlay_closing: [Option<u64>; OVERLAY_SLOTS],
    overlay_generation: [u64; OVERLAY_SLOTS],
    /// The content manager: four grids, their filters and the two detail panels.
    content: crate::overlays::content::controller::Content,
    /// Whether the overlay is up, and which list it drew last.
    content_open: bool,
    /// `LaunchState`: the flow that takes the task centre's exclusive lane.
    launch: crate::screens::launch::controller::LaunchBinding,
    /// `GameState`, projected. Its `data` takes `&mut self` because it caches the
    /// rows it built, so the shell refreshes it once per update and the screen
    /// draws it from `Shared`.
    game: crate::screens::game::controller::Game,
    /// The quick-join panel's worlds and servers, which are read off the current
    /// instance on its own clock and written over the screen's data.
    quick_join: crate::screens::game::quick_join_data::QuickJoin,
    /// The instance whose quick-join targets are loaded (or loading), so a new
    /// selection starts a fresh read and a late answer for the old one is dropped.
    quick_join_for: Option<String>,
    /// `AppConfig.changed`: re-resolves the theme and the catalogue, then writes
    /// the config back after a delay. The drawer and every other surface that
    /// edits a setting publish [`Message::ConfigChanged`].
    config: crate::services::config::ConfigBinding,
    title_bar: TitleBar,
    screens: Screens,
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

/// The shell's messages: its own navigation, and each screen's.
///
fn launch_error(
    dialog: crate::usecases::launch::LaunchDialog,
) -> crate::overlays::dialogs::launch_errors::LaunchError {
    use crate::overlays::dialogs::launch_errors::LaunchError;
    use crate::usecases::launch::LaunchDialog;

    match dialog {
        LaunchDialog::NoAccount => LaunchError::NoAccount,
        LaunchDialog::NoMicrosoftAccount => LaunchError::NoMicrosoftAccount,
        LaunchDialog::AccountRefreshFailed => LaunchError::AccountRefreshFailed,
        LaunchDialog::NoSuitableJava => LaunchError::NoSuitableJava,
    }
}

/// `open-instance-folder`: the instance's own root, in the file manager.
fn open_instance_folder(id: &str) {
    let path = storage::LOCATIONS.instances.get_instance_root(id);

    if let Err(error) = open::that(&path) {
        log::warn!(
            target: "app",
            "failed to open the instance folder {}: {error}",
            path.display()
        );
    }
}

/// The window's key shortcuts, which `app.slint`'s `FocusScope` binds.
///
/// Slint's `Control` is the command key on macOS and the control key everywhere
/// else, which is what iced's [`Modifiers::command`](iced::keyboard::Modifiers::command)
/// is too. `⌘Q` is bound here as well as on the platform's terminate hook: an
/// unpackaged run has no application menu, so AppKit never sees the key.
fn on_key(key: iced::keyboard::Key, modifiers: iced::keyboard::Modifiers) -> Option<Message> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    if modifiers.command() {
        match key.as_ref() {
            Key::Character("/") => {
                return Some(Message::TitleBar(title_bar::Message::OpenSearch));
            }
            Key::Character("w" | "W" | "q" | "Q") => return Some(Message::QuitRequested),
            _ => {}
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
fn on_pointer(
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

/// A filter chip in one of the news panel's three rows, as the binding's own
/// message. An empty value on the year and month rows is "all".
fn chip_filter(row: &str, value: &str) -> crate::overlays::news::controller::Message {
    match row {
        "type" => crate::overlays::news::controller::Message::SetKind(
            crate::usecases::news::NewsKind::from_key(value),
        ),
        "year" => crate::overlays::news::controller::Message::SetYear(value.parse().ok()),
        "month" => crate::overlays::news::controller::Message::SetMonth(value.parse().ok()),
        _ => crate::overlays::news::controller::Message::SetQuery(String::new()),
    }
}

/// Opens `url` in the reader's browser, reporting a refusal rather than dropping
/// it.
fn open_external_url(url: &str) -> Task<Message> {
    if url.is_empty() {
        return Task::none();
    }
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open '{url}': {error}");
    }

    Task::none()
}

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
            quick_join: crate::screens::game::quick_join_data::QuickJoin::idle(),
            quick_join_for: None,
            launch: crate::screens::launch::controller::LaunchBinding::new(),
            content: crate::overlays::content::controller::Content::default(),
            content_open: false,
            account_summary_open: false,
            account_details_open: false,
            pending_account_selection: None,
            account_add_open: false,
            account_add: account_add_controller::AccountAddFlow::new(),
            instance_menu_open: false,
            instance_menu_anchor: (0.0, 0.0),
            instance_menu_key: None,
            instance_menu_closing: false,
            overlay_closing: [None; OVERLAY_SLOTS],
            overlay_generation: [0; OVERLAY_SLOTS],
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

        (
            app,
            Task::batch([size, accounts, refresh, instances, attach]),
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
        let settings_open_before = self.shared.shell.open;
        let task = self.route(message);
        let navigation = self.reconcile_navigation(&navigation_before);
        let settle = self.track_overlay_closes(open_before, self.overlay_open_snapshot());
        let dialog_settle = self.track_dialog_close(dialog_before, self.shared.dialogs.open);
        let settings_open = if !settings_open_before && self.shared.shell.open {
            self.settings.opened(&self.shared).map(Message::Settings)
        } else {
            Task::none()
        };

        // Everything a surface draws is projected after the message, not before
        // it: a listing that just landed, a setting that was just written and an
        // overlay that just opened are all in the frame that follows them.
        let install = self.game.list.current_id().and_then(|id| {
            self.centre
                .active_on(shared::task::TaskKind::GameInstall, id)
        });
        let mut data = self.game.data(&self.shared, install.as_ref());
        self.quick_join.apply(&mut data);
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
            ]);
        }

        Task::batch([task, navigation, settle, dialog_settle, settings_open])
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

    /// Answers a screen change, whether it came through [`Message::Navigate`],
    /// Escape, or a controller that wrote `Shared::navigation` itself.
    ///
    /// The swap's timers, the outgoing slot, the launched game's refresh and the
    /// game-screen intro all belong to the shell, so they follow the screen that
    /// actually changed rather than whichever call site asked for it.
    fn reconcile_navigation(&mut self, before: &super::shared::Navigation) -> Task<Message> {
        let from = before.current;
        let to = self.shared.navigation.current;

        if from == to {
            return Task::none();
        }

        if to != Screen::Game && self.shared.shell.open {
            self.shared.shell.close();
        }

        self.screens.leaving = self.shared.navigation.leaving;

        let mut tasks = Vec::new();

        if from == Screen::Launch {
            if self.launch.cancel(&mut self.shared) {
                log::info!(
                    target: "launch",
                    "the launch screen was left; the launch was cancelled"
                );
            }
            if self.shared.dialogs.open == Some(super::shared::Dialog::LaunchErrors) {
                self.shared.dialogs.close();
            }
            tasks.push(self.reload_instances());
        }

        if to == Screen::Game {
            self.game.restart_intro();
        }

        // `app.slint`: the arriving screen is held one 16ms frame at its start
        // values, then the outgoing screen plays its exit over the 250ms it is
        // allowed before clearing `leaving-screen` unmounts it.
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(super::shared::SETTLE).await;
            },
            |()| Message::SwapRunning,
        ));
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(super::shared::SETTLE + super::shared::SWAP).await;
            },
            |()| Message::Settled,
        ));

        Task::batch(tasks)
    }

    /// Which overlay layers are open right now.
    fn overlay_open_snapshot(&self) -> [bool; OVERLAY_SLOTS] {
        [
            self.shared.shell.open,
            self.news.visible(),
            self.news_detail_visible,
            self.account_details_open,
            self.content_open,
            self.shared.crash.visible,
            self.account_summary_open,
            self.account_add_open,
            self.shared.music.panel_open,
            self.multiplayer.visible(),
            self.shared.palette.visible(),
            self.shared.dropdown.open,
        ]
    }

    /// Starts a settle timer when a layer closes, and keeps the layer mounted
    /// until it fires. A reopen invalidates the old timer through the generation.
    fn track_overlay_closes(
        &mut self,
        before: [bool; OVERLAY_SLOTS],
        after: [bool; OVERLAY_SLOTS],
    ) -> Task<Message> {
        let mut tasks = Vec::new();

        for (index, (&before, &after)) in before.iter().zip(after.iter()).enumerate() {
            if before == after {
                continue;
            }

            self.overlay_generation[index] = self.overlay_generation[index].wrapping_add(1);
            let generation = self.overlay_generation[index];

            if before && !after {
                self.overlay_closing[index] = Some(generation);
                let slot = overlay_slot(index);
                let duration = slot.leave();
                tasks.push(Task::perform(
                    async move {
                        tokio::time::sleep(duration).await;
                    },
                    move |()| Message::OverlaySettled(slot, generation),
                ));
            } else {
                self.overlay_closing[index] = None;
            }
        }

        Task::batch(tasks)
    }

    /// Whether `slot` is open or still playing its exit.
    fn overlay_active(&self, slot: OverlaySlot, open: bool) -> bool {
        open || self.overlay_closing[slot.index()].is_some()
    }

    /// One message, and what the shell does about it.
    fn route(&mut self, message: Message) -> Task<Message> {
        match message {
            // `Navigation.navigate`; `reconcile_navigation` plays the swap once
            // the message has been applied.
            Message::Navigate(screen) => {
                self.shared.navigation.navigate(screen);

                Task::none()
            }
            Message::SwapRunning => {
                self.shared.navigation.stage = super::shared::TransitionStage::Running;

                Task::none()
            }
            Message::Settled => {
                self.shared.navigation.leaving = None;
                self.shared.navigation.stage = super::shared::TransitionStage::Idle;
                self.screens.leaving = None;

                Task::none()
            }
            // `Navigation.escape` is the app-wide shortcut. The palette owns the
            // key while it is open — `command-palette.slint`'s own `key-pressed`
            // handler — and only otherwise does it return home.
            Message::Escape => {
                if self
                    .shared
                    .dialogs
                    .open
                    .is_some_and(crate::overlays::dialogs::controller::is_confirmation)
                {
                    return self
                        .dialogs
                        .cancel_current(&mut self.shared)
                        .map(Message::Dialogs);
                }

                if self.account_add_open {
                    self.close_account_add();

                    return Task::none();
                }

                if self.shared.palette.visible() {
                    return crate::overlays::command_palette::controller::update(
                        &mut self.shared,
                        crate::overlays::command_palette::controller::Message::Escape,
                    )
                    .map(Message::Palette);
                }

                self.shared.navigation.escape();

                Task::none()
            }
            // The menu's reveal has finished shrinking back: its layer unmounts.
            Message::InstanceMenuSettled => {
                self.instance_menu_closing = false;

                Task::none()
            }
            Message::OverlaySettled(slot, generation) => {
                if self.overlay_closing[slot.index()] == Some(generation) {
                    self.overlay_closing[slot.index()] = None;
                    if slot == OverlaySlot::NewsDetail && !self.news_detail_visible {
                        self.news_detail.hidden();
                    }
                    if slot == OverlaySlot::AccountSummary
                        && !self.account_summary_open
                        && let Some(key) = self.pending_account_selection.take()
                    {
                        return crate::services::accounts::select(&mut self.shared, &key)
                            .map(Message::Accounts);
                    }
                }

                Task::none()
            }
            // `move-selection`: Up and Down walk the instance list in display
            // order, opening the target's group and centring it.
            Message::MoveSelection(delta) => {
                if self.shared.navigation.current != Screen::Game || self.shared.palette.visible() {
                    return Task::none();
                }

                Task::done(Message::Game(screens::game::Message::MoveSelection(delta)))
            }
            // The bar's own presses on its platform controls are window
            // operations, which iced runs against the window it is given.
            Message::TitleBar(title_bar::Message::Minimize) => {
                iced::window::latest().and_then(|id| iced::window::minimize(id, true))
            }
            Message::TitleBar(title_bar::Message::ToggleMaximize) => {
                iced::window::latest().and_then(iced::window::toggle_maximize)
            }
            Message::TitleBar(title_bar::Message::Close) => {
                iced::window::latest().and_then(iced::window::close)
            }
            // The bar's own actions. Each one opens the surface the same button
            // opens in `title-bar.slint`; the bar itself answers only its window
            // controls.
            Message::TitleBar(inner) => {
                use title_bar::Message as Bar;

                match inner {
                    Bar::OpenSettings => {
                        if self.shared.shell.open {
                            self.shared.shell.close();
                        } else {
                            if self.shared.navigation.current != Screen::Game {
                                self.shared.navigation.navigate(Screen::Game);
                            }
                            self.shared.shell.open_settings();
                        }

                        Task::none()
                    }
                    Bar::OpenHome => Task::done(Message::Navigate(Screen::Game)),
                    Bar::OpenSearch => self.shared.palette.toggle().map(Message::Palette),
                    Bar::OpenNotifications => {
                        if !self.notifications.visible() {
                            crate::services::tasks::expire_previews(&mut self.shared);
                        }
                        self.notifications.toggle();

                        Task::none()
                    }
                    Bar::OpenAccount => {
                        if self.account_add_open {
                            self.close_account_add();

                            Task::none()
                        } else if self.account_summary_open {
                            self.account_summary_open = false;

                            Task::none()
                        } else if self.shared.accounts.has_account() {
                            self.account_summary_open = true;
                            self.account_details_open = false;

                            if let Some(key) = self.pending_account_selection.take() {
                                crate::services::accounts::select(&mut self.shared, &key)
                                    .map(Message::Accounts)
                            } else {
                                crate::services::accounts::load(&mut self.shared)
                                    .map(Message::Accounts)
                            }
                        } else {
                            self.open_account_add()
                        }
                    }
                    Bar::OpenNews => {
                        if self.news.visible() || self.news_detail_visible {
                            self.news_detail_visible = false;

                            Task::done(Message::News(
                                crate::overlays::news::controller::Message::Closed,
                            ))
                        } else {
                            Task::done(Message::News(
                                crate::overlays::news::controller::Message::Opened,
                            ))
                        }
                    }
                    Bar::ToggleMusic => {
                        Task::done(Message::Music(crate::services::music::Message::TogglePanel))
                    }
                    Bar::OpenMultiplayer => Task::done(Message::Multiplayer(
                        crate::overlays::multiplayer::controller::Message::Open,
                    )),
                    other => self.title_bar.update(other, &mut self.shared),
                }
            }
            // The overlay layers' flags are the shell's: a press on a dim closes
            // what is above it, and everything else is the layer's own.
            Message::Overlay(overlays::Message::AppScrim) => {
                let mut tasks = Vec::new();
                self.shared.shell.close();
                self.account_details_open = false;

                if self.news.visible() {
                    tasks.push(
                        self.news
                            .update(
                                crate::overlays::news::controller::Message::Closed,
                                &self.shared,
                            )
                            .map(Message::News),
                    );
                }

                tasks.push(self.player(iced_ui_music::Message::ClosePanel));

                if self.notifications.visible() {
                    self.notifications.close();
                }

                Task::batch(tasks)
            }
            Message::Overlay(overlays::Message::PaletteScrim) => {
                self.shared.palette.close();

                Task::none()
            }
            // A layer's own messages: the overlay reports the component's type,
            // and each domain is joined to its binding below.
            // A terminate request runs the same close flow as the window's own
            // button: ask first when a task is running, then leave.
            Message::QuitRequested => {
                // A terminate request runs the same close flow as the window's own
                // button: a running task asks first, and nothing running leaves.
                if self.shared.tasks.running() {
                    self.shared.dialogs.confirm_quit();

                    Task::none()
                } else {
                    iced::exit()
                }
            }
            Message::LaunchFlow(inner) => {
                use crate::screens::launch::controller::Message as LaunchMessage;

                let centre = std::sync::Arc::clone(&self.centre);
                // A request opens the launch screen once its instance is read;
                // the flow's own cancel and its reports leave the navigation
                // where it is unless they finish.
                let requested = matches!(
                    inner,
                    LaunchMessage::Request(_) | LaunchMessage::RequestWithTarget(_, _)
                );
                let dialog = match &inner {
                    LaunchMessage::Dialog(dialog) => Some(*dialog),
                    _ => None,
                };
                let finished = match &inner {
                    LaunchMessage::Finished {
                        quit_app,
                        pause_music,
                    } => Some((*quit_app, *pause_music)),
                    _ => None,
                };
                let task = self
                    .launch
                    .update(inner, &mut self.shared, &centre)
                    .map(Message::LaunchFlow);

                if let Some(dialog) = dialog {
                    self.dialogs
                        .raise_launch_error(&mut self.shared, launch_error(dialog));

                    return task;
                }

                if let Some((quit_app, pause_music)) = finished {
                    let mut tasks = vec![task];

                    if pause_music {
                        tasks.push(
                            self.music
                                .update(crate::services::music::Message::Pause, &mut self.shared)
                                .map(Message::Music),
                        );
                    }

                    if quit_app {
                        super::native::leave_dock();
                        tasks.push(iced::exit());
                    } else {
                        tasks.push(Task::done(Message::Navigate(Screen::Game)));
                    }

                    return Task::batch(tasks);
                }

                if requested {
                    // `read` proves an instance exists; a failed read must not
                    // open a blank launch screen.
                    task.chain(Task::done(Message::OpenLaunch))
                } else if self.launch.phase() == crate::screens::launch::controller::Phase::Idle
                    && self.shared.navigation.current == Screen::Launch
                {
                    // A cancel leaves nothing behind, so the screen it owned goes
                    // with it.
                    task.chain(Task::done(Message::Navigate(Screen::Game)))
                } else {
                    task
                }
            }
            Message::OpenLaunch => {
                if self.shared.launch.has_instance {
                    Task::done(Message::Navigate(Screen::Launch))
                } else {
                    Task::none()
                }
            }
            Message::ContentIgnored => {
                log::debug!(target: "app", "a content panel press has no binding counterpart");

                Task::none()
            }
            Message::Content(inner) => {
                let inner = inner.clone();
                let closing = matches!(
                    inner,
                    crate::overlays::content::controller::Message::Close
                        | crate::overlays::content::controller::Message::CloseDetail
                );
                let opened = matches!(
                    inner,
                    crate::overlays::content::controller::Message::OpenSave(_)
                );
                let detail_settled = matches!(
                    inner,
                    crate::overlays::content::controller::Message::DetailSettled(_)
                );

                if closing {
                    self.content_open = matches!(
                        inner,
                        crate::overlays::content::controller::Message::CloseDetail
                    );
                }
                if matches!(inner, crate::overlays::content::controller::Message::Close)
                    || detail_settled
                {
                    self.shared.world_map.close();
                }

                let gesture = match &inner {
                    crate::overlays::content::controller::Message::Map(gesture) => Some(*gesture),
                    _ => None,
                };
                let task = self
                    .content
                    .update(&mut self.shared, inner)
                    .map(Message::Content);

                // A save's details open its map: the world it names, at the spawn
                // its file reports.
                if opened {
                    return Task::batch([task, self.open_save_map()]);
                }

                // The map's gestures are the world-map binding's, and the panel
                // speaks the component's: the translation is here.
                if let Some(gesture) = gesture {
                    let mut map = std::mem::take(&mut self.shared.world_map);
                    let task = map.gesture(gesture);
                    self.shared.world_map = map;

                    return task.map(Message::WorldMap);
                }

                task
            }
            Message::Tasks(crate::services::tasks::Message::Event(event)) => {
                let removed = matches!(&event, shared::task::TaskEvent::Removed { .. });
                // The centre's own open flag is the notification binding's; until
                // it is wired the rows land as if it were closed, which is the
                // state the game screen opens in.
                self.tasks.apply(&mut self.shared, false, event);

                let mut follow = Vec::new();
                // Every task event is a chance for a waiting launch to take the
                // lane; the centre going idle is only visible through these.
                if self.launch.phase() == crate::screens::launch::controller::Phase::Waiting {
                    follow.push(Task::done(Message::LaunchFlow(
                        crate::screens::launch::controller::Message::TryStart,
                    )));
                }
                // The install lock is written by the installer, so the listing has
                // to be re-read once the task leaves for the button to turn into
                // Launch (or stay Download after a failure).
                if removed {
                    follow.push(self.reload_instances());
                }

                Task::batch(follow)
            }
            Message::TaskNotice(target) => self.activate_task_target(target),
            Message::Overlay(inner) => {
                match inner {
                    overlays::Message::Settings(inner) => self.drawer(inner),
                    overlays::Message::Palette(inner) => self.palette(inner),
                    overlays::Message::Notifications(inner) => self.notice(inner),
                    overlays::Message::Music(inner) => self.player(inner),
                    overlays::Message::AccountSummary(inner) => self.account_summary(inner),
                    overlays::Message::AccountAdd(inner) => self.account_add_ui(inner),
                    overlays::Message::InstanceMenu(inner) => self.instance_menu(inner),
                    overlays::Message::AccountDetails(inner) => self.account_details(inner),
                    overlays::Message::Crash(inner) => self
                        .crash
                        .update(&mut self.shared, inner)
                        .map(Message::Crash),
                    overlays::Message::News(news) => match news {
                        crate::overlays::news::Message::Close => Task::done(Message::News(
                            crate::overlays::news::controller::Message::Closed,
                        )),
                        crate::overlays::news::Message::Query(query) => Task::done(Message::News(
                            crate::overlays::news::controller::Message::SetQuery(query),
                        )),
                        crate::overlays::news::Message::ChipClicked { row, value } => {
                            Task::done(Message::News(chip_filter(&row, &value)))
                        }
                        crate::overlays::news::Message::CardClicked(id) => self.open_news_card(&id),
                        crate::overlays::news::Message::CloseDetail
                        | crate::overlays::news::Message::DetailHidden => {
                            self.news_detail_visible = false;

                            Task::none()
                        }
                        crate::overlays::news::Message::DetailScrolled(viewport) => self
                            .news_detail
                            .update(crate::overlays::news::detail::Message::Scrolled(viewport))
                            .map(Message::NewsDetail),
                        crate::overlays::news::Message::DetailLink(url) => Task::done(
                            Message::NewsDetail(crate::overlays::news::detail::Message::Link(url)),
                        ),
                        crate::overlays::news::Message::DetailSection(index) => self
                            .news_detail
                            .update(crate::overlays::news::detail::Message::SectionToggled(
                                index,
                            ))
                            .map(Message::NewsDetail),
                    },
                    // The floating dropdown, the instance menu and the two
                    // tooltips have components but no binding yet: their open
                    // state and their rows are the game screen's and the settings
                    // drawer's, and neither publishes through them so far.
                    other => {
                        log::debug!(target: "app", "an overlay reported {other:?}; its binding is not wired yet");

                        Task::none()
                    }
                }
            }
            Message::ConfigChanged => {
                let task = self.config.changed(&mut self.shared).map(Message::Config);

                // A setting that decides the background picture — the image, the
                // darkness, the parallax — re-resolves it.
                Task::batch([
                    task,
                    Task::done(Message::Background(
                        crate::services::background::Message::SettingsChanged,
                    )),
                ])
            }
            Message::Config(inner) => {
                let task = self
                    .config
                    .update(inner, &mut self.shared)
                    .map(Message::Config);

                Task::batch([
                    task,
                    Task::done(Message::Background(
                        crate::services::background::Message::SettingsChanged,
                    )),
                ])
            }
            // The controllers' own, each beside its screen, overlay or service.
            Message::Details(inner) => {
                // The page both reads and writes `Shared`, so it is lifted out for
                // the call and put back: one borrow at a time.
                let mut page = std::mem::take(&mut self.shared.account_details);
                let task = page.update(inner, &mut self.shared);
                self.shared.account_details = page;

                task.map(Message::Details)
            }
            Message::Accounts(inner) => {
                let notice = match &inner {
                    crate::services::accounts::Message::Session(event) => self.crash.crashed(event),
                    _ => None,
                };
                let accounts = crate::services::accounts::update(&mut self.shared, inner)
                    .map(Message::Accounts);

                match notice {
                    Some(notice) => Task::batch([
                        accounts,
                        self.notifications.push(notice).map(Message::Notifications),
                    ]),
                    None => accounts,
                }
            }
            Message::AccountAdd(inner) => self.account_add_flow(inner),
            Message::Palette(inner) => {
                let task =
                    crate::overlays::command_palette::controller::update(&mut self.shared, inner)
                        .map(Message::Palette);

                if self.shared.dialogs.open == Some(super::shared::Dialog::AccountAdd) {
                    self.shared.dialogs.close();

                    Task::batch([task, self.open_account_add()])
                } else {
                    task
                }
            }
            Message::Music(inner) => self
                .music
                .update(inner, &mut self.shared)
                .map(Message::Music),
            Message::Settings(inner) => {
                let config_changed = matches!(
                    inner,
                    crate::overlays::settings::controller::Message::ConfigChanged
                );
                let task = self
                    .settings
                    .update(inner, &mut self.shared)
                    .map(Message::Settings);

                if config_changed {
                    self.music.config_changed(&mut self.shared);
                    let background = self
                        .background
                        .update(
                            crate::services::background::Message::SettingsChanged,
                            &mut self.shared,
                        )
                        .map(Message::Background);

                    Task::batch([task, background])
                } else {
                    task
                }
            }
            Message::Crash(inner) => self
                .crash
                .update(&mut self.shared, inner)
                .map(Message::Crash),
            Message::Dialogs(inner) => {
                let deleted = matches!(
                    &inner,
                    crate::overlays::dialogs::controller::Message::InstanceDeleted(Ok(()))
                );
                let stop_task = match &inner {
                    crate::overlays::dialogs::controller::Message::StopTask(id) => Some(*id),
                    _ => None,
                };
                let task = self
                    .dialogs
                    .update(inner, &mut self.shared)
                    .map(Message::Dialogs);
                if let Some(id) = stop_task {
                    self.centre.cancel_now(id);
                }

                // A completed delete asks the list for a fresh read, which also
                // drops a selection that named the instance that just went.
                if deleted {
                    Task::batch([task, self.reload_instances()])
                } else {
                    task
                }
            }
            Message::DialogConfirm => self
                .dialogs
                .confirm_current(&mut self.shared)
                .map(Message::Dialogs),
            Message::DialogShortcut(index) => self
                .dialogs
                .shortcut(index, &mut self.shared)
                .map(Message::Dialogs),
            Message::DialogLeaveSettled(generation) => {
                self.dialogs.settle_leave(generation);

                Task::none()
            }
            Message::InstanceSettings(inner) => {
                if let crate::overlays::instance_settings::controller::Message::Request(request) =
                    inner
                {
                    return self.instance_settings_request(request);
                }

                self.instance_settings
                    .update(inner, &mut self.shared)
                    .map(Message::InstanceSettings)
            }
            Message::Wizard(inner) => self
                .setup
                .update(inner, &mut self.shared)
                .map(Message::Wizard),
            Message::Notifications(inner) => {
                self.notifications.update(inner).map(Message::Notifications)
            }
            Message::News(inner) => self.news.update(inner, &self.shared).map(Message::News),
            Message::NewsDetail(inner) => self.news_detail.update(inner).map(Message::NewsDetail),
            Message::WorldMap(inner) => {
                let mut map = std::mem::take(&mut self.shared.world_map);
                let task = map.update(inner);
                self.shared.world_map = map;

                task.map(Message::WorldMap)
            }
            Message::CreateInstance(inner) => {
                use crate::overlays::create_instance::controller::Message as Create;

                match inner {
                    Create::Created(ref id) => {
                        let written = id.clone();
                        if self.shared.dialogs.open == Some(super::shared::Dialog::CreateInstance) {
                            self.shared.dialogs.close();
                        }
                        let task = self.create_instance.update(inner, &mut self.shared);

                        Task::batch([
                            task.map(Message::CreateInstance),
                            match written {
                                Some(id) => self.reload_selecting(id),
                                None => self.reload_instances(),
                            },
                        ])
                    }
                    Create::Close => {
                        if self.shared.dialogs.open == Some(super::shared::Dialog::CreateInstance) {
                            self.shared.dialogs.close();
                        }

                        self.create_instance
                            .update(inner, &mut self.shared)
                            .map(Message::CreateInstance)
                    }
                    inner => self
                        .create_instance
                        .update(inner, &mut self.shared)
                        .map(Message::CreateInstance),
                }
            }
            Message::Multiplayer(inner) => {
                // The dialog reads `Shared` and submits through the task centre, so
                // both are handed in rather than reached for.
                let mut dialog = std::mem::take(&mut self.multiplayer);
                let task = dialog.update(inner, &mut self.shared, &self.centre);
                self.multiplayer = dialog;

                task.map(Message::Multiplayer)
            }
            Message::Background(inner) => self
                .background
                .update(inner, &mut self.shared)
                .map(Message::Background),
            Message::ReopenInstanceSettings(id) => {
                crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                    .map(Message::InstanceSettings)
            }
            Message::OpenDeleteInstance(instance) => match instance {
                Some(instance) => self
                    .dialogs
                    .open_delete_instance(&mut self.shared, &instance)
                    .map(Message::Dialogs),
                None => Task::none(),
            },
            Message::QuickJoin(read) => {
                let (id, view) = read.as_ref();

                // A late read of an instance the player already left is dropped,
                // which is what the `.slint`'s `changed` guard did.
                if self.game.list.current_id() != Some(id.as_str()) {
                    return Task::none();
                }

                self.quick_join = crate::screens::game::quick_join_data::QuickJoin::project(
                    view,
                    self.shared.i18n,
                    chrono::Local::now(),
                );
                self.quick_join_for = Some(id.clone());

                Task::none()
            }
            Message::InstancesSelecting(instances, id) => {
                self.game
                    .list
                    .land(std::sync::Arc::unwrap_or_clone(instances));
                self.game.list.select(&id);

                Task::batch([self.push_background_instance(), self.refresh_quick_join()])
            }
            Message::Instances(instances) => {
                self.game
                    .list
                    .land(std::sync::Arc::unwrap_or_clone(instances));

                // The launcher background may be the current instance's picture,
                // and until the listing lands there is no current instance. The
                // list centres on that instance before the entrance plays.
                Task::batch([self.push_background_instance(), self.refresh_quick_join()])
            }
            Message::WindowAttached => {
                super::native::install_window_hooks();

                Task::none()
            }
            Message::Fullscreen(fullscreen) => {
                self.shared.window.fullscreen = fullscreen;

                Task::none()
            }
            Message::Resized(size) => {
                self.shared.window_size = size;

                let mut tasks = vec![
                    self.background
                        .update(
                            crate::services::background::Message::Resized(size.width, size.height),
                            &mut self.shared,
                        )
                        .map(Message::Background),
                ];

                if self.content_open {
                    tasks.push(
                        self.content
                            .update(
                                &mut self.shared,
                                crate::overlays::content::controller::Message::Resized {
                                    width: size.width,
                                    height: size.height,
                                },
                            )
                            .map(Message::Content),
                    );
                }

                Task::batch(tasks)
            }
            // The game screen's presses go through its binding first: the list and
            // the summary keep view state the binding owns, and it answers with
            // what is the shell's to do.
            Message::Game(inner) => {
                let screen = self
                    .screens
                    .update(Message::Game(inner.clone()), &mut self.shared);

                screen.chain(self.route_game(inner))
            }
            // The wizard's presses go to its binding, which owns the writes and
            // the flows; the screen keeps the step machine and the slide.
            Message::Setup(inner) => {
                let inner = inner.clone();
                let task = self
                    .screens
                    .update(Message::Setup(inner.clone()), &mut self.shared);

                match self.route_setup(inner) {
                    Some(binding) => task.chain(
                        self.setup
                            .update(binding, &mut self.shared)
                            .map(Message::Wizard),
                    ),
                    None => task,
                }
            }
            // The launch screen's one press is the cancel: the binding owns what
            // cancelling means, the screen owns the intro beats.
            Message::Launch(inner) => {
                let task = self
                    .screens
                    .update(Message::Launch(inner.clone()), &mut self.shared);

                match inner {
                    screens::launch::Message::Cancel => task.chain(Task::done(
                        Message::LaunchFlow(crate::screens::launch::controller::Message::Cancel),
                    )),
                }
            }
        }
    }

    /// The settings drawer's press.
    ///
    /// The component and the binding name their messages apart: the drawer's own
    /// two — which section is showing, and the outside press that closes it — are
    /// the shell's, and the eight sections' are the binding's, which is why this
    /// is a mapping and not a `map` on the element.
    fn drawer(&mut self, message: iced_ui_settings::Message) -> Task<Message> {
        self.settings
            .update(
                crate::overlays::settings::controller::Message::Drawer(message),
                &mut self.shared,
            )
            .map(Message::Settings)
    }

    /// The instance list's context menu.
    ///
    /// Every row is a press the game screen already names — the summary's pill,
    /// the drawer, the star, the folder, the repair and the delete dialog — so this
    /// is a translation, not new behaviour.
    /// Closes the menu over the 200ms its reveal takes to shrink back.
    fn close_instance_menu(&mut self) -> Task<Message> {
        self.instance_menu_open = false;
        self.instance_menu_closing = true;

        Task::perform(
            async {
                std::thread::sleep(std::time::Duration::from_millis(220));
            },
            |()| Message::InstanceMenuSettled,
        )
    }

    fn instance_menu(&mut self, message: iced_ui_instance_menu::Message) -> Task<Message> {
        use iced_ui_instance_menu::Message as Menu;

        // Every item acts on the card the menu was raised over: a right-click
        // does not select it, so the current instance is only the fallback.
        let key = self
            .instance_menu_key
            .clone()
            .or_else(|| self.game.list.current_id().map(str::to_owned));

        match message {
            Menu::Close => self.close_instance_menu(),
            Menu::Primary => {
                let task = match key {
                    Some(key) => self.menu_primary(&key),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            // `Instance settings` is the one item that switches the selection: the
            // drawer edits the game screen's current instance.
            Menu::InstanceSettings => {
                let task = match key {
                    Some(key) => {
                        self.game.list.select(&key);

                        Task::batch([
                            self.refresh_quick_join(),
                            self.push_background_instance(),
                            crate::overlays::instance_settings::controller::InstanceSettings::open(
                                &key,
                            )
                            .map(Message::InstanceSettings),
                        ])
                    }
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            Menu::ToggleStarred => {
                let task = match key {
                    Some(key) => self.toggle_starred(&key),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            Menu::OpenFolder => {
                if let Some(key) = &key {
                    open_instance_folder(key);
                }

                self.close_instance_menu()
            }
            Menu::RepairInstall => {
                log::debug!(target: "app", "the menu asked to repair the install");

                self.close_instance_menu()
            }
            Menu::DeleteInstance => {
                let task = match key {
                    Some(id) => Task::perform(
                        async move { instance::get_instance_by_id(&id).await },
                        |instance| Message::OpenDeleteInstance(instance.map(Box::new)),
                    ),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
        }
    }

    /// The instance menu's first row, which follows the state the menu named:
    /// stop asks first, download and launch are the same flow, and cancel drops a
    /// running task.
    fn menu_primary(&mut self, key: &str) -> Task<Message> {
        let Some(instance) = self
            .game
            .list
            .instances()
            .iter()
            .find(|instance| instance.id == key)
            .cloned()
        else {
            return Task::none();
        };

        if self
            .shared
            .sessions
            .running
            .iter()
            .any(|s| s.id == instance.id)
        {
            self.dialogs.raise_stop_game(&mut self.shared, &instance.id);

            return Task::none();
        }

        if let Some(task) = self
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &instance.id)
        {
            return self.cancel_task(task.id);
        }

        if !instance.installed {
            return self.start_install(instance);
        }

        Task::done(Message::LaunchFlow(
            crate::screens::launch::controller::Message::Request(instance.id),
        ))
    }

    /// `toggle-starred` on one instance: the "starred" group is the marker, so
    /// the write is the group list and the listing is re-read after it.
    fn toggle_starred(&mut self, key: &str) -> Task<Message> {
        let Some(instance) = self
            .game
            .list
            .instances()
            .iter()
            .find(|instance| instance.id == key)
            .cloned()
        else {
            return Task::none();
        };

        let mut config = instance.config.clone();
        let mut groups = config.group.clone().unwrap_or_default();
        if instance.is_starred() {
            groups.retain(|group| group != "starred");
        } else {
            groups.push("starred".to_owned());
        }
        config.group = Some(groups);
        let id = instance.id;
        let sort = self.game.list.sort();

        Task::perform(
            async move {
                if let Err(error) = instance::update_instance(config, &id).await {
                    log::error!(target: "app", "failed to update instance: {error}");
                    return Vec::new();
                }

                instance::list_instances(sort).await.unwrap_or_default()
            },
            |instances| Message::Instances(std::sync::Arc::new(instances)),
        )
    }

    /// The presses the instance-settings drawer reports for the shell to carry
    /// out: the picks, the folders and the delete prompt.
    fn instance_settings_request(
        &mut self,
        request: crate::overlays::instance_settings::controller::Request,
    ) -> Task<Message> {
        use crate::overlays::instance_settings::controller::Request;

        match request {
            Request::RefreshGameView => {
                let sort = self.game.list.sort();
                crate::screens::game::controller::instances::Listing::reload(sort)
                    .map(|instances| Message::Instances(std::sync::Arc::new(instances)))
            }
            Request::OpenGameLogFolder { path } => {
                if let Err(error) = open::that(&path) {
                    log::warn!(
                        target: "app",
                        "failed to open the game logs at {}: {error}",
                        path.display()
                    );
                }

                Task::none()
            }
            // `pick-background`: the panel, then the copy into the instance, then a
            // fresh read so the card and the window background show the picture.
            Request::PickBackground { instance_id, label } => Task::perform(
                async move {
                    const IMAGE_EXTENSIONS: [&str; 9] = [
                        "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg", "ico",
                    ];

                    let file = rfd::AsyncFileDialog::new()
                        .add_filter(label, &IMAGE_EXTENSIONS)
                        .pick_file()
                        .await?;

                    if let Err(error) =
                        instance::add_background_image(file.path(), &instance_id).await
                    {
                        log::error!(
                            target: "app",
                            "failed to set the background of '{instance_id}': {error}"
                        );
                    }

                    Some(instance_id)
                },
                |picked| match picked {
                    Some(id) => Message::ReopenInstanceSettings(id),
                    None => Message::InstanceSettings(
                        crate::overlays::instance_settings::controller::Message::Closed,
                    ),
                },
            ),
            // "Repair install" needs the install producer, which is not ported yet:
            // logged rather than half-done, so the lock is never dropped without
            // the reinstall behind it.
            Request::Repair { instance_id } => {
                log::warn!(
                    target: "app",
                    "repairing '{instance_id}' needs the install producer, which is not wired yet"
                );

                Task::none()
            }
            // `open-delete-for`: the instance is read again on the runtime, then
            // the confirm prompt is raised over it.
            Request::Delete { instance_id } => Task::perform(
                async move { instance::get_instance_by_id(&instance_id).await },
                |instance| Message::OpenDeleteInstance(instance.map(Box::new)),
            ),
        }
    }

    /// Queues the installer for `instance` through the task centre.
    fn start_install(&mut self, instance: instance::Instance) -> Task<Message> {
        let id = instance.id.clone();
        if self
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &id)
            .is_some()
        {
            return Task::none();
        }

        crate::screens::game::install::start(&self.centre, self.shared.config.clone(), instance);

        Task::none()
    }

    /// Opens what a finished or running task's card points at.
    fn activate_task_target(&mut self, target: shared::task::TaskTarget) -> Task<Message> {
        self.notifications.close();

        match target {
            shared::task::TaskTarget::Content {
                instance_id,
                kind,
                platform,
                project_id,
            } => {
                let select = self.select_task_instance(&instance_id);
                let mut content = std::mem::take(&mut self.content);
                let open = content.open_task_target(
                    &mut self.shared,
                    &instance_id,
                    &kind,
                    &platform,
                    &project_id,
                );
                self.content = content;
                self.content_open = true;

                Task::batch([select, open.map(Message::Content)])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let select = self.select_task_instance(&instance_id);

                Task::batch([select, Task::done(Message::Navigate(Screen::Game))])
            }
            shared::task::TaskTarget::MultiplayerLibrary => {
                self.multiplayer.open().map(Message::Multiplayer)
            }
            shared::task::TaskTarget::None => Task::none(),
        }
    }

    /// Makes a task target's instance current, re-reading the listing when it
    /// has not landed yet.
    fn select_task_instance(&mut self, instance_id: &str) -> Task<Message> {
        let listed = self
            .game
            .list
            .instances()
            .iter()
            .any(|instance| instance.id == instance_id);

        if listed {
            self.game.list.select(instance_id);
            self.game.list.center();

            Task::batch([self.push_background_instance(), self.refresh_quick_join()])
        } else {
            self.reload_selecting(instance_id.to_owned())
        }
    }

    /// Asks the task centre to stop `id`, raising the confirmation after the
    /// centre's grace period.
    fn cancel_task(&mut self, id: shared::task::TaskId) -> Task<Message> {
        match self.centre.request_cancel(id) {
            crate::usecases::tasks::CancelDecision::Immediate => {
                self.centre.cancel_now(id);
            }
            crate::usecases::tasks::CancelDecision::NeedsConfirm(_) => {
                self.dialogs.raise_cancel_task(&mut self.shared, id);
            }
            crate::usecases::tasks::CancelDecision::Unknown => {}
        }

        Task::none()
    }

    /// Re-reads the listing, which is what the game screen draws.
    fn reload_instances(&self) -> Task<Message> {
        crate::screens::game::controller::instances::Listing::reload(self.game.list.sort())
            .map(|instances| Message::Instances(std::sync::Arc::new(instances)))
    }

    /// Re-reads the listing and makes `id` the current instance as it lands.
    fn reload_selecting(&self, id: String) -> Task<Message> {
        crate::screens::game::controller::instances::Listing::reload(self.game.list.sort()).map(
            move |instances| {
                Message::InstancesSelecting(std::sync::Arc::new(instances), id.clone())
            },
        )
    }

    /// Reads the quick-join targets for the current instance, once per selection.
    fn refresh_quick_join(&mut self) -> Task<Message> {
        let id = self.game.list.current_id().map(str::to_owned);

        if self.quick_join_for == id {
            return Task::none();
        }

        self.quick_join_for = id.clone();

        let Some(id) = id else {
            self.quick_join = crate::screens::game::quick_join_data::QuickJoin::idle();
            return Task::none();
        };

        let Some(instance) = self.game.list.current().cloned() else {
            return Task::none();
        };

        Task::perform(
            async move {
                let view = crate::usecases::quick_join::load(&instance).await;
                (id, view)
            },
            |(id, view)| Message::QuickJoin(std::sync::Arc::new((id, view))),
        )
    }

    /// Tells the background which instance is current, which is what decides
    /// whether the instance's own picture is the one showing.
    fn push_background_instance(&mut self) -> Task<Message> {
        let id = self.game.list.current_id().map(str::to_owned);

        Task::perform(
            async move {
                let instance = instance::get_instance_by_id(&id?).await?;

                Some((
                    instance.id.clone(),
                    instance.config.use_as_launcher_background,
                    instance.has_background,
                    instance.config.background_darkness,
                ))
            },
            |instance| {
                Message::Background(crate::services::background::Message::Instance(instance))
            },
        )
    }

    /// The save whose details just opened, and its map with it.
    fn open_save_map(&mut self) -> Task<Message> {
        let Some(detail) = self.content.save_detail.as_ref() else {
            return Task::none();
        };
        if !detail.map_supported {
            return Task::none();
        }

        let spawn = detail.has_spawn.then_some((detail.spawn_x, detail.spawn_z));
        let size = (
            (self.shared.window_size.width - 300.0).max(0.0),
            super::overlays::content::save_details_panel::MAP_HEIGHT,
        );

        self.shared
            .world_map
            .open(&detail.instance_id, &detail.folder, spawn, size)
            .map(Message::WorldMap)
    }

    /// A card in the flow was pressed: a changelog opens over the list, a news
    /// card opens its link in the browser.
    fn open_news_card(&mut self, id: &str) -> Task<Message> {
        let Some(entry) = self.news.changelog(id).cloned() else {
            return match self.news.news_item(id) {
                Some(item) => open_external_url(&item.read_more),
                None => Task::none(),
            };
        };

        self.news_detail_visible = true;
        self.news_detail
            .update(crate::overlays::news::detail::Message::open(&entry))
            .map(Message::NewsDetail)
    }

    /// Opens the add-account overlay from whichever surface asked for it.
    fn open_account_add(&mut self) -> Task<Message> {
        self.account_summary_open = false;
        self.account_details_open = false;
        self.account_add_open = true;
        self.account_add.reset();

        crate::services::accounts::load(&mut self.shared).map(Message::Accounts)
    }

    /// Closes the add-account overlay, stopping every running flow.
    fn close_account_add(&mut self) {
        self.account_add_open = false;
        self.account_add.close();
    }

    /// The add-account overlay's presses.
    fn account_add_ui(&mut self, message: iced_ui_account_add::OverlayMessage) -> Task<Message> {
        use iced_ui_account_add::OverlayMessage as Ui;

        match message {
            Ui::Close => {
                self.close_account_add();

                Task::none()
            }
            Ui::Select(service) => self
                .account_add
                .update(
                    account_add_controller::Message::SelectService(service),
                    &mut self.shared,
                )
                .map(Message::AccountAdd),
            Ui::Microsoft(message) => self
                .account_add
                .update(
                    account_add_controller::Message::Microsoft(message),
                    &mut self.shared,
                )
                .map(Message::AccountAdd),
            Ui::Yggdrasil(message) => self
                .account_add
                .update(
                    account_add_controller::Message::Yggdrasil(message),
                    &mut self.shared,
                )
                .map(Message::AccountAdd),
            Ui::Offline(message) => self
                .account_add
                .update(
                    account_add_controller::Message::Offline(message),
                    &mut self.shared,
                )
                .map(Message::AccountAdd),
        }
    }

    /// The add-account flow's asynchronous replies.
    fn account_add_flow(&mut self, message: account_add_controller::Message) -> Task<Message> {
        let done = matches!(message, account_add_controller::Message::Done);
        let task = self
            .account_add
            .update(message, &mut self.shared)
            .map(Message::AccountAdd);

        if done {
            self.close_account_add();

            Task::batch([
                task,
                crate::services::accounts::added(&mut self.shared).map(Message::Accounts),
            ])
        } else {
            task
        }
    }

    /// The account chip's menu.
    ///
    /// Its four presses are navigation between the two account panels, a change of
    /// the current account — which is the accounts binding's — and the add-account
    /// overlay.
    fn account_summary(&mut self, message: iced_ui_account_summary::Message) -> Task<Message> {
        use iced_ui_account_summary::Message as Menu;

        match message {
            Menu::Close => {
                self.account_summary_open = false;

                Task::none()
            }
            Menu::Details => {
                self.account_summary_open = false;
                self.account_details_open = true;

                let mut page = std::mem::take(&mut self.shared.account_details);
                let task = page.open(&mut self.shared);
                self.shared.account_details = page;

                task.map(Message::Details)
            }
            Menu::SelectAccount(key) => {
                self.account_summary_open = false;
                self.pending_account_selection = Some(key);

                Task::none()
            }
            Menu::AddAccount => self.open_account_add(),
        }
    }

    /// The account page.
    ///
    /// Everything but its close is the accounts binding's or a dialog's; the page
    /// draws the account it was opened on.
    fn account_details(&mut self, message: iced_ui_account_details::Message) -> Task<Message> {
        use iced_ui_account_details::Message as Page;

        match message {
            Page::Close => {
                self.account_details_open = false;

                Task::none()
            }
            Page::Capes(iced_ui_account_details::account_details_capes::Message::SelectCape(
                index,
            )) => {
                let mut page = std::mem::take(&mut self.shared.account_details);
                let task = page.select_cape(&mut self.shared, index);
                self.shared.account_details = page;

                task.map(Message::Details)
            }
            // The danger card raises the confirmation; the dialogs binding owns the
            // removal, and the store is what the page re-reads afterwards.
            Page::Danger(iced_ui_account_details::account_details_danger::Message::Delete) => {
                self.account_details_open = false;

                let page = std::mem::take(&mut self.shared.account_details);
                page.open_delete(&mut self.shared, &mut self.dialogs);
                self.shared.account_details = page;

                Task::none()
            }
            Page::Empty(iced_ui_account_details::account_details_empty::Message::AddAccount) => {
                self.open_account_add()
            }
            Page::Graph(never) => match never {},
            Page::Activity(never) => match never {},
        }
    }

    /// The music player's press, which the binding takes almost verbatim: the
    /// component draws the card and the transport, and the binding owns the player
    /// behind them.
    fn player(&mut self, message: iced_ui_music::Message) -> Task<Message> {
        use crate::services::music::Message as Binding;
        use iced_ui_music::Message as Player;

        let converted = match message {
            Player::ClosePanel => Binding::ClosePanel,
            Player::ToggleShuffle => Binding::ToggleShuffle,
            Player::CycleRepeat => Binding::CycleRepeat,
            Player::Previous => Binding::Previous,
            Player::TogglePlay => Binding::TogglePlay,
            Player::Next => Binding::Next,
            Player::OpenMusicFolder => Binding::OpenMusicFolder,
            Player::TogglePlaylist => Binding::TogglePlaylist,
            Player::PlayIndex(index) => Binding::PlayIndex(index),
            Player::SeekRatio(ratio) => Binding::SeekRatio(ratio),
            Player::EndDrag => Binding::EndDrag,
        };

        self.music
            .update(converted, &mut self.shared)
            .map(Message::Music)
    }

    /// The command palette's press.
    ///
    /// The component reports three the palette's own state machine answers —
    /// which row the pointer is over, which one was pressed, and the submit that
    /// acts on it — and the binding, whose rows come from the modes, has no
    /// counterpart for them yet.
    fn palette(&mut self, message: iced_ui_palette::Message) -> Task<Message> {
        use crate::overlays::command_palette::controller::Message as Binding;
        use iced_ui_palette::Message as Palette;

        let converted = match message {
            Palette::Close => Some(Binding::Close),
            Palette::MoveSelection(delta) => Some(Binding::MoveSelection(delta)),
            Palette::BackToRoot => Some(Binding::BackToRoot),
            Palette::ClearQuery => Some(Binding::ClearQuery),
            Palette::Escape => Some(Binding::Escape),
            Palette::QueryChanged(query) => Some(Binding::QueryChanged(query)),
            Palette::Submit | Palette::Hover(_) | Palette::Press(_) => None,
        };

        match converted {
            Some(message) => {
                crate::overlays::command_palette::controller::update(&mut self.shared, message)
                    .map(Message::Palette)
            }
            None => Task::none(),
        }
    }

    /// The notification centre's press.
    ///
    /// A task's cancel is the task binding's — it owns the confirmation — so the
    /// centre reports it and the shell does not answer it here.
    fn notice(&mut self, message: iced_ui_notifications::Message) -> Task<Message> {
        use crate::services::notifications::Message as Binding;
        use iced_ui_notifications::Message as Centre;

        match message {
            Centre::TaskActivate(id) => {
                crate::services::tasks::expire_preview(&mut self.shared, id);

                match self.tasks.activate(id) {
                    Some(target) => self.activate_task_target(target),
                    None => Task::none(),
                }
            }
            Centre::TaskDeadline(id) => {
                crate::services::tasks::close_preview(&mut self.shared, id);

                Task::none()
            }
            Centre::TaskExpireToast(id) => {
                crate::services::tasks::expire_preview(&mut self.shared, id);

                Task::none()
            }
            Centre::NotificationDeadline(id) => self
                .notifications
                .update(Binding::Deadline(id))
                .map(Message::Notifications),
            Centre::TaskCancel(id) => match shared::task::TaskId::try_from(id) {
                Ok(task_id) => self.cancel_task(task_id),
                Err(_) => Task::none(),
            },
            Centre::NotificationActivate(id) => {
                let activated = self
                    .notifications
                    .update(Binding::Activate(id))
                    .map(Message::Notifications);
                let expired = self
                    .notifications
                    .update(Binding::Expire(id))
                    .map(Message::Notifications);
                self.crash.activated(&mut self.shared);

                Task::batch([activated, expired])
            }
            other => {
                let converted = match other {
                    Centre::Close => Some(Binding::Close),
                    Centre::ClearAll => Some(Binding::ClearAll),
                    Centre::NotificationExpire(id) => Some(Binding::Expire(id)),
                    Centre::NotificationDismiss(id) => Some(Binding::Dismiss(id)),
                    Centre::NotificationActivate(_)
                    | Centre::TaskActivate(_)
                    | Centre::TaskCancel(_)
                    | Centre::TaskDeadline(_)
                    | Centre::TaskExpireToast(_)
                    | Centre::NotificationDeadline(_) => None,
                };

                match converted {
                    Some(message) => self
                        .notifications
                        .update(message)
                        .map(Message::Notifications),
                    None => Task::none(),
                }
            }
        }
    }

    /// The wizard's press, as its binding names it.
    ///
    /// `None` for the ones the screen owns: the step machine, the two halves of
    /// the beat, and the add-account step, which is its own flow.
    fn route_setup(
        &self,
        message: screens::setup::Message,
    ) -> Option<crate::screens::setup::controller::Message> {
        use screens::setup::Message as Wizard;

        match message {
            Wizard::Language(code) => {
                Some(crate::screens::setup::controller::Message::Language(code))
            }
            Wizard::FollowSystem(follow) => Some(
                crate::screens::setup::controller::Message::FollowSystem(follow),
            ),
            Wizard::PickStorage(which) => Some(
                crate::screens::setup::controller::Message::PickStorage(which),
            ),
            Wizard::Close => Some(crate::screens::setup::controller::Message::Skip),
            Wizard::Next => Some(crate::screens::setup::controller::Message::Finish),
            Wizard::CreateRelease => Some(crate::screens::setup::controller::Message::Create(
                crate::screens::setup::controller::Channel::Release,
            )),
            Wizard::CreateSnapshot => Some(crate::screens::setup::controller::Message::Create(
                crate::screens::setup::controller::Channel::Snapshot,
            )),
            Wizard::Back | Wizard::Beat(_) | Wizard::AccountAdd(_) => None,
        }
    }

    /// The game screen's presses: the list's own two the binding applies, the
    /// rest the shell routes.
    fn route_game(&mut self, message: screens::game::Message) -> Task<Message> {
        use screens::game::Message as GameMessage;

        // The screen keeps its own transient state (open menus, focus) in
        // `GameScreen::update`; these have no shell route.
        match &message {
            GameMessage::SortOpened(_)
            | GameMessage::GroupOpened(_)
            | GameMessage::FocusCleared
            | GameMessage::Ignored => return Task::none(),
            GameMessage::MoveSelection(delta) => {
                let delta = *delta;
                if self.shared.palette.visible() {
                    return Task::none();
                }
                if self.game.list.move_selection(delta) {
                    return Task::batch([
                        self.refresh_quick_join(),
                        self.push_background_instance(),
                    ]);
                }
                return Task::none();
            }
            GameMessage::SearchChanged(query) => {
                let query = query.clone();
                self.game.list.set_search(&query);

                return Task::none();
            }
            GameMessage::SetGroup(key) => {
                let group = if key == "loader" {
                    crate::usecases::game::GroupMode::Loader
                } else {
                    crate::usecases::game::GroupMode::None
                };
                self.game.list.set_group(group);

                return Task::none();
            }
            GameMessage::SetSort(key) => {
                let sort = match key.as_str() {
                    "name" => instance::SortBy::Name,
                    "version" => instance::SortBy::Version,
                    "lastplay" => instance::SortBy::LastPlayed,
                    _ => instance::SortBy::Playtime,
                };
                self.game.list.set_sort(sort);

                return self.reload_instances();
            }
            _ => {}
        }

        let selecting = matches!(&message, GameMessage::SelectInstance(_));
        let before = self.game.list.current_id().map(str::to_owned);

        // The list's own presses are the binding's: a card press selects, a group
        // header flips its group, and both are written to the saved view state
        // there. What comes back is the shell's to route.
        match self.game.update(message, &mut self.shared) {
            Some(message) => self.route_game_shell(message),
            None if selecting && before.as_deref() != self.game.list.current_id() => {
                // The selection moved: the background and the quick-join targets
                // are the new instance's; the list itself glides to the new row
                // through the serial its controller bumped.
                Task::batch([self.refresh_quick_join(), self.push_background_instance()])
            }
            None => Task::none(),
        }
    }

    /// The game screen's presses that the binding did not take.
    fn route_game_shell(&mut self, message: screens::game::Message) -> Task<Message> {
        use screens::game::Message as GameMessage;

        match message {
            // The footer's tiles open the content manager on their list.
            GameMessage::OpenContent(kind) => {
                let panel = match kind {
                    screens::game::footer::ContentKind::Saves => {
                        crate::overlays::content::controller::Panel::Saves
                    }
                    screens::game::footer::ContentKind::Mods => {
                        crate::overlays::content::controller::Panel::Mods
                    }
                    screens::game::footer::ContentKind::ResourcePacks => {
                        crate::overlays::content::controller::Panel::ResourcePacks
                    }
                };

                self.content_open = true;

                Task::done(Message::Content(
                    crate::overlays::content::controller::Message::Open(panel.key().to_owned()),
                ))
            }
            // The modpack tile: the remote list, seeded from the instance.
            GameMessage::OpenPacks => {
                let Some(instance) = self.game.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                self.content_open = true;

                let mut content = std::mem::take(&mut self.content);
                let task = content.open_packs(&instance);
                self.content = content;

                task.map(Message::Content)
            }
            GameMessage::InstanceMenu { key, x, y } => {
                self.instance_menu_open = true;
                self.instance_menu_closing = false;
                self.instance_menu_key = Some(key);
                self.instance_menu_anchor = (x, y);

                Task::none()
            }
            GameMessage::OpenSettings => {
                let id = self.game.list.current_id().map(str::to_owned);

                match id {
                    Some(id) => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(Message::InstanceSettings)
                    }
                    None => Task::none(),
                }
            }
            // The summary's pill acts on what the current instance is: cancel its
            // install, ask before stopping its running game, install it when it is
            // not installed, and launch it only once it is.
            GameMessage::SummaryPress => {
                let Some(id) = self.game.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                if self
                    .shared
                    .sessions
                    .running
                    .iter()
                    .any(|session| session.id == id)
                {
                    self.dialogs.raise_stop_game(&mut self.shared, &id);

                    return Task::none();
                }

                if let Some(task) = self
                    .centre
                    .active_on(shared::task::TaskKind::GameInstall, &id)
                {
                    return self.cancel_task(task.id);
                }

                let Some(instance) = self.game.list.current().cloned() else {
                    return Task::none();
                };
                if !instance.installed {
                    return self.start_install(instance);
                }

                Task::done(Message::LaunchFlow(
                    crate::screens::launch::controller::Message::Request(id),
                ))
            }
            // `open-instance-folder`: the instance's own root, in the file manager.
            GameMessage::OpenFolder => {
                if let Some(id) = self.game.list.current_id() {
                    open_instance_folder(id);
                }

                Task::none()
            }
            // `toggle-starred`: the "starred" group is the marker.
            GameMessage::ToggleStarred => match self.game.list.current_id().map(str::to_owned) {
                Some(id) => self.toggle_starred(&id),
                None => Task::none(),
            },
            // The footer's "new instance": the create dialog, which the dialog
            // layer mounts.
            GameMessage::NewInstance => {
                self.shared.dialogs.open = Some(super::shared::Dialog::CreateInstance);

                Task::none()
            }
            // A quick-join row enters a world or a server once the game is up.
            GameMessage::QuickJoin { kind, index } => {
                let Some(instance_id) = self.game.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                let row = match kind {
                    screens::game::quick_join::Kind::World => self.shared.game.worlds.get(index),
                    screens::game::quick_join::Kind::Server => self.shared.game.servers.get(index),
                };

                let Some(row) = row else {
                    return Task::none();
                };

                let target = match kind {
                    screens::game::quick_join::Kind::World => launch::LaunchTarget::World {
                        folder: row.name.clone(),
                    },
                    screens::game::quick_join::Kind::Server => {
                        launch::LaunchTarget::Server(launch::ServerTarget::parse(&row.description))
                    }
                };

                Task::perform(
                    async move { (instance_id, target) },
                    |(instance_id, target)| {
                        Message::LaunchFlow(
                            crate::screens::launch::controller::Message::RequestWithTarget(
                                instance_id,
                                Box::new(target),
                            ),
                        )
                    },
                )
            }
            // The footer's visualiser: the width it has, which is how many bars
            // the music binding samples.
            GameMessage::VisualizerResized(bars) => Task::done(Message::Music(
                crate::services::music::Message::Resized(bars),
            )),
            GameMessage::QuickJoinTab(kind) => {
                self.quick_join.mode = kind;

                Task::none()
            }
            other => {
                log::debug!(target: "app", "the game screen reported {other:?}; nothing routes it yet");

                Task::none()
            }
        }
    }

    /// What the shell listens to: the account store's session events, the
    /// palette's keys, the music player's clock and the background's camera.
    ///
    /// Each of those is a stream a `view` cannot own, which is why they are here
    /// and not in the surface that shows them.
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
            super::native::quit_requests().map(|()| Message::QuitRequested),
            super::native::fullscreen_changes().map(Message::Fullscreen),
            // A close button on the frame runs the same flow as `⌘W`.
            iced::window::close_requests().map(|_| Message::QuitRequested),
            // The window's size drives the background, the overlays and the game
            // screen's right-aligned list.
            iced::window::resize_events().map(|(_window, size)| Message::Resized(size)),
            // `app.slint`'s `FocusScope`: `⌘/`, `⌘W`, Escape and Up/Down.
            iced::keyboard::listen().filter_map(|event| match event {
                iced::keyboard::Event::KeyPressed { key, modifiers, .. } => on_key(key, modifiers),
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

    /// `app.slint`: the title bar over the screen stack, both inside the window's
    /// own background.
    pub fn view(&self) -> Element<'_, Message> {
        // The layer the binding resolved: its sky, its world, its customs and the
        // configured dim. An empty `BackgroundData` draws the window colour and
        // nothing else, which is what a boot with no data looks like.
        let background = super::window::WindowBackground::new(
            self.shared.tokens,
            self.background.data(&self.shared),
        )
        .view()
        .map(|()| Message::Escape);

        // The screen stack reserves the bar's 44px row and the bar is mounted as a
        // layer of its own, which is what lets the palette and the dialogs cover
        // it while the news, music and notification layers stay under it.
        let screens: Element<'_, Message> = column![
            iced::widget::Space::new().height(iced::Length::Fixed(44.0)),
            self.screens.view(&self.shared),
        ]
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        // The prompts, in the layer order `dialog-root.slint` declares. The binding
        // fills every slot its prompt is ported for; a closed one draws nothing.
        // `dialog-root.slint`'s order: the create dialog is its first layer, so the
        // prompts the binding composes draw over it.
        let dialogs: Element<'_, Message> = iced::widget::stack![
            self.create_instance
                .view(self.shared.tokens)
                .map(Message::CreateInstance),
            self.dialogs.view(&self.shared).map(Message::Dialogs),
        ]
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        let tokens = self.shared.tokens;
        let window_size = self.shared.window_size;

        // Windows paints its own caption; every theme change has to reach it.
        super::native::sync_theme(tokens);

        // The content manager's overlay sits over the screens and under the bar,
        // which is where the `.slint` mounted it.
        let content = self
            .overlay_active(OverlaySlot::Content, self.content_open)
            .then(|| {
                crate::overlays::content::overlay::view(
                    &self.content,
                    tokens,
                    window_size,
                    self.shared.i18n,
                    &self.shared.world_map,
                )
            });

        // The news browser: the list and the changelog detail, both built from
        // their bindings on this frame.
        let news: Option<Element<'_, Message>> = (self
            .overlay_active(OverlaySlot::News, self.news.visible())
            || self.overlay_active(OverlaySlot::NewsDetail, self.news_detail_visible))
        .then(|| {
            crate::overlays::news::view(
                &self.news,
                &self.news_detail,
                tokens,
                self.shared.i18n,
                window_size,
                self.news_detail_visible,
            )
            .map(|inner| Message::Overlay(overlays::Message::News(inner)))
        });

        // The per-instance drawer, from the draft the instance-settings binding
        // holds: only an open form has anything to draw.
        let instance_settings: Option<Element<'_, Message>> = self
            .instance_settings
            .view(&self.shared, window_size)
            .map(|layer| {
                let layer = layer.map(Message::InstanceSettings);

                // The drawer is mounted by `game-screen.slint`, which sits below the
                // title bar's 44px: its own top edge is under the bar.
                iced::widget::container(layer)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .padding(iced::Padding {
                        top: super::window::title_bar::HEIGHT,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .into()
            });

        let settings = self
            .overlay_active(OverlaySlot::Settings, self.shared.shell.open)
            .then(|| self.settings.view(&self.shared).map(Message::Settings));

        let dropdown = self
            .overlay_active(OverlaySlot::Dropdown, self.shared.dropdown.open)
            .then(|| {
                let state = &self.shared.dropdown;

                crate::overlays::dropdown_overlay::DropdownOverlay::new()
                    .open(state.open)
                    .current(state.current.clone())
                    .options(state.options.clone())
                    .anchor(state.anchor.0, state.anchor.1, state.anchor.2)
                    .view(tokens)
                    .map(|inner| Message::Overlay(overlays::Message::Dropdown(inner)))
            });

        let menu_instance = self.instance_menu_key.as_deref().and_then(|key| {
            self.game
                .list
                .instances()
                .iter()
                .find(|instance| instance.id == key)
        });
        let instance_menu = (self.instance_menu_open || self.instance_menu_closing).then(|| {
            crate::screens::game::controller::instance_menu(
                &self.shared,
                menu_instance,
                self.instance_menu_anchor,
            )
            .visible(self.instance_menu_open)
            .view(tokens)
            .map(|inner| Message::Overlay(overlays::Message::InstanceMenu(inner)))
        });

        let description_tooltip = self
            .shared
            .tooltips
            .description
            .as_ref()
            .map(|description| {
                crate::overlays::description_tooltip::DescriptionTooltipOverlay::new()
                    .text(description.text.clone())
                    .shown(true)
                    .view(tokens)
                    .map(|inner| Message::Overlay(overlays::Message::DescriptionTooltip(inner)))
            });

        let music = self
            .overlay_active(OverlaySlot::Music, self.shared.music.panel_open)
            .then(|| {
                self.shared
                    .music
                    .overlay(window_size.height)
                    .view(tokens)
                    .map(|inner| Message::Overlay(overlays::Message::Music(inner)))
            });

        let account_details = self
            .overlay_active(OverlaySlot::AccountDetails, self.account_details_open)
            .then(|| {
                self.shared
                    .account_details
                    .view(&self.shared, window_size, self.account_details_open)
                    .map(|inner| Message::Overlay(overlays::Message::AccountDetails(inner)))
            });

        let account_summary = self
            .overlay_active(OverlaySlot::AccountSummary, self.account_summary_open)
            .then(|| {
                crate::services::accounts::summary(&self.shared)
                    .visible(self.account_summary_open)
                    .view(tokens)
                    .map(|inner| Message::Overlay(overlays::Message::AccountSummary(inner)))
            });

        let account_add = self
            .overlay_active(OverlaySlot::AccountAdd, self.account_add_open)
            .then(|| {
                self.account_add
                    .view(&self.shared, self.account_add_open)
                    .map(|inner| Message::Overlay(overlays::Message::AccountAdd(inner)))
            });

        let notifications = crate::overlays::notifications::NotificationOverlay::new()
            .visible(self.notifications.visible())
            .clearing(self.notifications.clearing())
            .notifications(self.notifications.items())
            .tasks(
                self.shared
                    .tasks
                    .items
                    .iter()
                    .map(crate::services::tasks::card)
                    .collect(),
            )
            .view(tokens)
            .map(|inner| Message::Overlay(overlays::Message::Notifications(inner)));

        let toasts = crate::overlays::notifications::NotificationToasts::new()
            .notifications(self.notifications.previews())
            .tasks(
                self.shared
                    .tasks
                    .previews
                    .iter()
                    .map(crate::services::tasks::card)
                    .collect(),
            )
            .view(tokens)
            .map(|inner| Message::Overlay(overlays::Message::Notifications(inner)));

        let crash = self
            .overlay_active(OverlaySlot::Crash, self.shared.crash.visible)
            .then(|| {
                self.shared
                    .crash
                    .view(tokens, window_size)
                    .map(|inner| Message::Overlay(overlays::Message::Crash(inner)))
            });

        let palette = self
            .overlay_active(OverlaySlot::Palette, self.shared.palette.visible())
            .then(|| {
                crate::overlays::command_palette::controller::palette(
                    &self.shared,
                    None,
                    window_size.width,
                )
                .view(tokens)
                .map(|inner| Message::Overlay(overlays::Message::Palette(inner)))
            });

        let tooltip = self.shared.tooltips.generic.as_ref().map(|tooltip| {
            crate::overlays::tooltip_overlay::TooltipOverlay::new()
                .text(tooltip.text.clone())
                .shown(true)
                .view(tokens)
                .map(|never| match never {})
        });

        let palette_shadow = self.shared.palette.visible();
        let app_shadow = !palette_shadow
            && (self.shared.shell.open
                || self.news.visible()
                || self.shared.music.panel_open
                || self.account_details_open
                || self.account_summary_open
                || self.account_add_open
                || self.notifications.visible()
                || self.shared.crash.visible);
        let screen_shadow = !palette_shadow
            && !app_shadow
            && (self.content_open || self.instance_settings.panel_visible());

        let layers: Element<'_, Message> = overlays::view(overlays::Layers {
            screens,
            instance_settings,
            content,
            screen_shadow,
            app_shadow,
            palette_shadow,
            settings,
            dropdown,
            instance_menu,
            description_tooltip,
            music,
            news,
            account_details,
            account_summary,
            account_add,
            notifications,
            toasts,
            crash,
            title_bar: self.title_bar.view(&self.shared),
            palette,
            dialogs,
            tooltip,
        });

        // The Conic Nexus dialog sits above the layer stack because its body is
        // driven by the multiplayer binding.
        let extension = self.multiplayer.overlay();
        let dialog: Element<'_, Message> =
            if self.overlay_active(OverlaySlot::Multiplayer, self.multiplayer.visible()) {
                // `MultiplayerExtension` is the dialog's *body*: `Dialog` is what mounts
                // it over the scrim, centres it and closes on a press outside, exactly as
                // `multiplayer-extension.slint` wraps it.
                let dialog_width = extension.dialog_width();
                let body = extension.view(self.shared.tokens).map(|inner| {
                    Message::Multiplayer(
                        crate::overlays::multiplayer::controller::Message::Extension(inner),
                    )
                });

                crate::overlays::dialogs::shell::Dialog::new(self.shared.tokens, body)
                    .dialog_visible(self.multiplayer.visible())
                    .dialog_width(dialog_width)
                    .dismissible(true)
                    .on_dismiss(Message::Multiplayer(
                        crate::overlays::multiplayer::controller::Message::Close,
                    ))
                    .view()
            } else {
                iced::widget::Space::new()
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .into()
            };

        // `stack!` is `Length::Shrink` by construction, and a shrinking stack lays
        // its layers out inside the base layer's intrinsic size: a `Fill` background
        // resolves to nothing and every later layer is clamped to nothing. The
        // `.slint` root is a rectangle over the whole window, so the stack states
        // that size itself. The third slot stays present so opening the multiplayer
        // dialog does not change the tree above the screens and replay their entrance.
        iced::widget::stack![background, layers, dialog]
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into()
    }

    /// `app.slint`'s title-bar properties, from what the shell knows.
    fn title_bar_data(&self) -> title_bar::TitleBarData {
        let account = self.shared.accounts.current.as_ref();

        title_bar::TitleBarData {
            settings_open: self.shared.shell.open,
            command_palette_open: self.shared.palette.visible(),
            multiplayer_open: self.multiplayer.visible(),
            news_open: self.news.visible() || self.news_detail_visible,
            notifications_open: self.notifications.visible(),
            account_summary_open: self.account_summary_open,
            account_add_open: self.account_add_open,
            account_name: account
                .map(|account| account.name.clone())
                .unwrap_or_default(),
            account_skin: self.shared.accounts.chip_head(),
            unlogged: account.is_none(),
            account_status: match self.shared.accounts.refresh {
                crate::services::accounts::RefreshState::Idle => title_bar::AccountStatus::Idle,
                crate::services::accounts::RefreshState::Refreshing => {
                    title_bar::AccountStatus::Refreshing
                }
                crate::services::accounts::RefreshState::Failed => title_bar::AccountStatus::Failed,
                crate::services::accounts::RefreshState::NeedsLogin => {
                    title_bar::AccountStatus::NeedsLogin
                }
            },
            music_enabled: self.shared.config.music.enabled,
            // `app.slint`: `search-placeholder: @tr("Action")`, and the hotkey
            // `main` set per platform.
            search_placeholder: crate::i18n::app::app::action_in(self.shared.i18n).to_string(),
            search_hotkey: if cfg!(target_os = "macos") {
                "⌘/".to_owned()
            } else {
                "Ctrl+/".to_owned()
            },
        }
    }
}
