// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The live map widget for a save: tiles, transform, gestures, fade-in, status
//! overlay, and cursor coordinates readout.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::advanced::image::{self, FilterMethod};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{
    self, Alignment, LineHeight, Paragraph as _, Shaping, Text as TextLayout, Wrapping,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::widget::{container, row, text as text_widget};
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow, Size,
    Theme, alignment, keyboard, mouse, window,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Loading};

const RADIUS: f32 = 7.0;

const INITIAL_VIEW_BLOCKS: f32 = 512.0;

const ZOOM_LERP: f32 = 0.25;
const ZOOM_EPSILON: f32 = 0.0005;
const WHEEL_LINE_PX: f32 = 60.0;
const WHEEL_ZOOM_COEFF: f32 = 0.0016;
const WHEEL_STEEP_ZOOM_COEFF: f32 = 0.01;

/// Minimum interval between `RequestTiles` updates while a zoom glide or pinch
/// is actively changing the viewport every frame, so high-refresh zoom gestures
/// do not trigger full-app `view()` rebuilds at 120Hz.
const ZOOM_RANGE_THROTTLE: Duration = Duration::from_millis(40);

const TILE_FADE_MS: f32 = 100.0;
const TILE_FADE_DURATION: Duration = Duration::from_millis(100);

const STATUS_SPACING: f32 = 8.0;
const SPINNER: f32 = 22.0;
const SPINNER_STROKE: f32 = 5.0;
const SPINNER_GAP: f32 = 2.0;

const ERROR_GLYPH: f32 = 16.0;
const ERROR_TEXT: f32 = 12.0;

const COORDS_INSET: f32 = 8.0;
const COORDS_PAD_X: f32 = 10.0;
const COORDS_PAD_Y: f32 = 4.0;
const COORDS_TEXT_SIZE: f32 = 12.0;
const COORDS_RADIUS: f32 = 6.0;
const COORDS_BORDER: f32 = 1.0;
const COORDS_FILL_ALPHA: f32 = 0.7;

/// Where the cursor coordinates overlay sits inside the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorPosition {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    #[default]
    BottomCenter,
    BottomRight,
}

impl CursorPosition {
    fn horizontal(self) -> alignment::Horizontal {
        match self {
            Self::TopLeft | Self::CenterLeft | Self::BottomLeft => alignment::Horizontal::Left,
            Self::TopRight | Self::CenterRight | Self::BottomRight => alignment::Horizontal::Right,
            Self::TopCenter | Self::Center | Self::BottomCenter => alignment::Horizontal::Center,
        }
    }

    fn vertical(self) -> alignment::Vertical {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => alignment::Vertical::Top,
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => {
                alignment::Vertical::Bottom
            }
            Self::CenterLeft | Self::Center | Self::CenterRight => alignment::Vertical::Center,
        }
    }
}

/// One rendered tile of the map.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    /// The tile's column and row, in tiles.
    pub tx: i32,
    pub tz: i32,
    /// The decoded tile image, one block per pixel.
    pub image: image::Handle,
}

/// Inclusive tile coordinates currently visible inside the map viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRange {
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
}

/// Messages reported by [`WorldMap`] to its tile-cache binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The visible tile range moved; refill the visible list and queue missing
    /// renders.
    RequestTiles(TileRange),
}

/// Builder for the live save map widget.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldMap {
    /// Monotonic generation identifying the currently open world; changing it
    /// resets the view framing, gesture state, and fade timestamps.
    pub world_seq: u64,
    /// The world block to centre the opening view on.
    pub center_x: i32,
    pub center_z: i32,
    /// Blocks per tile edge.
    pub tile_size: i32,
    /// Zoom limits, in pixels per block.
    pub min_scale: f32,
    pub max_scale: f32,
    pub show_cursor_coords: bool,
    pub cursor_coordinates_position: CursorPosition,
    tiles: Arc<Vec<Tile>>,
    tiles_version: u64,
    loading: bool,
    error: String,
}

