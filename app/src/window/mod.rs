// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/`: the chrome the app draws inside the frame it was given.
//!
//! macOS keeps its native frame and traffic lights, so the title bar draws only
//! its contents there; Linux and Windows go frameless and the bar carries their
//! controls. The background layer composites the user's picture over the window
//! colour.

pub mod controller;
pub mod resize_border;
pub mod shortcuts;
pub mod title_bar;
pub mod window_background;
pub mod window_control;

pub use window_background::{BackgroundData, WindowBackground};
