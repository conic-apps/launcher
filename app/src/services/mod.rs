// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell-scoped controllers: the state and background work that outlives a
//! single screen or overlay.

pub(crate) mod account_add;
pub mod accounts;
pub mod background;
pub mod config;
pub(crate) mod instance_import;
pub(crate) mod minecraft_update;
pub mod music;
pub mod notifications;
pub mod tasks;
pub(crate) mod update;

/// The shell-scoped controllers and bindings, grouped for the shell and the
/// feature handlers that reach them through their context.
pub(crate) struct Services {
    pub(crate) notifications: crate::services::notifications::Notifications,
    pub(crate) background: crate::services::background::Background,
    pub(crate) centre: std::sync::Arc<crate::services::tasks::center::TaskCenter>,
    pub(crate) tasks: crate::services::tasks::Tasks,
    pub(crate) config: crate::services::config::ConfigBinding,
    pub(crate) title_bar: crate::window::title_bar::TitleBar,
}
