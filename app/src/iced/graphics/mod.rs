// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system: the resolved theme, the widget styles every surface draws
//! with, and the widgets iced does not ship.
//!
//! `ui/graphics/` in the `.slint` tree, kept as a directory of its own inside the
//! frontend. Nothing here reaches the domain crates: a `view` takes plain data and
//! returns an [`iced::Element`].

// These were a library's public API until they moved in here; a binary crate has
// no exported surface, so every re-export reads as unused.
#![allow(unused_imports)]
// The design system and the overlay surfaces were a library: a binary crate has no
// exported surface, so what only the audit hooks render reads as dead.
#![allow(dead_code)]

pub mod components;
pub mod fonts;
pub mod icons;
pub mod styles;
pub mod theme;
pub mod widgets;

pub use styles::{ButtonClass, ButtonOverrides, ContainerClass};
pub use theme::{Flavor, Tokens};
pub use widgets::Scaled;
