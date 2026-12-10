// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/`: the surfaces that sit above a screen.
//!
//! They are pure widgets — they read no application state and hold none — so
//! they live in this crate rather than in `app/src/iced/`. A caller passes the
//! data in and receives the surface's own messages back.

pub mod account_add;
pub mod account_details;
pub mod account_summary;
pub mod command_palette;
pub mod content;
pub mod crash;
pub mod create_instance;
pub mod description_tooltip;
pub mod dialog_root;
pub mod dialogs;
pub mod dropdown_overlay;
pub mod instance_menu;
pub mod instance_settings;
pub mod multiplayer;
pub mod music_player;
pub mod news;
pub mod notifications;
pub mod overlay_panel;
pub mod pressable_fill;
pub mod settings;
pub mod tooltip_overlay;
