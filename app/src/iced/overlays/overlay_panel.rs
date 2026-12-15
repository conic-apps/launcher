// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `shell/overlay-panel.slint`: the full-window panel overlays slide in with —
//! a container 150px narrower than the window, flush left, and the four
//! sheared bands that lead it in.
//!
//! The `.slint` runs a phase machine (`closed`/`starting`/`shown`/`leaving`)
//! with two timers, and the container's `y` — not its opacity or scale, which
//! would put the subtree in a render layer the renderer gives up on above
//! 8192px — carries the whole entrance. A `view` owns neither timers nor
//! animation, so what the port cannot hold is the caller's:
//!
//! * The phase machine, and with it `drawn` and `disappeared`. The caller keeps
//!   the phase, drops the element on `closed`, and mounts its own `Scrim` — the
//!   `.slint` mounts the scrim from the overlay's own band of the window, not
//!   from this component.
//! * The travel of the container and of the bands. [`OverlayPanel`] draws the
//!   panel at its resting position, and [`OverlayWaves`] takes the fraction the
//!   caller's 800ms/500ms track has reached, so a caller that wants the motion
//!   mounts the waves itself above the resting panel. iced cannot offset a
//!   container, only pad it inside its parent.
//! * `clip: true` on the root, which cuts the part of the container that has not
//!   arrived yet. Nothing needs it once the panel rests at `y: 0px`.
//!
//! What the port does keep: the panel's width, its `panel-background`, the
//! 10px drop shadow, the press on the scrim reporting `closed`, and the press on
//! the panel stopping there ([`opaque`]).

use std::time::Duration;

use iced::widget::{canvas, container, mouse_area, opaque, space};
use iced::{
    Background, Color, Element, Length, Point, Rectangle, Renderer, Shadow, Size, Theme, Vector,
};

use crate::iced_frontend::graphics::slint_mix;
use crate::iced_frontend::graphics::theme::Tokens;

/// How much narrower than the window the container is, all of it taken from
/// the right: `panel-width: max(0px, root.width - 150px)` at `x: 0`.
const PANEL_MARGIN: f32 = 150.0;

/// `drop-shadow-color: #00000033`, `drop-shadow-blur: 10px`.
const PANEL_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0x33 as f32 / 255.0),
    offset: Vector::ZERO,
    blur_radius: 10.0,
};

/// The four bands' `tilt`, `rest` and `accent`, in the order they stack.
const WAVES: [(f32, f32, f32); 4] = [
    (0.231, -0.93, 0.68),
    (-0.123, -0.56, 0.54),
    (0.07, -0.39, 0.40),
    (-0.035, -0.22, 0.26),
];

/// The `.slint` `appear` / `disappear` defaults, shared with the container.
const APPEAR: Duration = Duration::from_millis(800);
const DISAPPEAR: Duration = Duration::from_millis(500);

/// One band of the entrance: a sheared strip as wide as the container, sized to
/// its own bounds so the path is not scaled to fit.
#[derive(Debug, Clone, Copy)]
pub struct WaveSheet {
    band_width: f32,
    band_thickness: f32,
    band_tilt: f32,
    fill: Color,
}

impl WaveSheet {
    /// A band with no width, height or tilt.
    pub fn new(fill: Color) -> Self {
        Self {
            band_width: 0.0,
            band_thickness: 0.0,
            band_tilt: 0.0,
            fill,
        }
    }

    /// `band-width`.
    pub fn band_width(mut self, band_width: f32) -> Self {
        self.band_width = band_width;
        self
    }

    /// `band-thickness`: the height measured vertically, before the shear widens
    /// the box.
    pub fn band_thickness(mut self, band_thickness: f32) -> Self {
        self.band_thickness = band_thickness;
        self
    }

    /// `band-tilt`: how far the edges drop across the width; negative rises.
    pub fn band_tilt(mut self, band_tilt: f32) -> Self {
        self.band_tilt = band_tilt;
        self
    }

    /// The `over` the sheet's box carries above the band proper.
    fn over(&self) -> f32 {
        if self.band_tilt < 0.0 {
            -self.band_tilt
        } else {
            0.0
        }
    }

    /// The `under` the sheet's box carries below it.
    fn under(&self) -> f32 {
        if self.band_tilt > 0.0 {
            self.band_tilt
        } else {
            0.0
        }
    }

    /// The band's own box: its height is the thickness plus both edges' fall.
    pub fn size(&self) -> Size {
        Size::new(
            self.band_width,
            self.band_thickness + self.over() + self.under(),
        )
    }

