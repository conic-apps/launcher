// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The window colour, the user's two background picture slots and the dim over
//! them.
//!
//! The slots cross-fade; [`BackgroundData`] carries the alphas, pictures, dim and
//! parallax the view draws, while the clock lives in
//! [`crate::services::background`]. A change lands over [`FADE_MS`] with
//! [`ease_in_out`]; two changes inside [`BURST_MS`] are one gesture, and a change
//! after a fade's midpoint waits for [`DEBOUNCE_MS`].
//!
//! The stack sits in a wrapper scaled by [`BACKGROUND_SCALE`] and shifted by the
//! pointer parallax, hiding the edge while it moves and while the shell shifts the
//! screen for open edge overlays. The pointer moves it up to [`MAX_OFFSET`] logical
//! pixels, eased over [`PARALLAX_EASE_SECS`]; open edge overlays push the screen by
//! [`OVERLAY_OFFSET_RATIO`] of their width, damped over
//! [`OVERLAY_OFFSET_HALF_TIME_MS`] per halving. A picture is decoded at no more
//! than [`IMAGE_MAX_EDGE`] on its longest edge.
//!
//! iced cannot advance an animation from a `view`, so the caller drives the fade
//! and parallax by writing new alphas or offsets; iced repaints on state change.

use std::time::{Duration, Instant};

use crate::graphics::Tokens;
use crate::graphics::geometric_background::{
    GeometricSpec, ScenePalette, draw_scene, layer_offsets,
};
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::widget::canvas;
use iced::widget::image::Handle;
use iced::widget::{container, image as image_widget, stack};
use iced::{
    ContentFit, Element, Event, Length, Rectangle, Size, Theme, Transformation, Vector, mouse,
    window,
};

/// How long a cross-fade takes.
pub(crate) const FADE_MS: f32 = 400.0;

/// Two changes inside this window are one gesture.
pub(crate) const BURST_MS: u64 = 500;

/// How long a burst waits before the fade it armed starts.
pub(crate) const DEBOUNCE_MS: u64 = 200;

/// The longest edge a picture is kept at, which bounds what an 8K wallpaper costs.
pub(crate) const IMAGE_MAX_EDGE: u32 = 2560;

/// How far the parallax moves the picture, in logical pixels.
pub(crate) const MAX_OFFSET: f32 = 4.0;

/// The parallax time constant, in seconds: every change eases, so a pointer
/// flicking in and out moves the picture a little rather than flashing.
pub(crate) const PARALLAX_EASE_SECS: f32 = 0.035;

/// Slightly silkier ease for the three-layer geometric depth parallax.
pub(crate) const GEOMETRIC_PARALLAX_EASE_SECS: f32 = 0.055;

/// Duration of the macOS-style smooth deceleration / acceleration ramp when
/// pausing or resuming the default geometric background's ambient motion.
pub(crate) const MOTION_RAMP_SECS: f32 = 1.1;

/// Global ambient motion speed multiplier so presets drift gently over ~45–90s
/// cycles without distracting from foreground content.
pub(crate) const AMBIENT_TIME_SCALE: f32 = 0.45;

/// How the default geometric background should advance its ambient motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MotionMode {
    /// Smoothly accelerate toward cruise speed (`1.0`) and keep advancing.
    #[default]
    Active,
    /// Smoothly decelerate to `0.0`, then stop requesting redraws.
    SmoothPause,
    /// Stop immediately without ramping (minimized or fully covered).
    ImmediatePause,
}

/// Combined coverage of the two custom image slots (`0.0..=1.0`).
///
/// Used both to fade a solid `tokens.base` veil behind custom images (so even a
/// translucent PNG never clashes with geometric shapes beneath) and to pause
/// the geometric layer once a custom picture covers the window.
pub(crate) fn custom_cover_alpha(alpha_a: f32, alpha_b: f32) -> f32 {
    let a = alpha_a.clamp(0.0, 1.0);
    let b = alpha_b.clamp(0.0, 1.0);
    (1.0 - (1.0 - a) * (1.0 - b)).clamp(0.0, 1.0)
}

