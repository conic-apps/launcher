// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The two files the frontend embeds that are not icons: the licence list the
//! licences dialog renders, and the picture a server with no icon of its own gets.
//!
//! They lived in the Slint crate's generated `assets` module, which meant the iced
//! binary reached into that crate for two `include_str!`s. The files are at the
//! workspace root now — where `assets/icons/` already is, because the icon pipeline
//! reads it — so nothing in this bin has to know the Slint crate exists.

/// `tools/generate-licenses.py` writes this: one entry per dependency.
pub const LICENSES_JSON: &str = include_str!("../../assets/licenses.json");

/// `app-icon.png`: the launcher's own icon, which the Dock and the window use.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/images/app-icon.png");

/// `unknown-server.webp`: the picture a server row falls back to.
pub const UNKNOWN_SERVER_WEBP: &[u8] = include_bytes!("../../assets/images/unknown-server.webp");

/// The default skins a test account draws with, as the `.slint` crate exposed them.
pub mod skins {
    /// `assets/skins/slim/alex.webp`.
    pub const SLIM_ALEX: &[u8] = include_bytes!("../../assets/skins/slim/alex.webp");
    /// `assets/skins/slim/ari.webp`.
    pub const SLIM_ARI: &[u8] = include_bytes!("../../assets/skins/slim/ari.webp");
    /// `assets/skins/slim/efe.webp`.
    pub const SLIM_EFE: &[u8] = include_bytes!("../../assets/skins/slim/efe.webp");
    /// `assets/skins/slim/kai.webp`.
    pub const SLIM_KAI: &[u8] = include_bytes!("../../assets/skins/slim/kai.webp");
    /// `assets/skins/slim/makena.webp`.
    pub const SLIM_MAKENA: &[u8] = include_bytes!("../../assets/skins/slim/makena.webp");
    /// `assets/skins/slim/noor.webp`.
    pub const SLIM_NOOR: &[u8] = include_bytes!("../../assets/skins/slim/noor.webp");
    /// `assets/skins/slim/steve.webp`.
    pub const SLIM_STEVE: &[u8] = include_bytes!("../../assets/skins/slim/steve.webp");
    /// `assets/skins/slim/sunny.webp`.
    pub const SLIM_SUNNY: &[u8] = include_bytes!("../../assets/skins/slim/sunny.webp");
    /// `assets/skins/slim/zuri.webp`.
    pub const SLIM_ZURI: &[u8] = include_bytes!("../../assets/skins/slim/zuri.webp");
    /// `assets/skins/wide/alex.webp`.
    pub const WIDE_ALEX: &[u8] = include_bytes!("../../assets/skins/wide/alex.webp");
    /// `assets/skins/wide/ari.webp`.
    pub const WIDE_ARI: &[u8] = include_bytes!("../../assets/skins/wide/ari.webp");
    /// `assets/skins/wide/efe.webp`.
    pub const WIDE_EFE: &[u8] = include_bytes!("../../assets/skins/wide/efe.webp");
    /// `assets/skins/wide/kai.webp`.
    pub const WIDE_KAI: &[u8] = include_bytes!("../../assets/skins/wide/kai.webp");
    /// `assets/skins/wide/makena.webp`.
    pub const WIDE_MAKENA: &[u8] = include_bytes!("../../assets/skins/wide/makena.webp");
    /// `assets/skins/wide/noor.webp`.
    pub const WIDE_NOOR: &[u8] = include_bytes!("../../assets/skins/wide/noor.webp");
    /// `assets/skins/wide/steve.webp`.
    pub const WIDE_STEVE: &[u8] = include_bytes!("../../assets/skins/wide/steve.webp");
    /// `assets/skins/wide/sunny.webp`.
    pub const WIDE_SUNNY: &[u8] = include_bytes!("../../assets/skins/wide/sunny.webp");
    /// `assets/skins/wide/zuri.webp`.
    pub const WIDE_ZURI: &[u8] = include_bytes!("../../assets/skins/wide/zuri.webp");
}
