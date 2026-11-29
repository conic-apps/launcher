// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Assets the Rust side hands to Slint as bytes. A `.slint` file's `@image-url` is
//! embedded by the compiler and never reaches Rust; these textures are different,
//! because the app decodes or forwards them.

/// The bundled default skins, slim models first, then wide.
///
/// The order matches `DEFAULT_SKINS` in
/// `app/src/ui/components/account_avatar.rs`, whose `get_default_skin` indexes
/// into it, so it must not be sorted.
pub mod skins {
    pub const SLIM_ALEX: &[u8] = include_bytes!("../assets/skins/slim/alex.webp");
    pub const SLIM_ARI: &[u8] = include_bytes!("../assets/skins/slim/ari.webp");
    pub const SLIM_EFE: &[u8] = include_bytes!("../assets/skins/slim/efe.webp");
    pub const SLIM_KAI: &[u8] = include_bytes!("../assets/skins/slim/kai.webp");
    pub const SLIM_MAKENA: &[u8] = include_bytes!("../assets/skins/slim/makena.webp");
    pub const SLIM_NOOR: &[u8] = include_bytes!("../assets/skins/slim/noor.webp");
    pub const SLIM_STEVE: &[u8] = include_bytes!("../assets/skins/slim/steve.webp");
    pub const SLIM_SUNNY: &[u8] = include_bytes!("../assets/skins/slim/sunny.webp");
    pub const SLIM_ZURI: &[u8] = include_bytes!("../assets/skins/slim/zuri.webp");

    pub const WIDE_ALEX: &[u8] = include_bytes!("../assets/skins/wide/alex.webp");
    pub const WIDE_ARI: &[u8] = include_bytes!("../assets/skins/wide/ari.webp");
    pub const WIDE_EFE: &[u8] = include_bytes!("../assets/skins/wide/efe.webp");
    pub const WIDE_KAI: &[u8] = include_bytes!("../assets/skins/wide/kai.webp");
    pub const WIDE_MAKENA: &[u8] = include_bytes!("../assets/skins/wide/makena.webp");
    pub const WIDE_NOOR: &[u8] = include_bytes!("../assets/skins/wide/noor.webp");
    pub const WIDE_STEVE: &[u8] = include_bytes!("../assets/skins/wide/steve.webp");
    pub const WIDE_SUNNY: &[u8] = include_bytes!("../assets/skins/wide/sunny.webp");
    pub const WIDE_ZURI: &[u8] = include_bytes!("../assets/skins/wide/zuri.webp");
}

/// The third-party credits list, written by `tools/generate-licenses.py` and
/// turned into the `Licenses` global by `app/src/ui/services/licenses.rs`.
pub const LICENSES_JSON: &str = include_str!("../assets/licenses.json");

/// The 512px app icon, which `dock_icon` hands to the macOS Dock when the binary
/// runs outside an `.app` bundle and so has no `CFBundleIconFile` to show.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../assets/images/app-icon.png");

/// The card icon a save, mod, resource pack or pack falls back to when it has
/// no icon of its own.
pub const UNKNOWN_SERVER_WEBP: &[u8] = include_bytes!("../assets/images/unknown-server.webp");
