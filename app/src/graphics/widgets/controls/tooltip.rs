// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The trigger and animated overlay for the generic pointer tooltip.
//!
//! Wrap any control in [`TooltipArea`] and give it a label; the panel is drawn
//! as an iced overlay at the window level so clipping containers never cut it
//! off.
//!
//! Motion is inspired by osu!'s `OsuTooltipContainer`, backed by a single shared
//! tooltip state across all controls:
//!
//! - **Fade in:** 150ms `OutQuint` (`1 - (1 - t)^5`).
//! - **Fade out:** 300ms linger delay followed by 150ms `OutQuint`.
//! - **Cross-control morphing:** moving to another control while the tooltip is
//!   still visible (hovering, lingering, or fading out) transfers ownership
//!   immediately, reverses any fade-out, replaces the label, glides to the new
//!   pointer position (~50ms), and smoothly morphs the panel size (`250ms`
//!   `OutQuint`, matching osu!'s `AutoSizeDuration`).
//! - **Cursor follow:** snaps immediately when appearing from hidden, then
//!   smoothly interpolates toward the pointer while visible.

use std::borrow::Cow;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::text::{Alignment, LineHeight, Paragraph as _, Shaping, Text, Wrapping};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::widget::tooltip;
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow, Size,
    Theme, Vector, mouse, touch, window,
};

use crate::graphics::theme::Tokens;

/// How long the pointer must rest before the panel appears from hidden.
const HOVER_DELAY: Duration = Duration::from_millis(400);

/// Fade-in duration.
const FADE_IN_DURATION: Duration = Duration::from_millis(150);

/// Linger delay before fading out.
const FADE_OUT_DELAY: Duration = Duration::from_millis(300);

/// Fade-out duration.
const FADE_OUT_DURATION: Duration = Duration::from_millis(150);

/// Panel size morph duration when content changes while visible (matching osu!'s
/// `AutoSizeDuration = 250`).
const SIZE_MORPH_DURATION: Duration = Duration::from_millis(250);

/// Exponential smoothing time constant (seconds) for cursor follow (~50ms settle).
const FOLLOW_TAU: f32 = 0.016;

/// Bounds on the frame delta used for cursor follow smoothing.
const FRAME_MIN: f32 = 0.004;
const FRAME_MAX: f32 = 0.05;

/// Distance (px) below which the smoothed position snaps to the target.
const POSITION_EPSILON: f32 = 0.25;

/// Opacity below which the tooltip is treated as hidden.
const ALPHA_EPSILON: f32 = 0.002;

/// Quintic ease-out (`1 - (1 - t)^5`), matching osu!'s `Easing.OutQuint`.
const OUT_QUINT: Easing = Easing::Custom(out_quint);

/// The panel's horizontal and vertical padding.
const PANEL_PADDING_H: f32 = 10.0;
const PANEL_PADDING_V: f32 = 7.0;

/// The panel's corner radius.
const PANEL_RADIUS: f32 = 8.0;

/// The panel background's resting alpha.
const PANEL_ALPHA: f32 = 0.8;

/// The panel shadow color and blur.
const PANEL_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x59 as f32 / 255.0);
const PANEL_SHADOW_BLUR: f32 = 12.0;

/// The label font size and line height factor.
const PANEL_FONT_SIZE: f32 = 12.0;
const PANEL_LINE_FACTOR: f32 = 1.3;

/// Default pointer-to-panel offsets when following the cursor.
const OFFSET_X: f32 = 14.0;
const OFFSET_Y: f32 = 20.0;

/// Gap used for non-cursor positions (`Top`, `Bottom`, `Left`, `Right`).
const EDGE_GAP: f32 = 8.0;

/// Minimum distance kept from the window edges.
const EDGE_MARGIN: f32 = 8.0;

static NEXT_OWNER_ID: AtomicU64 = AtomicU64::new(1);

fn global_state() -> &'static Mutex<GlobalTooltipState> {
    static STATE: OnceLock<Mutex<GlobalTooltipState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(GlobalTooltipState::new()))
}

#[derive(Debug)]
struct GlobalTooltipState {
    owner: Option<u64>,
    text: String,
    alpha: Animation<f32>,
    alpha_target: f32,
    alpha_at: f32,
    hovered_at: Option<Instant>,
    effective_delay: Duration,
    leave_at: Option<Instant>,
    want_shown: bool,
    /// Last known pointer position in window (logical) coordinates, shared
    /// across all widgets so scroll translations never perturb the tooltip.
    last_window_cursor: Option<Point>,
    target_pos: Option<Point>,
    displayed_pos: Option<Point>,
    instant_movement: bool,
    width_anim: Animation<f32>,
    height_anim: Animation<f32>,
    target_size: Option<Size>,
    displayed_size: Option<Size>,
    instant_size: bool,
    pending_size_measure: bool,
    last_tick: Option<Instant>,
    last_owner_activity: Option<Instant>,
}

