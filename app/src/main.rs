// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

#![cfg_attr(not(test), deny(clippy::unwrap_used))]
#![warn(clippy::self_named_module_files)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! The composition root: the config, the embedded fonts, the window and the
//! shell.
//!
//! The layers below are declared here once: `shell` is the shell, `screens` and
//! `overlays` what it draws together with the controllers that own their state,
//! `services` the controllers shared across surfaces, `shared` the state more than
//! one screen reads, `graphics` the design system, and `support` the UI-neutral
//! plumbing underneath them.

mod assets;
mod graphics;
mod localization;
mod native;
mod overlays;
mod screens;
mod services;
mod shared;
mod shell;
mod support;
mod window;

use std::borrow::Cow;

use shell::App;

/// Reverse-DNS identity shared with the bundle identifier and the desktop entry.
const APP_ID: &str = "app.conicmc.launcher";

fn main() -> iced::Result {
    storage::LOCATIONS.init();
    support::logs::init();

    log::info!(
        "Conic Launcher {} is starting up",
        env!("CARGO_PKG_VERSION")
    );
    log::info!(
        "Conic Launcher is open source, You can view the source code on Github: https://github.com/conic-apps/launcher"
    );

    let Some(single_instance) = acquire_single_instance() else {
        log::info!(target: "shell", "another instance is already running");
        return Ok(());
    };

    // Must land before the config load: `UpdateChannel`'s default derives from it.
    ::shared::set_app_version(env!("CARGO_PKG_VERSION"));

    let config = config::load_config_file().unwrap_or_else(|error| {
        log::error!("failed to load config: {error}");
        config::Config::default()
    });

    // AppKit's Dock icon and terminate request, which have to be installed before
    // any window exists.
    native::install();

    // Before the first request: the HTTP client reads both once.
    ::shared::set_system_proxy(config.download.use_system_proxy);
    ::shared::http_cache::set_dir(storage::LOCATIONS.launcher.cache.join("http"));

    log::info!(
        "Conic Launcher is running on {:?} ({})",
        platform::PLATFORM_INFO.os_type,
        platform::PLATFORM_INFO.os_family
    );

    crate::services::notifications::spawn_startup_notices(&config);
    watch_application_launches(single_instance);

    // The window `App` declares: 840x532 at rest, and the same as the minimum,
    // with the decoration policy each platform needs. macOS keeps its native
    // frame — the title bar is drawn inside it — while the others go frameless
    // and the interface draws its own controls. Linux leaves the surface
    // transparent for its rounded corners; Windows stays opaque because DWM
    // rounds the frame itself.
    let window_settings = iced::window::Settings {
        size: iced::Size::new(840.0, 532.0),
        min_size: Some(iced::Size::new(840.0, 532.0)),
        resizable: true,
        decorations: cfg!(target_os = "macos"),
        transparent: cfg!(not(any(target_os = "macos", target_os = "windows"))),
        icon: window_icon(),
        // Every close request — `⌘W`, the frame's button, the platform's terminate
        // — runs the shell's own close flow, which asks first while a task is
        // running, so the window must not close itself.
        exit_on_close_request: false,
        platform_specific: {
            #[allow(unused_mut)]
            #[cfg_attr(
                not(any(target_os = "macos", target_os = "linux", target_os = "windows")),
                allow(clippy::default_constructed_unit_structs)
            )]
            let mut specific = iced::window::settings::PlatformSpecific::default();

            #[cfg(target_os = "macos")]
            {
                specific.title_hidden = true;
                specific.titlebar_transparent = true;
                specific.fullsize_content_view = true;
            }

            // `iced::window::settings::PlatformSpecific::application_id` is
            // compiled on Linux only (not FreeBSD/BSD).
            #[cfg(target_os = "linux")]
            {
                specific.application_id = APP_ID.to_owned();
            }

            specific
        },
        ..iced::window::Settings::default()
    };

    let application = iced::application(move || App::boot(config.clone()), App::update, App::view)
        .title(|app: &App| app.title())
        .theme(App::theme)
        .style(App::style)
        .subscription(App::subscription)
        .default_font(iced::Font::with_name(graphics::fonts::BODY_FAMILY))
        .window(window_settings);

    let application = graphics::fonts::all()
        .into_iter()
        .fold(application, |application, font| {
            application.font(Cow::Borrowed(font))
        });

    let result = application.run();
    run_exit_work();
    result
}

/// Window and taskbar icon for Windows and Linux WMs. macOS uses its Dock icon
/// instead: winit's window-icon path is a no-op there.
fn window_icon() -> Option<iced::window::Icon> {
    #[cfg(target_os = "macos")]
    {
        None
    }

    #[cfg(not(target_os = "macos"))]
    {
        let image = match image::load_from_memory(crate::assets::APP_ICON_PNG) {
            Ok(image) => image.into_rgba8(),
            Err(error) => {
                log::warn!(target: "shell", "failed to decode window icon: {error}");
                return None;
            }
        };
        let (width, height) = image.dimensions();
        match iced::window::icon::from_rgba(image.into_raw(), width, height) {
            Ok(icon) => Some(icon),
            Err(error) => {
                log::warn!(target: "shell", "failed to build window icon: {error}");
                None
            }
        }
    }
}

/// Claims the single-instance role. A relaunch retries briefly because the
/// parent it replaces is still releasing the claim.
fn acquire_single_instance() -> Option<iced::single_instance::SingleInstance> {
    let relaunch = std::env::var_os("CONIC_RELAUNCH").is_some();
    let attempts = if relaunch { 50 } else { 1 };

    for attempt in 0..attempts {
        match iced::single_instance::try_acquire(APP_ID) {
            Ok(instance) => return Some(instance),
            Err(_) if attempt + 1 < attempts => {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(_) => return None,
        }
    }

    None
}

/// Hands later launches to the running window, which is brought forward.
fn watch_application_launches(single_instance: iced::single_instance::SingleInstance) {
    let spawn = std::thread::Builder::new()
        .name("conic-single-instance".into())
        .spawn(move || {
            while let Some(launch) = single_instance.next_launch() {
                log::info!(
                    target: "shell",
                    "another launch was handed over: {:?} (in {})",
                    launch.args,
                    launch.cwd
                );
                native::request_focus();
            }
        });

    if let Err(error) = spawn {
        log::error!("failed to start the single-instance watcher: {error}");
    }
}

/// Exit work, run once whether the window closed or the process is terminating.
fn run_exit_work() {
    // Once the event loop has returned, nothing will read the executable again.
    match update::apply_pending() {
        Ok(true) => log::info!("a staged update was applied; it takes effect next launch"),
        Ok(false) => {}
        Err(error) => log::error!("failed to apply the staged update: {error}"),
    }

    crate::services::config::drop_clipboard();
    cleanup_temp_folder();
}

/// Removes the per-run scratch directory.
fn cleanup_temp_folder() {
    match std::fs::remove_dir_all(&storage::LOCATIONS.launcher.temp) {
        Ok(_) => log::info!("Temporary files cleared"),
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            log::error!("Could not clear temp folder: {error}")
        }
        _ => (),
    }
}
