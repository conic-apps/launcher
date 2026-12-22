// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use download::DownloadConfig;

/// The launcher settings an install runs with.
#[derive(Clone)]
pub struct InstallSettings {
    pub download: DownloadConfig,

    pub prefer_mojang_java: bool,

    pub disabled_java_runtimes: Vec<String>,

    pub change_game_language: bool,

    pub language: Option<String>,
}