/// Advances `(speed_ramp, phase_secs)` over `dt` seconds according to `mode`,
/// returning `(next_speed_ramp, next_phase_secs, still_moving)`.
///
/// Phase advances at `ease_in_out(speed_ramp)` so pausing decelerates with zero
/// jerk and feathers to a stop like macOS dynamic wallpapers.
pub(crate) fn step_ambient_motion(
    speed_ramp: f32,
    phase_secs: f32,
    mode: MotionMode,
    dt: f32,
) -> (f32, f32, bool) {
    let dt = dt.clamp(0.0, 0.1);
    let s = speed_ramp.clamp(0.0, 1.0);

    match mode {
        MotionMode::ImmediatePause => (0.0, phase_secs, false),
        MotionMode::SmoothPause => {
            if s <= 0.001 {
                (0.0, phase_secs, false)
            } else {
                let next_s = (s - dt / MOTION_RAMP_SECS).max(0.0);
                let vel = ease_in_out(next_s) * AMBIENT_TIME_SCALE;
                let next_phase = phase_secs + dt * vel;
                if next_s <= 0.001 {
                    (0.0, next_phase, false)
                } else {
                    (next_s, next_phase, true)
                }
            }
        }
        MotionMode::Active => {
            let next_s = (s + dt / MOTION_RAMP_SECS).min(1.0);
            let vel = ease_in_out(next_s) * AMBIENT_TIME_SCALE;
            let next_phase = phase_secs + dt * vel;
            (next_s, next_phase, true)
        }
    }
}

/// Normalized pointer position in `-1..=1` for layered geometric parallax.
pub(crate) fn normalized_parallax_target(
    pointer: Option<(f32, f32)>,
    size: (f32, f32),
    enabled: bool,
) -> (f32, f32) {
    if !enabled || size.0 <= 0.0 || size.1 <= 0.0 {
        return (0.0, 0.0);
    }

    let Some((x, y)) = pointer else {
        return (0.0, 0.0);
    };

    (
        ((x / size.0) * 2.0 - 1.0).clamp(-1.0, 1.0),
        ((y / size.1) * 2.0 - 1.0).clamp(-1.0, 1.0),
    )
}

/// How far an open edge overlay pushes the screen, as a share of the overlay's
/// width.
pub(crate) const OVERLAY_OFFSET_RATIO: f32 = 0.05;

/// The edge-overlay offset's damping half-life in milliseconds: every 100ms
/// covers half the remaining distance.
pub(crate) const OVERLAY_OFFSET_HALF_TIME_MS: f32 = 100.0;

/// The clock a fade and the parallax advance on. Faster than any display, so the
/// steps come from real elapsed time rather than the interval.
pub(crate) const TICK: Duration = Duration::from_millis(8);

/// Whether a picture hides what is behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Alpha {
    /// Fully opaque.
    Opaque,
    /// Has transparent pixels.
    Translucent,
    /// Not decoded yet, which is treated as translucent rather than assumed.
    #[default]
    Unknown,
}

/// The horizontal offset the open edge overlays ask for: the settings drawer on
/// the left and the notification centre on the right, each by a share of its
/// width.
pub(crate) fn overlay_offset_target(
    settings_open: bool,
    notifications_open: bool,
    window_width: f32,
) -> f32 {
    let mut adjust = 0.0;

    if settings_open {
        adjust += crate::overlays::settings::drawer_width(window_width) * OVERLAY_OFFSET_RATIO;
    }

    if notifications_open {
        adjust -= crate::overlays::notifications::PANEL_WIDTH * OVERLAY_OFFSET_RATIO;
    }

    adjust
}

/// Damps `current` toward `target`: every [`OVERLAY_OFFSET_HALF_TIME_MS`] covers
/// half the remaining distance.
pub(crate) fn damp_continuously(current: f32, target: f32, elapsed_ms: f32) -> f32 {
    if elapsed_ms <= 0.0 {
        return current;
    }

    let exponent = elapsed_ms / OVERLAY_OFFSET_HALF_TIME_MS;
    current + (target - current) * (1.0 - 0.5f32.powf(exponent))
}

