// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system's components, one module per `ui/graphics/` file.

pub mod app_icon;
pub mod button;
pub mod checkbox;
pub mod dropdown;
pub mod empty_state;
pub mod input;
pub mod list_item;
pub mod loading;
pub mod markdown_types;
pub mod pill;
pub mod progress;
pub mod scrim;
pub mod scroll_view;
pub mod select;
pub mod slide_transition;
pub mod slider_bar;
pub mod switch;
pub mod title_bar_action_button;
pub mod tooltip;
pub mod zoom_transition;

pub use app_icon::AppIcon;
pub use button::Button;
pub use checkbox::Checkbox;
pub use dropdown::DropdownSelect;
pub use empty_state::{EmptyState, loading_state};
pub use input::Input;
pub use list_item::ListItem;
pub use loading::Loading;
pub use markdown_types::{MarkdownPalette, MdIconPath};
pub use pill::PillFace;
pub use progress::Progress;
pub use scrim::Scrim;
pub use scroll_view::{ScrollView, ScrollViewHorizontal};
pub use select::Select;
pub use slide_transition::SlideTransition;
pub use slider_bar::SliderBar;
pub use switch::Switch;
pub use title_bar_action_button::TitleBarActionButton;
pub use tooltip::TooltipArea;
pub use zoom_transition::ZoomTransition;
