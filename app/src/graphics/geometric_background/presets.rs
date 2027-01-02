// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The six procedural geometric wallpaper presets.
//!
//! Focal presets (`ConicArcs`, `BauhausBands`, `PrismOrbit`, `ConcentricRings`)
//! map a `1280x720` design space onto the viewport using aspect-preserving
//! cover scaling so circles stay circular at every aspect ratio. Tiled grid
//! presets (`IsoBlocks`, `FacetedMesh`) dynamically extend their lattice to
//! fill arbitrary window dimensions without stretching.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI, TAU};

use iced::advanced::graphics::geometry;
use iced::widget::canvas::{self, Frame, Path, Stroke, gradient, path};
use iced::{Color, Point, Radians, Size, Vector};

use crate::graphics::color_mix;

use super::palette::ScenePalette;
use super::{GeometricSpec, LayerOffsets, Preset};

const REF_W: f32 = 1280.0;
const REF_H: f32 = 720.0;

/// Draws the preset identified by `spec` into `frame`.
pub(super) fn draw_preset<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    spec: GeometricSpec,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    if size.width <= 0.0 || size.height <= 0.0 {
        return;
    }

    match spec.preset {
        Preset::ConicArcs => draw_conic_arcs(frame, size, spec.seed, palette, phase, parallax),
        Preset::IsoBlocks => draw_iso_blocks(frame, size, spec.seed, palette, phase, parallax),
        Preset::FacetedMesh => draw_faceted_mesh(frame, size, spec.seed, palette, phase, parallax),
        Preset::BauhausBands => {
            draw_bauhaus_bands(frame, size, spec.seed, palette, phase, parallax)
        }
        Preset::PrismOrbit => draw_prism_orbit(frame, size, spec.seed, palette, phase, parallax),
        Preset::ConcentricRings => {
            draw_concentric_rings(frame, size, spec.seed, palette, phase, parallax)
        }
    }
}

/// Deterministic lightweight PRNG (SplitMix64) for per-launch micro-variations.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.f32()
    }

    fn flip(&mut self) -> bool {
        (self.next_u64() & 1) == 1
    }
}

/// Deterministic hash for grid coordinates so tiled presets remain stable
/// across resizes as new columns and rows appear.
fn cell_hash(seed: u64, gx: i32, gy: i32, salt: u64) -> f32 {
    let mut x = seed
        ^ (gx as i64 as u64).wrapping_mul(0x517C_C1B7_2722_0A95)
        ^ (gy as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB)
        ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / (1u32 << 24) as f32
}

/// Aspect-preserving cover mapping from `1280x720` design coordinates into `size`.
#[derive(Debug, Clone, Copy)]
struct Cover {
    scale: f32,
    origin_x: f32,
    origin_y: f32,
    mirror_x: bool,
}

impl Cover {
    fn new(size: Size, mirror_x: bool) -> Self {
        let scale = (size.width / REF_W).max(size.height / REF_H);
        let origin_x = (size.width - REF_W * scale) * 0.5;
        let origin_y = (size.height - REF_H * scale) * 0.5;
        Self {
            scale,
            origin_x,
            origin_y,
            mirror_x,
        }
    }

    fn pt(&self, x: f32, y: f32, offset: Vector) -> Point {
        let sx = if self.mirror_x { REF_W - x } else { x };
        Point::new(
            self.origin_x + sx * self.scale + offset.x,
            self.origin_y + y * self.scale + offset.y,
        )
    }

    fn len(&self, value: f32) -> f32 {
        value * self.scale
    }

    fn angle(&self, radians: f32) -> f32 {
        if self.mirror_x { -radians } else { radians }
    }

    fn stroke_width(&self, width: f32) -> f32 {
        (width * self.scale).max(0.55)
    }
}

fn fill_backdrop<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    top: Color,
    bottom: Color,
    tilt: f32,
) {
    let shift = size.width * tilt.clamp(-0.35, 0.35);
    let grad = gradient::Linear::new(
        Point::new(shift.max(0.0), 0.0),
        Point::new(size.width + shift.min(0.0), size.height),
    )
    .add_stop(0.0, top)
    .add_stop(1.0, bottom);
    frame.fill_rectangle(Point::ORIGIN, size, grad);
}

fn linear_fill(start: Point, end: Point, from: Color, to: Color) -> gradient::Linear {
    let end = if (start.x - end.x).abs() < 0.5 && (start.y - end.y).abs() < 0.5 {
        Point::new(start.x + 1.0, start.y + 1.0)
    } else {
        end
    };
    gradient::Linear::new(start, end)
        .add_stop(0.0, from)
        .add_stop(1.0, to)
}

