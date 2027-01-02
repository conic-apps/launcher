// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Procedural geometric default background and miniature launcher theme preview.
//!
//! Six curated geometric presets are drawn directly with `iced::widget::canvas`
//! vectors so they stay sharp at any DPI, adapt smoothly to all four Catppuccin
//! flavors (plus high-contrast mode), and share one renderer between the main
//! window background and the `ThemeRow` miniature launcher thumbnails.

pub mod palette;
mod presets;

use iced::advanced::graphics::geometry;
use iced::widget::canvas::{Frame, Path, Stroke};
use iced::{Color, Point, Size, Vector};

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;

pub use palette::{PALETTE_VARIANT_COUNT, ScenePalette};

/// Far, mid, and near parallax shifts in logical pixels.
pub type LayerOffsets = [Vector; 3];

/// Maximum pointer parallax shift for far, mid, and near geometric layers.
pub const PARALLAX_DEPTHS: [f32; 3] = [4.0, 10.0, 16.0];

/// The six built-in geometric wallpaper styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Preset {
    ConicArcs,
    IsoBlocks,
    FacetedMesh,
    BauhausBands,
    PrismOrbit,
    ConcentricRings,
}

impl Preset {
    /// Every built-in preset, in stable order.
    pub const ALL: [Self; 6] = [
        Self::ConicArcs,
        Self::IsoBlocks,
        Self::FacetedMesh,
        Self::BauhausBands,
        Self::PrismOrbit,
        Self::ConcentricRings,
    ];

    /// Looks up a preset by index, wrapping around [`Self::ALL`].
    pub const fn from_index(index: usize) -> Self {
        Self::ALL[index % Self::ALL.len()]
    }

    /// Parses a preset name (case-insensitive, hyphen/underscore tolerant).
    pub fn from_name(name: &str) -> Option<Self> {
        let normalized = name
            .trim()
            .to_ascii_lowercase()
            .replace(['-', '_', ' '], "");
        match normalized.as_str() {
            "conicarcs" | "conic" | "arcs" => Some(Self::ConicArcs),
            "isoblocks" | "iso" | "blocks" => Some(Self::IsoBlocks),
            "facetedmesh" | "faceted" | "mesh" | "lowpoly" => Some(Self::FacetedMesh),
            "bauhausbands" | "bauhaus" | "bands" => Some(Self::BauhausBands),
            "prismorbit" | "prism" | "orbit" => Some(Self::PrismOrbit),
            "concentricrings" | "concentric" | "rings" => Some(Self::ConcentricRings),
            _ => None,
        }
    }
}

/// The immutable per-launch choice of preset, accent sub-palette, and micro-variation seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GeometricSpec {
    pub preset: Preset,
    pub palette_variant: u8,
    pub seed: u64,
}

impl Default for GeometricSpec {
    fn default() -> Self {
        Self {
            preset: Preset::ConicArcs,
            palette_variant: 0,
            seed: 0xC041_C202_6000_0001,
        }
    }
}

impl GeometricSpec {
    /// Picks a fresh random preset, accent sub-palette, and variation seed.
    ///
    /// Honors `CONIC_BG_PRESET` when set to a valid preset name so developers
    /// can inspect a specific preset deterministically.
    pub fn random() -> Self {
        let raw = uuid::Uuid::new_v4().as_u128();
        let hi = (raw >> 64) as u64;
        let lo = raw as u64;

        let env_preset = std::env::var("CONIC_BG_PRESET")
            .ok()
            .and_then(|value| Preset::from_name(&value));
        let preset = env_preset.unwrap_or_else(|| Preset::from_index(hi as usize));
        let palette_variant = ((hi >> 16) as u8) % PALETTE_VARIANT_COUNT;

        Self {
            preset,
            palette_variant,
            seed: lo,
        }
    }
}

/// Computes three-layer parallax shifts from a normalized pointer in `-1..=1`.
pub fn layer_offsets(normalized_pointer: (f32, f32)) -> LayerOffsets {
    let nx = normalized_pointer.0.clamp(-1.0, 1.0);
    let ny = normalized_pointer.1.clamp(-1.0, 1.0);
    [
        Vector::new(nx * PARALLAX_DEPTHS[0], ny * PARALLAX_DEPTHS[0]),
        Vector::new(nx * PARALLAX_DEPTHS[1], ny * PARALLAX_DEPTHS[1]),
        Vector::new(nx * PARALLAX_DEPTHS[2], ny * PARALLAX_DEPTHS[2]),
    ]
}