/// The offset the pointer asks for: the window's own normalised to -1..1, scaled by
/// [`MAX_OFFSET`]. Disabled, outside, or with no size it is the centre.
pub(crate) fn parallax_target(
    pointer: Option<(f32, f32)>,
    size: (f32, f32),
    enabled: bool,
) -> (f32, f32) {
    if !enabled || size.0 <= 0.0 || size.1 <= 0.0 {
        return (0.0, 0.0);
    }

    let Some((x, y)) = pointer else {
        return (0.0, 0.0);
    };

    let normalized_x = (x / size.0) * 2.0 - 1.0;
    let normalized_y = (y / size.1) * 2.0 - 1.0;

    (
        normalized_x.clamp(-1.0, 1.0) * MAX_OFFSET,
        normalized_y.clamp(-1.0, 1.0) * MAX_OFFSET,
    )
}

/// Smoothstep easing, `t²(3-2t)`.
pub(crate) fn ease_in_out(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Decodes `bytes` at no more than [`IMAGE_MAX_EDGE`] on its longest edge, and
/// reports whether any pixel is transparent.
pub(crate) fn decode_picture(bytes: &[u8]) -> Result<(Handle, Alpha), String> {
    let image = image::load_from_memory(bytes).map_err(|error| error.to_string())?;
    let (width, height) = (image.width(), image.height());

    let scaled = if width.max(height) > IMAGE_MAX_EDGE {
        let ratio = IMAGE_MAX_EDGE as f32 / width.max(height) as f32;
        // The fast integer box down-scale: a triangle filter is smoother, much
        // slower, and invisible at `ContentFit::Cover`.
        image.thumbnail_exact(
            ((width as f32 * ratio) as u32).max(1),
            ((height as f32 * ratio) as u32).max(1),
        )
    } else {
        image
    };
    let scaled = scaled.into_rgba8();
    let alpha = if scaled.pixels().any(|pixel| pixel.0[3] < 250) {
        Alpha::Translucent
    } else {
        Alpha::Opaque
    };

    Ok((
        Handle::from_rgba(scaled.width(), scaled.height(), scaled.as_raw().clone()),
        alpha,
    ))
}

/// The wrapper scale: pictures are drawn larger than the window so the parallax
/// can move inside the spill and a shifted screen still covers the window.
pub const BACKGROUND_SCALE: f32 = 1.12;

/// The two pictures, the alphas eased for them, the dim over them, and the
/// default procedural geometric background's state.
#[derive(Debug, Clone, Default)]
pub struct BackgroundData {
    /// The picture in the slot a transition leaves.
    pub custom_a: Option<iced::widget::image::Handle>,
    /// The picture the transition arrives in.
    pub custom_b: Option<iced::widget::image::Handle>,
    /// The opacity of `custom_a`.
    pub custom_a_alpha: f32,
    /// The opacity of `custom_b`.
    pub custom_b_alpha: f32,
    /// The black layer over both, composited from each picture's own darkness
    /// weighted by how much of the window it covers.
    pub dim_alpha: f32,
    /// Whether pointer parallax is enabled for the background.
    pub parallax_enabled: bool,
    /// The per-launch default geometric wallpaper preset and variation seed.
    pub geometric: GeometricSpec,
    /// How the default geometric background should advance ambient motion.
    pub motion_mode: MotionMode,
}

/// The background layer.
pub struct WindowBackground<'a> {
    tokens: Tokens,
    data: BackgroundData,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> WindowBackground<'a> {
    /// The layer for `data`, over the geometric default background or window
    /// colour `tokens` carries.
    pub fn new(tokens: Tokens, data: BackgroundData) -> Self {
        Self {
            tokens,
            data,
            _marker: std::marker::PhantomData,
        }
    }

    /// The geometric default layer, custom-image base veil, two picture slots,
    /// and dim, inside the scaled wrapper the parallax moves.
    pub fn view(self) -> Element<'a, ()> {
        let has_picture = self.data.custom_a.is_some() || self.data.custom_b.is_some();
        let custom_cover = custom_cover_alpha(self.data.custom_a_alpha, self.data.custom_b_alpha);
        let geometric_hidden = custom_cover >= 0.999;

        // `stack!` shrinks unless told otherwise, and a shrinking stack clamps its
        // layers to the base layer's intrinsic size: a `Fill` picture would have
        // none. Each layer covers the window.
        let mut layers = stack![].width(Length::Fill).height(Length::Fill);

        // Keep `GeometricBackground` mounted in slot 0 so its animation phase,
        // palette transition state, and geometry cache survive transient custom
        // image previews and fade-outs cleanly.
        let target_palette =
            ScenePalette::from_tokens(self.tokens, self.data.geometric.palette_variant);
        layers = layers.push(Element::new(GeometricBackground {
            spec: self.data.geometric,
            target_palette,
            transitions_enabled: self.tokens.transitions_enabled,
            transitions_duration: self.tokens.transitions_duration,
            motion_mode: self.data.motion_mode,
            parallax_enabled: self.data.parallax_enabled && !has_picture,
            hidden: geometric_hidden,
        }));

        // Any custom/instance picture (even a translucent PNG) sits over a
        // solid `tokens.base` veil rather than directly on top of the geometric
        // shapes, fading smoothly during 400ms transitions.
        if custom_cover > 0.001 {
            let base = self.tokens.base;
            layers = layers.push(
                container(iced::widget::Space::new())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| container::Style {
                        background: Some(
                            iced::Color {
                                a: custom_cover,
                                ..base
                            }
                            .into(),
                        ),
                        ..container::Style::default()
                    }),
            );
        }

        if let Some(picture) = self.data.custom_a.clone() {
            layers = layers.push(
                container(
                    image_widget(picture)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .content_fit(ContentFit::Cover)
                        .opacity(self.data.custom_a_alpha),
                )
                .width(Length::Fill)
                .height(Length::Fill),
            );
        }

        if let Some(picture) = self.data.custom_b.clone() {
            layers = layers.push(
                container(
                    image_widget(picture)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .content_fit(ContentFit::Cover)
                        .opacity(self.data.custom_b_alpha),
                )
                .width(Length::Fill)
                .height(Length::Fill),
            );
        }

        layers = layers.push(
            container(iced::widget::Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(
                        iced::Color {
                            a: self.data.dim_alpha,
                            ..iced::Color::BLACK
                        }
                        .into(),
                    ),
                    ..container::Style::default()
                }),
        );

        // The extra spill from the scale covers both the edge overlays' push
        // and the geometric near-layer parallax; custom images still use
        // `ParallaxBackground`'s single-layer shift when present.
        let content: Element<'a, ()> = container(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(self.tokens.base.into()),
                ..container::Style::default()
            })
            .into();

        Element::new(ParallaxBackground {
            content,
            scale: BACKGROUND_SCALE,
            enabled: self.data.parallax_enabled && has_picture,
        })
    }
}