impl WorldMap {
    /// A map at `world_seq` with 64-block tiles and standard zoom bounds.
    pub fn new(world_seq: u64) -> Self {
        Self {
            world_seq,
            center_x: 0,
            center_z: 0,
            tile_size: 64,
            min_scale: 0.15,
            max_scale: 64.0,
            show_cursor_coords: false,
            cursor_coordinates_position: CursorPosition::BottomCenter,
            tiles: Arc::new(Vec::new()),
            tiles_version: 0,
            loading: false,
            error: String::new(),
        }
    }

    pub fn center(mut self, center_x: i32, center_z: i32) -> Self {
        self.center_x = center_x;
        self.center_z = center_z;
        self
    }

    pub fn tile_size(mut self, tile_size: i32) -> Self {
        self.tile_size = tile_size.max(1);
        self
    }

    pub fn zoom_limits(mut self, min_scale: f32, max_scale: f32) -> Self {
        self.min_scale = min_scale;
        self.max_scale = max_scale;
        self
    }

    pub fn cursor_coordinates(mut self, position: CursorPosition) -> Self {
        self.show_cursor_coords = true;
        self.cursor_coordinates_position = position;
        self
    }

    pub fn tiles(mut self, tiles: impl Into<Arc<Vec<Tile>>>, version: u64) -> Self {
        self.tiles = tiles.into();
        self.tiles_version = version;
        self
    }

    pub fn status(mut self, loading: bool, error: String) -> Self {
        self.loading = loading;
        self.error = error;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let status = (self.loading || !self.error.is_empty())
            .then(|| status_overlay(tokens, self.loading, &self.error));

        Element::new(WorldMapWidget {
            tokens,
            world_seq: self.world_seq,
            center_x: self.center_x,
            center_z: self.center_z,
            tile_size: self.tile_size.max(1),
            min_scale: self.min_scale,
            max_scale: self.max_scale,
            show_cursor_coords: self.show_cursor_coords,
            cursor_coordinates_position: self.cursor_coordinates_position,
            tiles: self.tiles,
            tiles_version: self.tiles_version,
            status,
        })
    }
}

struct WorldMapWidget {
    tokens: Tokens,
    world_seq: u64,
    center_x: i32,
    center_z: i32,
    tile_size: i32,
    min_scale: f32,
    max_scale: f32,
    show_cursor_coords: bool,
    cursor_coordinates_position: CursorPosition,
    tiles: Arc<Vec<Tile>>,
    tiles_version: u64,
    status: Option<Element<'static, Message>>,
}

struct State {
    world_seq: u64,
    initialized: bool,
    /// Pixels per block.
    scale: f32,
    /// Screen position of block (0, 0), relative to the map's top-left corner.
    offset_x: f32,
    offset_y: f32,
    /// Last reported tile range, so unchanged frames emit nothing.
    last_range: Option<TileRange>,
    /// When `RequestTiles` was last emitted, used to throttle high-frequency
    /// range changes during active zoom glides or pinches.
    last_range_sent: Option<Instant>,
    /// Pointer coordinates local to the map while hovered.
    hover: Option<Point>,
    /// Whether a left-button drag is active.
    dragging: bool,
    /// Last local pointer position during a drag.
    drag_pos: Point,
    /// Current keyboard modifiers, for Ctrl/Cmd + wheel steeper zoom.
    modifiers: keyboard::Modifiers,
    /// Wheel zoom glide state.
    zooming: bool,
    target_scale: f32,
    anchor_x: f32,
    anchor_y: f32,
    anchor_world_x: f32,
    anchor_world_z: f32,
    last_tick: Instant,
    /// Active touchpad pinch-to-zoom state.
    pinch_began: bool,
    pinch_world_x: f32,
    pinch_world_z: f32,
    /// Last `tiles_version` scanned for new fade timestamps.
    tiles_version: u64,
    /// First-appearance timestamp per tile key, for the 100ms entrance fade.
    /// Kept after a tile leaves the viewport so returning cache hits do not
    /// re-fade.
    fade_starts: HashMap<(i32, i32), Instant>,
    /// Tiles currently inside their 100ms entrance fade; empty at steady state
    /// so `draw()` and `RedrawRequested` skip all per-tile hash lookups.
    fading: Vec<((i32, i32), Instant)>,
    now: Instant,
}

