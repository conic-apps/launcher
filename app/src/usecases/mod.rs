// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The app's use cases: UI-neutral orchestration over the domain crates. Nothing
//! here mentions Slint, the `ui/` modules or `slint_backend`; a frontend owns the
//! state and the ports and calls in.

pub(crate) mod content;
pub(crate) mod content_install;
pub(crate) mod crash_report;
pub(crate) mod game;
pub(crate) mod generation;
pub(crate) mod install;
pub(crate) mod instance_import;
pub(crate) mod launch;
pub(crate) mod minecraft_update;
pub(crate) mod multiplayer;
pub(crate) mod news;
pub(crate) mod progress;
pub(crate) mod quick_join;
pub(crate) mod tasks;
pub(crate) mod update;
pub(crate) mod worldmap;
