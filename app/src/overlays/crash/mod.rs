// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The crash report and the overlay layer that raises it.

pub mod controller;
pub mod crash_panel;
pub(crate) mod report;

pub use crash_panel::{CrashLogLine, CrashPanel, CrashReason, LogLineKind};