impl State {
    fn new(world_seq: u64) -> Self {
        let now = Instant::now();
        Self {
            world_seq,
            initialized: false,
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            last_range: None,
            last_range_sent: None,
            hover: None,
            dragging: false,
            drag_pos: Point::ORIGIN,
            modifiers: keyboard::Modifiers::default(),
            zooming: false,
            target_scale: 1.0,
            anchor_x: 0.0,
            anchor_y: 0.0,
            anchor_world_x: 0.0,
            anchor_world_z: 0.0,
            last_tick: now,
            pinch_began: false,
            pinch_world_x: 0.0,
            pinch_world_z: 0.0,
            tiles_version: u64::MAX,
            fade_starts: HashMap::new(),
            fading: Vec::new(),
            now,
        }
    }

    fn reset_for_world(&mut self, world_seq: u64) {
        self.world_seq = world_seq;
        self.initialized = false;
        self.scale = 1.0;
        self.offset_x = 0.0;
        self.offset_y = 0.0;
        self.last_range = None;
        self.last_range_sent = None;
        self.dragging = false;
        self.zooming = false;
        self.target_scale = 1.0;
        self.pinch_began = false;
        self.tiles_version = u64::MAX;
        self.fade_starts.clear();
        self.fading.clear();
    }

    fn ensure_framed(
        &mut self,
        size: Size,
        center_x: i32,
        center_z: i32,
        min_scale: f32,
        max_scale: f32,
    ) {
        if self.initialized || size.width <= 0.0 || size.height <= 0.0 {
            return;
        }
        self.scale =
            (size.width.min(size.height) / INITIAL_VIEW_BLOCKS).clamp(min_scale, max_scale);
        self.target_scale = self.scale;
        self.offset_x = size.width / 2.0 - center_x as f32 * self.scale;
        self.offset_y = size.height / 2.0 - center_z as f32 * self.scale;
        self.initialized = true;
    }

    fn visible_range(&self, size: Size, tile_size: i32) -> Option<TileRange> {
        let edge = tile_size as f32 * self.scale;
        if edge <= 0.0 || size.width <= 0.0 || size.height <= 0.0 {
            return None;
        }
        Some(TileRange {
            x0: (-self.offset_x / edge).floor() as i32,
            x1: ((size.width - self.offset_x) / edge).floor() as i32,
            z0: (-self.offset_y / edge).floor() as i32,
            z1: ((size.height - self.offset_y) / edge).floor() as i32,
        })
    }

    fn sync_range(
        &mut self,
        size: Size,
        tile_size: i32,
        now: Instant,
        throttle: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(range) = self.visible_range(size, tile_size) else {
            return;
        };
        if self.last_range == Some(range) {
            return;
        }
        if throttle
            && self
                .last_range_sent
                .is_some_and(|sent| now.saturating_duration_since(sent) < ZOOM_RANGE_THROTTLE)
        {
            return;
        }
        self.last_range = Some(range);
        self.last_range_sent = Some(now);
        shell.publish(Message::RequestTiles(range));
    }

    fn stop_zoom(&mut self) {
        self.zooming = false;
        self.target_scale = self.scale;
    }

