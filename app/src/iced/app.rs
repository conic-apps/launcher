// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use iced::widget::column;
use iced::{Element, Task, Theme};

use crate::iced_frontend::i18n;
use crate::iced_frontend::overlays::account_details as iced_ui_account_details;
use crate::iced_frontend::overlays::account_summary as iced_ui_account_summary;
use crate::iced_frontend::overlays::command_palette as iced_ui_palette;
use crate::iced_frontend::overlays::crash::crash_root as iced_ui_crash;
use crate::iced_frontend::overlays::instance_menu as iced_ui_instance_menu;
use crate::iced_frontend::overlays::music_player as iced_ui_music;
use crate::iced_frontend::overlays::news::news_root as iced_ui_news;
use crate::iced_frontend::overlays::notifications as iced_ui_notifications;
use crate::iced_frontend::overlays::settings as iced_ui_settings;

use super::bindings;
use super::overlays::{self, Overlays};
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

pub struct App {
    shared: Shared,
    /// The binding layer: one state per area, each projecting a domain into
    /// `Shared` or into the surface it fills.
    music: bindings::music::MusicBinding,
    settings: bindings::settings::SettingsBinding,
    crash: bindings::crash::CrashBinding,
    dialogs: bindings::dialogs::DialogState,
    instance_settings: bindings::instance_settings::InstanceSettings,
    setup: bindings::setup::Setup,
    notifications: bindings::notifications::Notifications,
    news: bindings::news::News,
    /// The changelog detail, which is the second half of the news browser.
    news_detail: bindings::news_detail::NewsDetail,
    /// The create-instance dialog: its form, its manifest and its loader lists.
    create_instance: bindings::create_instance::CreateInstance,
    /// The Conic Nexus dialog.
    multiplayer: bindings::multiplayer::Multiplayer,
    background: bindings::background::Background,
    /// The task centre: the one registry of downloads and installs. The shell
    /// owns it, as `main` did on the Slint side, and the launch binding is what
    /// will take its exclusive lane.
    #[allow(dead_code)]
    centre: std::sync::Arc<crate::usecases::tasks::TaskCenter>,
    /// What the centre reports, projected into `Shared::tasks`.
    tasks: bindings::tasks::Tasks,
    /// The two account panels' open state, which the title bar's chip reaches from
    /// every screen.
    account_summary_open: bool,
    account_details_open: bool,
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
    /// The content manager: four grids, their filters and the two detail panels.
    content: bindings::content::Content,
    /// Whether the overlay is up, and which list it drew last.
    content_open: bool,
    /// `LaunchState`: the flow that takes the task centre's exclusive lane.
    launch: bindings::launch::LaunchBinding,
    /// `GameState`, projected. Its `data` takes `&mut self` because it caches the
    /// rows it built, so the shell refreshes it once per update and the screen
    /// draws it from `Shared`.
    game: bindings::game::Game,
    /// The quick-join panel's worlds and servers, which are read off the current
    /// instance on its own clock and written over the screen's data.
    quick_join: bindings::game_quick_join::QuickJoin,
    /// The instance whose quick-join targets are loaded (or loading), so a new
    /// selection starts a fresh read and a late answer for the old one is dropped.
    quick_join_for: Option<String>,
    /// `AppConfig.changed`: re-resolves the theme and the catalogue, then writes
    /// the config back after a delay. The drawer and every other surface that
    /// edits a setting publish [`Message::ConfigChanged`].
    config: bindings::config::ConfigBinding,
    title_bar: TitleBar,
    /// Whether the window's own platform hooks are installed, which waits for the
    /// window to exist.
    window_hooks: bool,
    /// How many frames this run has captured.
    shots: u32,
    screens: Screens,
    /// `app.slint`'s overlay layers, above every screen.
    overlays: Overlays<'static>,
}

/// The news panel's width: `OverlayPanel`'s `max(0px, root.width - 150px)`,
/// which is what `news-root.slint` hands both its panels.
fn news_panel_width(window_width: f32) -> f32 {
    (window_width - 150.0).max(0.0)
}

