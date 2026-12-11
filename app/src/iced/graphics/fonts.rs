// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The two fonts the interface embeds.
//!
//! Both are registered by the composition root through
//! `iced::Application::font`, so naming their family here is all a `view` needs
//! to reach them.

/// The body face: Comfortaa with Nunito's digits merged in
/// (`tools/merge-digit-font.py`).
pub const BODY_FAMILY: &str = "Comfortaa Nunito";

/// The monospace face, for code in the content views.
pub const MONO_FAMILY: &str = "Fira Code";

/// `ComfortaaNunito.ttf`, as registered by `Application::font`.
pub const BODY_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/ComfortaaNunito.ttf");

/// `FiraCode-VF.ttf`, as registered by `Application::font`.
pub const MONO_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/FiraCode-VF.ttf");

/// Every embedded font, in registration order.
pub fn all() -> [&'static [u8]; 2] {
    [BODY_BYTES, MONO_BYTES]
}