/// Draws the geometric scene for `spec` and `palette` into `frame`.
pub fn draw_scene<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    spec: GeometricSpec,
    palette: &ScenePalette,
    phase_secs: f32,
    parallax: LayerOffsets,
) {
    presets::draw_preset(frame, size, spec, palette, phase_secs, parallax);
}

/// Draws a miniature Conic Launcher window preview (`ThemeRow` tile) using
/// `tokens` for chrome/cards and `spec` for the resting geometric background.
///
/// `host_background` is the surrounding container's fill color so the four
/// corner cutouts round the miniature window cleanly without an offscreen pass.
pub fn draw_launcher_preview<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    tokens: Tokens,
    host_background: Color,
    spec: GeometricSpec,
    corner_radius: f32,
    alpha: f32,
) {
    if size.width <= 1.0 || size.height <= 1.0 {
        return;
    }

    let palette = ScenePalette::from_tokens(tokens, spec.palette_variant);
    let w = size.width;
    let h = size.height;
    let radius = corner_radius.clamp(0.0, (w.min(h) * 0.5).max(0.0));

    let window_outline = Path::rounded_rectangle(
        Point::new(0.5, 0.5),
        Size::new((w - 1.0).max(0.0), (h - 1.0).max(0.0)),
        radius.into(),
    );
    frame.with_clip(iced::Rectangle::with_size(size), |frame| {
        // 1. Static geometric wallpaper backdrop.
        draw_scene(frame, size, spec, &palette, 0.0, [Vector::ZERO; 3]);

        // 2. Top title bar strip with miniature window dots & account chip.
        let bar_h = (h * 0.145).max(6.5);
        let bar_bg = fade(
            color_mix(tokens.titlebar_background, tokens.base, 0.78),
            0.92,
        );
        frame.fill_rectangle(Point::ORIGIN, Size::new(w, bar_h), bar_bg);

        let dot_r = (bar_h * 0.19).clamp(1.2, 2.0);
        let dot_y = bar_h * 0.5;
        for (i, col) in [tokens.red, tokens.yellow, tokens.green]
            .into_iter()
            .enumerate()
        {
            let dot_x = w * 0.075 + i as f32 * (dot_r * 3.1);
            frame.fill(
                &Path::circle(Point::new(dot_x, dot_y), dot_r),
                fade(col, 0.85),
            );
        }

        // Miniature right-side account pill in titlebar.
        let pill_w = w * 0.16;
        let pill_h = bar_h * 0.52;
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(w - pill_w - w * 0.055, (bar_h - pill_h) * 0.5),
                Size::new(pill_w, pill_h),
                (pill_h * 0.5).into(),
            ),
            fade(tokens.surface_1, 0.88),
        );

        // 3. Left column: instance summary block, launch pill, and quick-join card.
        let left_x = w * 0.065;
        let left_w = w * 0.40;
        let title_y = bar_h + h * 0.10;

        // Instance icon square + title/subtitle bars.
        let icon_sz = h * 0.14;
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(left_x, title_y),
                Size::new(icon_sz, icon_sz),
                2.0.into(),
            ),
            fade(tokens.lavender, 0.88),
        );
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(left_x + icon_sz + w * 0.035, title_y + icon_sz * 0.14),
                Size::new(left_w * 0.58, h * 0.048),
                1.5.into(),
            ),
            fade(tokens.default_text_color, 0.86),
        );
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(left_x + icon_sz + w * 0.035, title_y + icon_sz * 0.62),
                Size::new(left_w * 0.36, h * 0.034),
                1.2.into(),
            ),
            fade(tokens.subtext_0, 0.72),
        );

        // Accent launch button pill.
        let launch_y = title_y + icon_sz + h * 0.075;
        let launch_h = h * 0.115;
        let launch_color = if tokens.is_dark() {
            tokens.blue
        } else {
            tokens.lavender
        };
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(left_x, launch_y),
                Size::new(left_w * 0.74, launch_h),
                (launch_h * 0.5).into(),
            ),
            fade(launch_color, 0.94),
        );

        // Quick-join card panel below launch button.
        let card_y = launch_y + launch_h + h * 0.07;
        let card_h = h * 0.22;
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(left_x, card_y),
                Size::new(left_w, card_h),
                2.5.into(),
            ),
            fade(tokens.card_background, 0.88),
        );
        frame.stroke(
            &Path::rounded_rectangle(
                Point::new(left_x, card_y),
                Size::new(left_w, card_h),
                2.5.into(),
            ),
            Stroke::default()
                .with_color(fade(tokens.card_border, 0.75))
                .with_width(0.6),
        );

        // 4. Right column: parabolic staggered instance cards overhanging right edge.
        let card_w = w * 0.44;
        let row_h = h * 0.135;
        let row_gap = h * 0.042;
        let start_y = bar_h + h * 0.095;
        let curve_offsets = [w * 0.055, w * 0.015, w * 0.0, w * 0.030];

        for (i, curve_x) in curve_offsets.into_iter().enumerate() {
            let y = start_y + i as f32 * (row_h + row_gap);
            let x = w * 0.56 + curve_x;
            let selected = i == 1;
            let fill = if selected {
                fade(color_mix(tokens.surface_1, tokens.lavender, 0.82), 0.94)
            } else {
                fade(tokens.card_background, 0.88)
            };
            let rect =
                Path::rounded_rectangle(Point::new(x, y), Size::new(card_w, row_h), 2.5.into());
            frame.fill(&rect, fill);
            frame.stroke(
                &rect,
                Stroke::default()
                    .with_color(if selected {
                        fade(tokens.lavender, 0.85)
                    } else {
                        fade(tokens.card_border, 0.65)
                    })
                    .with_width(if selected { 0.85 } else { 0.55 }),
            );

            // Tiny title bar inside each instance card.
            frame.fill(
                &Path::rounded_rectangle(
                    Point::new(x + w * 0.035, y + row_h * 0.34),
                    Size::new(w * 0.21, row_h * 0.32),
                    1.0.into(),
                ),
                fade(
                    tokens.default_text_color,
                    if selected { 0.82 } else { 0.54 },
                ),
            );
        }

        // 5. Bottom footer strip: 3 tiny tiles on the left.
        let tile_y = h - h * 0.115;
        let tile_h = h * 0.068;
        let tile_w = w * 0.115;
        for i in 0..3 {
            let tx = left_x + i as f32 * (tile_w + w * 0.022);
            frame.fill(
                &Path::rounded_rectangle(
                    Point::new(tx, tile_y),
                    Size::new(tile_w, tile_h),
                    1.8.into(),
                ),
                fade(tokens.surface_0, 0.86),
            );
        }

        // Disabled dimming veil when swatches are inactive (follow-system on).
        if alpha < 0.999 {
            let veil = Color {
                a: (1.0 - alpha).clamp(0.0, 1.0) * 0.65,
                ..host_background
            };
            frame.fill_rectangle(Point::ORIGIN, size, veil);
        }

        // Mask the four outer corners into `host_background` to round the tile.
        if radius > 0.5 {
            fill_corner_cutouts(frame, size, radius, host_background);
        }

        // Subtle inner frame border so light Latte tiles separate cleanly from
        // their surrounding settings group background.
        frame.stroke(
            &window_outline,
            Stroke::default()
                .with_color(fade(tokens.card_border, 0.9))
                .with_width(0.85),
        );
    });
}

