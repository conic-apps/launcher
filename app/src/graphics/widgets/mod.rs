// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The widgets iced does not ship.

pub mod animate;
pub mod button;
pub mod deadline;
pub mod ease;
pub mod faded;
pub mod position;
pub mod reveal;
pub mod scaled;
pub mod slide_in;

pub use animate::Animate;
pub use button::{Button, button};
pub use deadline::Deadline;
pub use faded::Faded;
pub use position::Position;
pub use reveal::Reveal;
pub use scaled::Scaled;
pub use slide_in::SlideIn;