    /// The sheared quadrilateral, in the sheet's own coordinates.
    fn path(&self) -> canvas::Path {
        let (over, under) = (self.over(), self.under());

        canvas::Path::new(|builder| {
            builder.move_to(Point::new(0.0, over));
            builder.line_to(Point::new(self.band_width, under));
            builder.line_to(Point::new(self.band_width, under + self.band_thickness));
            builder.line_to(Point::new(0.0, over + self.band_thickness));
            builder.close();
        })
    }
}

/// The bands that lead the container in.
///
/// Each is a sheet one and a half windows tall, parked with its top edge at the
/// window's bottom and drawn up to its own resting height. All four share one
/// curve pair and differ only in how far they travel, which is what crosses
/// their edges into a stack.
#[derive(Debug, Clone, Copy)]
pub struct OverlayWaves {
    tokens: Tokens,
    shown: bool,
    leaving: bool,
    band_width: f32,
    appear: Duration,
    disappear: Duration,
    progress: Option<f32>,
}

impl OverlayWaves {
    /// The `.slint` defaults: parked, arriving, and as wide as nothing.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            shown: false,
            leaving: false,
            band_width: 0.0,
            appear: APPEAR,
            disappear: DISAPPEAR,
            progress: None,
        }
    }

    /// `shown`: whether the container has arrived, and the bands are covered by
    /// it.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// `leaving`: which of the two durations and easings the caller's track is
    /// playing.
    pub fn leaving(mut self, leaving: bool) -> Self {
        self.leaving = leaving;
        self
    }

    /// `band-width`.
    pub fn band_width(mut self, band_width: f32) -> Self {
        self.band_width = band_width;
        self
    }

    /// `appear`.
    pub fn appear(mut self, appear: Duration) -> Self {
        self.appear = appear;
        self
    }

    /// `disappear`.
    pub fn disappear(mut self, disappear: Duration) -> Self {
        self.disappear = disappear;
        self
    }

    /// How far the caller's track has travelled: `0` parked a window below,
    /// `1` at rest. The `.slint` animates it; a `view` cannot, so the caller
    /// hands it back. Left unset, it follows `shown`.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// `duration: root.leaving ? root.disappear : root.appear`, for the caller's
    /// timer.
    pub fn duration(&self) -> Duration {
        if self.leaving {
            self.disappear
        } else {
            self.appear
        }
    }

    /// The fraction every band is drawn at.
    fn reached(&self) -> f32 {
        self.progress
            .unwrap_or(if self.shown { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0)
    }

    /// The four bands' sheets, resting on `top`'s scale.
    fn sheets(&self) -> Vec<(WaveSheet, f32)> {
        WAVES
            .iter()
            .map(|&(tilt, rest, accent)| {
                let sheet = WaveSheet::new(slint_mix(
                    self.tokens.base,
                    self.tokens.lavender,
                    1.0 - accent,
                ))
                .band_width(self.band_width)
                .band_tilt(tilt * self.band_width);

                (sheet, rest)
            })
            .collect()
    }

    pub fn view<Message: 'static>(self) -> Element<'static, Message> {
        let band_width = self.band_width;

        canvas(WaveCanvas { waves: self })
            .width(Length::Fixed(band_width))
            .height(Length::Fill)
            .into()
    }
}

/// Draws the four bands at the height the caller's track has reached.
struct WaveCanvas {
    waves: OverlayWaves,
}

impl<Message> canvas::Program<Message> for WaveCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let height = frame.height();
        let reached = self.waves.reached();

        for (sheet, rest) in self.waves.sheets() {
            let sheet = sheet.band_thickness(1.5 * height);
            let parked = height;
            let resting = rest * height;
            let top = parked + (resting - parked) * reached;
            let fill = sheet.fill;

            frame.with_save(|frame| {
                frame.translate(Vector::new(0.0, top));
                frame.fill(&sheet.path(), fill);
            });
        }

        vec![frame.into_geometry()]
    }
}

/// The shell of a full-window panel overlay: the sliding container and the bands
/// that lead it in.
pub struct OverlayPanel<'a, Message> {
    content: Element<'a, Message>,
    panel_visible: bool,
    panel_background: Color,
    window_size: Size,
    closed: Option<Message>,
}

