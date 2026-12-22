// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

/// Mirror sources for library and asset downloads.
///
/// The downloader picks the URL with the fewest active connections and falls
/// back to another if a download through it fails.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MirrorConfig {
    pub libraries: Vec<String>,

    pub assets: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DownloadConfig {
    /// Whether several files may be fetched at the same time. Off fetches them
    /// one after another, which is slower but kinder to a metered link.
    pub concurrent_downloads: bool,

    /// Maximum download speed in bytes per second; `0` disables throttling.
    pub max_download_speed: u64,

    pub mirror: MirrorConfig,

    pub use_system_proxy: bool,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        Self {
            concurrent_downloads: true,
            max_download_speed: 0,
            mirror: MirrorConfig::default(),
            use_system_proxy: true,
        }
    }
}
