// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The widgets iced does not ship.

pub mod button;
pub mod ease;
pub mod faded;
pub mod reveal;
pub mod scaled;
pub mod slide_in;

pub use button::{Button, button};
pub use faded::Faded;
pub use reveal::Reveal;
pub use scaled::Scaled;
pub use slide_in::SlideIn;