impl GlobalTooltipState {
    fn new() -> Self {
        Self {
            owner: None,
            text: String::new(),
            alpha: Animation::new(0.0)
                .duration(FADE_IN_DURATION)
                .easing(OUT_QUINT),
            alpha_target: 0.0,
            alpha_at: 0.0,
            hovered_at: None,
            effective_delay: HOVER_DELAY,
            leave_at: None,
            want_shown: false,
            last_window_cursor: None,
            target_pos: None,
            displayed_pos: None,
            instant_movement: true,
            width_anim: Animation::new(0.0)
                .duration(SIZE_MORPH_DURATION)
                .easing(OUT_QUINT),
            height_anim: Animation::new(0.0)
                .duration(SIZE_MORPH_DURATION)
                .easing(OUT_QUINT),
            target_size: None,
            displayed_size: None,
            instant_size: true,
            pending_size_measure: false,
            last_tick: None,
            last_owner_activity: None,
        }
    }

    fn reset_hidden(&mut self) {
        self.owner = None;
        self.hovered_at = None;
        self.leave_at = None;
        self.want_shown = false;
        self.alpha_target = 0.0;
        self.alpha_at = 0.0;
        self.alpha = Animation::new(0.0)
            .duration(FADE_IN_DURATION)
            .easing(OUT_QUINT);
        self.instant_movement = true;
        self.instant_size = true;
        self.pending_size_measure = false;
        self.target_size = None;
        self.displayed_size = None;
        self.last_tick = None;
        self.last_owner_activity = None;
    }

    fn is_visible(&self) -> bool {
        self.alpha_at > ALPHA_EPSILON
    }

    fn aim_alpha(&mut self, target: f32, duration: Duration, now: Instant) {
        if (target - self.alpha_target).abs() <= f32::EPSILON {
            return;
        }

        if target > 0.0 && !self.is_visible() {
            self.instant_movement = true;
            self.instant_size = true;
            if let Some(pos) = self.target_pos {
                self.displayed_pos = Some(pos);
            }
        }

        let current = self.alpha.interpolate_with(|a| a, now).clamp(0.0, 1.0);
        let mut next = Animation::new(current).duration(duration).easing(OUT_QUINT);
        next.go_mut(target, now);
        self.alpha = next;
        self.alpha_target = target;
        self.alpha_at = current;
        self.last_tick = Some(now);
    }

    /// Updates the panel's target size during `draw()` and returns the current
    /// animated size to paint.
    fn resolve_panel_size(&mut self, measured: Size, now: Instant) -> Size {
        self.pending_size_measure = false;

        if self.instant_size || self.displayed_size.is_none() {
            self.target_size = Some(measured);
            self.displayed_size = Some(measured);
            self.width_anim = Animation::new(measured.width)
                .duration(SIZE_MORPH_DURATION)
                .easing(OUT_QUINT);
            self.height_anim = Animation::new(measured.height)
                .duration(SIZE_MORPH_DURATION)
                .easing(OUT_QUINT);
            self.instant_size = false;
            return measured;
        }

        let changed = self.target_size.is_none_or(|prev| {
            (prev.width - measured.width).abs() > 0.5 || (prev.height - measured.height).abs() > 0.5
        });

        if changed {
            let cur_w = self.width_anim.interpolate_with(|v| v, now);
            let cur_h = self.height_anim.interpolate_with(|v| v, now);

            let mut next_w = Animation::new(cur_w)
                .duration(SIZE_MORPH_DURATION)
                .easing(OUT_QUINT);
            next_w.go_mut(measured.width, now);

            let mut next_h = Animation::new(cur_h)
                .duration(SIZE_MORPH_DURATION)
                .easing(OUT_QUINT);
            next_h.go_mut(measured.height, now);

            self.width_anim = next_w;
            self.height_anim = next_h;
            self.target_size = Some(measured);
            let size = Size::new(cur_w, cur_h);
            self.displayed_size = Some(size);
            size
        } else {
            let size = Size::new(
                self.width_anim.interpolate_with(|v| v, now),
                self.height_anim.interpolate_with(|v| v, now),
            );
            self.displayed_size = Some(size);
            size
        }
    }
}

