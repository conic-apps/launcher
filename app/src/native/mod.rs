// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What each platform needs beyond the window settings: the Dock icon, the
//! terminate request that has to run the close confirmation rather than exit,
//! the macOS traffic lights and the Windows caption.
//!
//! The Slint frontend's `support/native` was 2,832 lines, and what a port can
//! carry decides what happened to each part:
//!
//! | Part | Lines | Here |
//! | ---- | ----- | ---- |
//! | `macos/dock_icon.rs` | 98 | **moved**: AppKit, not Slint |
//! | `macos/terminate.rs` | 163 | moved, with its callback sending into the shell's quit channel |
//! | `macos/traffic_lights.rs` | 858 | **moved**: the metric route, its fullscreen observer and the frame-writing fallback |
//! | `windows/caption.rs` | 858 | **partly moved**: DWM is told the palette's caption, border and dark mode once the native window is handed over; the rest of that file drew the controls' hit areas, which iced's own decoration policy handles |
//! | `windows/cjk_font.rs` | 122 | **not needed**: it patched Slint's fontique because that build loaded only the bundled faces. iced's text stack calls `load_system_fonts` and falls back per script, and the wizard's 简体中文 / 繁體中文 / 日本語 / 한국어 render from it |
//! | `fonts.rs` | 78 | replaced with the above |
//!
//! iced exposes the native window after creating it through `window::run`;
//! [`attach_window`] runs that callback on the event loop thread and hands the
//! platform the handle. AppKit's traffic-light route is installed before the
//! first window exists, because it subclasses `NSThemeFrame`, and the Windows
//! caption remembers the `HWND` when [`attach_window`] reaches it.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use raw_window_handle::RawWindowHandle;

/// The one channel a native terminate request is reported through, for the same
/// reason the task centre has one: the request arrives on a foreign callback and
/// the shell has to see it as a message.
static QUIT_SENDER: std::sync::OnceLock<futures::channel::mpsc::UnboundedSender<()>> =
    std::sync::OnceLock::new();
static QUIT_RECEIVER: std::sync::Mutex<Option<futures::channel::mpsc::UnboundedReceiver<()>>> =
    std::sync::Mutex::new(None);

/// Reports a terminate request to the shell.
fn send_quit() {
    let sender = QUIT_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = QUIT_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    });

    let _ = sender.unbounded_send(());
}

static FOCUS_SENDER: std::sync::OnceLock<futures::channel::mpsc::UnboundedSender<()>> =
    std::sync::OnceLock::new();
static FOCUS_RECEIVER: std::sync::Mutex<Option<futures::channel::mpsc::UnboundedReceiver<()>>> =
    std::sync::Mutex::new(None);

/// Brings the running window to the front when another launch is handed over.
pub fn request_focus() {
    let sender = FOCUS_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = FOCUS_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    });

    let _ = sender.unbounded_send(());
}

/// Every focus request, as one stream.
pub fn focus_requests() -> iced::Subscription<()> {
    iced::Subscription::run(|| {
        let receiver = FOCUS_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            futures::StreamExt::next(&mut receiver).await?;

            Some(((), Some(receiver)))
        })
    })
}

/// Every terminate request, as one stream.
pub fn quit_requests() -> iced::Subscription<()> {
    iced::Subscription::run(|| {
        let receiver = QUIT_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            futures::StreamExt::next(&mut receiver).await?;

            Some(((), Some(receiver)))
        })
    })
}

#[cfg(target_os = "macos")]
static FULLSCREEN_SENDER: std::sync::OnceLock<futures::channel::mpsc::UnboundedSender<bool>> =
    std::sync::OnceLock::new();
#[cfg(target_os = "macos")]
static FULLSCREEN_RECEIVER: std::sync::Mutex<
    Option<futures::channel::mpsc::UnboundedReceiver<bool>>,
> = std::sync::Mutex::new(None);

