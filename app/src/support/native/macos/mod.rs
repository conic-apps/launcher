// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! macOS window-shell integration: the Chrome-style window created by the winit
//! hook in [`install_backend`], the traffic lights kept in step with the custom
//! title bar ([`traffic_lights`]), the Dock icon ([`dock_icon`]), and AppKit's
//! terminate requests ([`terminate`]).

mod dock_icon;
mod terminate;
mod traffic_lights;

use crate::slint_backend::App;

/// Installs the winit window-attributes hook and the traffic-light metrics.
///
/// Must run before any winit window exists.
pub(crate) fn install_backend() {
    use slint::platform::set_platform;
    use winit::platform::macos::WindowAttributesExtMacOS;

    let backend = i_slint_backend_winit::Backend::builder()
        .with_window_attributes_hook(|attributes| {
            attributes
                .with_titlebar_transparent(true)
                .with_title_hidden(true)
                .with_fullsize_content_view(true)
        })
        .build()
        .expect("failed to build the winit backend");
    set_platform(Box::new(backend)).expect("failed to install the winit backend");

    traffic_lights::install();
}

pub(crate) fn install(ui: &App) {
    // The title bar stops leaving room for the traffic lights while they are
    // hidden by fullscreen.
    traffic_lights::watch_fullscreen(ui);

    // The Dock icon draws from NSApplication, not the window.
    dock_icon::install();
}

pub(crate) fn install_terminate_handler(
    request_close: impl Fn() + 'static,
    run_exit_work: impl Fn() + 'static,
) {
    terminate::install(request_close, run_exit_work);
}

/// Switches the app to the accessory activation policy, the state AppKit
/// documents as leaving no Dock entry.
///
/// Only for a quit that hands the session to a process the app started: macOS
/// charges that process to the app, so the regular policy keeps the launcher in
/// the Dock — marked as running in the background, with a menu item that ends the
/// app's background work — for as long as the game lives.
pub(crate) fn leave_dock() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    // `NSApplicationActivationPolicyAccessory`. AppKit is not bound for the one
    // value this needs, and a wrong one would silently mean the regular policy.
    const ACCESSORY: isize = 1;

    // SAFETY: AppKit is up — the event loop is running — and this is called from
    // an event-loop callback, so it is the main thread.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let applied: bool = msg_send![app, setActivationPolicy: ACCESSORY];
        if applied {
            log::debug!(target: "shell", "the app left the Dock for the quit");
        } else {
            log::warn!(
                target: "shell",
                "the accessory policy was refused, so the Dock keeps the icon for the game"
            );
        }
    }
}
