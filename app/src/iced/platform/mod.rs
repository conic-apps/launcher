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
//! | `macos/traffic_lights.rs` | 858 | **owed**: it needs the `NSWindow`, which iced owns |
//! | `windows/caption.rs` | 858 | **owed**: likewise the `HWND` |
//! | `windows/cjk_font.rs` | 122 | **replaced**: it patches Slint's fontique; iced picks its own fallbacks |
//! | `fonts.rs` | 78 | replaced with the above |
//!
//! The two owed files are the ones that reach the native window handle. iced keeps
//! its winit integration private — `raw_window_handle` is re-exported but no task
//! hands one out — so the traffic lights sit at AppKit's default inset rather than
//! at the header's 16px, and the Windows caption colour is not synced with the
//! palette. Both are visible differences and both are recorded rather than
//! papered over; the way to close them is an iced-side window hook, which this
//! tree does not have.

#[cfg(target_os = "macos")]
mod macos;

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
    macos::dock_icon::install();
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
