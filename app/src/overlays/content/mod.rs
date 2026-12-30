// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The content manager: panel views, controller, model and world map.

pub mod card;
pub mod card_grid;
pub mod controller;
pub mod detail;
pub mod details_panel;
pub mod filter_panel;
pub(crate) mod icons;
pub(crate) mod install;
pub(crate) mod local_cache;
pub mod markdown_body;
pub(crate) mod model;
pub mod mods_panel;
pub mod overlay;
pub mod packs_panel;
pub mod panel_failure;
pub mod panel_loading;
pub(crate) mod projection;
pub(crate) mod remote;
pub mod resourcepacks_panel;
pub mod save_details_panel;
pub mod saves_panel;
mod shell;
pub mod version_picker;
pub mod versions;
pub mod world_map;
pub mod world_map_data;

/// The scroll view of one content panel, for the panel-open scroll reset.
pub(crate) fn panel_scroll_id(panel: controller::Panel) -> iced::widget::Id {
    match panel {
        controller::Panel::Saves => iced::widget::Id::new("content-saves-list"),
        controller::Panel::Mods => iced::widget::Id::new("content-mods-list"),
        controller::Panel::ResourcePacks => iced::widget::Id::new("content-resourcepacks-list"),
        controller::Panel::Packs => iced::widget::Id::new("content-packs-list"),
    }
}