struct GeometricState {
    spec: GeometricSpec,
    current_palette: ScenePalette,
    from_palette: ScenePalette,
    target_palette: ScenePalette,
    palette_started: Option<Instant>,
    speed_ramp: f32,
    phase_secs: f32,
    pointer: Option<(f32, f32)>,
    norm_offset: (f32, f32),
    last_tick: Instant,
    animating: bool,
    cache: canvas::Cache<iced::Renderer>,
}

struct GeometricBackground {
    spec: GeometricSpec,
    target_palette: ScenePalette,
    transitions_enabled: bool,
    transitions_duration: Duration,
    motion_mode: MotionMode,
    parallax_enabled: bool,
    hidden: bool,
}

impl GeometricBackground {
    fn sync_targets(&self, state: &mut GeometricState, now: Instant) -> bool {
        let mut dirty = false;

        if state.spec != self.spec {
            state.spec = self.spec;
            dirty = true;
        }

        if state.target_palette != self.target_palette {
            state.target_palette = self.target_palette;
            if self.transitions_enabled && !self.transitions_duration.is_zero() && !self.hidden {
                state.from_palette = state.current_palette;
                state.palette_started = Some(now);
            } else {
                state.from_palette = self.target_palette;
                state.current_palette = self.target_palette;
                state.palette_started = None;
            }
            dirty = true;
        }

        if self.motion_mode == MotionMode::ImmediatePause && state.speed_ramp > 0.0 {
            state.speed_ramp = 0.0;
        }

        dirty
    }

