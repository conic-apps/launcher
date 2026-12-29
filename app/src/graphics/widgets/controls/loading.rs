// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A 48-unit circle drawn as a stroked arc with a round cap and a gap, turned
//! once every 1.9s.
//!
//! The arc is rasterized into the renderer's vector atlas as a cached SVG image
//! and only its rotation changes each frame; a `canvas::Canvas` would add a
//! second layer of per-widget state for the same result, while this widget
//! keeps the phase in its own state where [`Widget::update`] can advance it.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock};

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg::{Handle, Svg as SvgImage};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::time::Instant;
use iced::widget::canvas;
use iced::{
    Color, Element, Event, Length, Point, Radians, Rectangle, Size, Theme, Vector, mouse, window,
};

use crate::graphics::theme::Tokens;

/// The SVG's 48-unit view box: what every length here is relative to.
const VIEW_BOX: f32 = 48.0;

/// The circle's radius in view box units; its centre is [`VIEW_BOX`] / 2.
const RADIUS: f32 = 20.0;

/// One turn per 1.9s.
const PERIOD: f64 = 1.9;

/// The icon color's alpha.
const ICON_ALPHA: f32 = 0.9;

/// A spinning arc, shown while something loads.
#[derive(Debug, Clone, Copy)]
pub struct Loading {
    size: f32,
    stroke_width: f32,
    gap: f32,
    icon_color: Color,
}

impl Loading {
    pub fn new(tokens: Tokens) -> Self {
        Self {
            size: 32.0,
            stroke_width: 4.0,
            gap: 6.0,
            icon_color: alpha(tokens.default_text_color, ICON_ALPHA),
        }
    }

    /// The diameter of the circle, in pixels.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The stroke width in the SVG's 48-unit view box.
    pub fn stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = stroke_width;
        self
    }

    /// How much of the ring the stroke leaves unpainted, in view box units,
    /// leaving room for the stroke width too.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The icon color.
    pub fn icon_color(mut self, icon_color: Color) -> Self {
        self.icon_color = icon_color;
        self
    }

    /// How much of the circle the dash covers, as an angle. Clamped at both
    /// ends; the dash is also short by the stroke width because a round cap
    /// straddles the dash's start and paints half its width on each side, so a
    /// dash shortened by only `gap` would close the ring.
    fn arc_sweep(&self) -> f32 {
        ((100.0 - self.gap - self.stroke_width) * 3.6)
            .clamp(0.0, 360.0)
            .to_radians()
    }

    fn extent(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    /// The period of one full turn, in seconds.
    pub const PERIOD_SECS: f64 = PERIOD;

    /// Draws the spinning arc directly into `bounds` at `phase` (`0..1`),
    /// avoiding a child widget or offscreen opacity group when a composite
    /// widget manages its own spinner phase.
    pub fn draw_arc<Renderer: geometry::Renderer>(
        renderer: &mut Renderer,
        bounds: Rectangle,
        stroke_width: f32,
        gap: f32,
        color: Color,
        phase: f32,
    ) {
        if bounds.width < 1.0 || bounds.height < 1.0 || color.a <= 0.001 {
            return;
        }
        let sweep = ((100.0 - gap - stroke_width) * 3.6)
            .clamp(0.0, 360.0)
            .to_radians();
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let handle = arc_handle(stroke_width, sweep);
        let svg = SvgImage::new(handle)
            .color(color)
            .rotation(Radians(phase * std::f32::consts::TAU));
        frame.draw_svg(Rectangle::new(Point::ORIGIN, bounds.size()), svg);
        let geometry = frame.into_geometry();

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

#[derive(Debug)]
struct State {
    /// Turn phase in `0..1`. iced has no process-wide animation tick, so the
    /// phase is measured from this widget's first frame.
    phase: f32,
    tick: Option<Instant>,
}

impl State {
    fn new() -> Self {
        Self {
            phase: 0.0,
            tick: None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Loading
where
    Renderer: geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        self.extent()
    }

    fn size_hint(&self) -> Size<Length> {
        self.extent()
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };

        let state = tree.state.downcast_mut::<State>();

        let tick = *state.tick.get_or_insert(*now);
        state.phase = ((*now - tick).as_secs_f64() / PERIOD).fract() as f32;

        // A spinner never rests, so every frame asks for the next one.
        shell.request_redraw();
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        // An empty box has no geometry worth building.
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }

        let state = tree.state.downcast_ref::<State>();

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let handle = arc_handle(self.stroke_width, self.arc_sweep());
        let svg = SvgImage::new(handle)
            .color(self.icon_color)
            .rotation(Radians(state.phase * std::f32::consts::TAU));
        frame.draw_svg(Rectangle::new(Point::ORIGIN, bounds.size()), svg);
        let geometry = frame.into_geometry();

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

impl<'a, Message, Renderer> From<Loading> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: geometry::Renderer + 'a,
{
    fn from(loading: Loading) -> Self {
        Self::new(loading)
    }
}

fn arc_handle(stroke_width: f32, sweep: f32) -> Handle {
    static ARCS: OnceLock<Mutex<HashMap<(u32, u32), Handle>>> = OnceLock::new();

    let key = (stroke_width.to_bits(), sweep.to_bits());
    let arcs = ARCS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut arcs = arcs.lock().expect("Lock loading arc handles");
    if let Some(handle) = arcs.get(&key) {
        return handle.clone();
    }

    let mut markup =
        String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 48 48\">");

    if sweep <= 0.0001 {
        // Nothing to draw.
    } else if sweep >= std::f32::consts::TAU - 0.0001 {
        let _ = write!(
            markup,
            "<circle cx=\"24\" cy=\"24\" r=\"20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{stroke_width}\" stroke-linecap=\"round\"/>"
        );
    } else {
        let start = -std::f32::consts::FRAC_PI_2;
        let end = start + sweep;
        let end_x = 24.0 + RADIUS * end.cos();
        let end_y = 24.0 + RADIUS * end.sin();
        let large = u8::from(sweep > std::f32::consts::PI);
        let _ = write!(
            markup,
            "<path d=\"M 24 {} A {} {} 0 {large} 1 {end_x} {end_y}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{stroke_width}\" stroke-linecap=\"round\"/>",
            24.0 - RADIUS,
            RADIUS,
            RADIUS,
        );
    }

    markup.push_str("</svg>");
    let handle = Handle::from_memory(markup.into_bytes());
    let _ = arcs.insert(key, handle.clone());
    handle
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
