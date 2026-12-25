// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The window's lifecycle, native hooks, chrome and title-bar projection.

use iced::{Size, Subscription, Task};

use crate::overlays::state::{Message as OverlayMessage, OverlayContext, Overlays};
use crate::screens::Message as ScreenMessage;
use crate::services::Services;
use crate::shared::Shared;
use crate::shell::Message as ShellMessage;
use crate::window::title_bar::{self, TitleBarData};

/// The window's own messages: its lifecycle, its chrome and the title bar.
#[derive(Clone)]
pub enum Message {
    /// The title bar's window controls and actions.
    TitleBar(title_bar::Message),
    /// The window's size changed.
    Resized(Size),
    /// iced handed the shell its native window, so the platform hooks can be installed.
    Attached,
    /// The macOS window entered or left fullscreen.
    Fullscreen(bool),
    /// The platform asked the app to quit, or a window close button was pressed.
    QuitRequested,
    /// A later launch was handed over; bring the window forward.
    FocusRequested,
}

/// The parts the window's handlers can reach outside it.
pub(crate) struct WindowContext<'a> {
    pub(crate) shared: &'a mut Shared,
    pub(crate) overlays: &'a mut Overlays,
    pub(crate) screens: &'a mut crate::screens::Screens,
    pub(crate) services: &'a mut Services,
}

/// The first window tasks: ask for the initial size and attach the native window.
pub fn boot() -> Task<Message> {
    Task::batch([
        iced::window::latest().and_then(|window| iced::window::size(window).map(Message::Resized)),
        crate::native::attach_window().map(|()| Message::Attached),
    ])
}

/// The window's subscriptions: shortcuts, close, focus, fullscreen and resize.
pub fn subscription() -> Subscription<Message> {
    Subscription::batch([
        crate::window::shortcuts::subscription(),
        crate::native::quit_requests().map(|()| Message::QuitRequested),
        crate::native::focus_requests().map(|()| Message::FocusRequested),
        crate::native::fullscreen_changes().map(Message::Fullscreen),
        iced::window::close_requests().map(|_| Message::QuitRequested),
        iced::window::resize_events().map(|(_window, size)| Message::Resized(size)),
    ])
}

/// Applies one window message.
pub fn update(cx: &mut WindowContext<'_>, message: Message) -> Task<ShellMessage> {
    match message {
        Message::TitleBar(inner) => title_bar_message(cx, inner),
        Message::Resized(size) => resized(cx, size),
        Message::Attached => {
            crate::native::install_window_hooks();

            Task::none()
        }
        Message::Fullscreen(fullscreen) => {
            cx.shared.window.fullscreen = fullscreen;

            Task::none()
        }
        Message::QuitRequested => quit_requested(cx),
        Message::FocusRequested => iced::window::latest().and_then(iced::window::gain_focus),
    }
}

fn quit_requested(cx: &mut WindowContext<'_>) -> Task<ShellMessage> {
    if cx.shared.tasks.running() {
        cx.shared.dialogs.confirm_quit();

        Task::none()
    } else {
        iced::exit()
    }
}

