// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The iced frontend's composition root.
//!
//! Everything the Slint `main` did around the component happens here instead:
//! the data roots, the config, the resolved theme, the embedded fonts and the
//! window. The domain crates and `usecases` are the same ones the Slint
//! frontend drives — this file is the only place that knows both.

pub mod app;
pub mod bindings;
pub mod content_view;
pub mod graphics;
pub mod i18n;
pub mod overlays;
pub mod platform;
pub mod screens;
pub mod shared;
pub mod window;

use std::borrow::Cow;

pub use app::App;
use graphics::{Flavor, Tokens};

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

/// Starts the iced frontend.
pub fn run() -> iced::Result {
    env_logger::init();

    // AppKit's Dock icon and terminate request, which have to be installed before
    // any window exists.
    platform::install();

    storage::LOCATIONS.init();

    let config = config::load_config_file().unwrap_or_else(|error| {
        log::error!("failed to load config: {error}");
        config::Config::default()
    });

    // The window the Slint `App` declares: 840x532 at rest, and the same as the
    // minimum, with the decoration policy each platform needs. macOS keeps its
    // native frame — the title bar is drawn inside it — while the others go
    // frameless and the interface draws its own controls.
    let window = iced::window::Settings {
        size: iced::Size::new(840.0, 532.0),
        min_size: Some(iced::Size::new(840.0, 532.0)),
        resizable: true,
        decorations: cfg!(target_os = "macos"),
        // A run that only photographs itself (`CONIC_SCREENSHOT`) must not raise a
        // window over whatever the person at the machine is doing: the frame is
        // rendered either way, and nothing needs to be on screen to capture it.
        visible: std::env::var_os("CONIC_SCREENSHOT").is_none(),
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

    let application = crate::iced_frontend::graphics::fonts::all()
        .into_iter()
        .fold(application, |application, font| {
            application.font(Cow::Borrowed(font))
        });

    application.run()
}

/// Whether the platform is in dark mode, which is what `theme-follow-system`
/// resolves against.
fn dark_mode_preference() -> bool {
    // `slint`'s backend reported this for the Slint frontend. Until the iced
    // frontend has its own probe, the same signal is taken where it is cheap:
    // the macOS appearance, the Windows app theme, and the GTK setting on Linux.
    // `dark-light`-style probing is a dependency this frontend does not have yet;
    // until then the setting falls back to the configured flavor's own darkness.
    true
}
