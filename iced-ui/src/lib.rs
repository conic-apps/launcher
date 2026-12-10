// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The iced frontend's design system: the resolved theme, the widget styles
//! every surface draws with, and the widgets iced does not ship.
//!
//! The crate is a frontend adapter, so it may depend on iced and nothing in here
//! may reach the domain crates: a `view` takes plain data and returns an
//! [`iced::Element`].

pub mod components;
pub mod fonts;
pub mod icons;
pub mod styles;
pub mod theme;
pub mod widgets;

pub use styles::{ButtonClass, ButtonOverrides, ContainerClass};
pub use theme::{Flavor, Tokens};
pub use widgets::Scaled;
