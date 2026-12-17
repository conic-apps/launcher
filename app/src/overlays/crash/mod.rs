// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/crash/`: the crash report and the overlay layer that raises it.

pub mod controller;
pub mod crash_panel;

pub mod crash_root;

pub use crash_panel::{CrashLogLine, CrashPanel, CrashReason};
pub use crash_root::CrashRoot;