    fn wants_redraw(&self, state: &GeometricState, bounds: Rectangle) -> bool {
        if self.hidden {
            return false;
        }

        let motion_active = match self.motion_mode {
            MotionMode::Active => true,
            MotionMode::SmoothPause => state.speed_ramp > 0.001,
            MotionMode::ImmediatePause => false,
        };

        let palette_active = state.palette_started.is_some();

        let target_norm = normalized_parallax_target(
            state.pointer,
            (bounds.width, bounds.height),
            self.parallax_enabled,
        );
        let parallax_active = (target_norm.0 - state.norm_offset.0).abs() > 0.001
            || (target_norm.1 - state.norm_offset.1).abs() > 0.001;

        motion_active || palette_active || parallax_active
    }
}

impl Widget<(), Theme, iced::Renderer> for GeometricBackground {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<GeometricState>()
    }

    fn state(&self) -> tree::State {
        let initial_speed = if self.motion_mode == MotionMode::Active && !self.hidden {
            1.0
        } else {
            0.0
        };
        tree::State::new(GeometricState {
            spec: self.spec,
            current_palette: self.target_palette,
            from_palette: self.target_palette,
            target_palette: self.target_palette,
            palette_started: None,
            speed_ramp: initial_speed,
            phase_secs: 0.0,
            pointer: None,
            norm_offset: (0.0, 0.0),
            last_tick: Instant::now(),
            animating: initial_speed > 0.0,
            cache: canvas::Cache::new(),
        })
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, ()>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<GeometricState>();

        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let next = Some((position.x - bounds.x, position.y - bounds.y));
                if state.pointer != next {
                    state.pointer = next;
                    if self.parallax_enabled && !self.hidden {
                        if !state.animating {
                            state.last_tick = Instant::now();
                            state.animating = true;
                        }
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                if state.pointer.take().is_some()
                    && !self.hidden
                    && (self.parallax_enabled
                        || state.norm_offset.0.abs() > 0.001
                        || state.norm_offset.1.abs() > 0.001)
                {
                    if !state.animating {
                        state.last_tick = Instant::now();
                        state.animating = true;
                    }
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let mut changed = self.sync_targets(state, *now);

                if self.hidden {
                    state.animating = false;
                    return;
                }

                let dt = if state.animating {
                    now.saturating_duration_since(state.last_tick).as_secs_f32()
                } else {
                    0.0
                };
                state.last_tick = *now;

                // 1. Ambient motion with macOS-style smooth speed ramp.
                let (next_speed, next_phase, motion_running) =
                    step_ambient_motion(state.speed_ramp, state.phase_secs, self.motion_mode, dt);
                if (next_phase - state.phase_secs).abs() > 1e-6
                    || (next_speed - state.speed_ramp).abs() > 1e-6
                {
                    state.speed_ramp = next_speed;
                    state.phase_secs = next_phase;
                    changed = true;
                }

                // 2. Smooth 300ms theme palette interpolation.
                let mut palette_running = false;
                if let Some(started) = state.palette_started {
                    let duration = self.transitions_duration.as_secs_f32().max(0.001);
                    let progress = (now.saturating_duration_since(started).as_secs_f32()
                        / duration)
                        .clamp(0.0, 1.0);
                    let eased = ease_in_out(progress);
                    state.current_palette = state.from_palette.lerp(&state.target_palette, eased);
                    changed = true;

                    if progress >= 1.0 {
                        state.current_palette = state.target_palette;
                        state.palette_started = None;
                    } else {
                        palette_running = true;
                    }
                }

                // 3. Eased three-layer pointer parallax.
                let target_norm = normalized_parallax_target(
                    state.pointer,
                    (bounds.width, bounds.height),
                    self.parallax_enabled,
                );
                let dx = target_norm.0 - state.norm_offset.0;
                let dy = target_norm.1 - state.norm_offset.1;
                let mut parallax_running = false;

                if dx.abs() <= 0.001 && dy.abs() <= 0.001 {
                    if state.norm_offset != target_norm {
                        state.norm_offset = target_norm;
                        changed = true;
                    }
                } else {
                    let k = if dt > 0.0 {
                        1.0 - (-dt / GEOMETRIC_PARALLAX_EASE_SECS).exp()
                    } else {
                        0.0
                    };
                    let next = (state.norm_offset.0 + dx * k, state.norm_offset.1 + dy * k);
                    if (target_norm.0 - next.0).abs() <= 0.001
                        && (target_norm.1 - next.1).abs() <= 0.001
                    {
                        state.norm_offset = target_norm;
                    } else {
                        state.norm_offset = next;
                        parallax_running = true;
                    }
                    changed = true;
                }

                if changed {
                    state.cache.clear();
                }

                let keep_going = motion_running || palette_running || parallax_running;
                state.animating = keep_going;
                if keep_going {
                    shell.request_redraw();
                }
            }
            _ => {
                let now = Instant::now();
                if self.sync_targets(state, now) {
                    state.cache.clear();
                }
                if !state.animating && self.wants_redraw(state, bounds) {
                    state.last_tick = now;
                    state.animating = true;
                    shell.request_redraw();
                }
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        if self.hidden {
            return;
        }

        let bounds = layout.bounds();
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }

        let state = tree.state.downcast_ref::<GeometricState>();
        let offsets = layer_offsets(state.norm_offset);
        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            draw_scene(
                frame,
                bounds.size(),
                state.spec,
                &state.current_palette,
                state.phase_secs,
                offsets,
            );
        });

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

struct ParallaxState {
    pointer: Option<(f32, f32)>,
    offset: (f32, f32),
    last_tick: Instant,
    animating: bool,
}

impl Default for ParallaxState {
    fn default() -> Self {
        Self {
            pointer: None,
            offset: (0.0, 0.0),
            last_tick: Instant::now(),
            animating: false,
        }
    }
}

struct ParallaxBackground<'a> {
    content: Element<'a, ()>,
    scale: f32,
    enabled: bool,
}