    fn zoom_at(
        &mut self,
        anchor: Point,
        factor: f32,
        size: Size,
        min_scale: f32,
        max_scale: f32,
        now: Instant,
    ) {
        if size.width <= 0.0 || size.height <= 0.0 {
            return;
        }
        let block = self.scale.max(f32::EPSILON);
        self.anchor_world_x = (anchor.x - self.offset_x) / block;
        self.anchor_world_z = (anchor.y - self.offset_y) / block;
        self.anchor_x = anchor.x;
        self.anchor_y = anchor.y;
        self.target_scale = (self.target_scale * factor).clamp(min_scale, max_scale);
        self.last_tick = now;
        self.zooming = true;
    }

    fn advance_zoom(&mut self, now: Instant) -> bool {
        if !self.zooming {
            return false;
        }
        let elapsed = now.saturating_duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;

        if (self.target_scale - self.scale).abs() < ZOOM_EPSILON {
            self.scale = self.target_scale;
            self.zooming = false;
        } else {
            let factor = 1.0 - (1.0 - ZOOM_LERP).powf(elapsed.clamp(0.004, 0.05) * 60.0);
            self.scale += (self.target_scale - self.scale) * factor;
        }
        self.offset_x = self.anchor_x - self.anchor_world_x * self.scale;
        self.offset_y = self.anchor_y - self.anchor_world_z * self.scale;
        true
    }

    fn apply_pinch(&mut self, center: Point, delta: f32, min_scale: f32, max_scale: f32) {
        let factor = (1.0 + delta).clamp(0.2, 5.0);
        let next = (self.scale * factor).clamp(min_scale, max_scale);
        self.scale = next;
        self.target_scale = next;
        self.offset_x = center.x - self.pinch_world_x * next;
        self.offset_y = center.y - self.pinch_world_z * next;
    }

    fn register_new_tiles(&mut self, tiles: &[Tile], version: u64, now: Instant) {
        if self.tiles_version == version {
            return;
        }
        self.tiles_version = version;
        for tile in tiles {
            let key = (tile.tx, tile.tz);
            if let std::collections::hash_map::Entry::Vacant(entry) = self.fade_starts.entry(key) {
                entry.insert(now);
                self.fading.push((key, now));
            }
        }
    }

    fn tile_opacity(&self, key: (i32, i32)) -> f32 {
        if self.fading.is_empty() {
            return 1.0;
        }
        match self.fade_starts.get(&key) {
            Some(&start) => {
                let elapsed_ms = self.now.saturating_duration_since(start).as_secs_f32() * 1000.0;
                (elapsed_ms / TILE_FADE_MS).clamp(0.0, 1.0)
            }
            None => 1.0,
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for WorldMapWidget {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.world_seq))
    }

    fn children(&self) -> Vec<Tree> {
        self.status
            .as_ref()
            .map(|status| vec![Tree::new(status.as_widget())])
            .unwrap_or_default()
    }

