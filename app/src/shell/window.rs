// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell-level window event handling and title-bar projection.
//!
//! `crate::window::controller` owns the window-level `Message`, `boot()` and
//! `subscription()`; all cross-surface reactions to window and title-bar events
//! live here on [`App`] so `window/` never depends on `overlays`, `screens`,
//! `services` or `shell`.

use iced::{Size, Task};

use super::*;
use crate::native::CaptionEvent;
use crate::window::controller::{Message as WindowMessage, with_window};
use crate::window::title_bar::{self, TitleBarData};

impl App {
    pub(super) fn window_message(&mut self, message: WindowMessage) -> Task<Message> {
        match message {
            WindowMessage::TitleBar(inner) => self.title_bar_message(inner),
            WindowMessage::WindowOpened(id) => {
                self.shared.window.id = Some(id);
                self.shared.window.controls_inset = crate::native::window_controls_inset();

                Task::none()
            }
            WindowMessage::Resized(size) => self.window_resized(size),
            WindowMessage::Focused(focused) => {
                self.shared.window.focused = focused;
                self.services.music.set_focus(&mut self.shared, focused);

                if focused {
                    self.shared.window.minimized = false;
                    Task::none()
                } else {
                    with_window(self.shared.window.id, |id| {
                        iced::window::is_minimized(id)
                            .map(|minimized| WindowMessage::Minimized(minimized.unwrap_or(false)))
                    })
                    .map(Message::Window)
                }
            }
            WindowMessage::Minimized(minimized) => {
                self.shared.window.minimized = minimized;

                Task::none()
            }
            WindowMessage::Maximized(maximized) => {
                self.shared.window.maximized = maximized;

                Task::none()
            }
            WindowMessage::DragResize(direction) => with_window(self.shared.window.id, move |id| {
                iced::window::drag_resize(id, direction)
            }),
            WindowMessage::Attached => {
                crate::native::install_window_hooks();
                crate::native::sync_theme(self.shared.tokens);

                Task::none()
            }
            WindowMessage::Fullscreen(fullscreen) => {
                self.shared.window.fullscreen = fullscreen;

                Task::none()
            }
            WindowMessage::Caption(event) => {
                match event {
                    CaptionEvent::Controls(controls) => {
                        self.title_bar.set_window_controls(controls);
                    }
                    CaptionEvent::Pointer { hovered, pressed } => {
                        self.shared.window.control_hovered = hovered;
                        self.shared.window.control_pressed = pressed;
                        self.title_bar.set_control_state(hovered, pressed);
                    }
                }

                Task::none()
            }
            WindowMessage::QuitRequested => self.quit_requested(),
            WindowMessage::FocusRequested => {
                with_window(self.shared.window.id, iced::window::gain_focus)
            }
        }
    }

    fn quit_requested(&mut self) -> Task<Message> {
        if self.shared.tasks.running() {
            self.shared.dialogs.confirm_quit();

            Task::none()
        } else {
            iced::exit()
        }
    }