fn regular_polygon(center: Point, radius: f32, sides: usize, rotation: f32) -> Path {
    Path::new(|b| {
        for i in 0..sides {
            let a = rotation + TAU * (i as f32 / sides as f32);
            let p = Point::new(center.x + a.cos() * radius, center.y + a.sin() * radius);
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        b.close();
    })
}

fn diamond_path(center: Point, rx: f32, ry: f32, rotation: f32) -> Path {
    let (s, c) = rotation.sin_cos();
    let pts = [(0.0, -ry), (rx, 0.0), (0.0, ry), (-rx, 0.0)];
    Path::new(|b| {
        for (i, (lx, ly)) in pts.iter().enumerate() {
            let p = Point::new(center.x + lx * c - ly * s, center.y + lx * s + ly * c);
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        b.close();
    })
}

fn rotated_pill(center: Point, width: f32, height: f32, rotation: f32) -> Path {
    let hw = width * 0.5;
    let hh = height * 0.5;
    let r = hh.min(hw);
    let straight = (hw - r).max(0.0);
    let (sin_r, cos_r) = rotation.sin_cos();
    let to_world = |lx: f32, ly: f32| {
        Point::new(
            center.x + lx * cos_r - ly * sin_r,
            center.y + lx * sin_r + ly * cos_r,
        )
    };

    Path::new(|b| {
        let steps = 14usize;
        for i in 0..=steps {
            let a = -FRAC_PI_2 + PI * (i as f32 / steps as f32);
            let p = to_world(straight + a.cos() * r, a.sin() * r);
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        for i in 0..=steps {
            let a = FRAC_PI_2 + PI * (i as f32 / steps as f32);
            let p = to_world(-straight + a.cos() * r, a.sin() * r);
            b.line_to(p);
        }
        b.close();
    })
}

fn annular_sector(
    center: Point,
    inner_r: f32,
    outer_r: f32,
    start_angle: f32,
    end_angle: f32,
) -> Path {
    let steps = 40usize;
    Path::new(|b| {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let a = start_angle + (end_angle - start_angle) * t;
            let p = Point::new(center.x + a.cos() * outer_r, center.y + a.sin() * outer_r);
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        for i in 0..=steps {
            let t = 1.0 - (i as f32 / steps as f32);
            let a = start_angle + (end_angle - start_angle) * t;
            let p = Point::new(center.x + a.cos() * inner_r, center.y + a.sin() * inner_r);
            b.line_to(p);
        }
        b.close();
    })
}

fn ellipse_point(center: Point, rx: f32, ry: f32, rot: f32, theta: f32) -> Point {
    let (sr, cr) = rot.sin_cos();
    let lx = theta.cos() * rx;
    let ly = theta.sin() * ry;
    Point::new(center.x + lx * cr - ly * sr, center.y + lx * sr + ly * cr)
}

fn ellipse_path(center: Point, rx: f32, ry: f32, rot: f32) -> Path {
    Path::new(|b| {
        b.ellipse(path::arc::Elliptical {
            center,
            radii: Vector::new(rx.max(0.5), ry.max(0.5)),
            rotation: Radians(rot),
            start_angle: Radians(0.0),
            end_angle: Radians(TAU),
        });
    })
}

// ============================================================================
// 1. Conic Arcs — calm sweeping ribbon, twin corner domes, and single orbit
// ============================================================================

fn draw_conic_arcs<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    seed: u64,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    let mut rng = Rng::new(seed);
    let mirror = rng.flip();
    let cover = Cover::new(size, mirror);
    let jx1 = rng.range(-28.0, 28.0);
    let jy1 = rng.range(-20.0, 20.0);
    let jx2 = rng.range(-28.0, 28.0);
    let jy2 = rng.range(-20.0, 20.0);
    let rot_bias = rng.range(-0.08, 0.08);
    let p0 = rng.range(0.0, TAU);
    let p1 = rng.range(0.0, TAU);

    fill_backdrop(frame, size, palette.bg_top, palette.bg_bottom, 0.16);

    // Layer 0 (Far): two broad anchored gradient domes framing negative space.
    let far = parallax[0];
    let breath_a = 1.0 + 0.024 * (phase * TAU / 38.0 + p0).sin();
    let breath_b = 1.0 + 0.022 * (phase * TAU / 34.0 + p1).cos();

    let c1 = cover.pt(150.0 + jx1, 110.0 + jy1, far);
    let r1 = cover.len(430.0 * breath_a);
    frame.fill(
        &Path::circle(c1, r1),
        linear_fill(
            Point::new(c1.x - r1, c1.y - r1 * 0.6),
            Point::new(c1.x + r1, c1.y + r1 * 0.8),
            palette.tone(palette.accent_a, 0.44),
            palette.tone(palette.surface_deep, 0.10),
        ),
    );

    let c2 = cover.pt(1110.0 + jx2, 635.0 + jy2, far);
    let r2 = cover.len(470.0 * breath_b);
    frame.fill(
        &Path::circle(c2, r2),
        linear_fill(
            Point::new(c2.x - r2, c2.y - r2 * 0.7),
            Point::new(c2.x + r2 * 0.8, c2.y + r2),
            palette.tone(palette.accent_b, 0.46),
            palette.tone(palette.surface_deep, 0.10),
        ),
    );

    // Layer 1 (Mid): one sweeping parabolic ribbon + one clean annular crescent.
    let mid = parallax[1];
    let sway = (phase * TAU / 40.0 + p0).sin() * 16.0;
    let ribbon = Path::new(|b| {
        b.move_to(cover.pt(-90.0, 565.0 + sway, mid));
        b.bezier_curve_to(
            cover.pt(330.0, 315.0 - sway * 0.7, mid),
            cover.pt(860.0, 265.0 + sway * 0.5, mid),
            cover.pt(1380.0, 445.0 - sway * 0.4, mid),
        );
        b.line_to(cover.pt(1380.0, 615.0 - sway * 0.4, mid));
        b.bezier_curve_to(
            cover.pt(880.0, 435.0 + sway * 0.5, mid),
            cover.pt(350.0, 480.0 - sway * 0.7, mid),
            cover.pt(-90.0, 735.0 + sway, mid),
        );
        b.close();
    });
    frame.fill(
        &ribbon,
        linear_fill(
            cover.pt(0.0, 470.0, mid),
            cover.pt(1280.0, 520.0, mid),
            palette.tone(palette.accent_c, 0.36),
            palette.tone(palette.accent_b, 0.22),
        ),
    );

    let arc_drift = (phase * TAU / 46.0 + p1).sin() * 0.08;
    let arc_c = cover.pt(710.0 + jx1 * 0.4, 385.0 + jy2 * 0.3, mid);
    let band = annular_sector(
        arc_c,
        cover.len(240.0),
        cover.len(340.0),
        cover.angle(-0.68 + rot_bias + arc_drift),
        cover.angle(1.38 + rot_bias + arc_drift),
    );
    frame.fill(
        &band,
        linear_fill(
            Point::new(arc_c.x - cover.len(280.0), arc_c.y - cover.len(220.0)),
            Point::new(arc_c.x + cover.len(300.0), arc_c.y + cover.len(220.0)),
            palette.tone(palette.accent_a, 0.34),
            palette.tone(palette.accent_b, 0.10),
        ),
    );

    // Layer 2 (Near): one crisp tilted elliptical orbit with two slow planets.
    let near = parallax[2];
    let orb_center = cover.pt(650.0 + jx1 * 0.25, 360.0 + jy1 * 0.25, near);
    let tilt = cover.angle(-0.28 + rot_bias + (phase * TAU / 54.0).sin() * 0.025);

    let rx = cover.len(475.0);
    let ry = cover.len(205.0);
    frame.stroke(
        &ellipse_path(orb_center, rx, ry, tilt),
        Stroke::default()
            .with_color(palette.stroke_bright)
            .with_width(cover.stroke_width(1.5)),
    );

    // Large orbital circumference needs a long period so linear glide speed
    // stays calm (~7 px/s).
    let orbit_theta = phase * TAU / 128.0 + p0;
    let planets = [
        (orbit_theta, 7.0, palette.accent_a),
        (orbit_theta + PI * 0.94, 5.2, palette.accent_c),
    ];
    for (theta, radius, color) in planets {
        let pos = ellipse_point(orb_center, rx, ry, tilt, theta);
        let r = cover.len(radius);
        frame.fill(&Path::circle(pos, r * 2.1), palette.tone(color, 0.18));
        frame.fill(&Path::circle(pos, r), palette.tone(color, 0.82));
    }
}

// ============================================================================
// 2. Iso Blocks — continuous stepped isometric column terrain
// ============================================================================

struct IsoCube {
    top_center: Point,
    radius: f32,
    height: f32,
    top_color: Color,
    left_color: Color,
    right_color: Color,
    edge_highlight: Option<Color>,
    stroke_w: f32,
}

fn draw_iso_cube<Renderer: geometry::Renderer>(frame: &mut Frame<Renderer>, cube: IsoCube) {
    let IsoCube {
        top_center,
        radius,
        height,
        top_color,
        left_color,
        right_color,
        edge_highlight,
        stroke_w,
    } = cube;

    let dx = radius * FRAC_PI_6.cos();
    let dy = radius * 0.5;

    let p_top = Point::new(top_center.x, top_center.y - radius);
    let p_right = Point::new(top_center.x + dx, top_center.y - dy);
    let p_front = Point::new(top_center.x, top_center.y);
    let p_left = Point::new(top_center.x - dx, top_center.y - dy);

    let b_left = Point::new(p_left.x, p_left.y + height);
    let b_front = Point::new(p_front.x, p_front.y + height);
    let b_right = Point::new(p_right.x, p_right.y + height);

    let top_face = Path::new(|b| {
        b.move_to(p_top);
        b.line_to(p_right);
        b.line_to(p_front);
        b.line_to(p_left);
        b.close();
    });
    frame.fill(
        &top_face,
        linear_fill(
            p_top,
            p_front,
            top_color,
            color_mix(top_color, left_color, 0.80),
        ),
    );

    let left_face = Path::new(|b| {
        b.move_to(p_left);
        b.line_to(p_front);
        b.line_to(b_front);
        b.line_to(b_left);
        b.close();
    });
    frame.fill(
        &left_face,
        linear_fill(
            p_left,
            b_front,
            left_color,
            color_mix(left_color, right_color, 0.68),
        ),
    );

    let right_face = Path::new(|b| {
        b.move_to(p_front);
        b.line_to(p_right);
        b.line_to(b_right);
        b.line_to(b_front);
        b.close();
    });
    frame.fill(
        &right_face,
        linear_fill(
            p_right,
            b_front,
            right_color,
            color_mix(right_color, left_color, 0.82),
        ),
    );

    if let Some(edge) = edge_highlight {
        let ridge = Path::new(|b| {
            b.move_to(p_left);
            b.line_to(p_front);
            b.line_to(p_right);
        });
        frame.stroke(
            &ridge,
            Stroke::default().with_color(edge).with_width(stroke_w),
        );
    }
}

fn draw_iso_blocks<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    seed: u64,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    let mut rng = Rng::new(seed);
    let wave_angle = rng.range(-0.45, 0.45);
    let wave_phase = rng.range(0.0, TAU);
    let wave_phase2 = rng.range(0.0, TAU);

    fill_backdrop(frame, size, palette.bg_top, palette.bg_bottom, 0.08);

    // Seamless interlocking hexagonal pillars rendered strictly back-to-front
    // (top row to bottom row) so isometric 3D occlusion is always physically
    // consistent with zero floating cutoffs.
    let radius = (size.width.max(size.height) / 10.5).clamp(11.0, 92.0);
    let col_step = radius * 3.0_f32.sqrt();
    let row_step = radius * 1.5;
    let stroke_w = (radius / 64.0).clamp(0.45, 1.15);

    let cols = ((size.width / col_step).ceil() as i32) + 5;
    let rows = ((size.height / row_step).ceil() as i32) + 6;
    let origin_x = -col_step * 2.0 + parallax[1].x;
    let origin_y = -row_step * 1.5 + parallax[1].y;

    // Slight radius overlap eliminates subpixel cracks between adjacent pillars.
    let draw_r = radius * 1.012;
    let max_lift = radius * 1.25;
    let (sin_a, cos_a) = wave_angle.sin_cos();
    let light_shift = (parallax[1].x / 10.0).clamp(-1.0, 1.0) * 0.08;

    for row in 0..rows {
        let x_stagger = if row % 2 != 0 { col_step * 0.5 } else { 0.0 };
        for col in 0..cols {
            let gx = origin_x + col as f32 * col_step + x_stagger;
            let gy = origin_y + row as f32 * row_step;

            let u = gx / size.width.max(1.0);
            let v = gy / size.height.max(1.0);
            let rx = u * cos_a - v * sin_a;
            let ry = u * sin_a + v * cos_a;

            let swell1 = (rx * 4.2 + ry * 2.4 + phase * TAU / 46.0 + wave_phase).sin();
            let swell2 = (rx * 2.1 - ry * 3.6 - phase * TAU / 58.0 + wave_phase2).cos();
            let micro = (cell_hash(seed, col, row, 1) - 0.5) * 0.22;
            let h_norm = ((swell1 * 0.45 + swell2 * 0.35 + micro) * 0.5 + 0.5).clamp(0.0, 1.0);

            let lift = h_norm * max_lift;
            // Extend every column well below the next row's top so pillars stay
            // solidly grounded rather than terminating in midair.
            let column_height = radius * 2.2 + lift;

            let hue_blend = (u * 0.65 + v * 0.35).clamp(0.0, 1.0);
            let crest_accent = color_mix(palette.accent_a, palette.accent_b, 1.0 - hue_blend);
            let accent_mix = (0.12 + h_norm * 0.52 * palette.prominence).clamp(0.0, 0.72);

            let top_base = color_mix(crest_accent, palette.surface_light, accent_mix);
            let top_color = if light_shift >= 0.0 {
                color_mix(palette.surface_light, top_base, light_shift)
            } else {
                color_mix(palette.surface_mid, top_base, -light_shift)
            };
            // Keep ambient fill in the shadowed faces so pillars read crisply
            // in 3D without dropping into heavy dark crevices.
            let shadow_base = color_mix(palette.surface_mid, palette.surface_deep, 0.56);
            let mid_base = color_mix(palette.surface_light, palette.surface_mid, 0.34);
            let left_color = color_mix(crest_accent, mid_base, accent_mix * 0.56);
            let right_color = color_mix(crest_accent, shadow_base, accent_mix * 0.44);

            let edge = if h_norm > 0.56 {
                Some(palette.stroke_soft)
            } else {
                None
            };

            draw_iso_cube(
                frame,
                IsoCube {
                    top_center: Point::new(gx, gy - lift + max_lift * 0.5),
                    radius: draw_r,
                    height: column_height,
                    top_color,
                    left_color,
                    right_color,
                    edge_highlight: edge,
                    stroke_w,
                },
            );
        }
    }
}

// ============================================================================
// 3. Faceted Mesh — organic 6-neighbor triangular lattice with 3D normal shading
// ============================================================================

fn draw_faceted_mesh<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    seed: u64,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    let mut rng = Rng::new(seed);
    let wave_p0 = rng.range(0.0, TAU);
    let wave_p1 = rng.range(0.0, TAU);

    fill_backdrop(frame, size, palette.bg_top, palette.bg_bottom, 0.20);

    // Equilateral staggered triangular lattice: every vertex naturally has
    // degree 6, avoiding the alternating 4/8-spoke pinwheels of a split square grid.
    let dx = (size.width.max(size.height) / 7.2).clamp(20.0, 168.0);
    let dy = dx * 0.866_025_4;
    let cols = ((size.width / dx).ceil() as i32) + 5;
    let rows = ((size.height / dy).ceil() as i32) + 5;
    let ox = -dx * 2.0 + parallax[1].x;
    let oy = -dy * 2.0 + parallax[1].y;

    let stride = (cols + 1) as usize;
    let mut verts = Vec::with_capacity(((rows + 1) as usize) * stride);

    for gy in 0..=rows {
        let row_shift = if (gy & 1) != 0 { dx * 0.5 } else { 0.0 };
        for gx in 0..=cols {
            let jx = (cell_hash(seed, gx, gy, 11) - 0.5) * 0.48 * dx;
            let jy = (cell_hash(seed, gx, gy, 12) - 0.5) * 0.48 * dy;
            let p0 = cell_hash(seed, gx, gy, 13) * TAU;
            let period = 32.0 + cell_hash(seed, gx, gy, 14) * 24.0;
            let amp = dx * 0.055;
            let theta = phase * TAU / period + p0;

            let x = ox + gx as f32 * dx + row_shift + jx + theta.cos() * amp;
            let y = oy + gy as f32 * dy + jy + theta.sin() * amp;

            // Smooth 3D height field so adjacent triangles form coherent
            // illuminated ridges and shadowed valleys.
            let u = x / size.width.max(1.0);
            let v = y / size.height.max(1.0);
            let z_wave = (u * 4.2 + v * 2.6 + phase * TAU / 44.0 + wave_p0).sin() * 0.55
                + (u * 2.4 - v * 4.4 - phase * TAU / 52.0 + wave_p1).cos() * 0.45;
            let z_micro = (cell_hash(seed, gx, gy, 15) - 0.5) * 0.72;
            let z = (z_wave + z_micro) * dx * 0.46;

            verts.push((Point::new(x, y), z));
        }
    }

    // Directional light gently tilts with pointer parallax so facets catch a
    // subtle silk-like sheen as the mouse moves.
    let lx = -0.48 + (parallax[1].x / 10.0).clamp(-1.0, 1.0) * 0.16;
    let ly = -0.56 + (parallax[1].y / 10.0).clamp(-1.0, 1.0) * 0.16;
    let lz = 0.68;
    let l_len = (lx * lx + ly * ly + lz * lz).sqrt().max(1e-4);
    let light = (lx / l_len, ly / l_len, lz / l_len);

    let draw_tri =
        |frame: &mut Frame<Renderer>, va: (Point, f32), vb: (Point, f32), vc: (Point, f32)| {
            let (a, za) = va;
            let (b, zb) = vb;
            let (c, zc) = vc;

            let abx = b.x - a.x;
            let aby = b.y - a.y;
            let abz = zb - za;
            let acx = c.x - a.x;
            let acy = c.y - a.y;
            let acz = zc - za;

            let mut nx = aby * acz - abz * acy;
            let mut ny = abz * acx - abx * acz;
            let mut nz = abx * acy - aby * acx;
            if nz < 0.0 {
                nx = -nx;
                ny = -ny;
                nz = -nz;
            }
            let n_len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-4);
            let ndotl = ((nx * light.0 + ny * light.1 + nz * light.2) / n_len).clamp(0.0, 1.0);

            let cx = (a.x + b.x + c.x) / 3.0;
            let cy = (a.y + b.y + c.y) / 3.0;
            let u = (cx / size.width.max(1.0)).clamp(0.0, 1.0);
            let v = (cy / size.height.max(1.0)).clamp(0.0, 1.0);

            let top_mix = color_mix(palette.accent_a, palette.accent_b, 1.0 - u);
            let bot_mix = color_mix(palette.accent_b, palette.accent_c, 1.0 - u);
            let tint = color_mix(top_mix, bot_mix, 1.0 - v);

            // Balanced ambient fill keeps facets sculpted without falling into
            // harsh black valleys or looking washed out.
            let lit = (0.12 + ((ndotl - 0.32) / 0.58).clamp(0.0, 1.0) * 0.88).clamp(0.0, 1.0);
            let shadow_floor = color_mix(palette.surface_mid, palette.surface_deep, 0.35);
            let base_surface = if lit >= 0.5 {
                color_mix(
                    palette.surface_light,
                    palette.surface_mid,
                    (lit - 0.5) * 2.0,
                )
            } else {
                color_mix(palette.surface_mid, shadow_floor, lit * 2.0)
            };
            let accent_strength = ((0.18 + lit * 0.36) * palette.prominence).clamp(0.0, 0.58);
            let face_color = color_mix(tint, base_surface, accent_strength);
            let edge_glow = color_mix(palette.surface_light, face_color, 0.13 * lit);

            let tri = Path::new(|builder| {
                builder.move_to(a);
                builder.line_to(b);
                builder.line_to(c);
                builder.close();
            });
            frame.fill(&tri, linear_fill(a, c, edge_glow, face_color));
            frame.stroke(
                &tri,
                Stroke::default().with_color(face_color).with_width(0.6),
            );
        };

    for gy in 0..rows {
        let odd = (gy & 1) != 0;
        for gx in 0..cols {
            let i00 = (gy as usize) * stride + (gx as usize);
            let i10 = i00 + 1;
            let i01 = i00 + stride;
            let i11 = i01 + 1;

            let p00 = verts[i00];
            let p10 = verts[i10];
            let p01 = verts[i01];
            let p11 = verts[i11];

            if odd {
                draw_tri(frame, p00, p10, p11);
                draw_tri(frame, p00, p11, p01);
            } else {
                draw_tri(frame, p00, p10, p01);
                draw_tri(frame, p10, p11, p01);
            }
        }
    }
}

