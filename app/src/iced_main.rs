// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The iced frontend's entry point.

// The frontend lives in the `iced/` directory, but a module named `iced` would
// shadow the crate of the same name inside this file.
#[path = "iced/mod.rs"]
mod iced_frontend;

// The same support layer and use cases the Slint bin drives, declared at this
// bin's own crate root: a second bin is a second crate, so the Slint `main.rs`
// declaring them does not reach here. They outlive the Slint frontend, which M7
// deletes; until each area's binding lands, most of `usecases` has no caller in
// this bin yet.
#[allow(dead_code)]
mod support;
#[allow(dead_code)]
mod usecases;

// `support::native` is the Slint window shell's driver, so it names the Slint
// component. The re-export is what lets this bin share `support` unchanged; it
// goes with `native` in M7.
pub(crate) mod slint_backend {
    pub use conic_ui::*;
}

fn main() -> iced::Result {
    iced_frontend::run()
}