impl Widget<(), Theme, iced::Renderer> for ParallaxBackground<'_> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ParallaxState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ParallaxState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, ()>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<ParallaxState>();

        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let next = Some((position.x - bounds.x, position.y - bounds.y));
                if state.pointer != next {
                    state.pointer = next;
                    if self.enabled {
                        if !state.animating {
                            state.last_tick = Instant::now();
                            state.animating = true;
                        }
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                if state.pointer.take().is_some()
                    && (self.enabled || state.offset.0.abs() > 0.01 || state.offset.1.abs() > 0.01)
                {
                    if !state.animating {
                        state.last_tick = Instant::now();
                        state.animating = true;
                    }
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target =
                    parallax_target(state.pointer, (bounds.width, bounds.height), self.enabled);
                let dx = target.0 - state.offset.0;
                let dy = target.1 - state.offset.1;

                if dx.abs() <= 0.01 && dy.abs() <= 0.01 {
                    state.offset = target;
                    state.animating = false;
                } else {
                    let dt = if state.animating {
                        now.saturating_duration_since(state.last_tick).as_secs_f32()
                    } else {
                        0.0
                    };
                    state.last_tick = *now;
                    state.animating = true;
                    let k = 1.0 - (-dt / PARALLAX_EASE_SECS).exp();
                    let next = (state.offset.0 + dx * k, state.offset.1 + dy * k);
                    if (target.0 - next.0).abs() <= 0.01 && (target.1 - next.1).abs() <= 0.01 {
                        state.offset = target;
                        state.animating = false;
                    } else {
                        state.offset = next;
                        shell.request_redraw();
                    }
                }
            }
            _ => {}
        }

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<ParallaxState>();
        let bounds = layout.bounds();
        let center = bounds.center();
        let (shift_x, shift_y) = state.offset;

        let transformation = Transformation::translate(center.x + shift_x, center.y + shift_y)
            * Transformation::scale(self.scale)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, (), Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// Shifts `content` horizontally toward `target_x` using continuous damping
/// (`OVERLAY_OFFSET_HALF_TIME_MS` per halving), advancing on `RedrawRequested`
/// without timer messages or `App::view` rebuilds.
pub fn screen_shift<'a, Message: 'a>(
    content: Element<'a, Message>,
    target_x: f32,
) -> Element<'a, Message> {
    Element::new(DampedShift { content, target_x })
}