fn title_bar_message(cx: &mut WindowContext<'_>, inner: title_bar::Message) -> Task<ShellMessage> {
    use title_bar::Message as Bar;

    match inner {
        Bar::Minimize => iced::window::latest().and_then(|id| iced::window::minimize(id, true)),
        Bar::ToggleMaximize => iced::window::latest().and_then(iced::window::toggle_maximize),
        Bar::Close => iced::window::latest().and_then(iced::window::close),
        Bar::OpenSettings => {
            if cx.overlays.settings.is_open() {
                cx.overlays.settings.close();
            } else {
                if cx.shared.navigation.current != crate::screens::Screen::Game {
                    cx.shared.navigation.navigate(crate::screens::Screen::Game);
                }
                cx.overlays.settings.open_settings();
            }

            Task::none()
        }
        Bar::OpenHome => Task::done(ShellMessage::Screens(ScreenMessage::Navigate(
            crate::screens::Screen::Game,
        ))),
        Bar::OpenCommandPalette => {
            Task::done(ShellMessage::Overlays(OverlayMessage::CommandPalette(
                crate::overlays::command_palette::controller::Message::Open,
            )))
        }
        Bar::OpenNotifications => {
            if !cx.services.notifications.visible() {
                crate::services::tasks::expire_previews(&mut *cx.shared);
            }
            cx.services.notifications.toggle();

            Task::none()
        }
        Bar::OpenAccount => {
            if cx.overlays.account_panels.add_open {
                {
                    let mut ocx = OverlayContext {
                        shared: &mut *cx.shared,
                        screens: &mut *cx.screens,
                        services: &mut *cx.services,
                    };
                    cx.overlays.close_account_add(&mut ocx);
                }

                Task::none()
            } else if cx.overlays.account_panels.summary_open {
                cx.overlays.account_panels.summary_open = false;

                Task::none()
            } else if cx.shared.accounts.has_account() {
                cx.overlays.account_panels.summary_open = true;
                cx.overlays.account_panels.details_open = false;

                if let Some(key) = cx.overlays.account_panels.pending_selection.take() {
                    crate::services::accounts::select(&mut *cx.shared, &key)
                        .map(ShellMessage::Accounts)
                } else {
                    crate::services::accounts::load(&mut *cx.shared).map(ShellMessage::Accounts)
                }
            } else {
                {
                    let mut ocx = OverlayContext {
                        shared: &mut *cx.shared,
                        screens: &mut *cx.screens,
                        services: &mut *cx.services,
                    };
                    cx.overlays.open_account_add(&mut ocx)
                }
            }
        }
        Bar::OpenNews => {
            if cx.overlays.news.visible() || cx.overlays.news_detail_visible {
                cx.overlays.news_detail_visible = false;

                Task::done(ShellMessage::Overlays(OverlayMessage::News(
                    crate::overlays::news::controller::Message::Closed,
                )))
            } else {
                let height =
                    (cx.shared.window_size.height - crate::window::title_bar::HEIGHT).max(0.0);
                let mut news = std::mem::take(&mut cx.overlays.news);
                let opened = news.update(
                    crate::overlays::news::controller::Message::Opened,
                    &*cx.shared,
                );
                let resized = news.update(
                    crate::overlays::news::controller::Message::Resized(height),
                    &*cx.shared,
                );
                cx.overlays.news = news;

                let reset = iced::widget::operation::scroll_to(
                    iced::widget::Id::new(crate::overlays::news::news_panel::SCROLL_ID),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(0.0),
                    },
                );

                Task::batch([
                    opened.map(|inner| ShellMessage::Overlays(OverlayMessage::News(inner))),
                    resized.map(|inner| ShellMessage::Overlays(OverlayMessage::News(inner))),
                    reset,
                ])
            }
        }
        Bar::ToggleMusic => Task::done(ShellMessage::Overlays(OverlayMessage::Music(
            crate::services::music::Message::TogglePanel,
        ))),
        Bar::OpenMultiplayer => Task::done(ShellMessage::Overlays(OverlayMessage::Multiplayer(
            crate::overlays::multiplayer::controller::Message::Open,
        ))),
        other => cx
            .services
            .title_bar
            .update(other, &mut *cx.shared)
            .map(ShellMessage::Window),
    }
}

fn resized(cx: &mut WindowContext<'_>, size: Size) -> Task<ShellMessage> {
    cx.shared.window_size = size;

    let mut tasks = vec![
        cx.services
            .background
            .update(
                crate::services::background::Message::Resized(size.width, size.height),
                &mut *cx.shared,
            )
            .map(ShellMessage::Background),
    ];

    if cx.overlays.content_open {
        let mut ocx = OverlayContext {
            shared: &mut *cx.shared,
            screens: &mut *cx.screens,
            services: &mut *cx.services,
        };
        tasks.push(cx.overlays.resize_content(size, &mut ocx));
    }

    if cx.overlays.content.save_detail_visible()
        && cx
            .overlays
            .content
            .save_detail
            .as_ref()
            .is_some_and(|detail| detail.map_supported)
    {
        let map_size = crate::overlays::content::save_details_panel::map_size(size);
        cx.overlays.world_map.resize(map_size);
    }

    if cx.overlays.news.visible() {
        let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
        let news = cx
            .overlays
            .news
            .update(
                crate::overlays::news::controller::Message::Resized(height),
                &*cx.shared,
            )
            .map(|inner| ShellMessage::Overlays(OverlayMessage::News(inner)));
        tasks.push(news);
    }

    Task::batch(tasks)
}

/// The title-bar properties, from what the shell knows.
pub fn title_bar_data(shared: &Shared, overlays: &Overlays, services: &Services) -> TitleBarData {
    let account = shared.accounts.current.as_ref();

    TitleBarData {
        settings_open: overlays.settings.is_open(),
        command_palette_open: overlays.command_palette.visible(),
        multiplayer_open: overlays.multiplayer.visible(),
        news_open: overlays.news.visible() || overlays.news_detail_visible,
        notifications_open: services.notifications.visible(),
        account_summary_open: overlays.account_panels.summary_open,
        account_add_open: overlays.account_panels.add_open,
        account_name: account
            .map(|account| account.name.clone())
            .unwrap_or_default(),
        account_skin: shared.accounts.chip_head(),
        unlogged: account.is_none(),
        account_status: match shared.accounts.refresh {
            crate::services::accounts::RefreshState::Idle => title_bar::AccountStatus::Idle,
            crate::services::accounts::RefreshState::Refreshing => {
                title_bar::AccountStatus::Refreshing
            }
            crate::services::accounts::RefreshState::Failed => title_bar::AccountStatus::Failed,
            crate::services::accounts::RefreshState::NeedsLogin => {
                title_bar::AccountStatus::NeedsLogin
            }
        },
        music_enabled: shared.config.music.enabled,
        // The command palette placeholder and the hotkey, which is set per platform.
        command_palette_placeholder: crate::i18n::app::app::action_in(shared.i18n).to_string(),
        command_palette_hotkey: if cfg!(target_os = "macos") {
            "⌘/".to_owned()
        } else {
            "Ctrl+/".to_owned()
        },
    }
}
