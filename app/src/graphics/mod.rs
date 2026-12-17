// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The design system: the resolved theme, the widget styles every surface draws
//! with, and the widgets iced does not ship.
//!
//! `ui/graphics/` in the `.slint` tree, kept as a directory of its own inside the
//! frontend. Nothing here reaches the domain crates: a `view` takes plain data and
//! returns an [`iced::Element`].

// These were a library's public API until they moved in here; a binary crate has
// no exported surface, so every re-export reads as unused.
#![allow(unused_imports)]
// The design system and the overlay surfaces were a library: a binary crate has no
// exported surface, so what only the audit hooks render reads as dead.
#![allow(dead_code)]

pub mod components;
pub mod fonts;
pub mod icons;
pub mod styles;
pub mod theme;
pub mod widgets;

pub use styles::{ButtonClass, ButtonOverrides, ContainerClass};
pub use theme::{Flavor, Tokens};
pub use widgets::Scaled;

/// `Color.mix(other, factor)`, Slint's channel mix.
///
/// `factor` weighs the receiver: `a.mix(b, 0.9)` is 90% `a` and 10% `b`, so a
/// ported call site keeps the `.slint`'s own number. The sass-style alpha
/// weighing is Slint's too (`i-slint-core`'s `Color::mix`), so a translucent
/// veil mixed over an opaque track lightens it instead of replacing it.
pub fn slint_mix(from: iced::Color, other: iced::Color, factor: f32) -> iced::Color {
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
