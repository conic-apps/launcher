// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Windows caption, in the launcher's palette.
//!
//! Windows draws the title bar itself, and DWM keeps it in the system's colours
//! unless the app says otherwise: a white caption over a dark interface, which is
//! the one place the two disagree. `windows/caption.rs` in the Slint tree did the
//! same through the `HWND`; the values here are the same three attributes.
//!
//! The palette arrives after the window does — the config is read first, then the
//! theme resolves — so the hook remembers the window and [`sync`] repaints it when
//! the colours are known, and again whenever the theme changes.

use std::sync::Mutex;

use raw_window_handle::RawWindowHandle;

/// `DWMWA_BORDER_COLOR`, `DWMWA_CAPTION_COLOR`, `DWMWA_USE_IMMERSIVE_DARK_MODE`.
const BORDER_COLOR: u32 = 34;
const CAPTION_COLOR: u32 = 35;
const DARK_MODE: u32 = 20;

/// The palette the caption is drawn in, as DWM takes it: `0x00BBGGRR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub caption: u32,
    pub border: u32,
    pub dark: bool,
}

impl Colors {
    /// A colour from iced's, which is linear and premultiplied-free; DWM wants
    /// sRGB bytes in `0x00BBGGRR` order.
    pub fn from_iced(caption: iced::Color, border: iced::Color, dark: bool) -> Self {
        let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;

        Self {
            caption: channel(caption.r) << 16 | channel(caption.g) << 8 | channel(caption.b),
            border: channel(border.r) << 16 | channel(border.g) << 8 | channel(border.b),
            dark,
        }
    }
}

/// The window the hook was handed, and the colours to paint it with.
static WINDOW: Mutex<Option<isize>> = Mutex::new(None);
static COLORS: Mutex<Option<Colors>> = Mutex::new(None);

/// Installs the hook that remembers the window. Called before any window exists.
pub fn install() {
    iced_winit::hook::on_window_created(|handle| {
        let RawWindowHandle::Win32(win32) = handle else {
            return;
        };

        let hwnd = win32.hwnd.get();

        if let Ok(mut window) = WINDOW.lock() {
            *window = Some(hwnd);
        }

        apply();
    });
}

/// Paints the caption with `colors`, now or as soon as the window exists.
pub fn sync(colors: Colors) {
    let unchanged = COLORS.lock().is_ok_and(|current| *current == Some(colors));

    if unchanged {
        return;
    }

    if let Ok(mut current) = COLORS.lock() {
        *current = Some(colors);
    }

    apply();
}

/// Sets the three attributes on the window, if both halves are known.
fn apply() {
    let Some(hwnd) = WINDOW.lock().ok().and_then(|window| *window) else {
        return;
    };

    let Some(colors) = COLORS.lock().ok().and_then(|colors| *colors) else {
        return;
    };

    let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
    let dark: i32 = i32::from(colors.dark);

    // SAFETY: the handle is the window iced created, and each call is DWM's own
    // setter for one attribute; a refusal is a system that predates the attribute,
    // which is why the results are logged rather than unwrapped.
    unsafe {
        for (attribute, value, size) in [
            (
                CAPTION_COLOR,
                &colors.caption as *const u32 as *const core::ffi::c_void,
                4,
            ),
            (
                BORDER_COLOR,
                &colors.border as *const u32 as *const core::ffi::c_void,
                4,
            ),
            (
                DARK_MODE,
                &dark as *const i32 as *const core::ffi::c_void,
                4,
            ),
        ] {
            let result = windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                hwnd, attribute, value, size,
            );

            if result != 0 {
                log::debug!(target: "shell", "DwmSetWindowAttribute({attribute}) returned {result:#x}");
            }
        }
    }
}