fn fill_corner_cutouts<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    r: f32,
    color: Color,
) {
    use std::f32::consts::{FRAC_PI_2, PI};

    let w = size.width;
    let h = size.height;
    let pad = 1.0;
    const STEPS: usize = 10;

    let corner_wedge =
        |outer: Point, edge_a: Point, edge_b: Point, center: Point, start_a: f32, end_a: f32| {
            Path::new(|b| {
                b.move_to(outer);
                b.line_to(edge_a);
                for i in 0..=STEPS {
                    let t = i as f32 / STEPS as f32;
                    let angle = start_a + (end_a - start_a) * t;
                    b.line_to(Point::new(
                        center.x + angle.cos() * r,
                        center.y + angle.sin() * r,
                    ));
                }
                b.line_to(edge_b);
                b.close();
            })
        };

    let corners = [
        // Top-left
        corner_wedge(
            Point::new(-pad, -pad),
            Point::new(-pad, r),
            Point::new(r, -pad),
            Point::new(r, r),
            PI,
            PI + FRAC_PI_2,
        ),
        // Top-right
        corner_wedge(
            Point::new(w + pad, -pad),
            Point::new(w - r, -pad),
            Point::new(w + pad, r),
            Point::new(w - r, r),
            -FRAC_PI_2,
            0.0,
        ),
        // Bottom-right
        corner_wedge(
            Point::new(w + pad, h + pad),
            Point::new(w + pad, h - r),
            Point::new(w - r, h + pad),
            Point::new(w - r, h - r),
            0.0,
            FRAC_PI_2,
        ),
        // Bottom-left
        corner_wedge(
            Point::new(-pad, h + pad),
            Point::new(r, h + pad),
            Point::new(-pad, h - r),
            Point::new(r, h - r),
            FRAC_PI_2,
            PI,
        ),
    ];

    for corner in corners {
        frame.fill(&corner, color);
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha.clamp(0.0, 1.0);
    color
}

#[cfg(test)]
mod tests {
    use super::{GeometricSpec, PALETTE_VARIANT_COUNT, Preset, ScenePalette, layer_offsets};
    use crate::graphics::theme::{Flavor, Tokens};

    #[test]
    fn preset_name_lookup_parses_all_six_presets() {
        assert_eq!(Preset::from_name("conic-arcs"), Some(Preset::ConicArcs));
        assert_eq!(Preset::from_name("Iso_Blocks"), Some(Preset::IsoBlocks));
        assert_eq!(Preset::from_name("faceted"), Some(Preset::FacetedMesh));
        assert_eq!(Preset::from_name("bauhaus"), Some(Preset::BauhausBands));
        assert_eq!(Preset::from_name("prism-orbit"), Some(Preset::PrismOrbit));
        assert_eq!(Preset::from_name("rings"), Some(Preset::ConcentricRings));
        assert_eq!(Preset::from_name("unknown"), None);
    }

    #[test]
    fn layer_offsets_clamp_and_increase_by_depth() {
        let off = layer_offsets((2.0, -2.0));
        assert!(off[0].x > 0.0 && off[1].x > off[0].x && off[2].x > off[1].x);
        assert!(off[0].y < 0.0 && off[1].y < off[0].y && off[2].y < off[1].y);
        assert!((off[2].x - 16.0).abs() < 1e-4);
        assert!((off[2].y + 16.0).abs() < 1e-4);
    }

    #[test]
    fn high_contrast_palette_strips_chromatic_accents_and_reduces_prominence() {
        for flavor in [
            Flavor::Latte,
            Flavor::Frappe,
            Flavor::Macchiato,
            Flavor::Mocha,
        ] {
            let normal = ScenePalette::from_tokens(Tokens::new(flavor, false), 0);
            let hc = ScenePalette::from_tokens(Tokens::new(flavor, true), 0);

            assert!(hc.prominence < normal.prominence);
            // High contrast keeps accent channels neutral/low-saturation.
            let spread = |c: iced::Color| c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b);
            assert!(
                spread(hc.accent_a) < spread(normal.accent_a),
                "high contrast accent_a should be less saturated for {flavor:?}"
            );
        }
    }

    #[test]
    fn palette_lerp_reaches_endpoints_smoothly() {
        let a = ScenePalette::from_tokens(Tokens::new(Flavor::Mocha, false), 0);
        let b = ScenePalette::from_tokens(Tokens::new(Flavor::Latte, false), 0);

        let start = a.lerp(&b, 0.0);
        let mid = a.lerp(&b, 0.5);
        let end = a.lerp(&b, 1.0);

        assert_eq!(start, a);
        assert_eq!(end, b);
        assert!((mid.bg_top.r - (a.bg_top.r + b.bg_top.r) * 0.5).abs() < 1e-5);
    }

    #[test]
    fn random_spec_selects_valid_palette_variant() {
        let spec = GeometricSpec::random();
        assert!(spec.palette_variant < PALETTE_VARIANT_COUNT);
    }
}
