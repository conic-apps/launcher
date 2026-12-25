// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system: the resolved theme, the widget styles every surface draws
//! with, and the reusable widgets.
//!
//! Kept as a directory of its own inside the frontend. Nothing here reaches the
//! domain crates: a `view` takes plain data and returns an [`iced::Element`].

// A binary crate has no exported surface, so re-exports and audit-only items read
// as unused.
#![allow(unused_imports)]
#![allow(dead_code)]

pub mod fonts;
pub mod icons;
pub mod layout;
pub mod motion;
pub mod styles;
pub mod theme;
pub mod widgets;

pub use styles::{ButtonClass, ButtonOverrides, ContainerClass};
pub use theme::{Flavor, Tokens};

/// Mixes two colors, weighing `factor` toward `from`.
///
/// The alpha is weighed the same way, so a translucent veil mixed over an opaque
/// track lightens it instead of replacing it.
pub fn color_mix(from: iced::Color, other: iced::Color, factor: f32) -> iced::Color {
    let factor = factor.clamp(0.0, 1.0);

    let normal_weight = 2.0 * factor - 1.0;
    let alpha_distance = from.a - other.a;
    let weight_by_distance = normal_weight * alpha_distance;

    let combined_weight = if weight_by_distance == -1.0 {
        normal_weight
    } else {
        (normal_weight + alpha_distance) / (1.0 + weight_by_distance)
    };

    let channel = (combined_weight + 1.0) / 2.0;

    let lerp = |a: f32, b: f32, f: f32| (a * f + b * (1.0 - f)).clamp(0.0, 1.0);

    iced::Color {
        r: lerp(from.r, other.r, channel),
        g: lerp(from.g, other.g, channel),
        b: lerp(from.b, other.b, channel),
        a: lerp(from.a, other.a, factor),
    }
}