/// Extracts a logical window-coordinate pointer position from an event.
///
/// Unlike `mouse::Cursor`, `Event::Mouse(CursorMoved)` and touch events are
/// never translated by ancestor `Scrollable` containers, so storing them avoids
/// scroll-induced jitter.
pub(crate) fn window_cursor_from_event(event: &Event) -> Option<Point> {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => Some(*position),
        Event::Touch(
            touch::Event::FingerPressed { position, .. }
            | touch::Event::FingerMoved { position, .. },
        ) => Some(*position),
        _ => None,
    }
}

/// Input snapshot for [`TooltipAnimator::update_trigger`].
pub(crate) struct TooltipTrigger<'a> {
    pub(crate) hovered: bool,
    pub(crate) immediate: bool,
    pub(crate) hover_delay: Duration,
    pub(crate) text: &'a str,
    /// Pointer position in logical window coordinates (from the event, never
    /// scroll-translated).
    pub(crate) cursor_pos: Option<Point>,
    pub(crate) now: Instant,
}

/// Per-widget handle into the shared global tooltip animator.
#[derive(Debug)]
pub(crate) struct TooltipAnimator {
    id: u64,
    was_owning_visible: bool,
}

impl TooltipAnimator {
    pub(crate) fn new() -> Self {
        Self {
            id: NEXT_OWNER_ID.fetch_add(1, Ordering::Relaxed),
            was_owning_visible: false,
        }
    }

    /// Updates trigger state from hover/press signals, label text, and cursor
    /// position.
    pub(crate) fn update_trigger<Message>(
        &mut self,
        trigger: TooltipTrigger<'_>,
        shell: &mut Shell<'_, Message>,
    ) {
        let TooltipTrigger {
            hovered,
            immediate,
            hover_delay,
            text,
            cursor_pos,
            now,
        } = trigger;
        let mut g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if let Some(pos) = cursor_pos {
            g.last_window_cursor = Some(pos);
        }
        let window_pos = cursor_pos.or(g.last_window_cursor);

        let active = (hovered || immediate) && !text.is_empty();

        if active {
            // If a previous owner was unmounted without finishing fade-out,
            // discard its stale state before taking over.
            if g.owner.is_some()
                && g.owner != Some(self.id)
                && g.last_owner_activity.is_some_and(|last| {
                    now.saturating_duration_since(last) > FADE_OUT_DELAY + FADE_OUT_DURATION
                })
            {
                g.reset_hidden();
            }

            let switched_owner = g.owner != Some(self.id);
            let text_changed = g.text != text;

            if switched_owner {
                g.owner = Some(self.id);
                g.hovered_at = None;
            }
            if text_changed {
                g.text.clear();
                g.text.push_str(text);
            }
            g.last_owner_activity = Some(now);

            if let Some(pos) = window_pos
                && g.target_pos != Some(pos)
            {
                g.target_pos = Some(pos);
                if g.instant_movement || g.displayed_pos.is_none() {
                    g.displayed_pos = Some(pos);
                } else if g.is_visible() {
                    shell.request_redraw();
                }
            }

            if immediate {
                g.hovered_at = None;
                g.leave_at = None;
                if !g.want_shown || switched_owner {
                    g.want_shown = true;
                    g.aim_alpha(1.0, FADE_IN_DURATION, now);
                    shell.request_redraw();
                }
            } else {
                g.leave_at = None;
                if g.is_visible() {
                    // Already visible (hovering another control, lingering, or
                    // fading out): immediately take over, reverse fade-out, and
                    // morph size/position smoothly.
                    if !g.want_shown || switched_owner || text_changed {
                        g.want_shown = true;
                        g.hovered_at = None;
                        g.aim_alpha(1.0, FADE_IN_DURATION, now);
                        shell.request_redraw();
                    }
                } else if !g.want_shown {
                    if let Some(started) = g.hovered_at {
                        let elapsed = now.saturating_duration_since(started);
                        if elapsed >= g.effective_delay {
                            g.want_shown = true;
                            g.hovered_at = None;
                            g.aim_alpha(1.0, FADE_IN_DURATION, now);
                            shell.request_redraw();
                        } else {
                            shell.request_redraw_at(started + g.effective_delay);
                        }
                    } else {
                        g.hovered_at = Some(now);
                        g.effective_delay = hover_delay;
                        shell.request_redraw_at(now + hover_delay);
                    }
                }
            }

            if (switched_owner || text_changed) && g.is_visible() {
                g.pending_size_measure = true;
                shell.request_redraw();
            }
        } else if g.owner == Some(self.id) {
            g.last_owner_activity = Some(now);
            g.hovered_at = None;
            if let Some(pos) = window_pos
                && g.target_pos != Some(pos)
            {
                g.target_pos = Some(pos);
                if g.is_visible() {
                    shell.request_redraw();
                }
            }
            if g.want_shown {
                g.want_shown = false;
                g.leave_at = Some(now);
                shell.request_redraw_at(now + FADE_OUT_DELAY);
            } else if let Some(left) = g.leave_at {
                let elapsed = now.saturating_duration_since(left);
                if elapsed >= FADE_OUT_DELAY {
                    g.leave_at = None;
                    g.aim_alpha(0.0, FADE_OUT_DURATION, now);
                    shell.request_redraw();
                } else {
                    shell.request_redraw_at(left + FADE_OUT_DELAY);
                }
            }
        }

        let owning_visible = g.owner == Some(self.id) && g.is_visible();
        drop(g);
        self.sync_visibility(owning_visible, shell);
    }