/// The shell's messages: its own navigation, and each screen's.
///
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

    match key {
        Key::Named(Named::Escape) => Some(Message::Escape),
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
    use bindings::background::Message as Background;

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
fn chip_filter(row: &str, value: &str) -> bindings::news::Message {
    match row {
        "type" => {
            bindings::news::Message::SetKind(crate::usecases::news::NewsKind::from_key(value))
        }
        "year" => bindings::news::Message::SetYear(value.parse().ok()),
        "month" => bindings::news::Message::SetMonth(value.parse().ok()),
        _ => bindings::news::Message::SetQuery(String::new()),
    }
}

/// `NewsText.month-label`: the twelve abbreviations, over the chip's own number.
fn month_label(value: &str) -> String {
    let name = match value {
        "1" => i18n::tr("NewsText", "Jan"),
        "2" => i18n::tr("NewsText", "Feb"),
        "3" => i18n::tr("NewsText", "Mar"),
        "4" => i18n::tr("NewsText", "Apr"),
        "5" => i18n::tr("NewsText", "May"),
        "6" => i18n::tr("NewsText", "Jun"),
        "7" => i18n::tr("NewsText", "Jul"),
        "8" => i18n::tr("NewsText", "Aug"),
        "9" => i18n::tr("NewsText", "Sep"),
        "10" => i18n::tr("NewsText", "Oct"),
        "11" => i18n::tr("NewsText", "Nov"),
        "12" => i18n::tr("NewsText", "Dec"),
        other => other,
    };

    name.to_owned()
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
/// are what will publish them, and `tools/check-iced-parity.py` counts those
/// screens as missing until they do.
///
/// Every domain's variant is routed below. Several have no surface raising them
/// yet — the screens publish their own messages through the binding layer once
/// they are wired — so the enum carries an allow with that reason.
#[allow(dead_code)]
#[derive(Clone)]
pub enum Message {
    /// `Navigation.navigate`. The shell answers a screen's own request with it
    /// once the screens' bindings publish one.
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
    Config(bindings::config::Message),
    /// The account store's own.
    Accounts(bindings::accounts::Message),
    /// The account page's own.
    Details(bindings::account_details::Message),
    /// The command palette's own.
    Palette(bindings::command_palette::Message),
    /// The music player's own.
    Music(bindings::music::Message),
    /// The settings drawer's own.
    Settings(bindings::settings::Message),
    /// The crash prompt's own.
    Crash(bindings::crash::Message),
    /// The dialog layer's own.
    Dialogs(bindings::dialogs::Message),
    /// The create-instance dialog's own.
    InstanceSettings(bindings::instance_settings::Message),
    /// The first-run wizard's binding.
    Wizard(bindings::setup::Message),
    /// The notification centre's own.
    Notifications(bindings::notifications::Message),
    /// The news browser's own.
    News(bindings::news::Message),
    /// The changelog detail's own: its body and hero landing, its scroller, a link.
    NewsDetail(bindings::news_detail::Message),
    /// The create-instance dialog's own.
    CreateInstance(bindings::create_instance::Message),
    /// The Conic Nexus dialog's own.
    Multiplayer(bindings::multiplayer::Message),
    /// The audit hook's: open the first changelog's detail, since a card press is
    /// not something a screenshot can make.
    AuditChangelog,
    /// The world map's tile queue and its renders.
    WorldMap(bindings::world_map::Message),
    /// The window background's own.
    Background(bindings::background::Message),
    /// The window's size, which the background renders at and the layers that
    /// size themselves to it need.
    Resized(iced::Size),
    /// The screen swap's 250ms elapsed: the outgoing screen unmounts.
    Settled,
    /// `CONIC_SCREENSHOT` was set: take one frame once the first paint has
    /// settled.
    Capture,
    /// That frame, which is written and then ends the run.
    Captured(Box<iced::window::Screenshot>),
    /// Take the frame of this window, once it has drawn one.
    CaptureNow(iced::window::Id),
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
    Tasks(bindings::tasks::Message),
    /// The content manager's own.
    Content(bindings::content::Message),
    /// A press the content manager's panels report that its binding has no
    /// counterpart for: deleting a modpack file, which the domain crate has no use
    /// case for either.
    ContentIgnored,
    /// The launch flow's own.
    LaunchFlow(bindings::launch::Message),
    /// The platform asked the app to quit: `⌘Q`, the application menu, a logout.
    QuitRequested,
    /// The instance menu's 200ms reveal has run its course: the layer unmounts.
    InstanceMenuSettled,
    /// `move-selection`: Up and Down walk the instance list.
    MoveSelection(i32),
    Game(screens::game::Message),
    Launch(screens::launch::Message),
    Setup(screens::setup::Message),
}

/// The settings drawer's eight sections, which the `.slint` translated where it
/// declared them.
fn settings_titles() -> [&'static str; 8] {
    [
        i18n::tr("SettingsGeneral", "General"),
        i18n::tr("SettingsDownload", "Download"),
        i18n::tr("SettingsGame", "Game"),
        i18n::tr("SettingsJvm", "Java"),
        i18n::tr("SettingsAppearance", "Appearance"),
        i18n::tr("SettingsAudio", "Audio"),
        i18n::tr("SettingsAccessibility", "Accessibility"),
        i18n::tr("SettingsAbout", "About"),
    ]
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
        let sink: shared::task::TaskSink = bindings::tasks::sink();
        let notice_sink: shared::notification::NoticeSink = std::sync::Arc::new(|notice| {
            log::debug!(target: "app", "the task centre raised a notice: {:?}", notice.kind);
        });
        // A finished task's notice carries no action: the rows the centre draws
        // are what a press goes to, and that is the notification binding's.
        let action: crate::usecases::tasks::TaskNoticeAction = std::sync::Arc::new(|_target| None);

        let centre = crate::usecases::tasks::TaskCenter::new(sink, notice_sink, action);
        let tokens = shared.tokens;
        let title_bar = TitleBar::new();
        let screens = Screens::new(&shared);
        let overlays = Overlays::new(tokens, settings_titles());

        let music = bindings::music::MusicBinding::new(&mut shared);
        let settings = bindings::settings::SettingsBinding::new(&shared);

        Self {
            shared,
            music,
            settings,
            crash: bindings::crash::CrashBinding::new(),
            dialogs: bindings::dialogs::DialogState::new(),
            instance_settings: bindings::instance_settings::InstanceSettings::new(),
            setup: bindings::setup::Setup::new(),
            notifications: bindings::notifications::Notifications::new(),
            news: bindings::news::News::default(),
            news_detail: bindings::news_detail::NewsDetail::default(),
            create_instance: bindings::create_instance::CreateInstance::new(),
            multiplayer: bindings::multiplayer::Multiplayer::new(),
            background: bindings::background::Background::new(),
            game: bindings::game::Game::new(),
            quick_join: bindings::game_quick_join::QuickJoin::idle(),
            quick_join_for: None,
            launch: bindings::launch::LaunchBinding::new(),
            content: bindings::content::Content::default(),
            content_open: false,
            account_summary_open: false,
            account_details_open: false,
            instance_menu_open: false,
            instance_menu_anchor: (0.0, 0.0),
            instance_menu_key: None,
            instance_menu_closing: false,
            centre,
            tasks: bindings::tasks::Tasks::new(),
            config: bindings::config::ConfigBinding::new(),
            title_bar,
            window_hooks: false,
            shots: 0,
            screens,
            overlays,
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
        let accounts = bindings::accounts::load(&mut app.shared).map(Message::Accounts);
        let instances = bindings::game::instances::Listing::reload(app.game.list.sort())
            .map(|instances| Message::Instances(std::sync::Arc::new(instances)));

        let mut tasks = vec![size, accounts, instances];

        // A launch to photograph: the launch screen is only ever reached during a
        // launch, so with no game to start it would draw its empty state.
        if std::env::var_os("CONIC_FAKE_LAUNCH").is_some() {
            let account = app.shared.accounts.current.as_ref();
            app.shared.launch = screens::launch::LaunchData {
                has_instance: true,
                instance_name: "26.3-quilt0.31.0-beta.6".to_owned(),
                minecraft_version: "26.3".to_owned(),
                has_loader: true,
                loader_type: "quilt".to_owned(),
                loader_version: "0.31.0-beta.6".to_owned(),
                account_avatar: account.and_then(|account| account.heads.chip.clone()),
                account_kind: account.map_or_else(String::new, |account| account.kind.to_owned()),
                profile_name: account.map_or_else(String::new, |account| account.name.clone()),
                error: false,
                progress_kind: screens::launch::ProgressKind::DownloadFiles,
                progress_current: "128 MiB".to_owned(),
                progress_total: "512 MiB".to_owned(),
                error_message: String::new(),
                progress_loading: false,
                ..screens::launch::LaunchData::default()
            };
        }

        if std::env::var("CONIC_OPEN").as_deref() == Ok("mods") {
            tasks.push(Task::perform(
                async {
                    std::thread::sleep(std::time::Duration::from_millis(1600));
                },
                |()| {
                    Message::Game(screens::game::Message::OpenContent(
                        screens::game::footer::ContentKind::Mods,
                    ))
                },
            ));
        }

        // A screen to photograph: `CONIC_SCREEN=launch` navigates the way the shell
        // does, so what is captured is the screen as the app mounts it.
        if let Ok(screen) = std::env::var("CONIC_SCREEN") {
            let target = match screen.as_str() {
                "launch" => Some(Screen::Launch),
                "setup" => Some(Screen::Setup),
                "game" => Some(Screen::Game),
                _ => None,
            };

            if let Some(target) = target {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(900));
                    },
                    move |()| Message::Navigate(target),
                ));
            }
        }

        // A surface to photograph: `CONIC_OPEN=settings` presses the title bar's own
        // button, so what is captured is the interface's own path in and not a
        // state seeded behind it.
        if let Ok(surface) = std::env::var("CONIC_OPEN") {
            let message = match surface.as_str() {
                "settings" => Some(title_bar::Message::OpenSettings),
                "search" => Some(title_bar::Message::OpenSearch),
                "news" => Some(title_bar::Message::OpenNews),
                "notifications" => Some(title_bar::Message::OpenNotifications),
                "multiplayer" => Some(title_bar::Message::OpenMultiplayer),
                "music" => Some(title_bar::Message::ToggleMusic),
                "account" => Some(title_bar::Message::OpenAccount),
                "home" => Some(title_bar::Message::OpenHome),
                _ => None,
            };

            if surface == "content" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1600));
                    },
                    |()| {
                        Message::Game(screens::game::Message::OpenContent(
                            screens::game::footer::ContentKind::Saves,
                        ))
                    },
                ));
            }

            // The list is loaded asynchronously, so the menu is asked for after it
            // lands; its handler anchors on the current card rather than on the key.
            if surface == "menu" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(2200));
                    },
                    |()| Message::Game(screens::game::Message::InstanceMenu(String::new())),
                ));
            }

            if let Some(message) = message {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1200));
                    },
                    move |()| Message::TitleBar(message.clone()),
                ));
            }

            // The per-instance drawer is behind the summary's gear, which is a press
            // the harness cannot make.
            if surface == "instancesettings" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1800));
                    },
                    |()| Message::Game(screens::game::Message::OpenSettings),
                ));
            }

            // The delete prompt is two presses deep (the menu, then its last row).
            if surface == "delete" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1800));
                    },
                    |()| {
                        Message::Overlay(overlays::Message::InstanceMenu(
                            iced_ui_instance_menu::Message::DeleteInstance,
                        ))
                    },
                ));
            }

            // The create dialog is behind the footer's button, which is a press
            // the harness cannot make.
            if surface == "createinstance" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1500));
                    },
                    |()| Message::Game(screens::game::Message::NewInstance),
                ));
            }

            // The changelog detail is behind a card press the harness cannot make,
            // so the first changelog is opened once the feed lands.
            if surface == "newsdetail" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1200));
                    },
                    |()| Message::TitleBar(title_bar::Message::OpenNews),
                ));
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(3200));
                    },
                    |()| {
                        Message::News(bindings::news::Message::SetKind(
                            crate::usecases::news::NewsKind::Changelog,
                        ))
                    },
                ));
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(5200));
                    },
                    |()| Message::AuditChangelog,
                ));
            }

            // The account page is one step further in: the chip opens the summary,
            // whose "details" row is what opens it.
            if surface == "details" {
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(400));
                    },
                    |()| Message::TitleBar(title_bar::Message::OpenAccount),
                ));
                tasks.push(Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(1600));
                    },
                    |()| {
                        Message::Overlay(overlays::Message::AccountSummary(
                            iced_ui_account_summary::Message::Details,
                        ))
                    },
                ));
            }
        }

        // A frame to look at, for a machine whose screen cannot be read: the
        // compositor hands back what it drew, which needs no permission at all.
        if std::env::var_os("CONIC_SCREENSHOT").is_some() {
            tasks.push(Task::perform(
                async {
                    let delay = std::env::var("CONIC_SCREENSHOT_DELAY")
                        .ok()
                        .and_then(|value| value.parse().ok())
                        .unwrap_or(1200);

                    std::thread::sleep(std::time::Duration::from_millis(delay));
                },
                |()| Message::Capture,
            ));
        }

        (app, Task::batch(tasks))
    }

    pub fn title(&self) -> String {
        "Conic Launcher".to_owned()
    }

    pub fn theme(&self) -> Theme {
        self.shared.tokens.theme()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.route(message);

        // Everything a surface draws is projected after the message, not before
        // it: a listing that just landed, a setting that was just written and an
        // overlay that just opened are all in the frame that follows them.
        let mut data = self.game.data(&self.shared);
        self.quick_join.apply(&mut data);
        self.shared.game = data;

        self.overlays.sync(&self.shared);
        self.overlays.set_data(self.overlays_data());

        let wizard = self.setup.data(&self.shared);
        self.screens.setup.set_data(wizard);

        // The content manager's filter form, from its own projection: only a
        // platform list has one.
        // The form wraps its chips inside the panel's own width, which the overlay
        // panel measures: the window less its 150px.
        let form_width = (self.shared.window_size.width - 150.0).max(0.0);
        self.overlays
            .set_filter_panel(self.content.filter_panel().available_width(form_width));

        // Windows paints its own caption; every theme change has to reach it.
        super::platform::sync_theme(self.shared.tokens);

        // The crash prompt, from the report the crash binding holds.
        self.overlays.set_crash(self.shared.crash.prompt());

        // The account page, from the store the accounts binding projected and the
        // page's own graph, capes and recent launches.
        self.overlays.set_account_details(
            self.shared
                .account_details
                .view(&self.shared, self.shared.window_size),
        );

        // The account summary, from the store the accounts binding projected.
        self.overlays.set_account_summary(
            bindings::accounts::summary(&self.shared).visible(self.account_summary_open),
        );

        // The context menu, from the instance it was raised over and the catalogue
        // its rows are named in.
        let menu_instance = self.instance_menu_key.as_deref().and_then(|key| {
            self.game
                .list
                .instances()
                .iter()
                .find(|instance| instance.id == key)
        });
        self.overlays.set_instance_menu(
            bindings::game::instance_menu(&self.shared, menu_instance, self.instance_menu_anchor)
                .visible(self.instance_menu_open),
        );

        // The notification centre and its previews, likewise from their projection.
        self.overlays.set_notifications(
            iced_ui_notifications::NotificationOverlay::new()
                .top_inset(super::window::title_bar::HEIGHT)
                .visible(self.notifications.visible())
                .clearing(self.notifications.clearing())
                .notifications(self.notifications.items())
                .tasks(
                    self.shared
                        .tasks
                        .items
                        .iter()
                        .map(bindings::tasks::card)
                        .collect(),
                ),
            iced_ui_notifications::NotificationToasts::new()
                .notifications(self.notifications.previews())
                .tasks(
                    self.shared
                        .tasks
                        .previews
                        .iter()
                        .map(bindings::tasks::card)
                        .collect(),
                ),
        );

        // The player is the same: the layer mounts what its projection built.
        self.overlays
            .set_music(self.shared.music.overlay(self.shared.window_size.height));

        // The palette's overlay is built from its binding each frame, so the layer
        // mounts one that already knows the query, the rows and the selection.
        self.overlays
            .set_palette(bindings::command_palette::palette(
                &self.shared,
                None,
                self.shared.window_size.width,
            ));

        // The bar's own projection: the chip, the field's placeholder and the
        // hotkey, none of which the widget can read for itself.
        self.title_bar.set_data(self.title_bar_data());

        // The create dialog's flag is the shell's: when it asks for that dialog the
        // binding resets its form and starts the manifest fetch.
        if self.shared.dialogs.open == Some(super::shared::Dialog::CreateInstance)
            && !self.create_instance.is_open()
        {
            let opened = self.create_instance.opened().map(Message::CreateInstance);

            return Task::batch([task, opened]);
        }

        task
    }

    /// One message, and what the shell does about it.
    fn route(&mut self, message: Message) -> Task<Message> {
        match message {
            // `Navigation.navigate`: leaving `launch` keeps the previous screen,
            // so back returns to wherever the launch was started from.
            Message::Navigate(screen) => {
                self.shared.navigation.navigate(screen);
                self.screens.leaving = self.shared.navigation.leaving;

                // `app.slint`: the swap is at most the 250ms any screen's exit is
                // allowed, and clearing `leaving-screen` is what unmounts the
                // screen that played it — without it a transparent screen would
                // keep the one it left visible behind it.
                Task::perform(
                    async {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                    },
                    |()| Message::Settled,
                )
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
                if self.shared.palette.visible() {
                    return bindings::command_palette::update(
                        &mut self.shared,
                        bindings::command_palette::Message::Escape,
                    )
                    .map(Message::Palette);
                }

                self.shared.navigation.escape();
                self.screens.leaving = self.shared.navigation.leaving;

                Task::none()
            }
            // The menu's reveal has finished shrinking back: its layer unmounts.
            Message::InstanceMenuSettled => {
                self.instance_menu_closing = false;

                Task::none()
            }
            // `move-selection`: Up and Down walk the cards the list is showing.
            Message::MoveSelection(delta) => {
                if self.shared.navigation.current != Screen::Game || self.shared.palette.visible() {
                    return Task::none();
                }

                let keys: Vec<String> = self
                    .shared
                    .game
                    .rows
                    .iter()
                    .filter_map(|row| match row {
                        screens::game::RowData::Card { key, .. } => Some(key.clone()),
                        _ => None,
                    })
                    .collect();

                if keys.is_empty() {
                    return Task::none();
                }

                let last = keys.len() - 1;
                let next = match self
                    .game
                    .list
                    .current_id()
                    .and_then(|id| keys.iter().position(|key| key == id))
                {
                    Some(index) => (index as i32 + delta).clamp(0, last as i32) as usize,
                    None if delta >= 0 => 0,
                    None => last,
                };

                Task::done(Message::Game(screens::game::Message::SelectInstance(
                    keys[next].clone(),
                )))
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
                        self.shared.shell.toggle();

                        Task::none()
                    }
                    Bar::OpenHome => Task::done(Message::Navigate(Screen::Game)),
                    Bar::OpenSearch => self.shared.palette.toggle().map(Message::Palette),
                    Bar::OpenNotifications => {
                        self.notifications.toggle();

                        Task::none()
                    }
                    Bar::OpenAccount => {
                        if self.shared.accounts.has_account() {
                            self.account_summary_open = true;
                            self.account_details_open = false;

                            bindings::accounts::load(&mut self.shared).map(Message::Accounts)
                        } else {
                            // Nobody is signed in: `title-bar.slint` opens the
                            // add-account dialog from here, and the dialog layer has
                            // no arm that raises it yet. Named rather than silently
                            // ignored — it is the one button this route cannot
                            // answer.
                            log::debug!("the account chip asked for the add-account dialog");

                            Task::none()
                        }
                    }
                    Bar::OpenNews => Task::done(Message::News(bindings::news::Message::Opened)),
                    Bar::ToggleMusic => {
                        Task::done(Message::Music(bindings::music::Message::TogglePanel))
                    }
                    Bar::OpenMultiplayer => {
                        Task::done(Message::Multiplayer(bindings::multiplayer::Message::Open))
                    }
                    other => self.title_bar.update(other, &mut self.shared),
                }
            }
            // The overlay layers' flags are the shell's: a press on a dim closes
            // what is above it, and everything else is the layer's own.
            Message::Overlay(overlays::Message::AppScrim) => {
                let mut data = self.overlays_data();
                data.settings_open = false;
                data.news_open = false;
                data.music_open = false;
                data.account_details_open = false;
                data.notifications_open = false;
                self.overlays.set_data(data);

                Task::none()
            }
            Message::Overlay(overlays::Message::PaletteScrim) => {
                let mut data = self.overlays_data();
                data.palette_open = false;
                self.overlays.set_data(data);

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
                let centre = std::sync::Arc::clone(&self.centre);
                // A request opens the launch screen; the flow's own cancel and its
                // reports leave the navigation where it is.
                let requested = matches!(inner, bindings::launch::Message::Request(_));
                let task = self
                    .launch
                    .update(inner, &mut self.shared, &centre)
                    .map(Message::LaunchFlow);

                if requested {
                    task.chain(Task::done(Message::Navigate(Screen::Launch)))
                } else if self.launch.phase() == bindings::launch::Phase::Idle
                    && self.shared.navigation.current == Screen::Launch
                {
                    // A cancel leaves nothing behind, so the screen it owned goes
                    // with it.
                    task.chain(Task::done(Message::Navigate(Screen::Game)))
                } else {
                    task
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
                    bindings::content::Message::Close | bindings::content::Message::CloseDetail
                );
                let opened = matches!(inner, bindings::content::Message::OpenSave(_));

                if closing {
                    self.content_open = !matches!(inner, bindings::content::Message::CloseDetail);
                    self.shared.world_map.close();
                }

                let gesture = match &inner {
                    bindings::content::Message::Map(gesture) => Some(*gesture),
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
            Message::Tasks(bindings::tasks::Message::Event(event)) => {
                // The centre's own open flag is the notification binding's; until
                // it is wired the rows land as if it were closed, which is the
                // state the game screen opens in.
                self.tasks.apply(&mut self.shared, false, event);

                Task::none()
            }
            Message::Overlay(inner) => {
                match inner {
                    overlays::Message::Settings(inner) => self.drawer(inner),
                    overlays::Message::Palette(inner) => self.palette(inner),
                    overlays::Message::Notifications(inner) => self.notice(inner),
                    overlays::Message::Music(inner) => self.player(inner),
                    overlays::Message::AccountSummary(inner) => self.account_summary(inner),
                    overlays::Message::InstanceMenu(inner) => self.instance_menu(inner),
                    overlays::Message::AccountDetails(inner) => self.account_details(inner),
                    // The crash prompt has one press: the close, which the
                    // binding names the same way.
                    overlays::Message::Crash(iced_ui_crash::Message::Close) => self
                        .crash
                        .update(&mut self.shared, bindings::crash::Message::Close)
                        .map(Message::Crash),
                    // The browser's own three: closing it, a card pressed, and the
                    // detail leaving. The card's detail needs the entry the list
                    // does not hand over yet, which MIGRATION.md names.
                    // The browser's own: closing it, the search row's two, a card
                    // pressed, and the detail's three. A card is a changelog's
                    // detail opening; a news card opens its link instead.
                    overlays::Message::News(news) => match news {
                        iced_ui_news::Message::Close => {
                            Task::done(Message::News(bindings::news::Message::Closed))
                        }
                        iced_ui_news::Message::Query(query) => {
                            Task::done(Message::News(bindings::news::Message::SetQuery(query)))
                        }
                        iced_ui_news::Message::ChipClicked { row, value } => {
                            Task::done(Message::News(chip_filter(&row, &value)))
                        }
                        iced_ui_news::Message::CardClicked(id) => self.open_news_card(&id),
                        iced_ui_news::Message::CloseDetail => {
                            self.news_detail.hidden();

                            Task::none()
                        }
                        iced_ui_news::Message::DetailHidden => {
                            self.news_detail.hidden();

                            Task::none()
                        }
                        iced_ui_news::Message::DetailScrolled(viewport) => self
                            .news_detail
                            .update(bindings::news_detail::Message::Scrolled(viewport))
                            .map(Message::NewsDetail),
                        iced_ui_news::Message::DetailLink(url) => Task::done(Message::NewsDetail(
                            bindings::news_detail::Message::Link(url),
                        )),
                        iced_ui_news::Message::DetailSection(index) => self
                            .news_detail
                            .update(bindings::news_detail::Message::SectionToggled(index))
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
                        bindings::background::Message::SettingsChanged,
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
                        bindings::background::Message::SettingsChanged,
                    )),
                ])
            }
            // The binding layer's own, each in its own module.
            Message::AuditChangelog => match self.news.first_changelog() {
                Some(entry) => self
                    .news_detail
                    .update(bindings::news_detail::Message::open(&entry))
                    .map(Message::NewsDetail),
                None => Task::none(),
            },
            Message::Details(inner) => {
                // The page both reads and writes `Shared`, so it is lifted out for
                // the call and put back: one borrow at a time.
                let mut page = std::mem::take(&mut self.shared.account_details);
                let task = page.update(inner, &mut self.shared);
                self.shared.account_details = page;

                task.map(Message::Details)
            }
            Message::Accounts(inner) => {
                bindings::accounts::update(&mut self.shared, inner).map(Message::Accounts)
            }
            Message::Palette(inner) => {
                bindings::command_palette::update(&mut self.shared, inner).map(Message::Palette)
            }
            Message::Music(inner) => self
                .music
                .update(inner, &mut self.shared)
                .map(Message::Music),
            Message::Settings(inner) => self
                .settings
                .update(inner, &mut self.shared)
                .map(Message::Settings),
            Message::Crash(inner) => self
                .crash
                .update(&mut self.shared, inner)
                .map(Message::Crash),
            Message::Dialogs(inner) => self
                .dialogs
                .update(inner, &mut self.shared)
                .map(Message::Dialogs),
            Message::InstanceSettings(inner) => {
                if let bindings::instance_settings::Message::Request(request) = inner {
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
                use bindings::create_instance::Message as Create;

                match inner {
                    Create::Created(ref id) => {
                        let written = id.clone();
                        let task = self.create_instance.update(inner, &mut self.shared);

                        Task::batch([
                            task.map(Message::CreateInstance),
                            match written {
                                Some(id) => self.reload_selecting(id),
                                None => self.reload_instances(),
                            },
                        ])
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
            // The compositor hands back the last frame it drew, so a state change
            // that landed without a repaint would be photographed as it was: the
            // window is nudged into a frame first, then the shot is taken.
            // The compositor hands back the frame it drew last, so a state change
            // that landed without a repaint would be photographed as it was: the
            // window is pushed into a frame first, then the shot is taken.
            Message::Capture => iced::window::latest().and_then(|window| {
                Task::batch([
                    iced::window::resize(window, iced::Size::new(840.0, 532.0)),
                    Task::perform(
                        async {
                            std::thread::sleep(std::time::Duration::from_millis(400));
                        },
                        move |()| Message::CaptureNow(window),
                    ),
                ])
            }),
            Message::CaptureNow(window) => {
                iced::window::screenshot(window).map(|shot| Message::Captured(Box::new(shot)))
            }
            Message::Captured(shot) => {
                let Some(path) = std::env::var_os("CONIC_SCREENSHOT") else {
                    return Task::none();
                };

                // `CONIC_SHOTS=n` takes n frames in one run, so a frame that differs
                // from the next is the capture's doing and not the interface's.
                let wanted: u32 = std::env::var("CONIC_SHOTS")
                    .ok()
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(2);
                let taken = self.shots + 1;
                self.shots = taken;

                let path = if wanted > 1 {
                    let mut numbered = std::path::PathBuf::from(&path);
                    let stem = numbered
                        .file_stem()
                        .map(|stem| stem.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    numbered.set_file_name(format!("{stem}-{taken}.png"));
                    numbered.into_os_string()
                } else {
                    path
                };

                let size = shot.size;
                let written =
                    image::RgbaImage::from_raw(size.width, size.height, shot.rgba.to_vec())
                        .ok_or_else(|| "the frame is not the size it claims".to_owned())
                        .and_then(|image| {
                            image.save(&path).map_err(|error| {
                                format!("could not write {}: {error}", path.display())
                            })
                        });

                match written {
                    Ok(()) => log::info!(
                        "wrote {}x{} to {}",
                        size.width,
                        size.height,
                        std::path::Path::new(&path).display()
                    ),
                    Err(error) => log::error!("the screenshot failed: {error}"),
                }

                if taken < wanted {
                    return Task::perform(
                        async {
                            std::thread::sleep(std::time::Duration::from_millis(400));
                        },
                        |()| Message::Capture,
                    );
                }

                iced::exit()
            }
            Message::ReopenInstanceSettings(id) => {
                bindings::instance_settings::InstanceSettings::open(&id)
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

                self.quick_join = bindings::game_quick_join::QuickJoin::project(
                    view,
                    &self.shared.i18n,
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
                // and until the listing lands there is no current instance.
                Task::batch([self.push_background_instance(), self.refresh_quick_join()])
            }
            Message::Resized(size) => {
                self.shared.window_size = size;

                if !self.window_hooks {
                    self.window_hooks = true;
                    super::platform::install_window_hooks();
                }

                let mut tasks = vec![
                    self.background
                        .update(
                            bindings::background::Message::Resized(size.width, size.height),
                            &mut self.shared,
                        )
                        .map(Message::Background),
                ];

                if self.content_open {
                    tasks.push(
                        self.content
                            .update(
                                &mut self.shared,
                                bindings::content::Message::Resized {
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
            Message::Game(inner) => self.route_game(inner),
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
                        Message::LaunchFlow(bindings::launch::Message::Cancel),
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
        use iced_ui_settings::Message as Drawer;

        match message {
            Drawer::NavSelected(index) => {
                self.shared.shell.active_section = index;

                Task::none()
            }
            Drawer::Closed => {
                self.shared.shell.close();

                Task::none()
            }
            Drawer::General(inner) => self
                .settings
                .update(
                    bindings::settings::Message::General(inner),
                    &mut self.shared,
                )
                .map(Message::Settings),
            Drawer::Game(inner) => self
                .settings
                .update(bindings::settings::Message::Game(inner), &mut self.shared)
                .map(Message::Settings),
            Drawer::Jvm(inner) => self
                .settings
                .update(bindings::settings::Message::Jvm(inner), &mut self.shared)
                .map(Message::Settings),
            Drawer::Appearance(inner) => self
                .settings
                .update(
                    bindings::settings::Message::Appearance(inner),
                    &mut self.shared,
                )
                .map(Message::Settings),
            Drawer::Audio(inner) => self
                .settings
                .update(bindings::settings::Message::Audio(inner), &mut self.shared)
                .map(Message::Settings),
            Drawer::Download(inner) => self
                .settings
                .update(
                    bindings::settings::Message::Download(inner),
                    &mut self.shared,
                )
                .map(Message::Settings),
            Drawer::Accessibility(inner) => self
                .settings
                .update(
                    bindings::settings::Message::Accessibility(inner),
                    &mut self.shared,
                )
                .map(Message::Settings),
            Drawer::About(inner) => self
                .settings
                .update(bindings::settings::Message::About(inner), &mut self.shared)
                .map(Message::Settings),
            Drawer::Footer(inner) => self
                .settings
                .update(bindings::settings::Message::Footer(inner), &mut self.shared)
                .map(Message::Settings),
        }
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
                            bindings::instance_settings::InstanceSettings::open(&key)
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

        // Both `download` and `launch` open the launch flow: it installs what is
        // missing before it starts the game.
        Task::done(Message::LaunchFlow(bindings::launch::Message::Request(
            instance.id,
        )))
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
        request: bindings::instance_settings::Request,
    ) -> Task<Message> {
        use bindings::instance_settings::Request;

        match request {
            Request::RefreshGameView => {
                let sort = self.game.list.sort();
                bindings::game::instances::Listing::reload(sort)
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
                    None => Message::InstanceSettings(bindings::instance_settings::Message::Closed),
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

    /// Re-reads the listing, which is what the game screen draws.
    fn reload_instances(&self) -> Task<Message> {
        bindings::game::instances::Listing::reload(self.game.list.sort())
            .map(|instances| Message::Instances(std::sync::Arc::new(instances)))
    }

    /// Re-reads the listing and makes `id` the current instance as it lands.
    fn reload_selecting(&self, id: String) -> Task<Message> {
        bindings::game::instances::Listing::reload(self.game.list.sort()).map(move |instances| {
            Message::InstancesSelecting(std::sync::Arc::new(instances), id.clone())
        })
    }

    /// Reads the quick-join targets for the current instance, once per selection.
    fn refresh_quick_join(&mut self) -> Task<Message> {
        let id = self.game.list.current_id().map(str::to_owned);

        if self.quick_join_for == id {
            return Task::none();
        }

        self.quick_join_for = id.clone();

        let Some(id) = id else {
            self.quick_join = bindings::game_quick_join::QuickJoin::idle();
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
            |instance| Message::Background(bindings::background::Message::Instance(instance)),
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

        self.news_detail
            .update(bindings::news_detail::Message::open(&entry))
            .map(Message::NewsDetail)
    }

    /// The account chip's menu.
    ///
    /// Its four presses are navigation between the two account panels, a change of
    /// the current account — which is the accounts binding's — and the add-account
    /// flow, which is a dialog.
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

                bindings::accounts::select(&mut self.shared, &key).map(Message::Accounts)
            }
            Menu::AddAccount => {
                self.account_summary_open = false;
                self.shared.dialogs.open = Some(super::shared::Dialog::AccountAdd);

                Task::none()
            }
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
            // The band's switcher is the chip's menu: the same panel, opened from
            // inside the page it was opened from.
            Page::Summary(
                iced_ui_account_details::account_details_summary::Message::SwitchAccount,
            ) => {
                self.account_summary_open = true;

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
                let page = std::mem::take(&mut self.shared.account_details);
                page.open_delete(&mut self.shared, &mut self.dialogs);
                self.shared.account_details = page;

                Task::none()
            }
            Page::Empty(iced_ui_account_details::account_details_empty::Message::AddAccount) => {
                self.shared.dialogs.open = Some(super::shared::Dialog::AccountAdd);

                Task::none()
            }
            Page::Graph(never) => match never {},
            Page::Activity(never) => match never {},
        }
    }

    /// The music player's press, which the binding takes almost verbatim: the
    /// component draws the card and the transport, and the binding owns the player
    /// behind them.
    fn player(&mut self, message: iced_ui_music::Message) -> Task<Message> {
        use bindings::music::Message as Binding;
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
        use bindings::command_palette::Message as Binding;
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
                bindings::command_palette::update(&mut self.shared, message).map(Message::Palette)
            }
            None => Task::none(),
        }
    }

    /// The notification centre's press.
    ///
    /// A task's cancel is the task binding's — it owns the confirmation — so the
    /// centre reports it and the shell does not answer it here.
    fn notice(&mut self, message: iced_ui_notifications::Message) -> Task<Message> {
        use bindings::notifications::Message as Binding;
        use iced_ui_notifications::Message as Centre;

        let converted = match message {
            Centre::Close => Some(Binding::Close),
            Centre::ClearAll => Some(Binding::ClearAll),
            Centre::TaskActivate(id) | Centre::NotificationActivate(id) => {
                Some(Binding::Activate(id))
            }
            Centre::TaskExpireToast(id) | Centre::NotificationExpire(id) => {
                Some(Binding::Expire(id))
            }
            Centre::NotificationDismiss(id) => Some(Binding::Dismiss(id)),
            Centre::TaskCancel(id) => {
                log::debug!(
                    target: "app",
                    "the centre asked to cancel task {id}; the task binding owns that"
                );

                None
            }
        };

        match converted {
            Some(message) => self
                .notifications
                .update(message)
                .map(Message::Notifications),
            None => Task::none(),
        }
    }

    /// The wizard's press, as its binding names it.
    ///
    /// `None` for the ones the screen owns: the step machine, the two halves of
    /// the beat, and the add-account step, which is its own flow.
    fn route_setup(&self, message: screens::setup::Message) -> Option<bindings::setup::Message> {
        use screens::setup::Message as Wizard;

        match message {
            Wizard::Language(code) => Some(bindings::setup::Message::Language(code)),
            Wizard::FollowSystem(follow) => Some(bindings::setup::Message::FollowSystem(follow)),
            Wizard::PickStorage(which) => Some(bindings::setup::Message::PickStorage(which)),
            Wizard::Close => Some(bindings::setup::Message::Skip),
            Wizard::Next => Some(bindings::setup::Message::Finish),
            Wizard::CreateRelease => Some(bindings::setup::Message::Create(
                bindings::setup::Channel::Release,
            )),
            Wizard::CreateSnapshot => Some(bindings::setup::Message::Create(
                bindings::setup::Channel::Snapshot,
            )),
            Wizard::Back | Wizard::Beat(_) | Wizard::AccountAdd(_) => None,
        }
    }

    /// The game screen's presses: the list's own two the binding applies, the
    /// rest the shell routes.
    fn route_game(&mut self, message: screens::game::Message) -> Task<Message> {
        // The list's own presses are the binding's: a card press selects, a group
        // header flips its group, and both are written to the saved view state
        // there. What comes back is the shell's to route.
        match self.game.update(message, &mut self.shared) {
            Some(message) => self.route_game_shell(message),
            None => {
                // The selection moved: the background and the quick-join targets
                // are the new instance's.
                Task::batch([self.refresh_quick_join(), self.push_background_instance()])
            }
        }
    }

    /// The game screen's presses that the binding did not take.
    fn route_game_shell(&mut self, message: screens::game::Message) -> Task<Message> {
        use screens::game::Message as GameMessage;

        match message {
            // The footer's tiles open the content manager on their list.
            GameMessage::OpenContent(kind) => {
                let panel = match kind {
                    screens::game::footer::ContentKind::Saves => bindings::content::Panel::Saves,
                    screens::game::footer::ContentKind::Mods => bindings::content::Panel::Mods,
                    screens::game::footer::ContentKind::ResourcePacks => {
                        bindings::content::Panel::ResourcePacks
                    }
                };

                self.content_open = true;

                Task::done(Message::Content(bindings::content::Message::Open(
                    panel.key().to_owned(),
                )))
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
            GameMessage::InstanceMenu(key) => {
                self.instance_menu_open = true;
                self.instance_menu_closing = false;
                self.instance_menu_key = Some(key.clone());
                // `instance-menu.slint` is placed at the card that was
                // right-clicked; `mouse_area` reports the press but not where, so
                // the anchor is that card's row and the list's own left edge.
                let row_y = self
                    .shared
                    .game
                    .rows
                    .iter()
                    .find_map(|row| match row {
                        screens::game::RowData::Card {
                            key: row_key,
                            row_y,
                            ..
                        } if *row_key == key => Some(*row_y),
                        _ => None,
                    })
                    .unwrap_or(0.0);

                self.instance_menu_anchor = (
                    screens::game::list_left(self.shared.window_size.width)
                        + screens::game::instances_list::CONTENT_CARD_LEFT,
                    screens::game::TITLE_BAR_HEIGHT + row_y,
                );

                Task::none()
            }
            GameMessage::OpenSettings => {
                let id = self.game.list.current_id().map(str::to_owned);

                match id {
                    Some(id) => bindings::instance_settings::InstanceSettings::open(&id)
                        .map(Message::InstanceSettings),
                    None => Task::none(),
                }
            }
            // The summary's pill is the launch: the flow opens its own screen and
            // takes the task centre's lane.
            GameMessage::SummaryPress => {
                let id = self.game.list.current_id().map(str::to_owned);

                match id {
                    Some(id) => {
                        Task::done(Message::LaunchFlow(bindings::launch::Message::Request(id)))
                    }
                    None => Task::none(),
                }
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
                        Message::LaunchFlow(bindings::launch::Message::RequestWithTarget(
                            instance_id,
                            Box::new(target),
                        ))
                    },
                )
            }
            // The footer's visualiser: the width it has, which is how many bars
            // the music binding samples.
            GameMessage::VisualizerResized(bars) => {
                Task::done(Message::Music(bindings::music::Message::Resized(bars)))
            }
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
            bindings::accounts::subscription().map(Message::Accounts),
            bindings::command_palette::subscription().map(Message::Palette),
            self.music.subscription().map(Message::Music),
            self.background
                .subscription(&self.shared)
                .map(Message::Background),
            bindings::tasks::subscription().map(Message::Tasks),
            super::platform::quit_requests().map(|()| Message::QuitRequested),
            // A close button on the frame runs the same flow as `⌘W`.
            iced::window::close_requests().map(|_| Message::QuitRequested),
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

        // The content manager's overlay sits over the screens and under the bar,
        // which is where the `.slint` mounted it.
        let content = self.content_open.then(|| {
            super::content_view::view(
                &self.content,
                self.shared.tokens,
                self.shared.window_size,
                &self.shared.i18n,
                self.overlays.filter_panel.as_ref(),
                &self.shared.world_map,
            )
        });

        // The news browser: the flow its binding built, the search row over it, and
        // the changelog detail the second half of the binding reads.
        let news: Option<Element<'_, Message>> = self.news.visible().then(|| {
            use crate::iced_frontend::overlays::news::news_panel::NewsListPanel;
            use crate::iced_frontend::overlays::news::news_root::{Message as Root, NewsRoot};
            use crate::iced_frontend::overlays::news::news_search_panel::NewsSearchPanel;

            let catalog = &self.shared.i18n;
            let height = (self.shared.window_size.height - 44.0).max(0.0);
            let panel_width = news_panel_width(self.shared.window_size.width);

            // The chips borrow from this projection, so it is kept alive for as long
            // as the elements built below.
            let chips = self.news.chips();
            let search = NewsSearchPanel::new(self.shared.tokens)
                // The rows wrap inside the panel's padding and the rows' own inset,
                // less the 52px label column and the 10px after it.
                .available_width((panel_width - 2.0 * 24.0 - 2.0 * 8.0 - 52.0 - 10.0).max(0.0))
                .query(self.news.query().to_owned())
                .placeholder(catalog.t("NewsText", "Search...").to_owned())
                .type_chips(&chips.type_chips)
                .year_chips(&chips.year_chips)
                .month_chips(&chips.month_chips)
                .row_labels([
                    catalog.t("NewsText", "Type"),
                    catalog.t("NewsText", "Year"),
                    catalog.t("NewsText", "Month"),
                ])
                // `NewsText`'s three label functions: an empty value is the "All"
                // chip, a type chip names its feed, a month chip its abbreviation,
                // and a year chip prints its own year.
                .label_of(|row, chip| {
                    if chip.value.is_empty() {
                        return catalog.t("NewsText", "All").to_owned();
                    }

                    match row {
                        "type" if chip.value == "changelog" => {
                            catalog.t("NewsText", "Java changelog").to_owned()
                        }
                        "type" => catalog.t("NewsText", "Mojang news").to_owned(),
                        "month" => month_label(&chip.value),
                        _ => chip.text.clone(),
                    }
                })
                .on_chip_clicked(|row, value| Root::ChipClicked {
                    row: row.to_owned(),
                    value: value.to_owned(),
                })
                .on_input(Root::Query);

            let list = NewsListPanel::new(self.shared.tokens)
                .panel_width(panel_width)
                .panel_height(height)
                .title(self.news.title(catalog).to_owned())
                .kind_label(self.news.title(catalog).to_owned())
                .search(search)
                .cards(self.news.cards())
                .loading(self.news.loading())
                .on_card_clicked(|card| Root::CardClicked(card.id.clone()))
                .view();

            let detail_open = self.news_detail.is_open();
            let detail = self
                .news_detail
                .view(self.shared.tokens, catalog, panel_width, height)
                .map(|inner| match inner {
                    bindings::news_detail::Message::Scrolled(viewport) => {
                        Root::DetailScrolled(viewport)
                    }
                    bindings::news_detail::Message::Link(url) => Root::DetailLink(url),
                    bindings::news_detail::Message::SectionToggled(index) => {
                        Root::DetailSection(index)
                    }
                    // The rest are the panel's own replies, which its `Task` carries
                    // to the binding rather than through the element.
                    _ => Root::DetailSection(usize::MAX),
                });

            NewsRoot::new(self.shared.tokens)
                .window_size(iced::Size::new(
                    self.shared.window_size.width,
                    (self.shared.window_size.height - super::window::title_bar::HEIGHT).max(0.0),
                ))
                .list(list)
                .detail(detail)
                .list_visible(true)
                .detail_visible(detail_open)
                .on_close(Root::Close)
                .on_close_detail(Root::CloseDetail)
                .view()
                .map(|inner| Message::Overlay(overlays::Message::News(inner)))
        });

        // The per-instance drawer, from the draft the instance-settings binding
        // holds: only an open form has anything to draw.
        let instance_settings: Option<Element<'_, Message>> =
            self.instance_settings.config(&self.shared).map(|config| {
                use crate::iced_frontend::bindings::instance_settings::Message as Inner;
                use crate::iced_frontend::overlays::instance_settings::{
                    InstanceSettings, InstanceSettingsRoot, RootMessage,
                };

                let layer = InstanceSettingsRoot::new(InstanceSettings::new(config))
                    .window_size(self.shared.window_size)
                    .visible(true)
                    .view(self.shared.tokens)
                    .map(|root| match root {
                        RootMessage::Closed => Message::InstanceSettings(Inner::Closed),
                        RootMessage::Settings(inner) => {
                            Message::InstanceSettings(Inner::Edit(inner))
                        }
                    });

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

        let layers: Element<'_, Message> = self.overlays.view(
            self.shared.tokens,
            screens,
            instance_settings,
            content,
            self.shared
                .shell
                .open
                .then(|| self.settings.view(&self.shared).map(Message::Settings)),
            news,
            self.title_bar.view(&self.shared),
            dialogs,
            Message::Overlay,
        );

        // The Conic Nexus dialog is the shell's rather than the layer's, because its
        // element borrows the binding that drives it: `Overlays` holds no state of
        // its own and receives finished elements only.
        let extension = self.multiplayer.overlay();
        let layers: Element<'_, Message> = if self.multiplayer.visible() {
            // `MultiplayerExtension` is the dialog's *body*: `Dialog` is what mounts
            // it over the scrim, centres it and closes on a press outside, exactly as
            // `multiplayer-extension.slint` wraps it.
            let dialog_width = extension.dialog_width();
            let body = extension.view(self.shared.tokens).map(|inner| {
                Message::Multiplayer(bindings::multiplayer::Message::Extension(inner))
            });

            let dialog =
                crate::iced_frontend::overlays::dialogs::shell::Dialog::new(self.shared.tokens, body)
                    .dialog_visible(true)
                    .dialog_width(dialog_width)
                    .dismissible(true)
                    .on_dismiss(Message::Multiplayer(
                        bindings::multiplayer::Message::Extension(
                            crate::iced_frontend::overlays::multiplayer::MultiplayerExtensionMessage::Manager(
                                crate::iced_frontend::overlays::multiplayer::MultiplayerManagerMessage::LeaveRoom,
                            ),
                        ),
                    ))
                    .view();

            iced::widget::stack![layers, dialog]
                .width(iced::Length::Fill)
                .height(iced::Length::Fill)
                .into()
        } else {
            layers
        };

        // `stack!` is `Length::Shrink` by construction, and a shrinking stack lays
        // its layers out inside the base layer's intrinsic size: a `Fill` background
        // resolves to nothing and every later layer is clamped to nothing. The
        // `.slint` root is a rectangle over the whole window, so the stack states
        // that size itself.
        iced::widget::stack![background, layers]
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into()
    }

    /// `OverlayShadow` and the globals the layers read, gathered from the shell's
    /// own state.
    /// `app.slint`'s title-bar properties, from what the shell knows.
    fn title_bar_data(&self) -> title_bar::TitleBarData {
        let account = self.shared.accounts.current.as_ref();

        title_bar::TitleBarData {
            settings_open: self.shared.shell.open,
            command_palette_open: self.shared.palette.visible(),
            multiplayer_open: self.multiplayer.visible(),
            news_open: self.news.visible(),
            notifications_open: self.notifications.visible(),
            account_summary_open: self.account_summary_open,
            account_name: account
                .map(|account| account.name.clone())
                .unwrap_or_default(),
            account_skin: account.and_then(|account| account.heads.chip.clone()),
            unlogged: account.is_none(),
            music_enabled: self.shared.config.music.enabled,
            // `app.slint`: `search-placeholder: @tr("Action")`, and the hotkey
            // `main` set per platform.
            search_placeholder: self.shared.i18n.t("App", "Action").to_string(),
            search_hotkey: if cfg!(target_os = "macos") {
                "⌘/".to_owned()
            } else {
                "Ctrl+/".to_owned()
            },
        }
    }

    fn overlays_data(&self) -> overlays::OverlayData {
        overlays::OverlayData {
            window_size: self.shared.window_size,
            // The four whose state the shell already holds.
            settings_open: self.shared.shell.open,
            settings_section: self.shared.shell.active_section,
            palette_open: self.shared.palette.visible(),
            music_open: self.shared.music.panel_open,
            crash_visible: self.shared.crash.visible,
            dropdown: self.shared.dropdown.clone(),
            tooltip: self.shared.tooltips.generic.clone(),
            description_tooltip: self.shared.tooltips.description.clone(),
            account_summary_open: self.account_summary_open,
            account_details_open: self.account_details_open,
            instance_menu_open: self.instance_menu_open || self.instance_menu_closing,
            notifications_open: self.notifications.visible(),
            news_open: self.news.visible(),
            // The multiplayer overlay keeps its open state in a binding that has
            // not landed yet; until it does it stays closed rather than opening on
            // a guess.
            ..overlays::OverlayData::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};

    use super::{Message, on_key};

    fn character(text: &str) -> Key {
        Key::Character(text.to_owned().into())
    }

    /// `⌘/` opens the palette, `⌘W` and `⌘Q` close the app: the two bindings
    /// `app.slint`'s `FocusScope` carries, on the platform's command key.
    #[test]
    fn the_command_keys_toggle_the_palette_and_close() {
        assert!(matches!(
            on_key(character("/"), Modifiers::COMMAND),
            Some(Message::TitleBar(_))
        ));
        assert!(matches!(
            on_key(character("w"), Modifiers::COMMAND),
            Some(Message::QuitRequested)
        ));
        assert!(matches!(
            on_key(character("q"), Modifiers::COMMAND),
            Some(Message::QuitRequested)
        ));
        // Without the command key the letters are text, not shortcuts.
        assert!(on_key(character("w"), Modifiers::NONE).is_none());
    }

    /// Escape and the two arrows are the other three the `.slint` binds.
    #[test]
    fn escape_and_the_arrows_are_bound() {
        assert!(matches!(
            on_key(Key::Named(Named::Escape), Modifiers::NONE),
            Some(Message::Escape)
        ));
        assert!(matches!(
            on_key(Key::Named(Named::ArrowUp), Modifiers::NONE),
            Some(Message::MoveSelection(-1))
        ));
        assert!(matches!(
            on_key(Key::Named(Named::ArrowDown), Modifiers::NONE),
            Some(Message::MoveSelection(1))
        ));
    }
}
