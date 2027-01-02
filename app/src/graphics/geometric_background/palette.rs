// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Theme-aware color palettes for the procedural geometric background.
//!
//! Each Catppuccin flavor resolves into a [`ScenePalette`] with three curated
//! multi-accent sub-palettes, tuned separately for light (`Latte`) and dark
//! (`Frappé` / `Macchiato` / `Mocha`) flavors. High-contrast mode strips
//! chromatic accents and keeps only subtle neutral surface layering.

use iced::Color;

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;

/// Number of curated accent sub-palettes per flavor.
pub const PALETTE_VARIANT_COUNT: u8 = 3;

/// Resolved color roles consumed by every geometric preset.
///
/// Storing resolved colors in a flat struct lets theme changes interpolate all
/// roles smoothly over [`Tokens::transitions_duration`] without re-querying
/// flavor branches per shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScenePalette {
    /// Backdrop gradient top-left color.
    pub bg_top: Color,
    /// Backdrop gradient bottom-right color.
    pub bg_bottom: Color,
    /// Deepest neutral structural surface.
    pub surface_deep: Color,
    /// Mid-tone neutral structural surface.
    pub surface_mid: Color,
    /// Highlight neutral structural surface.
    pub surface_light: Color,
    /// Primary focal accent, pre-balanced for the active flavor.
    pub accent_a: Color,
    /// Secondary complementary accent.
    pub accent_b: Color,
    /// Tertiary highlight accent.
    pub accent_c: Color,
    /// Fourth accent for rich multi-color presets.
    pub accent_d: Color,
    /// Subtle structural hairline stroke.
    pub stroke_soft: Color,
    /// Crisp accent hairline stroke.
    pub stroke_bright: Color,
    /// Overall alpha scale for chromatic layers (reduced in high contrast).
    pub prominence: f32,
}

impl ScenePalette {
    /// Resolves a palette for `tokens` and accent sub-palette `variant` (`0..3`).
    pub fn from_tokens(tokens: Tokens, variant: u8) -> Self {
        if tokens.high_contrast {
            return Self::high_contrast(tokens);
        }

        let (raw_a, raw_b, raw_c, raw_d) = match variant % PALETTE_VARIANT_COUNT {
            // Aurora Indigo: signature Conic cool-violet harmony.
            0 => (tokens.lavender, tokens.blue, tokens.mauve, tokens.sapphire),
            // Sunset Rose: warm-pastel mauve/pink/peach/lavender balance.
            1 => (tokens.mauve, tokens.pink, tokens.peach, tokens.lavender),
            // Lagoon Mint: crisp teal/sapphire/blue/green harmony.
            _ => (tokens.teal, tokens.sapphire, tokens.blue, tokens.green),
        };

        if tokens.is_dark() {
            let a = desaturate(raw_a, 0.42);
            let b = desaturate(raw_b, 0.42);
            let c = desaturate(raw_c, 0.42);
            let d = desaturate(raw_d, 0.42);

            Self {
                bg_top: color_mix(tokens.base, tokens.mantle, 0.55),
                bg_bottom: color_mix(tokens.crust, tokens.base, 0.60),
                surface_deep: color_mix(tokens.crust, tokens.mantle, 0.50),
                surface_mid: color_mix(tokens.surface_0, tokens.base, 0.72),
                surface_light: color_mix(tokens.surface_1, tokens.surface_0, 0.62),
                accent_a: color_mix(a, tokens.base, 0.50),
                accent_b: color_mix(b, tokens.base, 0.46),
                accent_c: color_mix(c, tokens.base, 0.48),
                accent_d: color_mix(d, tokens.base, 0.44),
                stroke_soft: with_alpha(color_mix(tokens.overlay_1, a, 0.62), 0.20),
                stroke_bright: with_alpha(color_mix(a, tokens.text, 0.65), 0.34),
                prominence: 0.90,
            }
        } else {
            // Latte's raw accents are deeply saturated; desaturate and lift
            // them toward `base` so overlapping shapes stay airy and muted.
            let a = desaturate(raw_a, 0.40);
            let b = desaturate(raw_b, 0.40);
            let c = desaturate(raw_c, 0.40);
            let d = desaturate(raw_d, 0.40);

            Self {
                bg_top: tokens.base,
                bg_bottom: color_mix(tokens.mantle, tokens.crust, 0.55),
                surface_deep: color_mix(tokens.crust, tokens.surface_0, 0.52),
                surface_mid: color_mix(tokens.mantle, tokens.crust, 0.45),
                surface_light: color_mix(tokens.base, Color::WHITE, 0.65),
                accent_a: color_mix(a, tokens.base, 0.26),
                accent_b: color_mix(b, tokens.base, 0.24),
                accent_c: color_mix(c, tokens.base, 0.25),
                accent_d: color_mix(d, tokens.base, 0.22),
                stroke_soft: with_alpha(color_mix(tokens.overlay_0, a, 0.70), 0.20),
                stroke_bright: with_alpha(color_mix(a, tokens.subtext_0, 0.58), 0.30),
                prominence: 0.84,
            }
        }
    }

