// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The macOS pieces `native/mod.rs`'s table lists: the Dock icon, the terminate
//! request, and the traffic lights.

pub(super) mod dock_icon;
pub(super) mod terminate;
pub(super) mod traffic_lights;

/// Takes the app out of the Dock for a quit that leaves the game running.
pub(super) fn leave_dock() {
    dock_icon::leave_dock();
}
