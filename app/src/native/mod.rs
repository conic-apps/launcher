// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What each platform needs beyond the window settings: the Dock icon, the
//! terminate request that has to run the close confirmation rather than exit,
//! the macOS traffic lights and the Windows caption.
//!
//! The native window is handed over after iced creates it through `window::run`;
//! [`attach_window`] runs that callback on the event loop thread and hands the
//! platform the handle. AppKit's traffic-light route is installed before the
//! first window exists, because it subclasses `NSThemeFrame`, and the Windows
//! caption subclasses the `HWND` when [`attach_window`] reaches it.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use raw_window_handle::RawWindowHandle;

use crate::window::window_control::WindowControl;

/// Updates pushed from the Windows non-client caption subclass.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Debug, Clone)]
pub enum CaptionEvent {
    /// Rendered caption button glyphs and fills for the current DPI, theme and
    /// maximized state.
    Controls(Vec<WindowControl>),
    /// The hovered and pressed caption control indices (`-1` for none).
    Pointer { hovered: i32, pressed: i32 },
}

/// The one channel a native terminate request is reported through, for the same
/// reason the task centre has one: the request arrives on a foreign callback and
/// the shell has to see it as a message.
#[cfg(target_os = "macos")]
static QUIT: crate::support::channel::EventChannel<()> =
    crate::support::channel::EventChannel::new();

/// Reports a terminate request to the shell.
#[cfg(target_os = "macos")]
fn send_quit() {
    QUIT.send(());
}

static FOCUS: crate::support::channel::EventChannel<()> =
    crate::support::channel::EventChannel::new();

/// Brings the running window to the front when another launch is handed over.
pub fn request_focus() {
    FOCUS.send(());
}

/// Every focus request, as one stream.
pub fn focus_requests() -> iced::Subscription<()> {
    FOCUS.subscription()
}

/// Every terminate request, as one stream.
pub fn quit_requests() -> iced::Subscription<()> {
    #[cfg(target_os = "macos")]
    {
        QUIT.subscription()
    }

    #[cfg(not(target_os = "macos"))]
    {
        iced::Subscription::none()
    }
}

#[cfg(target_os = "macos")]
static FULLSCREEN: crate::support::channel::EventChannel<bool> =
    crate::support::channel::EventChannel::new();

/// Reports the macOS window's fullscreen state to the shell.
#[cfg(target_os = "macos")]
pub(crate) fn send_fullscreen(fullscreen: bool) {
    FULLSCREEN.send(fullscreen);
}

/// Every fullscreen change, as one stream.
pub fn fullscreen_changes() -> iced::Subscription<bool> {
    #[cfg(target_os = "macos")]
    {
        FULLSCREEN.subscription()
    }

    #[cfg(not(target_os = "macos"))]
    {
        iced::Subscription::none()
    }
}

#[cfg(target_os = "windows")]
static CAPTION: crate::support::channel::EventChannel<CaptionEvent> =
    crate::support::channel::EventChannel::new();

/// Reports a Windows caption control update to the shell.
#[cfg(target_os = "windows")]
pub(crate) fn send_caption_event(event: CaptionEvent) {
    CAPTION.send(event);
}

/// Every Windows caption control update, as one stream.
pub fn caption_events() -> iced::Subscription<CaptionEvent> {
    #[cfg(target_os = "windows")]
    {
        CAPTION.subscription()
    }

    #[cfg(not(target_os = "windows"))]
    {
        iced::Subscription::none()
    }
}

/// Logical width of the Windows non-client caption controls (`0.0` elsewhere).
pub const fn window_controls_inset() -> f32 {
    #[cfg(target_os = "windows")]
    {
        windows::caption::controls_inset()
    }

    #[cfg(not(target_os = "windows"))]
    {
        0.0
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

/// Whether the platform is in dark mode, used when the appearance setting
/// follows the system. Reports dark until a platform probe is implemented.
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
/// Windows redraws its caption button glyphs when switching themes; every other
/// platform ignores this.
pub fn sync_theme(tokens: crate::graphics::Tokens) {
    #[cfg(target_os = "windows")]
    {
        // `tokens` carries interpolated colours mid-transition, while `flavor`
        // and `high_contrast` already name the destination; resolving from them
        // avoids re-rasterising the GDI glyphs on every animation frame.
        let target = crate::graphics::Tokens::new(tokens.flavor, tokens.high_contrast);
        windows::caption::set_ink(target.default_text_color);
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn quit_receiver_is_ready_before_first_send() {
        let mut receiver = QUIT
            .take_receiver()
            .expect("quit receiver should be initialized");
        send_quit();
        assert_eq!(receiver.try_recv(), Ok(()));
    }

    #[test]
    fn focus_receiver_is_ready_before_first_send() {
        let mut receiver = FOCUS
            .take_receiver()
            .expect("focus receiver should be initialized");
        request_focus();
        assert_eq!(receiver.try_recv(), Ok(()));
    }
}