    /// Immediately hides the tooltip if owned by this widget (e.g. when a
    /// control becomes disabled).
    pub(crate) fn hide_immediately<Message>(&mut self, shell: &mut Shell<'_, Message>) {
        let mut g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if g.owner == Some(self.id) {
            g.reset_hidden();
        }
        drop(g);
        self.sync_visibility(false, shell);
    }

    /// Advances opacity, smooth cursor-follow, and size-morph animations on
    /// `RedrawRequested`.
    pub(crate) fn advance<Message>(&mut self, now: Instant, shell: &mut Shell<'_, Message>) {
        let mut g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if g.owner != Some(self.id) {
            drop(g);
            self.sync_visibility(false, shell);
            return;
        }

        g.last_owner_activity = Some(now);

        if let Some(left) = g.leave_at {
            if now.saturating_duration_since(left) >= FADE_OUT_DELAY {
                g.leave_at = None;
                g.aim_alpha(0.0, FADE_OUT_DURATION, now);
                shell.request_redraw();
            } else {
                shell.request_redraw_at(left + FADE_OUT_DELAY);
            }
        }

        g.alpha_at = g.alpha.interpolate_with(|a| a, now).clamp(0.0, 1.0);

        if g.alpha.is_animating(now) {
            shell.request_redraw();
        } else if !g.want_shown
            && g.hovered_at.is_none()
            && g.leave_at.is_none()
            && g.alpha_target == 0.0
            && g.alpha_at <= ALPHA_EPSILON
        {
            g.reset_hidden();
        }

        if g.is_visible() {
            if g.pending_size_measure
                || g.width_anim.is_animating(now)
                || g.height_anim.is_animating(now)
            {
                shell.request_redraw();
            }

            if let (Some(target), Some(current)) = (g.target_pos, g.displayed_pos) {
                if g.instant_movement {
                    g.displayed_pos = Some(target);
                    g.instant_movement = false;
                    g.last_tick = Some(now);
                } else {
                    let dx = target.x - current.x;
                    let dy = target.y - current.y;
                    if dx.abs() <= POSITION_EPSILON && dy.abs() <= POSITION_EPSILON {
                        g.displayed_pos = Some(target);
                        g.last_tick = Some(now);
                    } else {
                        let dt = g.last_tick.map_or(FRAME_MIN, |last| {
                            now.saturating_duration_since(last)
                                .as_secs_f32()
                                .clamp(FRAME_MIN, FRAME_MAX)
                        });
                        let factor = 1.0 - (-dt / FOLLOW_TAU).exp();
                        g.displayed_pos =
                            Some(Point::new(current.x + dx * factor, current.y + dy * factor));
                        g.last_tick = Some(now);
                        shell.request_redraw();
                    }
                }
            }
        }

        let owning_visible = g.owner == Some(self.id) && g.is_visible();
        drop(g);
        self.sync_visibility(owning_visible, shell);
    }

    pub(crate) fn is_visible(&self) -> bool {
        let g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        g.owner == Some(self.id) && g.is_visible()
    }

    pub(crate) fn alpha(&self) -> f32 {
        let g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if g.owner == Some(self.id) {
            g.alpha_at
        } else {
            0.0
        }
    }

    pub(crate) fn position(&self) -> Option<Point> {
        let g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if g.owner == Some(self.id) {
            g.displayed_pos.or(g.target_pos)
        } else {
            None
        }
    }