    fn title_bar_message(&mut self, inner: title_bar::Message) -> Task<Message> {
        use title_bar::Message as Bar;

        match inner {
            Bar::DragWindow => with_window(self.shared.window.id, iced::window::drag),
            Bar::MaximizeOrFullscreen => {
                #[cfg(target_os = "macos")]
                {
                    with_window(self.shared.window.id, |id| {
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
                    with_window(self.shared.window.id, iced::window::toggle_maximize)
                }
            }
            Bar::Minimize => {
                self.shared.window.minimized = true;
                with_window(self.shared.window.id, |id| iced::window::minimize(id, true))
            }
            Bar::ToggleMaximize => {
                with_window(self.shared.window.id, iced::window::toggle_maximize)
            }
            Bar::Close => self.quit_requested(),
            Bar::OpenSettings => {
                if self.overlays.settings.is_open() {
                    self.overlays.settings.close();
                } else {
                    if self.shared.navigation.current != Screen::Game {
                        self.shared.navigation.navigate(Screen::Game);
                    }
                    self.overlays.settings.open_settings();
                }

                Task::none()
            }
            Bar::OpenHome => self.route(Message::Screens(ScreenMessage::Navigate(Screen::Game))),
            Bar::OpenCommandPalette => {
                self.route(Message::Overlays(OverlayMessage::CommandPalette(
                    crate::overlays::command_palette::controller::Message::Open,
                )))
            }
            Bar::OpenNotifications => {
                if !self.services.notifications.visible() {
                    crate::services::tasks::expire_previews(&mut self.shared);
                }
                self.services.notifications.toggle();

                Task::none()
            }
            Bar::OpenAccount => {
                if self.overlays.account_panels.add_open {
                    self.close_account_add();

                    Task::none()
                } else if self.overlays.account_panels.summary_open {
                    self.overlays.account_panels.summary_open = false;

                    Task::none()
                } else if self.shared.accounts.has_account() {
                    self.overlays.account_panels.summary_open = true;
                    self.overlays.account_panels.details_open = false;

                    if let Some(key) = self.overlays.account_panels.pending_selection.take() {
                        crate::services::accounts::select(&mut self.shared, &key)
                            .map(Message::Accounts)
                    } else {
                        crate::services::accounts::load(&mut self.shared).map(Message::Accounts)
                    }
                } else {
                    self.open_account_add()
                }
            }
            Bar::OpenNews => {
                if self.overlays.news.visible() || self.overlays.news_detail_visible {
                    self.overlays.news_detail_visible = false;

                    self.route(Message::Overlays(OverlayMessage::News(
                        crate::overlays::news::controller::Message::Closed,
                    )))
                } else {
                    let height = (self.shared.window_size.height
                        - crate::window::title_bar::HEIGHT)
                        .max(0.0);
                    let opened = self
                        .overlays
                        .news
                        .update(crate::overlays::news::controller::Message::Opened);
                    let resized = self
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
                        opened.map(|inner| Message::Overlays(OverlayMessage::News(inner))),
                        resized.map(|inner| Message::Overlays(OverlayMessage::News(inner))),
                        reset,
                    ])
                }
            }
            Bar::ToggleMusic => self.route(Message::Overlays(OverlayMessage::Music(
                crate::services::music::Message::TogglePanel,
            ))),
            Bar::OpenMultiplayer => self.route(Message::Overlays(OverlayMessage::Multiplayer(
                crate::overlays::multiplayer::controller::Message::Open,
            ))),
        }
    }

    fn window_resized(&mut self, size: Size) -> Task<Message> {
        self.shared.window_size = size;
        if size.width <= 0.0 || size.height <= 0.0 {
            self.shared.window.minimized = true;
        } else if self.shared.window.minimized && self.shared.window.focused {
            self.shared.window.minimized = false;
        }

        let mut tasks = vec![
            self.services
                .background
                .update(
                    crate::services::background::Message::Resized(size.width, size.height),
                    &mut self.shared,
                )
                .map(Message::Background),
        ];

        // Query maximized state on Linux so the frameless resize border and corner
        // rounding track WM maximize/restore transitions.
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        tasks.push(
            with_window(self.shared.window.id, |id| {
                iced::window::is_maximized(id).map(WindowMessage::Maximized)
            })
            .map(Message::Window),
        );

        if self.overlays.content_open {
            tasks.push(self.resize_content(size));
        }

        if self.overlays.news.visible() {
            let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
            let news = self
                .overlays
                .news
                .update(crate::overlays::news::controller::Message::Resized(height))
                .map(|inner| Message::Overlays(OverlayMessage::News(inner)));
            tasks.push(news);
        }

        Task::batch(tasks)
    }

    pub(super) fn title_bar_data(&self) -> TitleBarData {
        let account = self.shared.accounts.current.as_ref();

        TitleBarData {
            settings_open: self.overlays.settings.is_open(),
            command_palette_open: self.overlays.command_palette.visible(),
            multiplayer_open: self.overlays.multiplayer.visible(),
            news_open: self.overlays.news.visible() || self.overlays.news_detail_visible,
            notifications_open: self.services.notifications.visible(),
            account_summary_open: self.overlays.account_panels.summary_open,
            account_add_open: self.overlays.account_panels.add_open,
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
            command_palette_hotkey: if cfg!(target_os = "macos") {
                "⌘/".to_owned()
            } else {
                "Ctrl+/".to_owned()
            },
        }
    }
}
