// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Sets the macOS Dock and app-switcher icon.
//!
//! Moved across unchanged: it is AppKit, not Slint — only its call site was the
//! Slint window. Windows and Linux set theirs through the window's icon instead.

/// Whether the running bundle names an icon of its own; false for an unpackaged
/// run, which is the one case the embedded PNG is for.
fn bundle_names_icon() -> bool {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::ns_string;

    unsafe {
        let bundle: *mut AnyObject = msg_send![class!(NSBundle), mainBundle];
        // `CFBundleIconFile` names an `.icns`, `CFBundleIconName` an asset
        // catalog entry; either is something IconServices can render.
        let file: *mut AnyObject =
            msg_send![bundle, objectForInfoDictionaryKey: ns_string!("CFBundleIconFile")];
        let name: *mut AnyObject =
            msg_send![bundle, objectForInfoDictionaryKey: ns_string!("CFBundleIconName")];
        !file.is_null() || !name.is_null()
    }
}

/// Defers [`set`] until the app has finished launching: AppKit discards an icon
/// set earlier during its own launch.
pub(crate) fn install() {
    use core::ptr::NonNull;
    use objc2_foundation::{NSNotification, NSNotificationCenter, ns_string};

    let block = block2::RcBlock::new(move |_notification: NonNull<NSNotification>| {
        set();
    });

    unsafe {
        // The observer token is dropped on purpose: the centre keeps the block
        // alive for the process.
        let _observer = NSNotificationCenter::defaultCenter()
            .addObserverForName_object_queue_usingBlock(
                Some(ns_string!("NSApplicationDidFinishLaunchingNotification")),
                None,
                None,
                &block,
            );
        log::debug!(target: "shell", "waiting for app launch to set the Dock icon");
    }
}

/// Hands the embedded PNG to the shared `NSApplication`, unless the bundle has
/// an icon for IconServices to render instead.
///
/// `setApplicationIconImage:` replaces the rendered icon with a raw bitmap, and
/// since macOS 26 the rendering is what puts the artwork on a rounded container
/// in the appearance's variant; a PNG skips it, so the Dock would show the bare
/// artwork beside every other app's tile.
fn set() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    const ICON: &[u8] = crate::assets::APP_ICON_PNG;

    if bundle_names_icon() {
        log::debug!(target: "shell", "the bundle's icon is left to IconServices");
        return;
    }

    unsafe {
        let data: *mut AnyObject = msg_send![
            class!(NSData),
            dataWithBytes: ICON.as_ptr() as *const core::ffi::c_void,
            length: ICON.len()
        ];
        if data.is_null() {
            log::warn!(target: "shell", "the embedded Dock icon could not be loaded");
            return;
        }
        let image: *mut AnyObject = msg_send![class!(NSImage), alloc];
        let image: *mut AnyObject = msg_send![image, initWithData: data];
        // `initWithData:` returns nil for a PNG it cannot decode, and
        // `setApplicationIconImage:` silently does nothing with nil.
        if image.is_null() {
            log::warn!(
                target: "shell",
                "the embedded Dock icon is not a decodable image ({} bytes); the Dock will \\
                 show the default icon",
                ICON.len()
            );
            return;
        }
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, setApplicationIconImage: image];
        // `setApplicationIconImage:` retains the image; balance our alloc/init.
        let _: () = msg_send![image, release];
        log::debug!(target: "shell", "the Dock icon was set from the embedded PNG");
    }
}

/// Switches the app to the accessory activation policy, the state AppKit
/// documents as leaving no Dock entry.
///
/// Only for a quit that hands the session to a process the app started: macOS
/// charges that process to the app, so the regular policy keeps the launcher in
/// the Dock for as long as the game lives.
pub(super) fn leave_dock() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    // `NSApplicationActivationPolicyAccessory`.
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