    fn sync_visibility<Message>(&mut self, owning_visible: bool, shell: &mut Shell<'_, Message>) {
        if owning_visible != self.was_owning_visible {
            self.was_owning_visible = owning_visible;
            // iced only collects/removes overlays when layout is invalidated.
            shell.invalidate_layout();
            shell.request_redraw();
        }
    }
}

/// Window-level animated tooltip overlay shared by [`TooltipArea`] and
/// [`crate::graphics::widgets::SliderBar`].
pub(crate) struct TooltipPanelOverlay {
    tokens: Tokens,
    text: String,
    alpha: f32,
    /// Anchor position in logical window coordinates (falls back to the
    /// overlay's own window-coordinate cursor if not yet seeded).
    anchor: Option<Point>,
    content_bounds: Rectangle,
    position: tooltip::Position,
    max_width: Option<f32>,
}

impl TooltipPanelOverlay {
    pub(crate) fn new(
        tokens: Tokens,
        text: String,
        alpha: f32,
        anchor: Option<Point>,
        content_bounds: Rectangle,
        position: tooltip::Position,
        max_width: Option<f32>,
    ) -> Self {
        Self {
            tokens,
            text,
            alpha,
            anchor,
            content_bounds,
            position,
            max_width,
        }
    }

    fn measure_text<Renderer>(&self) -> Size
    where
        Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
    {
        let (max_text_width, wrapping) = match self.max_width {
            Some(max_w) => ((max_w - 2.0 * PANEL_PADDING_H).max(1.0), Wrapping::Word),
            None => (f32::INFINITY, Wrapping::None),
        };

        let paragraph = Renderer::Paragraph::with_text(Text {
            content: &self.text,
            bounds: Size::new(max_text_width, f32::INFINITY),
            size: Pixels(PANEL_FONT_SIZE),
            line_height: LineHeight::Relative(PANEL_LINE_FACTOR),
            font: self.tokens.body_font(),
            align_x: Alignment::Left,
            align_y: iced::alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping,
        });

        paragraph.min_bounds()
    }