    fn diff(&self, tree: &mut Tree) {
        match self.status.as_ref() {
            Some(status) => tree.diff_children(&[status.as_widget()]),
            None => tree.diff_children(&[] as &[&dyn Widget<Message, Theme, iced::Renderer>]),
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let state = tree.state.downcast_mut::<State>();

        if state.world_seq != self.world_seq {
            state.reset_for_world(self.world_seq);
        }
        state.ensure_framed(
            size,
            self.center_x,
            self.center_z,
            self.min_scale,
            self.max_scale,
        );

        let children = if let Some(status) = self.status.as_mut() {
            let child_limits = layout::Limits::new(Size::ZERO, size);
            vec![
                status
                    .as_widget_mut()
                    .layout(&mut tree.children[0], renderer, &child_limits),
            ]
        } else {
            Vec::new()
        };

        layout::Node::with_children(size, children)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        if let (Some(status), Some(child_layout)) = (self.status.as_mut(), layout.children().next())
        {
            status.as_widget_mut().operate(
                &mut tree.children[0],
                child_layout,
                renderer,
                operation,
            );
        }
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
        if let (Some(status), Some(child_layout)) = (self.status.as_mut(), layout.children().next())
        {
            status.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State>();

        if state.world_seq != self.world_seq {
            state.reset_for_world(self.world_seq);
        }
        state.ensure_framed(
            bounds.size(),
            self.center_x,
            self.center_z,
            self.min_scale,
            self.max_scale,
        );

        let throttle_range = state.zooming || state.pinch_began || state.dragging;
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => state.now,
        };
        state.sync_range(bounds.size(), self.tile_size, now, throttle_range, shell);

        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.now = *now;
                let mut needs_redraw = false;

                if state.advance_zoom(*now) {
                    // Flush the exact final range when the glide settles;
                    // throttle intermediate zoom frames.
                    state.sync_range(bounds.size(), self.tile_size, *now, state.zooming, shell);
                    if state.zooming {
                        needs_redraw = true;
                    }
                }

                state.register_new_tiles(&self.tiles, self.tiles_version, *now);
                if !state.fading.is_empty() {
                    state.fading.retain(|&(_, start)| {
                        now.saturating_duration_since(start) < TILE_FADE_DURATION
                    });
                    if !state.fading.is_empty() {
                        needs_redraw = true;
                    }
                }

                if needs_redraw {
                    shell.request_redraw();
                }
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if !shell.is_event_captured()
                    && let Some(local) = cursor.position_in(bounds)
                {
                    state.stop_zoom();
                    state.dragging = true;
                    state.drag_pos = local;
                    state.hover = Some(local);
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    let now = Instant::now();
                    state.now = now;
                    state.sync_range(bounds.size(), self.tile_size, now, false, shell);
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.dragging {
                    if let Some(pos) = cursor.position() {
                        let local = Point::new(pos.x - bounds.x, pos.y - bounds.y);
                        state.offset_x += local.x - state.drag_pos.x;
                        state.offset_y += local.y - state.drag_pos.y;
                        state.drag_pos = local;
                        state.hover = cursor.position_in(bounds);
                        let now = Instant::now();
                        state.now = now;
                        state.sync_range(bounds.size(), self.tile_size, now, true, shell);
                        shell.request_redraw();
                    }
                } else {
                    let next_hover = cursor.position_in(bounds);
                    if state.hover != next_hover {
                        state.hover = next_hover;
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                if state.hover.is_some() || state.dragging {
                    state.hover = None;
                    state.dragging = false;
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if !shell.is_event_captured()
                    && let Some(local) = cursor.position_in(bounds)
                {
                    state.hover = Some(local);
                    shell.capture_event();

                    match *delta {
                        mouse::ScrollDelta::Lines { y, .. } => {
                            let px = y * WHEEL_LINE_PX;
                            let coeff = if state.modifiers.control() || state.modifiers.command() {
                                WHEEL_STEEP_ZOOM_COEFF
                            } else {
                                WHEEL_ZOOM_COEFF
                            };
                            let factor = (-px * coeff).exp().clamp(0.2, 5.0);
                            let now = Instant::now();
                            state.now = now;
                            state.zoom_at(
                                local,
                                factor,
                                bounds.size(),
                                self.min_scale,
                                self.max_scale,
                                now,
                            );
                            shell.request_redraw();
                        }
                        mouse::ScrollDelta::Pixels { x, y } => {
                            state.stop_zoom();
                            state.offset_x += x;
                            state.offset_y += y;
                            let now = Instant::now();
                            state.now = now;
                            state.sync_range(bounds.size(), self.tile_size, now, false, shell);
                            shell.request_redraw();
                        }
                    }
                }
            }
            Event::Mouse(mouse::Event::PinchGesture { delta, phase }) => {
                let over = cursor.position_in(bounds);
                if !shell.is_event_captured() && (state.pinch_began || over.is_some()) {
                    shell.capture_event();
                    let now = Instant::now();
                    state.now = now;
                    match *phase {
                        mouse::PinchPhase::Started => {
                            if let Some(center) = over.or(state.hover) {
                                state.stop_zoom();
                                let block = state.scale.max(f32::EPSILON);
                                state.pinch_began = true;
                                state.pinch_world_x = (center.x - state.offset_x) / block;
                                state.pinch_world_z = (center.y - state.offset_y) / block;
                                if delta.abs() > f32::EPSILON {
                                    state.apply_pinch(
                                        center,
                                        *delta,
                                        self.min_scale,
                                        self.max_scale,
                                    );
                                    state.sync_range(
                                        bounds.size(),
                                        self.tile_size,
                                        now,
                                        true,
                                        shell,
                                    );
                                }
                                shell.request_redraw();
                            }
                        }
                        mouse::PinchPhase::Moved => {
                            if !state.pinch_began
                                && let Some(center) = over
                            {
                                state.stop_zoom();
                                let block = state.scale.max(f32::EPSILON);
                                state.pinch_began = true;
                                state.pinch_world_x = (center.x - state.offset_x) / block;
                                state.pinch_world_z = (center.y - state.offset_y) / block;
                            }
                            if state.pinch_began {
                                let center = over
                                    .or(state.hover)
                                    .unwrap_or(Point::new(bounds.width / 2.0, bounds.height / 2.0));
                                state.apply_pinch(center, *delta, self.min_scale, self.max_scale);
                                state.sync_range(bounds.size(), self.tile_size, now, true, shell);
                                shell.request_redraw();
                            }
                        }
                        mouse::PinchPhase::Ended => {
                            state.pinch_began = false;
                            state.sync_range(bounds.size(), self.tile_size, now, false, shell);
                        }
                        mouse::PinchPhase::Cancelled => {
                            state.pinch_began = false;
                            state.stop_zoom();
                            state.sync_range(bounds.size(), self.tile_size, now, false, shell);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        if state.dragging {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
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
        use iced::advanced::Renderer as _;
        use iced::advanced::image::Renderer as _;
        use iced::advanced::text::Renderer as _;

        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        let tokens = self.tokens;

        let group = renderer::Group::opacity(1.0).radius(RADIUS);
        renderer.with_group(bounds, group, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: RADIUS.into(),
                        ..Border::default()
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(tokens.base),
            );

            // Snap tile edges directly in window coordinates so neighbouring
            // tiles share the exact same boundary pixel and never leave seams.
            let tile_edge = self.tile_size as f32 * state.scale;
            let origin_x = bounds.x + state.offset_x;
            let origin_y = bounds.y + state.offset_y;
            let clip_left = clip.x;
            let clip_right = clip.x + clip.width;
            let clip_top = clip.y;
            let clip_bottom = clip.y + clip.height;

            renderer.with_layer(clip, |renderer| {
                for tile in self.tiles.iter() {
                    let x0 = (origin_x + tile.tx as f32 * tile_edge).round();
                    let x1 = (origin_x + (tile.tx + 1) as f32 * tile_edge).round();
                    if x1 <= clip_left || x0 >= clip_right {
                        continue;
                    }
                    let y0 = (origin_y + tile.tz as f32 * tile_edge).round();
                    let y1 = (origin_y + (tile.tz + 1) as f32 * tile_edge).round();
                    if y1 <= clip_top || y0 >= clip_bottom {
                        continue;
                    }

                    let opacity = state.tile_opacity((tile.tx, tile.tz));
                    if opacity <= 0.0 {
                        continue;
                    }

                    renderer.draw_image(
                        image::Image::new(tile.image.clone())
                            .filter_method(FilterMethod::Nearest)
                            .opacity(opacity)
                            .snap(true),
                        Rectangle {
                            x: x0,
                            y: y0,
                            width: (x1 - x0).max(0.0),
                            height: (y1 - y0).max(0.0),
                        },
                        clip,
                    );
                }
            });

            if let (Some(status), Some(child_layout)) =
                (self.status.as_ref(), layout.children().next())
            {
                renderer.with_layer(clip, |renderer| {
                    status.as_widget().draw(
                        &tree.children[0],
                        renderer,
                        theme,
                        style,
                        child_layout,
                        cursor,
                        &clip,
                    );
                });
            }

            if self.show_cursor_coords
                && self.status.is_none()
                && let Some(local) = state.hover
            {
                let block = state.scale.max(f32::EPSILON);
                let bx = ((local.x - state.offset_x) / block).floor() as i32;
                let bz = ((local.y - state.offset_y) / block).floor() as i32;
                let label = format!("x: {bx}, z: {bz}");

                let paragraph =
                    <<iced::Renderer as text::Renderer>::Paragraph as text::Paragraph>::with_text(
                        TextLayout {
                            content: &label,
                            bounds: Size::new(bounds.width, bounds.height),
                            size: Pixels(COORDS_TEXT_SIZE),
                            line_height: LineHeight::default(),
                            font: tokens.body_font(),
                            align_x: Alignment::Left,
                            align_y: alignment::Vertical::Top,
                            shaping: Shaping::Basic,
                            wrapping: Wrapping::None,
                        },
                    );
                let text_size = paragraph.min_bounds();
                let badge_w = text_size.width.ceil() + 2.0 * COORDS_PAD_X;
                let badge_h = text_size.height.ceil() + 2.0 * COORDS_PAD_Y;

                let x = match self.cursor_coordinates_position.horizontal() {
                    alignment::Horizontal::Left => bounds.x + COORDS_INSET,
                    alignment::Horizontal::Center => bounds.x + (bounds.width - badge_w) / 2.0,
                    alignment::Horizontal::Right => {
                        bounds.x + bounds.width - badge_w - COORDS_INSET
                    }
                };
                let y = match self.cursor_coordinates_position.vertical() {
                    alignment::Vertical::Top => bounds.y + COORDS_INSET,
                    alignment::Vertical::Center => bounds.y + (bounds.height - badge_h) / 2.0,
                    alignment::Vertical::Bottom => {
                        bounds.y + bounds.height - badge_h - COORDS_INSET
                    }
                };
                let badge = Rectangle::new(Point::new(x, y), Size::new(badge_w, badge_h));

                renderer.with_layer(clip, |renderer| {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: badge,
                            border: Border {
                                color: tokens.surface_0,
                                width: COORDS_BORDER,
                                radius: COORDS_RADIUS.into(),
                            },
                            shadow: Shadow::default(),
                            snap: true,
                        },
                        Background::Color(fade(tokens.mantle, COORDS_FILL_ALPHA)),
                    );

                    renderer.fill_text(
                        TextLayout {
                            content: label,
                            bounds: Size::new(text_size.width + 2.0, text_size.height + 2.0),
                            size: Pixels(COORDS_TEXT_SIZE),
                            line_height: LineHeight::default(),
                            font: tokens.body_font(),
                            align_x: Alignment::Left,
                            align_y: alignment::Vertical::Top,
                            shaping: Shaping::Basic,
                            wrapping: Wrapping::None,
                        },
                        Point::new(badge.x + COORDS_PAD_X, badge.y + COORDS_PAD_Y),
                        tokens.text,
                        clip,
                    );
                });
            }
        });
    }
}

/// The spinner and the error share one element, centred in the map box.
fn status_overlay(tokens: Tokens, loading: bool, error: &str) -> Element<'static, Message> {
    let mut parts = row![]
        .spacing(STATUS_SPACING)
        .align_y(alignment::Vertical::Center);

    if loading {
        parts = parts.push(
            Loading::new(tokens)
                .size(SPINNER)
                .stroke_width(SPINNER_STROKE)
                .gap(SPINNER_GAP)
                .icon_color(tokens.subtext_0),
        );
    }

    if !error.is_empty() {
        parts = parts.push(
            AppIcon::new(tokens, "xmark")
                .size(ERROR_GLYPH)
                .color(tokens.red)
                .view(),
        );
        parts = parts.push(
            text_widget(error.to_owned())
                .size(Pixels(ERROR_TEXT))
                .font(tokens.body_font())
                .color(tokens.red),
        );
    }

    container(parts)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.base)),
            ..container::Style::default()
        })
        .into()
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use iced::{Element, Length, Point, Size, Theme};

