// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The window's lifecycle, native hooks, chrome and title-bar projection.

use iced::{Size, Subscription, Task};

use crate::native::CaptionEvent;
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
    /// The main window's id, cached so drags and resizes start synchronously.
    WindowOpened(iced::window::Id),
    /// The window's size changed.
    Resized(Size),
    /// The window gained or lost OS focus.
    Focused(bool),
    /// The window's maximized state changed.
    Maximized(bool),
    /// A Linux frameless resize border press started an edge or corner resize.
    #[cfg_attr(any(target_os = "macos", target_os = "windows"), allow(dead_code))]
    DragResize(iced::window::Direction),
    /// iced handed the shell its native window, so the platform hooks can be installed.
    Attached,
    /// The macOS window entered or left fullscreen.
    Fullscreen(bool),
    /// Windows non-client caption buttons or pointer state changed.
    Caption(CaptionEvent),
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
        iced::window::latest().and_then(|window| {
            Task::batch([
                Task::done(Message::WindowOpened(window)),
                iced::window::size(window).map(Message::Resized),
                iced::window::is_maximized(window).map(Message::Maximized),
            ])
        }),
        crate::native::attach_window().map(|()| Message::Attached),
    ])
}

/// The window's subscriptions: shortcuts, close, focus, fullscreen, caption and resize.
pub fn subscription() -> Subscription<Message> {
    Subscription::batch([
        crate::window::shortcuts::subscription(),
        crate::native::quit_requests().map(|()| Message::QuitRequested),
        crate::native::focus_requests().map(|()| Message::FocusRequested),
        crate::native::fullscreen_changes().map(Message::Fullscreen),
        crate::native::caption_events().map(Message::Caption),
        iced::window::close_requests().map(|_| Message::QuitRequested),
        iced::window::resize_events().map(|(_window, size)| Message::Resized(size)),
        iced::event::listen_with(on_window_focus),
    ])
}

fn on_window_focus(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    match event {
        iced::Event::Window(iced::window::Event::Focused) => Some(Message::Focused(true)),
        iced::Event::Window(iced::window::Event::Unfocused) => Some(Message::Focused(false)),
        _ => None,
    }
}

/// Applies one window message.
pub fn update(cx: &mut WindowContext<'_>, message: Message) -> Task<ShellMessage> {
    match message {
        Message::TitleBar(inner) => title_bar_message(cx, inner),
        Message::WindowOpened(id) => {
            cx.shared.window.id = Some(id);
            cx.shared.window.controls_inset = crate::native::window_controls_inset();

            Task::none()
        }
        Message::Resized(size) => resized(cx, size),
        Message::Focused(focused) => {
            cx.overlays.music.set_focus(cx.shared, focused);

            Task::none()
        }
        Message::Maximized(maximized) => {
            cx.shared.window.maximized = maximized;

            Task::none()
        }
        Message::DragResize(direction) => with_window(cx.shared.window.id, move |id| {
            iced::window::drag_resize(id, direction)
        }),
        Message::Attached => {
            crate::native::install_window_hooks();
            crate::native::sync_theme(cx.shared.tokens);

            Task::none()
        }
        Message::Fullscreen(fullscreen) => {
            cx.shared.window.fullscreen = fullscreen;

            Task::none()
        }
        Message::Caption(event) => {
            match event {
                CaptionEvent::Controls(controls) => {
                    cx.services.title_bar.set_window_controls(controls);
                }
                CaptionEvent::Pointer { hovered, pressed } => {
                    cx.shared.window.control_hovered = hovered;
                    cx.shared.window.control_pressed = pressed;
                    cx.services.title_bar.set_control_state(hovered, pressed);
                }
            }

            Task::none()
        }
        Message::QuitRequested => quit_requested(cx),
        Message::FocusRequested => with_window(cx.shared.window.id, iced::window::gain_focus),
    }
}

fn with_window<T: Send + 'static>(
    id: Option<iced::window::Id>,
    action: impl Fn(iced::window::Id) -> Task<T> + Send + 'static,
) -> Task<T> {
    match id {
        Some(id) => action(id),
        None => iced::window::latest().and_then(action),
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
        Bar::DragWindow => with_window(cx.shared.window.id, iced::window::drag),
        Bar::MaximizeOrFullscreen => {
            #[cfg(target_os = "macos")]
            {
                with_window(cx.shared.window.id, |id| {
                    iced::window::mode(id).then(move |mode| {
                        let next = if mode == iced::window::Mode::Fullscreen {
                            iced::window::Mode::Windowed
                        } else {
                            iced::window::Mode::Fullscreen
                        };

                        iced::window::set_mode(id, next)
                    })
                })
            }

            #[cfg(not(target_os = "macos"))]
            {
                with_window(cx.shared.window.id, iced::window::toggle_maximize)
            }
        }
        Bar::Minimize => with_window(cx.shared.window.id, |id| iced::window::minimize(id, true)),
        Bar::ToggleMaximize => with_window(cx.shared.window.id, iced::window::toggle_maximize),
        Bar::Close => quit_requested(cx),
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
                let opened = cx
                    .overlays
                    .news
                    .update(crate::overlays::news::controller::Message::Opened);
                let resized = cx
                    .overlays
                    .news
                    .update(crate::overlays::news::controller::Message::Resized(height));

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

    // Query maximized state on Linux so the frameless resize border and corner
    // rounding track WM maximize/restore transitions.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    tasks.push(
        with_window(cx.shared.window.id, |id| {
            iced::window::is_maximized(id).map(Message::Maximized)
        })
        .map(ShellMessage::Window),
    );

    if cx.overlays.content_open {
        let mut ocx = OverlayContext {
            shared: &mut *cx.shared,
            screens: &mut *cx.screens,
            services: &mut *cx.services,
        };
        tasks.push(cx.overlays.resize_content(size, &mut ocx));
    }

    if cx.overlays.news.visible() {
        let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
        let news = cx
            .overlays
            .news
            .update(crate::overlays::news::controller::Message::Resized(height))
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
        // The command palette hotkey, which is set per platform.
        command_palette_hotkey: if cfg!(target_os = "macos") {
            "⌘/".to_owned()
        } else {
            "Ctrl+/".to_owned()
        },
    }
}
