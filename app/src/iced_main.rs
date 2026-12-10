// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The iced frontend's entry point.

// The frontend lives in the `iced/` directory, but a module named `iced` would
// shadow the crate of the same name inside this file.
#[path = "iced/mod.rs"]
mod iced_frontend;

fn main() -> iced::Result {
    iced_frontend::run()
}
