// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system's default motion curve: CSS `ease`,
//! `cubic-bezier(0.25, 0.1, 0.25, 1)`.
//!
//! `lilt` has no bezier easing, so it goes through [`Easing::Custom`] and the
//! solver provided by iced.

use iced::animation::Easing;
pub use iced::animation::cubic_bezier;

/// `cubic-bezier(0.25, 0.1, 0.25, 1)`, as [`Easing::Custom`] takes it.
pub const EASE: Easing = Easing::Custom(css_ease);

/// CSS `ease`, solved for the value at time fraction `x`.
pub fn css_ease(x: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1.0, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_starts_and_ends_on_its_ends() {
        assert!(css_ease(0.0).abs() < 1e-4);
        assert!((css_ease(1.0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_curve_never_runs_backwards() {
        let mut previous = css_ease(0.0);

        for step in 1..=100 {
            let value = css_ease(step as f32 / 100.0);

            assert!(value >= previous - 1e-4, "{value} < {previous} at {step}");
            previous = value;
        }
    }
}