    use super::{Message, State, Tile, TileRange, WorldMap};
    use crate::graphics::Tokens;

    #[test]
    fn the_map_fills_its_allocated_frame() {
        let map = WorldMap::new(1);
        let view: Element<'_, Message, Theme> = map.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
        assert_eq!(view.as_widget().size_hint().height, Length::Fill);
    }

    #[test]
    fn visible_range_follows_the_transform() {
        let mut state = State::new(1);
        state.initialized = true;
        state.scale = 1.0;

        assert_eq!(
            state.visible_range(Size::new(160.0, 96.0), 64),
            Some(TileRange {
                x0: 0,
                x1: 2,
                z0: 0,
                z1: 1,
            })
        );

        state.offset_x = -32.0;
        assert_eq!(
            state.visible_range(Size::new(128.0, 128.0), 64),
            Some(TileRange {
                x0: 0,
                x1: 2,
                z0: 0,
                z1: 2,
            })
        );
    }

    #[test]
    fn wheel_zoom_glides_and_pins_the_anchor_block() {
        let start = Instant::now();
        let mut state = State::new(1);
        state.initialized = true;
        state.scale = 1.0;
        state.target_scale = 1.0;

        let factor = (-60.0f32 * 0.0016).exp();
        state.zoom_at(
            Point::new(64.0, 64.0),
            factor,
            Size::new(128.0, 128.0),
            0.15,
            64.0,
            start,
        );
        assert!(state.zooming);
        assert!((state.target_scale - factor).abs() < 1e-5);

        let mut clock = start;
        for _ in 0..120 {
            clock += Duration::from_millis(16);
            state.advance_zoom(clock);
        }
        assert!(!state.zooming);
        assert!((state.scale - factor).abs() < 1e-4);

        let pinned = 64.0 - 64.0 * factor;
        assert!((state.offset_x - pinned).abs() < 1e-3);
        assert!((state.offset_y - pinned).abs() < 1e-3);
    }

