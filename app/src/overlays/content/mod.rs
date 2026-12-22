// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/content/`: the content manager — the four lists' grids, the
//! search header, the detail pages and the map a save opens.
//!
//! Every piece of state the `.slint` globals held (`ContentState`,
//! `ContentSearch`, `SaveDetailState`, `WorldMapState`) arrives here as a field
//! or a builder on the component that draws it, and what the `.slint` ran on
//! timers belongs to the caller, which owns the frames. Each module states which
//! of those it hands back.

pub mod card;
pub mod card_grid;
pub mod controller;
pub mod detail;
pub mod details_panel;
pub mod filter_panel;
pub mod markdown_body;
pub mod mods_panel;
pub mod overlay;
pub mod packs_panel;
pub mod pagination;
pub mod panel_failure;
pub mod panel_loading;
pub mod resourcepacks_panel;
pub mod save_details_panel;
pub mod saves_panel;
pub mod world_map;
pub mod world_map_data;

/// The scroll view of one content panel, for the panel-open scroll reset.
pub(crate) fn panel_scroll_id(key: &str) -> iced::widget::Id {
    match key {
        "saves" => iced::widget::Id::new("content-saves-list"),
        "mods" => iced::widget::Id::new("content-mods-list"),
        "resourcepacks" => iced::widget::Id::new("content-resourcepacks-list"),
        _ => iced::widget::Id::new("content-packs-list"),
    }
}
