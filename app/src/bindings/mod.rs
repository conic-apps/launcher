// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The binding layer: one module per area of `app/src/ui/`, each one joining a
//! domain to the state `Shared` holds and to the ported components.
//!
//! `app/src/ui/` bound a domain to the `.slint` globals through one
//! `setup(&ui, …)` per area, and `main.rs` called twenty of them. What each
//! module here keeps instead is the seam: a controller that projects the
//! domain's events into the state a surface reads, reports every press back as a
//! message, and schedules the beats a component cannot own.

pub mod account_details;
pub mod accounts;
pub mod background;
pub mod command_palette;
pub mod config;
pub mod content;
pub mod content_detail;
pub mod crash;
pub mod create_instance;
pub mod dialogs;
pub mod game;
pub mod game_install;
pub mod game_quick_join;
pub mod html_to_markdown;
pub mod instance_settings;
pub mod launch;
pub mod multiplayer;
pub mod music;
pub mod news;
pub mod news_detail;
pub mod notifications;
pub mod settings;
pub mod setup;
pub mod tasks;
pub mod world_map;