struct DampedShiftState {
    current: f32,
    last_tick: Instant,
    animating: bool,
}

struct DampedShift<'a, Message> {
    content: Element<'a, Message>,
    target_x: f32,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for DampedShift<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<DampedShiftState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(DampedShiftState {
            current: self.target_x,
            last_tick: Instant::now(),
            animating: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let shift = {
            let state = tree.state.downcast_mut::<DampedShiftState>();

            if let Event::Window(window::Event::RedrawRequested(now)) = event {
                if (self.target_x - state.current).abs() <= 0.01 {
                    state.current = self.target_x;
                    state.animating = false;
                } else {
                    let elapsed_ms = if state.animating {
                        now.saturating_duration_since(state.last_tick).as_secs_f32() * 1000.0
                    } else {
                        0.0
                    };
                    state.last_tick = *now;
                    state.animating = true;
                    let next = damp_continuously(state.current, self.target_x, elapsed_ms);
                    if (next - self.target_x).abs() <= 0.01 {
                        state.current = self.target_x;
                        state.animating = false;
                    } else {
                        state.current = next;
                        shell.request_redraw();
                    }
                }
            } else if !state.animating && (self.target_x - state.current).abs() > 0.01 {
                state.last_tick = Instant::now();
                state.animating = true;
                shell.request_redraw();
            }

            state.current
        };

        let offset = Vector::new(shift, 0.0);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor - offset,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let shift = tree.state.downcast_ref::<DampedShiftState>().current;
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor - Vector::new(shift, 0.0),
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let shift = tree.state.downcast_ref::<DampedShiftState>().current;
        let offset = Vector::new(shift, 0.0);
        let bounds = layout.bounds();

        renderer.with_layer(bounds, |renderer| {
            renderer.with_translation(offset, |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    layout,
                    cursor - offset,
                    viewport,
                );
            });
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let shift = tree.state.downcast_ref::<DampedShiftState>().current;
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation + Vector::new(shift, 0.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MOTION_RAMP_SECS, MotionMode, OVERLAY_OFFSET_RATIO, custom_cover_alpha, damp_continuously,
        normalized_parallax_target, overlay_offset_target, parallax_target, step_ambient_motion,
    };

    #[test]
    fn the_parallax_is_the_pointer_normalised_to_four_pixels() {
        assert_eq!(
            parallax_target(Some((50.0, 50.0)), (100.0, 100.0), true),
            (0.0, 0.0)
        );
        assert_eq!(
            parallax_target(Some((100.0, 100.0)), (100.0, 100.0), true),
            (4.0, 4.0)
        );
        assert_eq!(
            parallax_target(Some((100.0, 100.0)), (100.0, 100.0), false),
            (0.0, 0.0)
        );
        assert_eq!(parallax_target(None, (100.0, 100.0), true), (0.0, 0.0));
    }

    #[test]
    fn the_edge_overlays_push_the_screen_apart() {
        let settings_width = crate::overlays::settings::drawer_width(840.0) * OVERLAY_OFFSET_RATIO;
        let notifications_width =
            crate::overlays::notifications::PANEL_WIDTH * OVERLAY_OFFSET_RATIO;

        assert_eq!(overlay_offset_target(false, false, 840.0), 0.0);
        assert_eq!(overlay_offset_target(true, false, 840.0), settings_width);
        assert_eq!(
            overlay_offset_target(false, true, 840.0),
            -notifications_width
        );
        assert_eq!(
            overlay_offset_target(true, true, 840.0),
            settings_width - notifications_width
        );
    }

    #[test]
    fn the_overlay_offset_damps_continuously() {
        assert_eq!(damp_continuously(10.0, 30.0, 0.0), 10.0);

        let midway = damp_continuously(0.0, 30.0, 16.0);
        assert!(midway > 0.0 && midway < 15.0);

        let half = damp_continuously(0.0, 30.0, 100.0);
        assert!((half - 15.0).abs() < 1e-3);

        let settled = damp_continuously(0.0, 30.0, 1200.0);
        assert!((settled - 30.0).abs() < 0.01);
    }

    #[test]
    fn custom_cover_alpha_combines_two_slots() {
        assert_eq!(custom_cover_alpha(0.0, 0.0), 0.0);
        assert!((custom_cover_alpha(0.5, 0.5) - 0.75).abs() < 1e-5);
        assert_eq!(custom_cover_alpha(1.0, 0.0), 1.0);
        assert_eq!(custom_cover_alpha(0.2, 1.0), 1.0);
    }

    #[test]
    fn smooth_pause_decelerates_gradually_and_stops_cleanly() {
        let mut speed = 1.0;
        let mut phase = 0.0;
        let mut moving = true;
        let mut steps = 0;

        // First few steps still advance phase smoothly while slowing down.
        let (s1, p1, m1) = step_ambient_motion(speed, phase, MotionMode::SmoothPause, 0.05);
        assert!(m1);
        assert!(s1 < 1.0 && s1 > 0.9);
        assert!(p1 > phase);

        // Stepping through the ramp duration settles to full rest.
        while moving && steps < 200 {
            (speed, phase, moving) =
                step_ambient_motion(speed, phase, MotionMode::SmoothPause, 0.016);
            steps += 1;
        }

        assert!(!moving);
        assert_eq!(speed, 0.0);
        assert!(steps as f32 * 0.016 >= MOTION_RAMP_SECS * 0.95);

        // Once stopped, further ticks advance neither speed nor phase.
        let (s_rest, p_rest, m_rest) =
            step_ambient_motion(speed, phase, MotionMode::SmoothPause, 0.016);
        assert!(!m_rest);
        assert_eq!(s_rest, 0.0);
        assert_eq!(p_rest, phase);
    }

    #[test]
    fn active_mode_accelerates_smoothly_from_rest_and_immediate_pause_stops_at_once() {
        let (s1, p1, m1) = step_ambient_motion(0.0, 2.0, MotionMode::Active, 0.05);
        assert!(m1);
        assert!(s1 > 0.0 && s1 < 0.1);
        assert!(p1 > 2.0);

        let (s_imm, p_imm, m_imm) = step_ambient_motion(0.8, p1, MotionMode::ImmediatePause, 0.05);
        assert!(!m_imm);
        assert_eq!(s_imm, 0.0);
        assert_eq!(p_imm, p1);
    }

    #[test]
    fn normalized_parallax_target_maps_window_edges_to_unit_range() {
        assert_eq!(
            normalized_parallax_target(Some((50.0, 50.0)), (100.0, 100.0), true),
            (0.0, 0.0)
        );
        assert_eq!(
            normalized_parallax_target(Some((100.0, 0.0)), (100.0, 100.0), true),
            (1.0, -1.0)
        );
        assert_eq!(
            normalized_parallax_target(Some((100.0, 0.0)), (100.0, 100.0), false),
            (0.0, 0.0)
        );
    }
}
