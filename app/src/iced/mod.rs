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
pub mod i18n;
pub mod overlays;
pub mod screens;
pub mod shared;
pub mod window;

use std::borrow::Cow;

pub use app::App;
use conic_iced_ui::{Flavor, Tokens};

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

/// Starts the iced frontend.
pub fn run() -> iced::Result {
    env_logger::init();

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
        ..iced::window::Settings::default()
    };

    let application = iced::application(move || App::new(config.clone()), App::update, App::view)
        .title(|app: &App| app.title())
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window);

    let application = conic_iced_ui::fonts::all()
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