// ============================================================================
// 4. Bauhaus Bands — restrained Swiss diagonal bands & bold focal shapes
// ============================================================================

fn draw_bauhaus_bands<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    seed: u64,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    let mut rng = Rng::new(seed);
    let mirror = rng.flip();
    let cover = Cover::new(size, mirror);
    let tilt = rng.range(160.0, 220.0);
    let shift = rng.range(-30.0, 30.0);
    let p0 = rng.range(0.0, TAU);
    let p1 = rng.range(0.0, TAU);

    fill_backdrop(frame, size, palette.bg_top, palette.bg_bottom, -0.16);

    // Layer 0 (Far): two broad sheared diagonal bands.
    let far = parallax[0];
    let bands = [
        (120.0, 200.0, palette.accent_a, palette.accent_b, 0.36, 38.0),
        (
            435.0,
            235.0,
            palette.surface_deep,
            palette.accent_c,
            0.42,
            42.0,
        ),
    ];
    for (idx, (y_top, thickness, c_from, c_to, alpha, period)) in bands.into_iter().enumerate() {
        let sway = (phase * TAU / period + p0 + idx as f32 * 1.8).sin() * 16.0;
        let y0 = y_top + shift * 0.4 + sway;
        let band = Path::new(|b| {
            b.move_to(cover.pt(-140.0, y0, far));
            b.line_to(cover.pt(1420.0, y0 - tilt, far));
            b.line_to(cover.pt(1420.0, y0 - tilt + thickness, far));
            b.line_to(cover.pt(-140.0, y0 + thickness, far));
            b.close();
        });
        frame.fill(
            &band,
            linear_fill(
                cover.pt(0.0, y0, far),
                cover.pt(1280.0, y0 - tilt + thickness, far),
                palette.tone(c_from, alpha),
                palette.tone(c_to, alpha * 0.58),
            ),
        );
    }

    // Layer 1 (Mid): three clear Bauhaus forms with ample negative space.
    let mid = parallax[1];
    let bob1 = (phase * TAU / 34.0 + p0).sin() * 11.0;
    let bob2 = (phase * TAU / 40.0 + p1).cos() * 10.0;

    // Large semicircle arch anchored right
    let semi_c = cover.pt(1045.0 + shift * 0.4, 485.0 + bob1, mid);
    let semi_r = cover.len(225.0);
    let semi = annular_sector(
        semi_c,
        0.0,
        semi_r,
        cover.angle(-FRAC_PI_2 - 0.22),
        cover.angle(FRAC_PI_2 - 0.22),
    );
    frame.fill(
        &semi,
        linear_fill(
            Point::new(semi_c.x - semi_r, semi_c.y - semi_r),
            Point::new(semi_c.x + semi_r, semi_c.y + semi_r),
            palette.tone(palette.accent_b, 0.58),
            palette.tone(palette.accent_a, 0.26),
        ),
    );

    // Tilted rounded pill upper-left
    let pill_c = cover.pt(250.0 - shift * 0.3, 215.0 + bob2, mid);
    let pill = rotated_pill(
        pill_c,
        cover.len(340.0),
        cover.len(112.0),
        cover.angle(-0.22 + (phase * TAU / 48.0).sin() * 0.025),
    );
    frame.fill(
        &pill,
        linear_fill(
            Point::new(pill_c.x - cover.len(170.0), pill_c.y - cover.len(56.0)),
            Point::new(pill_c.x + cover.len(170.0), pill_c.y + cover.len(56.0)),
            palette.tone(palette.accent_c, 0.56),
            palette.tone(palette.accent_a, 0.26),
        ),
    );

    // Crisp floating disc upper center-right
    let disc_c = cover.pt(760.0 + bob2 * 0.7, 170.0 - bob1 * 0.4, mid);
    let disc_r = cover.len(88.0);
    frame.fill(
        &Path::circle(disc_c, disc_r),
        linear_fill(
            Point::new(disc_c.x - disc_r, disc_c.y - disc_r),
            Point::new(disc_c.x + disc_r, disc_c.y + disc_r),
            palette.tone(palette.accent_a, 0.58),
            palette.tone(palette.accent_b, 0.24),
        ),
    );

    // Layer 2 (Near): one delicate diagonal guide line + single anchor dot.
    let near = parallax[2];
    let guide = Path::line(
        cover.pt(-60.0, 415.0 + bob2 * 0.35, near),
        cover.pt(1340.0, 415.0 - tilt + bob2 * 0.35, near),
    );
    frame.stroke(
        &guide,
        Stroke::default()
            .with_color(palette.stroke_soft)
            .with_width(cover.stroke_width(1.1)),
    );

    let dot_c = cover.pt(445.0 + bob1 * 0.5, 142.0 - bob2 * 0.4, near);
    frame.fill(
        &Path::circle(dot_c, cover.len(13.0)),
        palette.tone(palette.accent_c, 0.78),
    );
}