    fn high_contrast(tokens: Tokens) -> Self {
        // Keep whisper-quiet monochrome surface structure with zero chromatic
        // accents so text contrast remains uncompromised.
        let (deep, mid, light, stroke) = if tokens.is_dark() {
            (
                color_mix(tokens.base, tokens.mantle, 0.65),
                color_mix(tokens.base, tokens.surface_0, 0.74),
                color_mix(tokens.base, tokens.surface_1, 0.76),
                with_alpha(tokens.overlay_0, 0.14),
            )
        } else {
            (
                color_mix(tokens.base, tokens.mantle, 0.60),
                color_mix(tokens.base, tokens.crust, 0.68),
                color_mix(tokens.base, tokens.surface_0, 0.72),
                with_alpha(tokens.overlay_1, 0.16),
            )
        };

        Self {
            bg_top: tokens.base,
            bg_bottom: tokens.base,
            surface_deep: deep,
            surface_mid: mid,
            surface_light: light,
            accent_a: mid,
            accent_b: light,
            accent_c: deep,
            accent_d: mid,
            stroke_soft: with_alpha(stroke, stroke.a * 0.7),
            stroke_bright: stroke,
            prominence: 0.34,
        }
    }

    /// Linearly interpolates every color role from `self` toward `target`.
    pub fn lerp(&self, target: &Self, t: f32) -> Self {
        if t <= 0.0 {
            return *self;
        }
        if t >= 1.0 {
            return *target;
        }
        Self {
            bg_top: lerp_color(self.bg_top, target.bg_top, t),
            bg_bottom: lerp_color(self.bg_bottom, target.bg_bottom, t),
            surface_deep: lerp_color(self.surface_deep, target.surface_deep, t),
            surface_mid: lerp_color(self.surface_mid, target.surface_mid, t),
            surface_light: lerp_color(self.surface_light, target.surface_light, t),
            accent_a: lerp_color(self.accent_a, target.accent_a, t),
            accent_b: lerp_color(self.accent_b, target.accent_b, t),
            accent_c: lerp_color(self.accent_c, target.accent_c, t),
            accent_d: lerp_color(self.accent_d, target.accent_d, t),
            stroke_soft: lerp_color(self.stroke_soft, target.stroke_soft, t),
            stroke_bright: lerp_color(self.stroke_bright, target.stroke_bright, t),
            prominence: self.prominence + (target.prominence - self.prominence) * t,
        }
    }

    /// Returns `color` with alpha scaled by the palette's active prominence.
    pub fn tone(&self, color: Color, alpha: f32) -> Color {
        with_alpha(color, (alpha * self.prominence).clamp(0.0, 1.0))
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha.clamp(0.0, 1.0);
    color
}

/// Pulls `color` toward its perceptual luminance gray by `amount` (`0..=1`),
/// lowering saturation while keeping contrast and brightness intact.
fn desaturate(color: Color, amount: f32) -> Color {
    let t = amount.clamp(0.0, 1.0);
    let luma = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
    Color {
        r: color.r + (luma - color.r) * t,
        g: color.g + (luma - color.g) * t,
        b: color.b + (luma - color.b) * t,
        a: color.a,
    }
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
