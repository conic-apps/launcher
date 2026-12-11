// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What each platform needs beyond the window settings: the Dock icon, and the
//! terminate request that has to run the close confirmation rather than exit.
//!
//! The Slint frontend's `support/native` was 2,832 lines, and what a port can
//! carry decides what happened to each part:
//!
//! | Part | Lines | Here |
//! | ---- | ----- | ---- |
//! | `macos/dock_icon.rs` | 98 | **moved**: AppKit, not Slint |
//! | `macos/terminate.rs` | 163 | moved, with its callback sending into the shell's quit channel |
//! | `macos/traffic_lights.rs` | 858 | **partly moved**: the buttons are put at the bar's inset, through the fork's window hook (`libs/iced_winit`); the `NSThemeFrame` subclass that also changed AppKit's title-bar height is not |
//! | `windows/caption.rs` | 858 | **partly moved**: DWM is told the palette's caption, border and dark mode through the same hook; the rest of that file drew the controls' hit areas, which iced's own decoration policy handles |
//! | `windows/cjk_font.rs` | 122 | **not needed**: it patched Slint's fontique because that build loaded only the bundled faces. iced's text stack calls `load_system_fonts` and falls back per script, and the wizard's 简体中文 / 繁體中文 / 日本語 / 한국어 render from it |
//! | `fonts.rs` | 78 | replaced with the above |
//!
//! iced keeps its winit integration private: no task hands out a window handle, so
//! the two files that need one had nowhere to run. The fork in `libs/iced_winit`
//! adds exactly that — a callback handed the raw handle as soon as the window
//! exists — and both the traffic lights and the Windows caption use it.
//!
//! With that, none of the three is owed: the traffic lights and the caption have
//! the hook, and the CJK font turned out not to need one — `cosmic-text` loads the
//! system's faces and picks a fallback per script, which the language grid shows.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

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

/// Installs what has to be in place before the window exists.
pub fn install() {
    #[cfg(target_os = "macos")]
    {
        macos::dock_icon::install();
        macos::traffic_lights::install();
    }

    #[cfg(target_os = "windows")]
    windows::caption::install();
}

/// Hands the palette to whatever the platform draws outside the client area.
///
/// Windows paints its own caption, so the theme has to reach it; every other
/// platform ignores this.
pub fn sync_theme(tokens: crate::iced_frontend::graphics::Tokens) {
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
/// calls this from the first frame, which is after the loop exists.
pub fn install_window_hooks() {
    #[cfg(target_os = "macos")]
    {
        // Both AppKit callbacks land on the shell's quit channel; a logout also
        // has to let the app's exit work run first, which the shell does when it
        // handles the message.
        macos::terminate::install(send_quit, send_quit);
    }
}