impl<'a, Message> OverlayPanel<'a, Message> {
    /// The `.slint` defaults: closed, a `base` container, and no window yet.
    pub fn new(tokens: Tokens, content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            panel_visible: false,
            panel_background: tokens.base,
            window_size: Size::ZERO,
            closed: None,
        }
    }

    /// `panel-visible`.
    pub fn panel_visible(mut self, panel_visible: bool) -> Self {
        self.panel_visible = panel_visible;
        self
    }

    /// `panel-background`: a colour, or a mix the panels tint with their accent.
    pub fn panel_background(mut self, panel_background: Color) -> Self {
        self.panel_background = panel_background;
        self
    }

    /// The window the panel is measured against. `panel-width` and
    /// `panel-height` are read from it; the `.slint` reads `root.width` and
    /// `root.height` instead, and a `view` cannot measure its window.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// `closed`: a press landed on the scrim, or Escape was pressed.
    pub fn on_closed(mut self, closed: Message) -> Self {
        self.closed = Some(closed);
        self
    }

    /// `panel-width`: the window less 150px, taken from the right.
    pub fn panel_width(&self) -> f32 {
        (self.window_size.width - PANEL_MARGIN).max(0.0)
    }

    /// `panel-height`: the window's own height.
    pub fn panel_height(&self) -> f32 {
        self.window_size.height
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        if !self.panel_visible {
            return space().into();
        }

        let background = self.panel_background;
        let width = self.panel_width();

        let panel = opaque(
            container(self.content)
                .width(Length::Fixed(width))
                .height(Length::Fill)
                .style(move |_| container::Style {
                    text_color: None,
                    background: Some(Background::Color(background)),
                    border: iced::Border::default(),
                    shadow: PANEL_SHADOW,
                    snap: true,
                }),
        );

        // The container sits at the left edge; the rest of the window is the
        // scrim's, which the caller mounts. A press there closes.
        let laid_out: Element<'a, Message> = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::Alignment::Start)
            .into();

        // The container arrives from two window heights below: the `.slint`'s
        // `panel-y` travel, which is the one part of its entrance a `view` can
        // still own.
        let laid_out: Element<'a, Message> =
            crate::iced_frontend::graphics::widgets::SlideIn::new(laid_out).into();

        match self.closed {
            Some(closed) => mouse_area(laid_out).on_press(closed).into(),
            None => laid_out,
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size};

    use super::{OverlayPanel, OverlayWaves, WaveSheet};
    use crate::iced_frontend::graphics::theme::Tokens;

    /// The container is the window less 150px, and as tall as the window.
    #[test]
    fn the_panel_is_the_window_less_150px() {
        let panel: Element<'_, ()> = OverlayPanel::new(Tokens::default(), iced::widget::space())
            .window_size(Size::new(1280.0, 720.0))
            .panel_visible(true)
            .view();

        assert_eq!(panel.as_widget().size_hint().height, Length::Fill);

        let closed: OverlayPanel<'_, ()> =
            OverlayPanel::new(Tokens::default(), iced::widget::space())
                .window_size(Size::new(1280.0, 720.0));
        assert!((closed.panel_width() - 1130.0).abs() < f32::EPSILON);
        assert!((closed.panel_height() - 720.0).abs() < f32::EPSILON);

        // A window narrower than the margin leaves no container at all.
        let narrow: OverlayPanel<'_, ()> =
            OverlayPanel::new(Tokens::default(), iced::widget::space())
                .window_size(Size::new(100.0, 100.0));
        assert!((narrow.panel_width() - 0.0).abs() < f32::EPSILON);
    }

    /// A closed panel draws nothing, which is what `phase == "closed"` amounts
    /// to once the leave is the caller's.
    #[test]
    fn a_closed_panel_draws_nothing() {
        let closed: Element<'_, ()> =
            OverlayPanel::new(Tokens::default(), iced::widget::space()).view();

        assert_eq!(closed.as_widget().size_hint().width, Length::Shrink);
        assert_eq!(closed.as_widget().size_hint().height, Length::Shrink);
    }

    /// The band's box carries the shear's fall above or below the band proper.
    #[test]
    fn a_sheared_band_carries_its_tilt_in_its_box() {
        let falling = WaveSheet::new(iced::Color::WHITE)
            .band_width(100.0)
            .band_thickness(50.0)
            .band_tilt(20.0);
        assert!((falling.size().height - 70.0).abs() < f32::EPSILON);

        let rising = falling.band_tilt(-20.0);
        assert!((rising.size().height - 70.0).abs() < f32::EPSILON);

        let level = rising.band_tilt(0.0);
        assert!((level.size().height - 50.0).abs() < f32::EPSILON);
    }

    /// Unset, the travel follows `shown`; set, it wins; and the duration follows
    /// `leaving`.
    #[test]
    fn the_waves_take_the_travel_the_caller_reports() {
        let tokens = Tokens::default();

        let shown = OverlayWaves::new(tokens).shown(true);
        assert!((shown.reached() - 1.0).abs() < f32::EPSILON);

        let parked = OverlayWaves::new(tokens).shown(false);
        assert!((parked.reached() - 0.0).abs() < f32::EPSILON);

        let halfway = OverlayWaves::new(tokens).shown(true).progress(0.5);
        assert!((halfway.reached() - 0.5).abs() < f32::EPSILON);

        assert_eq!(
            OverlayWaves::new(tokens).leaving(true).duration(),
            super::DISAPPEAR
        );
        assert_eq!(OverlayWaves::new(tokens).duration(), super::APPEAR);
    }
}
