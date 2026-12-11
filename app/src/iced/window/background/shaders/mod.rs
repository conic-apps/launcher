// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The world's WGSL, kept as a file rather than a string so an editor highlights it
//! and a diff shows the line that changed. `include_str!` keeps it in the binary.

/// The three passes: the fills, the outlines, and the composite.
pub const WORLD: &str = include_str!("world.wgsl");