    fn panel_rect(&self, anchor: Point, panel_size: Size, viewport: Size) -> Rectangle {
        let panel_width = panel_size.width;
        let panel_height = panel_size.height;

        let max_x = (viewport.width - panel_width - EDGE_MARGIN).max(EDGE_MARGIN);
        let max_y = (viewport.height - panel_height - EDGE_MARGIN).max(EDGE_MARGIN);

        let (raw_x, raw_y) = match self.position {
            tooltip::Position::FollowCursor => {
                let flip_x = anchor.x + OFFSET_X + panel_width > viewport.width - EDGE_MARGIN;
                let flip_y = anchor.y + OFFSET_Y + panel_height > viewport.height - EDGE_MARGIN;

                let x = if flip_x {
                    anchor.x - OFFSET_X - panel_width
                } else {
                    anchor.x + OFFSET_X
                };
                let y = if flip_y {
                    anchor.y - OFFSET_Y - panel_height
                } else {
                    anchor.y + OFFSET_Y
                };
                (x, y)
            }
            tooltip::Position::Top => (
                self.content_bounds.center_x() - panel_width / 2.0,
                self.content_bounds.y - EDGE_GAP - panel_height,
            ),
            tooltip::Position::Bottom => (
                self.content_bounds.center_x() - panel_width / 2.0,
                self.content_bounds.y + self.content_bounds.height + EDGE_GAP,
            ),
            tooltip::Position::Left => (
                self.content_bounds.x - EDGE_GAP - panel_width,
                self.content_bounds.center_y() - panel_height / 2.0,
            ),
            tooltip::Position::Right => (
                self.content_bounds.x + self.content_bounds.width + EDGE_GAP,
                self.content_bounds.center_y() - panel_height / 2.0,
            ),
        };

        Rectangle::new(
            Point::new(
                raw_x.clamp(EDGE_MARGIN, max_x),
                raw_y.clamp(EDGE_MARGIN, max_y),
            ),
            Size::new(panel_width, panel_height),
        )
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer> for TooltipPanelOverlay
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    fn layout(&mut self, _renderer: &Renderer, bounds: Size) -> layout::Node {
        layout::Node::new(bounds)
    }

    fn update(
        &mut self,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        // Track window-coordinate pointer movement at the overlay level so
        // Scrollable's post-scroll CursorMoved throttle cannot stall following.
        if let Some(pos) = window_cursor_from_event(event) {
            let mut g = global_state()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            g.last_window_cursor = Some(pos);
            if g.target_pos != Some(pos) {
                g.target_pos = Some(pos);
                if g.is_visible() {
                    shell.request_redraw();
                }
            }
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let alpha = self.alpha.clamp(0.0, 1.0);
        if alpha <= ALPHA_EPSILON || self.text.is_empty() {
            return;
        }

        let Some(anchor) = self.anchor.or_else(|| cursor.land().position()) else {
            return;
        };

        // iced rebuilds every overlay before drawing without calling `layout`
        // on the new instance, so measure and morph directly from `layout`.
        let text_size = self.measure_text::<Renderer>();
        let measured_panel = Size::new(
            text_size.width.ceil() + 2.0 * PANEL_PADDING_H,
            text_size.height.ceil() + 2.0 * PANEL_PADDING_V,
        );
        let animated_panel = {
            let mut g = global_state()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if g.displayed_pos.is_none() {
                g.target_pos = Some(anchor);
                g.displayed_pos = Some(anchor);
                g.last_window_cursor = Some(anchor);
            }
            g.resolve_panel_size(measured_panel, Instant::now())
        };
        let panel = self.panel_rect(anchor, animated_panel, layout.bounds().size());

        renderer.fill_quad(
            renderer::Quad {
                bounds: panel,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: PANEL_RADIUS.into(),
                },
                shadow: Shadow {
                    color: scale_alpha(PANEL_SHADOW, alpha),
                    offset: Vector::ZERO,
                    blur_radius: PANEL_SHADOW_BLUR,
                },
                snap: true,
            },
            Background::Color(with_alpha(self.tokens.surface_2, PANEL_ALPHA * alpha)),
        );

        let wrapping = match self.max_width {
            Some(_) => Wrapping::Word,
            None => Wrapping::None,
        };

        let clip = Rectangle::new(
            Point::new(panel.x + PANEL_PADDING_H, panel.y),
            Size::new((panel.width - 2.0 * PANEL_PADDING_H).max(0.0), panel.height),
        );

        renderer.fill_text(
            Text {
                content: self.text.clone(),
                bounds: Size::new(text_size.width.ceil() + 1.0, text_size.height.ceil() + 1.0),
                size: Pixels(PANEL_FONT_SIZE),
                line_height: LineHeight::Relative(PANEL_LINE_FACTOR),
                font: self.tokens.body_font(),
                align_x: Alignment::Left,
                align_y: iced::alignment::Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping,
            },
            Point::new(panel.x + PANEL_PADDING_H, panel.y + PANEL_PADDING_V),
            scale_alpha(self.tokens.default_text_color, alpha),
            clip,
        );
    }
}

/// A tooltip trigger.
pub struct TooltipArea<'a> {
    tokens: Tokens,
    text: Cow<'a, str>,
    hovered: bool,
    pressed: bool,
    show_on_press: bool,
    hover_delay: Duration,
    wrap: bool,
    position: tooltip::Position,
    max_width: Option<f32>,
}

impl<'a> TooltipArea<'a> {
    /// A trigger for `text`, with the default options.
    pub fn new(tokens: Tokens, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            tokens,
            text: text.into(),
            hovered: false,
            pressed: false,
            show_on_press: true,
            hover_delay: HOVER_DELAY,
            wrap: true,
            position: tooltip::Position::FollowCursor,
            max_width: None,
        }
    }

    /// Whether the pointer is on a control that owns its own hover.
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// Whether a button is down on that control.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Show at once while pressed, instead of after [`TooltipArea::hover_delay`].
    pub fn show_on_press(mut self, show_on_press: bool) -> Self {
        self.show_on_press = show_on_press;
        self
    }

    /// How long the pointer must rest on the control before the panel appears.
    pub fn hover_delay(mut self, hover_delay: Duration) -> Self {
        self.hover_delay = hover_delay;
        self
    }

    /// Whether the content is plain enough for the tooltip to track the pointer
    /// itself. Turn it off when [`TooltipArea::hovered`] is bound instead.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Where the panel sits. The panel follows the pointer by default.
    pub fn position(mut self, position: tooltip::Position) -> Self {
        self.position = position;
        self
    }

    /// The widest the panel may get. Unset makes it shrink-wrap its label,
    /// however wide that turns out.
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// The tooltip and its trigger, or `content` alone when `text` is empty.
    pub fn view<Message, Renderer>(
        self,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
    {
        let content = content.into();

        if self.text.is_empty() {
            return content;
        }

        Element::new(AnimatedTooltip {
            content,
            tokens: self.tokens,
            text: self.text,
            hovered: self.hovered,
            pressed: self.pressed,
            show_on_press: self.show_on_press,
            hover_delay: self.hover_delay,
            wrap: self.wrap,
            position: self.position,
            max_width: self.max_width,
        })
    }
}

