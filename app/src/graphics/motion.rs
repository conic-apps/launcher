// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system's default easing curve,
//! `cubic-bezier(0.25, 0.1, 0.25, 1)`.
//!
//! `lilt` has no bezier easing, so it goes through [`Easing::Custom`] and the
//! solver provided by iced.

use iced::animation::Easing;
pub use iced::animation::cubic_bezier;

/// `cubic-bezier(0.25, 0.1, 0.25, 1)`, as [`Easing::Custom`] takes it.
pub const EASE: Easing = Easing::Custom(css_ease);

/// The ease curve solved at time fraction `x`.
pub fn css_ease(x: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1.0, x)
}