// ============================================================================
// 5. Prism Orbit — spacious geometric polygons & tranquil coaxial orbital ring
// ============================================================================

fn draw_prism_orbit<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    seed: u64,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    let mut rng = Rng::new(seed);
    let mirror = rng.flip();
    let cover = Cover::new(size, mirror);
    let jx = rng.range(-26.0, 26.0);
    let jy = rng.range(-18.0, 18.0);
    let p0 = rng.range(0.0, TAU);
    let p1 = rng.range(0.0, TAU);

    fill_backdrop(frame, size, palette.bg_top, palette.bg_bottom, 0.22);

    // Layer 0 (Far): one grand soft diagonal diamond wash.
    let far = parallax[0];
    let drift_far = (phase * TAU / 46.0 + p0).sin() * 0.035;
    let d1_c = cover.pt(1040.0 - jx, 220.0 - jy, far);
    let d1 = diamond_path(
        d1_c,
        cover.len(380.0),
        cover.len(520.0),
        cover.angle(-0.38 - drift_far),
    );
    frame.fill(
        &d1,
        linear_fill(
            Point::new(d1_c.x - cover.len(280.0), d1_c.y - cover.len(360.0)),
            Point::new(d1_c.x + cover.len(280.0), d1_c.y + cover.len(360.0)),
            palette.tone(palette.accent_a, 0.34),
            palette.tone(palette.surface_deep, 0.08),
        ),
    );

    // Layer 1 (Mid): three well-spaced translucent polygons.
    let mid = parallax[1];
    struct Prism {
        x: f32,
        y: f32,
        radius: f32,
        sides: usize,
        rotation: f32,
        from: Color,
        to: Color,
        period: f32,
    }

    let prisms = [
        Prism {
            x: 245.0 + jx * 0.4,
            y: 225.0 + jy * 0.4,
            radius: 145.0,
            sides: 6,
            rotation: 0.22,
            from: palette.accent_c,
            to: palette.accent_a,
            period: 38.0,
        },
        Prism {
            x: 690.0 - jx * 0.3,
            y: 525.0 - jy * 0.3,
            radius: 158.0,
            sides: 6,
            rotation: -0.32,
            from: palette.accent_b,
            to: palette.accent_a,
            period: 44.0,
        },
        Prism {
            x: 1020.0 - jx * 0.3,
            y: 265.0 + jy * 0.4,
            radius: 122.0,
            sides: 4,
            rotation: 0.46,
            from: palette.accent_a,
            to: palette.accent_c,
            period: 34.0,
        },
    ];

    for (idx, prism) in prisms.into_iter().enumerate() {
        let spin = (phase * TAU / prism.period + p1 + idx as f32 * 1.3).sin() * 0.11;
        let float_y = (phase * TAU / (prism.period * 0.9) + idx as f32 * 1.7).cos() * 10.0;
        let center = cover.pt(prism.x, prism.y + float_y, mid);
        let r = cover.len(prism.radius);
        let poly = regular_polygon(center, r, prism.sides, cover.angle(prism.rotation + spin));
        frame.fill(
            &poly,
            linear_fill(
                Point::new(center.x - r, center.y - r),
                Point::new(center.x + r, center.y + r),
                palette.tone(prism.from, 0.46),
                palette.tone(prism.to, 0.16),
            ),
        );
        frame.stroke(
            &poly,
            Stroke::default()
                .with_color(palette.stroke_soft)
                .with_width(cover.stroke_width(1.0)),
        );
    }

    // Layer 2 (Near): coaxial orbital pair with two serenely gliding satellites.
    let near = parallax[2];
    let orbit_c = cover.pt(640.0 + jx * 0.2, 360.0 + jy * 0.2, near);
    let rot = cover.angle(-0.26 + (phase * TAU / 56.0).sin() * 0.03);

    let rx_inner = cover.len(420.0);
    let ry_inner = cover.len(180.0);
    frame.stroke(
        &ellipse_path(orbit_c, rx_inner, ry_inner, rot),
        Stroke::default()
            .with_color(palette.stroke_bright)
            .with_width(cover.stroke_width(1.4)),
    );
    frame.stroke(
        &ellipse_path(orbit_c, cover.len(520.0), cover.len(250.0), rot),
        Stroke::default()
            .with_color(palette.stroke_soft)
            .with_width(cover.stroke_width(0.95)),
    );

    let sat_theta = phase * TAU / 136.0 + p0;
    let sats = [
        (sat_theta, 11.0, palette.accent_c),
        (sat_theta + PI * 0.96, 8.5, palette.accent_a),
    ];
    for (theta, sz, color) in sats {
        let pos = ellipse_point(orbit_c, rx_inner, ry_inner, rot, theta);
        let d = diamond_path(pos, cover.len(sz), cover.len(sz * 1.25), rot);
        frame.fill(&d, palette.tone(color, 0.80));
    }
}

