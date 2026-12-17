// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! CSS `ease`, which is what every `easing: Easing.ease` in the `.slint` tree
//! means — `cubic-bezier(0.25, 0.1, 0.25, 1)`.
//!
//! `lilt` has no bezier easing, so it goes through [`Easing::Custom`]. Three
//! components animate with this curve; keeping one copy means a hover fade
//! cannot drift between them.

use iced::animation::Easing;

/// `cubic-bezier(0.25, 0.1, 0.25, 1)`, as [`Easing::Custom`] takes it.
pub const EASE: Easing = Easing::Custom(css_ease);

/// CSS `ease`, solved for the value at time fraction `x`.
pub fn css_ease(x: f32) -> f32 {
    const X1: f32 = 0.25;
    const Y1: f32 = 0.1;
    const X2: f32 = 0.25;
    const Y2: f32 = 1.0;

    // The curve is parametric — `(x(t), y(t))` for `t` in `[0, 1]` — so `x(t)`
    // is inverted by bisection and `y(t)` read off the same `t`.
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier(mid, X1, X2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, Y1, Y2)
}

/// The `y` of a unit cubic Bézier `(x1, y1)`, `(x2, y2)` at `x`.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier(mid, x1, x2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, y1, y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;

    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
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
