// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Window-level messages, startup tasks, and native/winit subscriptions.
//!
//! Shell orchestration in response to these messages lives in
//! `crate::shell::window` so `window/` stays independent of overlays, screens,
//! services and the shell.

use iced::{Size, Subscription, Task};

use crate::native::CaptionEvent;
use crate::window::title_bar;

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
    /// The window's minimized state changed.
    Minimized(bool),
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

/// Runs `action` against the cached window id, or queries the latest window id
/// if it has not been cached yet.
pub(crate) fn with_window<T: Send + 'static>(
    id: Option<iced::window::Id>,
    action: impl Fn(iced::window::Id) -> Task<T> + Send + 'static,
) -> Task<T> {
    match id {
        Some(id) => action(id),
        None => iced::window::latest().and_then(action),
    }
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
