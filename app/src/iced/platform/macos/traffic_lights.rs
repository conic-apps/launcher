// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The macOS traffic lights, moved to the title bar's own inset.
//!
//! `TitleBar` draws a 44px bar and puts its first control at `x: 16` on macOS, so
//! AppKit's own position — about 20px in, centred on a taller native title bar —
//! leaves the two out of step. `traffic_lights.rs` in the Slint tree subclassed
//! `NSThemeFrame` to change the height AppKit reports and the inset it positions
//! the buttons at; this does the visible half of that: once the window exists, the
//! three buttons are moved so the group starts at the same 16px and sits centred on
//! the bar.
//!
//! The subclass also decided one thing this cannot: AppKit's own title bar height,
//! which the `.slint` app pinned to 44px. It is left at AppKit's value, and the bar
//! is drawn inside it either way.

use objc2::msg_send;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSPoint, NSRect};
use raw_window_handle::RawWindowHandle;

/// `app.slint`'s `title-bar-height`.
const TITLE_BAR_HEIGHT: f64 = 44.0;

/// `WIDGET_INSET_X`: the bar's own first control sits here.
const INSET_X: f64 = 16.0;

/// `CLOSE_BUTTON`. The other two follow it in AppKit's own order.
const BUTTONS: [i64; 3] = [0, 1, 2];

/// Installs the hook that moves them. Called before any window exists; the hook
/// runs once it does.
pub fn install() {
    iced_winit::hook::on_window_created(|handle| {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return;
        };

        // SAFETY: the hook runs on the main thread with a live NSView, and every
        // call below is an AppKit selector on the window that owns it.
        unsafe {
            let view = appkit.ns_view.as_ptr().cast::<AnyObject>();
            let window: *mut AnyObject = msg_send![view, window];

            if window.is_null() {
                log::warn!(target: "shell", "traffic lights: the view has no window yet");

                return;
            }

            let mut left = f64::NAN;

            for index in BUTTONS {
                let button: *mut AnyObject = msg_send![window, standardWindowButton: index];

                if button.is_null() {
                    log::warn!(target: "shell", "traffic lights: button {index} is missing");

                    continue;
                }

                let frame: NSRect = msg_send![button, frame];

                if left.is_nan() {
                    left = INSET_X;
                }

                let target = NSRect {
                    origin: NSPoint {
                        x: left,
                        y: (TITLE_BAR_HEIGHT - frame.size.height) / 2.0,
                    },
                    size: frame.size,
                };

                let _: () = msg_send![button, setFrame: target];

                left += frame.size.width + SPACING;
            }

            log::info!(target: "shell", "the traffic lights are at their 16px inset");
        }
    });
}

/// The gap AppKit leaves between two of its buttons.
const SPACING: f64 = 6.0;