#[cfg(target_os = "macos")]
fn fullscreen_sender() -> &'static futures::channel::mpsc::UnboundedSender<bool> {
    FULLSCREEN_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = FULLSCREEN_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    })
}

/// Reports the macOS window's fullscreen state to the shell.
#[cfg(target_os = "macos")]
pub(crate) fn send_fullscreen(fullscreen: bool) {
    let _ = fullscreen_sender().unbounded_send(fullscreen);
}

/// Every fullscreen change, as one stream.
pub fn fullscreen_changes() -> iced::Subscription<bool> {
    #[cfg(target_os = "macos")]
    {
        iced::Subscription::run(|| {
            // The channel is otherwise created by the first notification, after
            // the stream has already taken `None` and finished.
            let _ = fullscreen_sender();
            let receiver = FULLSCREEN_RECEIVER
                .lock()
                .ok()
                .and_then(|mut slot| slot.take());

            futures::stream::unfold(receiver, |state| async move {
                let mut receiver = state?;
                let fullscreen = futures::StreamExt::next(&mut receiver).await?;

                Some((fullscreen, Some(receiver)))
            })
        })
    }

    #[cfg(not(target_os = "macos"))]
    {
        iced::Subscription::none()
    }
}

/// Takes the app out of the platform's application switcher for a quit that
/// leaves a process of ours running — the game the launch handed over to.
///
/// Only macOS charges a spawned process to the app that started it; elsewhere
/// this is a no-op.
pub fn leave_dock() {
    #[cfg(target_os = "macos")]
    {
        macos::leave_dock();
    }
}

/// Whether the platform is in dark mode, which is what `theme-follow-system`
/// resolves against.
///
/// The platform probe is not wired yet; until it is, this reports dark.
pub fn dark_mode() -> bool {
    true
}

/// Installs what has to be in place before the window exists.
pub fn install() {
    #[cfg(target_os = "macos")]
    {
        macos::dock_icon::install();
        macos::traffic_lights::install();
    }
}

/// Hands the native window to the platform once iced has created it.
///
/// The callback runs on the event loop thread, where AppKit and DWM have to be
/// called. `window::latest` is chained behind the initial window open, so the
/// window is there by the time this runs.
pub fn attach_window() -> iced::Task<()> {
    iced::window::latest().and_then(|id| {
        iced::window::run(id, |window| {
            let Ok(handle) = window.window_handle() else {
                log::warn!(target: "shell", "native: iced did not expose the window handle");
                return;
            };

            attach_platform(handle.as_raw());
        })
    })
}

fn attach_platform(handle: RawWindowHandle) {
    #[cfg(target_os = "windows")]
    {
        windows::caption::attach(handle);
    }

    #[cfg(not(target_os = "windows"))]
    let _ = handle;
}

/// Hands the palette to whatever the platform draws outside the client area.
///
/// Windows paints its own caption, so the theme has to reach it; every other
/// platform ignores this.
pub fn sync_theme(tokens: crate::graphics::Tokens) {
    #[cfg(target_os = "windows")]
    windows::caption::sync(windows::caption::Colors::from_iced(
        tokens.crust,
        tokens.surface_0,
        tokens.flavor.is_dark(),
    ));

    #[cfg(not(target_os = "windows"))]
    let _ = tokens;
}

/// Installs what has to be in place once the window does.
///
/// AppKit answers a terminate request through the application delegate, and the
/// delegate is winit's, created with the event loop rather than before it: asking
/// earlier finds nothing to attach to and the hook is silently absent. The shell
/// calls this after iced has handed over the window, which is after the loop exists.
pub fn install_window_hooks() {
    #[cfg(target_os = "macos")]
    {
        // Both AppKit callbacks land on the shell's quit channel; a logout also
        // has to let the app's exit work run first, which the shell does when it
        // handles the message.
        macos::terminate::install(send_quit, send_quit);
    }
    #[cfg(not(target_os = "macos"))]
    {
        // Nothing beyond the window handle on the other platforms.
    }
}
