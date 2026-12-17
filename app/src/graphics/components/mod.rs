// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system's components, one module per `ui/graphics/` file.

// These were a library's public API until they moved in here; a binary crate has
// no exported surface, so every re-export reads as unused.
#![allow(unused_imports)]

pub mod account_avatar;
pub mod app_icon;
pub mod button;
pub mod checkbox;
pub mod dropdown;
pub mod empty_state;
pub mod header_bar;
pub mod input;
pub mod instance_card;
pub mod list_item;
pub mod loading;
pub mod markdown_rows;
pub mod markdown_types;
pub mod markdown_view;
pub mod pill;
pub mod progress;
pub mod quick_action_button;
pub mod scrim;
pub mod scroll_view;
pub mod select;
pub mod setting_collapse;
pub mod setting_group;
pub mod setting_item;
pub mod setting_reveal;
pub mod slide_transition;
pub mod slider_bar;
pub mod switch;
pub mod theme_provider;
pub mod title_bar_account_button;
pub mod title_bar_action_button;
pub mod tooltip;
pub mod window_control;
pub mod wrap_row;
pub mod zoom_transition;

pub use account_avatar::AccountAvatar;
pub use app_icon::AppIcon;
pub use button::Button;
pub use checkbox::Checkbox;
pub use dropdown::{DropdownOption, DropdownSelect};
pub use empty_state::{EmptyState, loading_state};
pub use header_bar::HeaderBar;
pub use input::Input;
pub use instance_card::{InstanceCard, tag_color};
pub use list_item::ListItem;
pub use loading::Loading;
pub use markdown_rows::{MarkdownColors, MdItem, MdLink, MdRect, MdText};
pub use markdown_types::{MarkdownPalette, MdIconPath};
pub use markdown_view::{MarkdownDocument, MarkdownMessage, MarkdownView};
pub use pill::PillFace;
pub use progress::Progress;
pub use quick_action_button::QuickActionButton;
pub use scrim::Scrim;
pub use scroll_view::{ScrollView, ScrollViewHorizontal};
pub use select::Select;
pub use setting_collapse::SettingCollapse;
pub use setting_group::SettingGroup;
pub use setting_item::SettingItem;
pub use setting_reveal::SettingReveal;
pub use slide_transition::SlideTransition;
pub use slider_bar::SliderBar;
pub use switch::Switch;
pub use theme_provider::{ThemeProvider, ThemeTransition};
pub use title_bar_account_button::TitleBarAccountButton;
pub use title_bar_action_button::TitleBarActionButton;
pub use tooltip::TooltipArea;
pub use window_control::{LinuxWindowControlButton, SystemWindowControl, WindowControl};
pub use zoom_transition::ZoomTransition;