struct AnimatedTooltip<'a, Message, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    tokens: Tokens,
    text: Cow<'a, str>,
    hovered: bool,
    pressed: bool,
    show_on_press: bool,
    hover_delay: Duration,
    wrap: bool,
    position: tooltip::Position,
    max_width: Option<f32>,
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer>
    for AnimatedTooltip<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.content.as_widget()]);
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TooltipAnimator>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TooltipAnimator::new())
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<TooltipAnimator>();
        let bounds = layout.bounds();

        let hovered = if self.wrap {
            cursor.is_over(bounds)
        } else {
            self.hovered
        };
        let immediate = self.show_on_press && self.pressed;
        let cursor_pos = window_cursor_from_event(event);

        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => Instant::now(),
        };

        state.update_trigger(
            TooltipTrigger {
                hovered,
                immediate,
                hover_delay: self.hover_delay,
                text: self.text.as_ref(),
                cursor_pos,
                now,
            },
            shell,
        );

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.advance(*now, shell);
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
        renderer: &Renderer,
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
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let Tree {
            state, children, ..
        } = tree;

        let content_overlay = self.content.as_widget_mut().overlay(
            &mut children[0],
            layout,
            renderer,
            viewport,
            translation,
        );

        let animator = state.downcast_ref::<TooltipAnimator>();
        let tooltip_overlay = if animator.is_visible() && !self.text.is_empty() {
            let bounds = layout.bounds();
            let translated_bounds = Rectangle::new(bounds.position() + translation, bounds.size());
            Some(overlay::Element::new(Box::new(TooltipPanelOverlay::new(
                self.tokens,
                self.text.clone().into_owned(),
                animator.alpha(),
                animator.position(),
                translated_bounds,
                self.position,
                self.max_width,
            ))))
        } else {
            None
        };

        match (content_overlay, tooltip_overlay) {
            (Some(c), Some(t)) => Some(overlay::Group::with_children(vec![c, t]).overlay()),
            (Some(c), None) => Some(c),
            (None, Some(t)) => Some(t),
            (None, None) => None,
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        });
    }
}

