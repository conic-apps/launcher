// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use config::Config;
use install::InstallSettings;

/// Projects the launcher configuration into the installer's inputs.
pub(crate) fn settings(config: &Config) -> InstallSettings {
    InstallSettings {
        download: config.download.clone(),
        prefer_mojang_java: config.prefer_mojang_java,
        disabled_java_runtimes: config.disabled_java_runtime.clone(),
        change_game_language: config.accessibility.change_game_language,
        language: config.language.clone(),
    }
}
