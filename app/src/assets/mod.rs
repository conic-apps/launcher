// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The asset files the binary embeds, beside the files themselves.
//!
//! The icon SVGs are read by `app/build.rs`; the constants here are what a
//! `view` or a platform hook reaches for at runtime, so no module has to spell a
//! path into the asset tree.

/// `licenses.json`: one entry per direct dependency, written by
/// `tools/generate-licenses.py`.
pub const LICENSES_JSON: &str = include_str!("licenses.json");

/// `images/app-icon.png`: the launcher's own icon, used for the Dock on an
/// unpackaged macOS run and as the window icon on Windows and Linux.
pub const APP_ICON_PNG: &[u8] = include_bytes!("images/app-icon.png");

/// `images/unknown-server.webp`: the picture a server row falls back to.
pub const UNKNOWN_SERVER_WEBP: &[u8] = include_bytes!("images/unknown-server.webp");

/// `logo-flat.svg`: the launcher's mark in the settings footer.
pub const LOGO_FLAT_SVG: &[u8] = include_bytes!("logo-flat.svg");

/// The two fonts the interface embeds.
pub mod fonts {
    /// `fonts/ComfortaaNunito.ttf`: Comfortaa with Nunito's digits merged in
    /// (`tools/merge-digit-font.py`).
    pub const BODY: &[u8] = include_bytes!("fonts/ComfortaaNunito.ttf");

    /// `fonts/FiraCode-VF.ttf`, for code in the content views.
    pub const MONO: &[u8] = include_bytes!("fonts/FiraCode-VF.ttf");
}

/// The pictures the interface draws as icons or brand marks.
pub mod images {
    /// `images/minecraft.webp`: the release version icon.
    pub const MINECRAFT: &[u8] = include_bytes!("images/minecraft.webp");
    /// `images/command-block.webp`: the snapshot version icon.
    pub const COMMAND_BLOCK: &[u8] = include_bytes!("images/command-block.webp");
    /// `images/ancient-debris.webp`: the old version icon.
    pub const ANCIENT_DEBRIS: &[u8] = include_bytes!("images/ancient-debris.webp");
    /// `images/fabric.webp`.
    pub const FABRIC: &[u8] = include_bytes!("images/fabric.webp");
    /// `images/quilt.svg`.
    pub const QUILT: &[u8] = include_bytes!("images/quilt.svg");
    /// `images/forge.svg`.
    pub const FORGE: &[u8] = include_bytes!("images/forge.svg");
    /// `images/neoforge.png`.
    pub const NEOFORGE: &[u8] = include_bytes!("images/neoforge.png");
    /// `images/theme-latte.png`: the Latte preview tile.
    pub const THEME_LATTE: &[u8] = include_bytes!("images/theme-latte.png");
    /// `images/theme-frappe.png`: the Frappé preview tile.
    pub const THEME_FRAPPE: &[u8] = include_bytes!("images/theme-frappe.png");
    /// `images/theme-macchiato.png`: the Macchiato preview tile.
    pub const THEME_MACCHIATO: &[u8] = include_bytes!("images/theme-macchiato.png");
    /// `images/theme-mocha.png`: the Mocha preview tile.
    pub const THEME_MOCHA: &[u8] = include_bytes!("images/theme-mocha.png");
    /// `images/osu-logo.png`: the osu! brand mark.
    pub const OSU_LOGO: &[u8] = include_bytes!("images/osu-logo.png");
    /// `images/catppuccin-circle.png`: the Catppuccin brand mark.
    pub const CATPPUCCIN_CIRCLE: &[u8] = include_bytes!("images/catppuccin-circle.png");
}

/// The default skins a test account draws with.
pub mod skins {
    /// `skins/slim/alex.webp`.
    pub const SLIM_ALEX: &[u8] = include_bytes!("skins/slim/alex.webp");
    /// `skins/slim/ari.webp`.
    pub const SLIM_ARI: &[u8] = include_bytes!("skins/slim/ari.webp");
    /// `skins/slim/efe.webp`.
    pub const SLIM_EFE: &[u8] = include_bytes!("skins/slim/efe.webp");
    /// `skins/slim/kai.webp`.
    pub const SLIM_KAI: &[u8] = include_bytes!("skins/slim/kai.webp");
    /// `skins/slim/makena.webp`.
    pub const SLIM_MAKENA: &[u8] = include_bytes!("skins/slim/makena.webp");
    /// `skins/slim/noor.webp`.
    pub const SLIM_NOOR: &[u8] = include_bytes!("skins/slim/noor.webp");
    /// `skins/slim/steve.webp`.
    pub const SLIM_STEVE: &[u8] = include_bytes!("skins/slim/steve.webp");
    /// `skins/slim/sunny.webp`.
    pub const SLIM_SUNNY: &[u8] = include_bytes!("skins/slim/sunny.webp");
    /// `skins/slim/zuri.webp`.
    pub const SLIM_ZURI: &[u8] = include_bytes!("skins/slim/zuri.webp");
    /// `skins/wide/alex.webp`.
    pub const WIDE_ALEX: &[u8] = include_bytes!("skins/wide/alex.webp");
    /// `skins/wide/ari.webp`.
    pub const WIDE_ARI: &[u8] = include_bytes!("skins/wide/ari.webp");
    /// `skins/wide/efe.webp`.
    pub const WIDE_EFE: &[u8] = include_bytes!("skins/wide/efe.webp");
    /// `skins/wide/kai.webp`.
    pub const WIDE_KAI: &[u8] = include_bytes!("skins/wide/kai.webp");
    /// `skins/wide/makena.webp`.
    pub const WIDE_MAKENA: &[u8] = include_bytes!("skins/wide/makena.webp");
    /// `skins/wide/noor.webp`.
    pub const WIDE_NOOR: &[u8] = include_bytes!("skins/wide/noor.webp");
    /// `skins/wide/steve.webp`.
    pub const WIDE_STEVE: &[u8] = include_bytes!("skins/wide/steve.webp");
    /// `skins/wide/sunny.webp`.
    pub const WIDE_SUNNY: &[u8] = include_bytes!("skins/wide/sunny.webp");
    /// `skins/wide/zuri.webp`.
    pub const WIDE_ZURI: &[u8] = include_bytes!("skins/wide/zuri.webp");
}