fn out_quint(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv * inv * inv
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

fn scale_alpha(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lock_global_for_test() -> std::sync::MutexGuard<'static, ()> {
        static TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let guard = TEST_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut g = global_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        g.reset_hidden();
        guard
    }

    #[test]
    fn out_quint_starts_at_zero_and_ends_at_one() {
        assert!((out_quint(0.0) - 0.0).abs() < 1e-6);
        assert!((out_quint(1.0) - 1.0).abs() < 1e-6);
        assert!(out_quint(0.5) > 0.9);
    }

    #[test]
    fn hover_delay_survives_intermediate_redraws_and_fades_in() {
        let _guard = lock_global_for_test();
        let mut a = TooltipAnimator::new();
        let mut messages = Vec::<()>::new();
        let t0 = Instant::now();
        let pos = Point::new(100.0, 100.0);

        {
            let mut shell = Shell::new(&mut messages);
            a.update_trigger(
                TooltipTrigger {
                    hovered: true,
                    immediate: false,
                    hover_delay: HOVER_DELAY,
                    text: "Hello",
                    cursor_pos: Some(pos),
                    now: t0,
                },
                &mut shell,
            );
        }
        assert!(!a.is_visible());

        // Intermediate redraw frames during the 400ms hover delay must NOT
        // wipe ownership or reset the hover timer.
        for ms in [16, 50, 200, 380] {
            let now = t0 + Duration::from_millis(ms);
            let mut shell = Shell::new(&mut messages);
            a.update_trigger(
                TooltipTrigger {
                    hovered: true,
                    immediate: false,
                    hover_delay: HOVER_DELAY,
                    text: "Hello",
                    cursor_pos: Some(pos),
                    now,
                },
                &mut shell,
            );
            a.advance(now, &mut shell);
            assert!(!a.is_visible(), "should still be hidden at {ms}ms");
        }

        // At 400ms the fade-in begins; 30ms later it is visible and animating.
        let t_open = t0 + HOVER_DELAY;
        {
            let mut shell = Shell::new(&mut messages);
            a.update_trigger(
                TooltipTrigger {
                    hovered: true,
                    immediate: false,
                    hover_delay: HOVER_DELAY,
                    text: "Hello",
                    cursor_pos: Some(pos),
                    now: t_open,
                },
                &mut shell,
            );
            a.advance(t_open, &mut shell);
        }

        let t_mid = t_open + Duration::from_millis(30);
        {
            let mut shell = Shell::new(&mut messages);
            a.advance(t_mid, &mut shell);
        }
        assert!(a.is_visible());
        assert!(a.alpha() > 0.3 && a.alpha() < 1.0);

        let t_done = t_open + FADE_IN_DURATION + Duration::from_millis(10);
        {
            let mut shell = Shell::new(&mut messages);
            a.advance(t_done, &mut shell);
        }
        assert!((a.alpha() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn switching_controls_while_fading_out_morphs_size_and_reverses_fade() {
        let _guard = lock_global_for_test();
        let mut a = TooltipAnimator::new();
        let mut b = TooltipAnimator::new();
        let mut messages = Vec::<()>::new();
        let t0 = Instant::now();

        // Open A immediately and establish its panel size.
        {
            let mut shell = Shell::new(&mut messages);
            a.update_trigger(
                TooltipTrigger {
                    hovered: true,
                    immediate: true,
                    hover_delay: HOVER_DELAY,
                    text: "Short",
                    cursor_pos: Some(Point::new(10.0, 10.0)),
                    now: t0,
                },
                &mut shell,
            );
            a.advance(t0 + FADE_IN_DURATION, &mut shell);
        }
        assert!(a.is_visible());
        let size_a = {
            let mut g = global_state().lock().unwrap();
            g.resolve_panel_size(Size::new(60.0, 30.0), t0 + FADE_IN_DURATION)
        };
        assert!((size_a.width - 60.0).abs() < 1e-3);

        // Leave A, wait past linger so fade-out starts.
        let t_leave = t0 + FADE_IN_DURATION + Duration::from_millis(10);
        {
            let mut shell = Shell::new(&mut messages);
            a.update_trigger(
                TooltipTrigger {
                    hovered: false,
                    immediate: false,
                    hover_delay: HOVER_DELAY,
                    text: "Short",
                    cursor_pos: Some(Point::new(10.0, 10.0)),
                    now: t_leave,
                },
                &mut shell,
            );
        }
        let t_fade_start = t_leave + FADE_OUT_DELAY;
        {
            let mut shell = Shell::new(&mut messages);
            a.advance(t_fade_start, &mut shell);
        }
        let t_fade_mid = t_fade_start + Duration::from_millis(25);
        {
            let mut shell = Shell::new(&mut messages);
            a.update_trigger(
                TooltipTrigger {
                    hovered: false,
                    immediate: false,
                    hover_delay: HOVER_DELAY,
                    text: "Short",
                    cursor_pos: Some(Point::new(80.0, 40.0)),
                    now: t_fade_mid,
                },
                &mut shell,
            );
            a.advance(t_fade_mid, &mut shell);
        }
        assert!(a.is_visible());
        assert!(a.alpha() < 1.0);
        // Must continue following the cursor while lingering and fading out.
        let pos_during_fade = a.position().unwrap();
        assert!(pos_during_fade.x > 10.0 && pos_during_fade.y > 10.0);

        // Hover B while A is fading out -> B takes over without waiting HOVER_DELAY.
        {
            let mut shell = Shell::new(&mut messages);
            b.update_trigger(
                TooltipTrigger {
                    hovered: true,
                    immediate: false,
                    hover_delay: HOVER_DELAY,
                    text: "A much wider tooltip label",
                    cursor_pos: Some(Point::new(120.0, 40.0)),
                    now: t_fade_mid,
                },
                &mut shell,
            );
        }
        assert!(!a.is_visible());
        assert!(b.is_visible());

        // Size starts at A's width and morphs smoothly toward B's width.
        let start_size = {
            let mut g = global_state().lock().unwrap();
            g.resolve_panel_size(Size::new(180.0, 30.0), t_fade_mid)
        };
        assert!((start_size.width - 60.0).abs() < 1.0);

        let mid_size = {
            let mut g = global_state().lock().unwrap();
            g.resolve_panel_size(
                Size::new(180.0, 30.0),
                t_fade_mid + Duration::from_millis(60),
            )
        };
        assert!(mid_size.width > 60.0 && mid_size.width < 180.0);

        let end_size = {
            let mut g = global_state().lock().unwrap();
            g.resolve_panel_size(
                Size::new(180.0, 30.0),
                t_fade_mid + SIZE_MORPH_DURATION + Duration::from_millis(10),
            )
        };
        assert!((end_size.width - 180.0).abs() < 1.0);
    }
}