// ============================================================================
// 6. Concentric Rings — two serene ripple centers & slow-drifting arc halos
// ============================================================================

fn draw_concentric_rings<Renderer: geometry::Renderer>(
    frame: &mut Frame<Renderer>,
    size: Size,
    seed: u64,
    palette: &ScenePalette,
    phase: f32,
    parallax: LayerOffsets,
) {
    let mut rng = Rng::new(seed);
    let mirror = rng.flip();
    let cover = Cover::new(size, mirror);
    let jx = rng.range(-26.0, 26.0);
    let jy = rng.range(-18.0, 18.0);
    let p0 = rng.range(0.0, TAU);
    let p1 = rng.range(0.0, TAU);

    fill_backdrop(frame, size, palette.bg_top, palette.bg_bottom, -0.14);

    // Layer 0 (Far): two calm off-center concentric ripple clusters (3 wide rings each).
    let far = parallax[0];
    let c_tr = cover.pt(1020.0 + jx, 155.0 + jy, far);
    let c_bl = cover.pt(235.0 - jx, 585.0 - jy, far);
    let pulse_a = 1.0 + 0.025 * (phase * TAU / 38.0 + p0).sin();
    let pulse_b = 1.0 + 0.025 * (phase * TAU / 42.0 + p1).cos();

    for step in (0..3).rev() {
        let r = cover.len((150.0 + step as f32 * 115.0) * pulse_a);
        let alpha = 0.24 - step as f32 * 0.055;
        let col = if step % 2 == 0 {
            palette.accent_a
        } else {
            palette.accent_b
        };
        frame.fill(&Path::circle(c_tr, r), palette.tone(col, alpha));
    }

    for step in (0..3).rev() {
        let r = cover.len((130.0 + step as f32 * 110.0) * pulse_b);
        let alpha = 0.22 - step as f32 * 0.052;
        let col = if step % 2 == 0 {
            palette.accent_c
        } else {
            palette.accent_b
        };
        frame.fill(&Path::circle(c_bl, r), palette.tone(col, alpha));
    }

    // Layer 1 (Mid): two clean gradient crescent arcs echoing each cluster.
    let mid = parallax[1];
    let rot1 = (phase * TAU / 48.0 + p0).sin() * 0.12;
    let rot2 = (phase * TAU / 44.0 + p1).cos() * 0.12;

    let disc_a = cover.pt(1020.0 + jx, 155.0 + jy, mid);
    let half_a = annular_sector(
        disc_a,
        cover.len(125.0),
        cover.len(225.0),
        cover.angle(1.42 + rot1),
        cover.angle(3.75 + rot1),
    );
    frame.fill(
        &half_a,
        linear_fill(
            Point::new(disc_a.x - cover.len(220.0), disc_a.y - cover.len(140.0)),
            Point::new(disc_a.x + cover.len(120.0), disc_a.y + cover.len(220.0)),
            palette.tone(palette.accent_b, 0.48),
            palette.tone(palette.accent_a, 0.16),
        ),
    );

    let disc_b = cover.pt(235.0 - jx, 585.0 - jy, mid);
    let half_b = annular_sector(
        disc_b,
        cover.len(110.0),
        cover.len(205.0),
        cover.angle(-1.50 - rot2),
        cover.angle(0.85 - rot2),
    );
    frame.fill(
        &half_b,
        linear_fill(
            Point::new(disc_b.x - cover.len(120.0), disc_b.y - cover.len(210.0)),
            Point::new(disc_b.x + cover.len(210.0), disc_b.y + cover.len(140.0)),
            palette.tone(palette.accent_c, 0.46),
            palette.tone(palette.accent_b, 0.14),
        ),
    );

    // Layer 2 (Near): two slow-drifting open arc halos with calm orbital orbs.
    let near = parallax[2];
    let near_tr = cover.pt(1020.0 + jx, 155.0 + jy, near);
    let near_bl = cover.pt(235.0 - jx, 585.0 - jy, near);

    let orb1_a = phase * TAU / 140.0 + p0;
    let orb2_a = -phase * TAU / 132.0 + p1 + 0.7;

    let arcs = [
        (
            near_tr,
            cover.len(285.0),
            orb1_a,
            FRAC_PI_3 * 2.1,
            palette.stroke_bright,
            1.5,
        ),
        (
            near_bl,
            cover.len(265.0),
            orb2_a,
            FRAC_PI_3 * 2.2,
            palette.stroke_bright,
            1.4,
        ),
    ];

    for (center, radius, start, sweep, stroke_color, sw) in arcs {
        let arc_path = Path::new(|b| {
            b.arc(path::Arc {
                center,
                radius,
                start_angle: Radians(start),
                end_angle: Radians(start + sweep),
            });
        });
        frame.stroke(
            &arc_path,
            Stroke::default()
                .with_color(stroke_color)
                .with_width(cover.stroke_width(sw))
                .with_line_cap(canvas::LineCap::Round),
        );
    }

    let orb1 = Point::new(
        near_tr.x + orb1_a.cos() * cover.len(285.0),
        near_tr.y + orb1_a.sin() * cover.len(285.0),
    );
    frame.fill(
        &Path::circle(orb1, cover.len(7.5)),
        palette.tone(palette.accent_c, 0.82),
    );

    let orb2 = Point::new(
        near_bl.x + orb2_a.cos() * cover.len(265.0),
        near_bl.y + orb2_a.sin() * cover.len(265.0),
    );
    frame.fill(
        &Path::circle(orb2, cover.len(7.0)),
        palette.tone(palette.accent_a, 0.82),
    );
}
