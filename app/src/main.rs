// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

#![warn(clippy::self_named_module_files)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! The composition root: the config, the resolved theme, the embedded fonts, the
//! window and the shell.
//!
//! The layers below are declared here once: `shell` is the shell, `screens` and
//! `overlays` what it draws together with the controllers that own their state,
//! `services` the controllers shared across surfaces, `shared` the state more than
//! one screen reads, `graphics` the design system, and `usecases`/`support` the
//! UI-neutral machinery underneath them.

mod assets;
mod graphics;
mod i18n;
mod native;
mod overlays;
mod screens;
mod services;
mod shared;
mod shell;
#[allow(dead_code)]
mod support;
#[allow(dead_code)]
mod usecases;
mod window;

use std::borrow::Cow;

use graphics::{Flavor, Tokens};
use shell::App;

/// Parses the configured flavor, following the platform's scheme when the
/// setting asks for it.
///
/// `system_dark` is passed in rather than read here so the resolution stays
/// testable and this file stays free of platform calls.
fn resolve_flavor(configured: &str, follow_system: bool, system_dark: bool) -> Flavor {
    if follow_system {
        return if system_dark {
            Flavor::Mocha
        } else {
            Flavor::Latte
        };
    }

    Flavor::from_name(configured)
}

/// The tokens the configured appearance resolves to: the `Theme` global's three
/// inputs, which is what a settings change re-resolves.
fn tokens_for(config: &config::Config) -> Tokens {
    let flavor = resolve_flavor(
        &config.appearance.theme,
        config.appearance.theme_follow_system,
        dark_mode_preference(),
    );

    Tokens::new(flavor, config.accessibility.high_contrast_mode)
}

/// What each platform needs beyond the plain window.
///
/// On macOS the frame stays and the title bar is drawn inside it, so the window is
/// asked to hide its own title and let the content fill the whole title bar: that
/// is what puts the traffic lights over the header. On Windows the frame is gone,
/// and the shadow is what a frameless window keeps so it does not look pasted on
/// the desktop. Linux needs an application id so the window is grouped with its
/// `.desktop` entry.
fn platform_window() -> iced::window::settings::PlatformSpecific {
    #[allow(unused_mut)]
    let mut specific = iced::window::settings::PlatformSpecific::default();

    #[cfg(target_os = "macos")]
    {
        specific.title_hidden = true;
        specific.titlebar_transparent = true;
        specific.fullsize_content_view = true;
    }

    #[cfg(target_os = "windows")]
    {
        specific.undecorated_shadow = true;
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        specific.application_id = "io.github.conic_apps.conic_launcher".to_owned();
    }

    specific
}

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

    let platform = platform::PLATFORM_INFO.clone();
    log::info!(
        "detected platform: {:?} ({})",
        platform.os_type,
        platform.os_family
    );

    spawn_startup_notices(&config);
    watch_launches(single_instance);

    // The window `App` declares: 840x532 at rest, and the same as the minimum,
    // with the decoration policy each platform needs. macOS keeps its native
    // frame — the title bar is drawn inside it — while the others go frameless
    // and the interface draws its own controls.
    let window = iced::window::Settings {
        size: iced::Size::new(840.0, 532.0),
        min_size: Some(iced::Size::new(840.0, 532.0)),
        resizable: true,
        decorations: cfg!(target_os = "macos"),
        // Every close request — `⌘W`, the frame's button, the platform's terminate
        // — runs the shell's own close flow, which asks first while a task is
        // running, so the window must not close itself.
        exit_on_close_request: false,
        platform_specific: platform_window(),
        ..iced::window::Settings::default()
    };

    let application = iced::application(move || App::boot(config.clone()), App::update, App::view)
        .title(|app: &App| app.title())
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window);

    let application = graphics::fonts::all()
        .into_iter()
        .fold(application, |application, font| {
            application.font(Cow::Borrowed(font))
        });

    let result = application.run();
    run_exit_work();
    result
}

/// Claims the single-instance role. A relaunch retries briefly because the
/// parent it replaces is still releasing the claim.
fn acquire_single_instance() -> Option<single_instance::SingleInstance> {
    let relaunch = std::env::var_os("CONIC_RELAUNCH").is_some();
    let attempts = if relaunch { 50 } else { 1 };

    for attempt in 0..attempts {
        match single_instance::try_acquire() {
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
fn watch_launches(single_instance: single_instance::SingleInstance) {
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

/// Posts the startup notices Slint's services raised: the update the previous
/// session applied, the Minecraft release reminder, and the update check.
fn spawn_startup_notices(config: &config::Config) {
    let notices = crate::services::notifications::sink();

    if let Some(version) = crate::usecases::update::applied_version() {
        log::info!("the launcher was updated to {version}");
        let url = release_url(&version);
        notices(
            ::shared::notification::Notice::new(::shared::notification::NoticeKind::UpdateApplied)
                .with_arg(version)
                .on_click(move || open_url(&url)),
        );
    }

    if config.auto_update && crate::usecases::update::is_self_updating() {
        let channel = config.update_channel.clone();
        let notices = notices.clone();

        support::runtime::spawn(async move {
            let Some(version) = crate::usecases::update::run(channel).await else {
                return;
            };

            notices(
                ::shared::notification::Notice::new(
                    ::shared::notification::NoticeKind::UpdateReady,
                )
                .with_arg(version)
                .on_click(relaunch),
            );
        });
    }

    let reminder = config.accessibility.version_reminder;
    if reminder.reminds_release() {
        let language = crate::services::config::active_language_code(config.language.as_deref());

        support::runtime::spawn(async move {
            for version in crate::usecases::minecraft_update::check(reminder).await {
                let language = language.clone();
                let notice_version = version.clone();
                notices(
                    ::shared::notification::Notice::new(
                        ::shared::notification::NoticeKind::MinecraftReleased,
                    )
                    .with_arg(version)
                    .on_click(move || {
                        let url = crate::services::config::minecraft_version_wiki_url(
                            &language,
                            &notice_version,
                        );
                        open_url(&url);
                    }),
                );
            }
        });
    }
}

fn release_url(version: &str) -> String {
    let version = version.trim().trim_start_matches(['v', 'V']);
    format!("https://github.com/conic-apps/launcher/releases/tag/v{version}")
}

fn open_url(url: &str) {
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open {url}: {error}");
    }
}

fn relaunch() {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            log::error!("failed to restart: {error}");
            return;
        }
    };
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();

    if let Err(error) = std::process::Command::new(exe)
        .args(args)
        .env("CONIC_RELAUNCH", "1")
        .spawn()
    {
        log::error!("failed to restart: {error}");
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

/// Whether the platform is in dark mode, which is what `theme-follow-system`
/// resolves against.
fn dark_mode_preference() -> bool {
    // The platform probe is not wired yet; until it is, the setting falls back to
    // the configured flavor's own darkness. A probe belongs in `native`.
    true
}
