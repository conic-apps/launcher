// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The shell: the state every screen shares, and the frame they are drawn in.

use iced::{Task, Theme};

use super::overlays;
use super::screens::Screens;
use super::shared::Shared;
use super::window::title_bar::TitleBar;

mod config_events;
mod navigation;
mod tasks;
mod view;

use crate::overlays::state::{Message as OverlayMessage, OverlayContext, Overlays};
use crate::screens::{Message as ScreenMessage, ScreenContext};
use crate::services::Services;

/// The screens the shell navigates between.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    Setup,
    #[default]
    Game,
    Launch,
}

pub struct App {
    shared: Shared,
    /// The app-root overlays and their controllers.
    overlays: Overlays,
    /// The screens and their controllers.
    screens: Screens,
    services: Services,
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
    /// The task centre's own.
    Tasks(crate::services::tasks::Message),
    /// The window's own lifecycle and chrome messages.
    Window(crate::window::controller::Message),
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

        let centre = crate::services::tasks::center::TaskCenter::new(sink, notice_sink, action);
        let title_bar = TitleBar::new();
        let overlays = Overlays::new(&mut shared);
        let screens = Screens::new(&shared);

        Self {
            shared,
            overlays,
            screens,
            services: Services {
                notifications: crate::services::notifications::Notifications::new(),
                background: crate::services::background::Background::new(),
                centre,
                tasks: crate::services::tasks::Tasks::new(),
                config: crate::services::config::ConfigBinding::new(),
                title_bar,
            },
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
            app.screens.sync_setup_screen(&app.shared);
        }

        let window = crate::window::controller::boot().map(Message::Window);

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
            Task::batch([window, accounts, refresh, instances, favorites, intro]),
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
        let open_before = self.overlays.overlay_open_snapshot();
        let dialog_before = self.shared.dialogs.open;
        let settings_open_before = self.overlays.settings.is_open();
        let notifications_visible_before = self.services.notifications.visible();
        let command_palette_visible_before = self.overlays.command_palette.visible();
        let content_open_before = self.overlays.content_open;
        let task = self.route(message);
        let navigation = self.reconcile_navigation(&navigation_before);
        let settle = self
            .overlays
            .layers
            .track_closes(open_before, self.overlays.overlay_open_snapshot());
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
            || notifications_visible_before != self.services.notifications.visible()
        {
            self.services
                .background
                .update(
                    crate::services::background::Message::Overlays {
                        settings: self.overlays.settings.is_open(),
                        notifications: self.services.notifications.visible(),
                    },
                    &mut self.shared,
                )
                .map(Message::Background)
        } else {
            Task::none()
        };
        let command_palette_visible = self.overlays.command_palette.visible();
        let command_palette_focus = if !command_palette_visible_before && command_palette_visible {
            crate::overlays::command_palette::controller::command_palette_focus()
        } else if command_palette_visible_before && !command_palette_visible {
            crate::overlays::command_palette::controller::command_palette_unfocus()
        } else {
            Task::none()
        };
        let command_palette_scroll = {
            let mut cx = OverlayContext {
                shared: &mut self.shared,
                screens: &mut self.screens,
                services: &mut self.services,
            };
            self.overlays.sync_palette(&mut cx)
        };
        let content_sync = {
            let mut cx = OverlayContext {
                shared: &mut self.shared,
                screens: &mut self.screens,
                services: &mut self.services,
            };
            self.overlays.sync_content_instance(&mut cx)
        };
        let content_resize = if !content_open_before && self.overlays.content_open {
            let window_size = self.shared.window_size;
            let mut cx = OverlayContext {
                shared: &mut self.shared,
                screens: &mut self.screens,
                services: &mut self.services,
            };
            self.overlays.resize_content(window_size, &mut cx)
        } else {
            Task::none()
        };
        {
            let mut cx = OverlayContext {
                shared: &mut self.shared,
                screens: &mut self.screens,
                services: &mut self.services,
            };
            self.overlays.sync_content_detail_task(&mut cx);
        }

        // Everything a surface draws is projected after the message, not before
        // it: a listing that just landed, a setting that was just written and an
        // overlay that just opened are all in the frame that follows them.
        let install = self.screens.game_binding.list.current_id().and_then(|id| {
            self.services
                .centre
                .active_on(shared::task::TaskKind::GameInstall, id)
        });
        let mut data = self
            .screens
            .game_binding
            .data(&self.shared, install.as_ref());
        self.screens.game_shell.quick_join.apply(&mut data);
        self.shared.game = data;

        // The bar's own projection: the chip, the command palette's placeholder and the
        // hotkey, none of which the widget can read for itself.
        self.services
            .title_bar
            .set_data(crate::window::controller::title_bar_data(
                &self.shared,
                &self.overlays,
                &self.services,
            ));
        self.services
            .title_bar
            .set_fullscreen(self.shared.window.fullscreen);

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
                command_palette_focus,
                command_palette_scroll,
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
            command_palette_focus,
            command_palette_scroll,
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
            Message::ConfigChanged => self.config_changed(),
            Message::Config(inner) => self.config_message(inner),
            Message::Accounts(inner) => {
                let mut cx = OverlayContext {
                    shared: &mut self.shared,
                    screens: &mut self.screens,
                    services: &mut self.services,
                };
                self.overlays.accounts_message(inner, &mut cx)
            }
            Message::Notifications(inner) => self
                .services
                .notifications
                .update(inner)
                .map(Message::Notifications),
            Message::TaskNotice(target) => self.task_notice(target),
            Message::Tasks(crate::services::tasks::Message::Event(event)) => {
                self.tasks_event(event)
            }
            Message::Background(inner) => self
                .services
                .background
                .update(inner, &mut self.shared)
                .map(Message::Background),
            Message::Window(inner) => {
                let mut cx = crate::window::controller::WindowContext {
                    shared: &mut self.shared,
                    overlays: &mut self.overlays,
                    screens: &mut self.screens,
                    services: &mut self.services,
                };
                crate::window::controller::update(&mut cx, inner)
            }
            Message::Overlays(inner) => {
                let mut cx = OverlayContext {
                    shared: &mut self.shared,
                    screens: &mut self.screens,
                    services: &mut self.services,
                };
                self.overlays.route(inner, &mut cx)
            }
            Message::Screens(inner) => {
                let mut cx = ScreenContext {
                    shared: &mut self.shared,
                    overlays: &mut self.overlays,
                    services: &mut self.services,
                };
                self.screens.route(inner, &mut cx)
            }
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::batch([
            crate::services::accounts::subscription().map(Message::Accounts),
            self.overlays.subscription().map(Message::Overlays),
            self.screens
                .subscription(&self.shared, self.overlays.command_palette.visible())
                .map(Message::Screens),
            crate::window::controller::subscription().map(Message::Window),
            self.services
                .background
                .subscription(&self.shared)
                .map(Message::Background),
            crate::services::tasks::subscription().map(Message::Tasks),
            crate::services::notifications::subscription().map(Message::Notifications),
            crate::services::notifications::target_subscription().map(Message::TaskNotice),
            // The pointer drives the background's parallax, and only while the
            // setting asks for it: a listener that wakes on every motion for a
            // feature that is off is a cost with no picture.
            if self.shared.config.appearance.background_parallax {
                iced::event::listen_with(on_pointer)
            } else {
                iced::Subscription::none()
            },
        ])
    }
}

/// The pointer, for the background's parallax: its position while it is inside the
/// window, and `None` once it leaves — leaving is a target of zero, not a position,
/// so the picture eases back rather than snapping.
pub(crate) fn on_pointer(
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
