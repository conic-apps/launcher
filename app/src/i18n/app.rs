// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The application itself: its name and shared command labels

/// App strings.
pub mod app {
    use super::super::{Lang, active, pick};

    pub fn action() -> &'static str {
        pick(&TABLE_ACTION, active())
    }

    pub fn action_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACTION, lang)
    }

    static TABLE_ACTION: [&str; Lang::COUNT] = [
        "快速操作",   // zh_cn
        "快速操作",   // zh_tw
        "アクション", // ja_jp
        "작업",       // ko_kr
        "Aktion",     // de_de
        "Action",     // fr_fr
        "Acción",     // es_es
        "Ação",       // pt_br
        "Действие",   // ru_ru
        "Eylem",      // tr_tr
        "Akcja",      // pl_pl
        "Action",     // en_us
    ];

    pub fn conic_launcher() -> &'static str {
        pick(&TABLE_CONIC_LAUNCHER, active())
    }

    pub fn conic_launcher_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONIC_LAUNCHER, lang)
    }

    static TABLE_CONIC_LAUNCHER: [&str; Lang::COUNT] = [
        "Conic Launcher", // zh_cn
        "Conic Launcher", // zh_tw
        "Conic Launcher", // ja_jp
        "Conic Launcher", // ko_kr
        "Conic Launcher", // de_de
        "Conic Launcher", // fr_fr
        "Conic Launcher", // es_es
        "Conic Launcher", // pt_br
        "Conic Launcher", // ru_ru
        "Conic Launcher", // tr_tr
        "Conic Launcher", // pl_pl
        "Conic Launcher", // en_us
    ];
}
