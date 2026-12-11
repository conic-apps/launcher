// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A window hook, so a frontend can reach the platform window an iced shell
//! created.
//!
//! Three of the launcher's window details live in the platform's own chrome — the
//! macOS traffic lights' inset, the Windows caption's colour, the Windows CJK font —
//! and every one of them needs the native window. iced keeps its winit window to
//! itself, so this is the one addition the fork carries: a callback handed the raw
//! handle as soon as the window exists, before anything is drawn.

use std::sync::OnceLock;

use winit::raw_window_handle::RawWindowHandle;

/// A function that gets the platform window once, at creation.
type OnWindowCreated = Box<dyn Fn(RawWindowHandle) + Send + Sync + 'static>;

static HOOK: OnceLock<OnWindowCreated> = OnceLock::new();

/// Registers `hook` for the next window created. A second registration is ignored:
/// one window, one hook.
pub fn on_window_created(hook: impl Fn(RawWindowHandle) + Send + Sync + 'static) {
    let _ = HOOK.set(Box::new(hook));
}

/// Calls the registered hook, if any.
pub(crate) fn window_created(handle: RawWindowHandle) {
    if let Some(hook) = HOOK.get() {
        hook(handle);
    }
}
