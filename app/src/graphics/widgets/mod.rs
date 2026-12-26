// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system's reusable widgets, grouped by role.

// These were a library's public API until they moved in here; a binary crate has
// no exported surface, so every re-export reads as unused.
#![allow(unused_imports)]

pub mod containers;
pub mod controls;
pub mod display;
pub mod markdown;
pub mod settings;

pub use containers::reveal::Reveal;
pub use containers::scroll_view::{ScrollView, ScrollViewHorizontal};
pub use containers::slide_in::SlideIn;
pub use containers::slide_transition::SlideTransition;
pub use containers::zoom_transition::ZoomTransition;
pub use controls::back_to_top::{BackToTop, ScrollBackState};
pub use controls::button::Button;
pub use controls::checkbox::Checkbox;
pub use controls::chip::Chip;
pub use controls::dialog_button::{DialogButton, DialogButtonKind};
pub use controls::dropdown::{
    DropdownAction, DropdownAnchor, DropdownChevron, DropdownOption, DropdownSelect,
    DropdownTrigger,
};
pub use controls::input::Input;
pub use controls::link::Link;
pub use controls::loading::Loading;
pub use controls::progress::Progress;
pub use controls::search_button::SearchButton;
pub use controls::select::Select;
pub use controls::slider_bar::SliderBar;
pub use controls::switch::Switch;
pub use controls::tooltip::TooltipArea;
pub use display::account_avatar::{AccountAvatar, AccountKind};
pub use display::app_icon::AppIcon;
pub use display::audio_visualizer::AudioVisualizer;
pub use display::empty_state::{EmptyState, loading_state};
pub use display::header_bar::HeaderBar;
pub use display::instance_card::{InstanceCard, ModLoaderKind, tag_color};
pub use display::pill::PillFace;
pub use display::scrim::Scrim;
pub use markdown::markdown_rows::{MarkdownColor, MarkdownColors, MdItem, MdLink, MdRect, MdText};
pub use markdown::markdown_types::{MarkdownPalette, MdIconPath};
pub use markdown::markdown_view::{MarkdownDocument, MarkdownMessage, MarkdownView};
pub use settings::setting_collapse::SettingCollapse;
pub use settings::setting_group::SettingGroup;
pub use settings::setting_item::SettingItem;
pub use settings::setting_reveal::SettingReveal;