    #[test]
    fn pinch_zoom_scales_around_cursor() {
        let mut state = State::new(1);
        state.initialized = true;
        state.scale = 2.0;
        state.target_scale = 2.0;
        state.pinch_began = true;
        state.pinch_world_x = 50.0;
        state.pinch_world_z = 25.0;

        state.apply_pinch(Point::new(100.0, 50.0), 0.5, 0.15, 64.0);
        assert!((state.scale - 3.0).abs() < 1e-5);
        assert!((state.offset_x - (100.0 - 50.0 * 3.0)).abs() < 1e-4);
        assert!((state.offset_y - (50.0 - 25.0 * 3.0)).abs() < 1e-4);
    }

    #[test]
    fn a_new_tile_fades_over_100ms_and_never_re_fades() {
        let start = Instant::now();
        let mut state = State::new(1);
        state.now = start;
        let tile = Tile {
            tx: 0,
            tz: 0,
            image: iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]),
        };
        state.register_new_tiles(&[tile], 1, start);
        assert!((state.tile_opacity((0, 0)) - 0.0).abs() < 1e-5);

        state.now = start + Duration::from_millis(50);
        assert!((state.tile_opacity((0, 0)) - 0.5).abs() < 1e-3);

        state.now = start + Duration::from_millis(150);
        assert!((state.tile_opacity((0, 0)) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn tiles_and_status_overlay_build_cleanly() {
        let tiles = vec![Tile {
            tx: 0,
            tz: 0,
            image: iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]),
        }];
        let map = WorldMap::new(1).tiles(tiles, 1).status(true, String::new());
        let _: Element<'_, Message, Theme> = map.view(Tokens::default());
    }
}
