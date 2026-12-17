// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `shell/overlay-panel.slint`: the full-window panel overlays slide in with —
//! a container 150px narrower than the window, centred, and the four sheared
//! bands that lead it in.
//!
//! The panel owns its own entrance and leave now, the way osu's overlays own a
//! persistent visibility state instead of being rebuilt by the shell. The
//! widget stays mounted while it leaves, clips its own travel, and gates input
//! once it has settled closed; the caller only reports `panel-visible`.
//!
//! The bands and the container share the `.slint` timings: 800ms
//! `ease-out-quint`/`ease-out-sine` in, 500ms `ease-in-quad`/`ease-in-sine`
//! out. The four bands live behind the container and disappear once it covers
//! them.

use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::widget::{canvas, container, mouse_area, opaque, space, stack};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Renderer, Shadow, Size,
    Theme, Vector, Window, window,
};

use crate::graphics::slint_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Animate;

/// How much narrower than the window the container is: `panel-width:
/// max(0px, root.width - 150px)`. It is centred rather than pinned to the left.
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

fn ease_out_sine(x: f32) -> f32 {
    (x.clamp(0.0, 1.0) * FRAC_PI_2).sin()
}

fn ease_in_sine(x: f32) -> f32 {
    1.0 - (x.clamp(0.0, 1.0) * FRAC_PI_2).cos()
}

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

    /// `leaving`: which of the two durations and easings the track is playing.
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

    /// How far the track has travelled: `0` parked a window below, `1` at rest.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// `duration: root.leaving ? root.disappear : root.appear`.
    pub fn duration(&self) -> Duration {
        if self.leaving {
            self.disappear
        } else {
            self.appear
        }
    }

    /// The fraction every band is drawn at, for the tests and for static uses.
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

    pub fn view<'a, Message: 'a>(self) -> Element<'a, Message> {
        let band_width = self.band_width;

        canvas(WaveProgram { waves: self })
            .width(Length::Fixed(band_width))
            .height(Length::Fill)
            .into()
    }
}

/// The canvas state that keeps the bands' own entrance/leave track.
struct WaveState {
    progress: Animation<f32>,
    value: f32,
    started: bool,
    last_shown: bool,
}

impl Default for WaveState {
    fn default() -> Self {
        Self {
            progress: Animation::new(0.0),
            value: 0.0,
            started: false,
            last_shown: false,
        }
    }
}

struct WaveProgram {
    waves: OverlayWaves,
}

impl<Message> canvas::Program<Message> for WaveProgram {
    type State = WaveState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        _bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return None;
        };

        if !state.started || state.last_shown != self.waves.shown {
            state.started = true;
            let target = if self.waves.shown { 1.0 } else { 0.0 };
            let current = state.value;

            if (current - target).abs() > f32::EPSILON {
                let (duration, easing) = if self.waves.shown {
                    (self.waves.appear, Easing::Custom(ease_out_sine))
                } else {
                    (self.waves.disappear, Easing::Custom(ease_in_sine))
                };

                state.progress = Animation::new(current).duration(duration).easing(easing);
                state.progress.go_mut(target, *now);
            } else {
                state.progress = Animation::new(target);
            }

            state.last_shown = self.waves.shown;
        }

        state.value = state.progress.interpolate_with(|value| value, *now);

        if state.progress.is_animating(*now) {
            Some(canvas::Action::request_redraw())
        } else {
            state.value = if self.waves.shown { 1.0 } else { 0.0 };

            None
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let reached = self
            .waves
            .progress
            .map(|progress| progress.clamp(0.0, 1.0))
            .unwrap_or(state.value.clamp(0.0, 1.0));

        if reached <= 0.0 || (reached >= 1.0 && self.waves.shown) {
            return Vec::new();
        }

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let height = frame.height();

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
    tokens: Tokens,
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
            tokens,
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

    /// `panel-width`: the window less 150px.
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
        let width = self.panel_width();
        let height = self.panel_height();
        let tokens = self.tokens;
        let visible = self.panel_visible;
        let background = self.panel_background;

        let panel = opaque(
            container(self.content)
                .width(Length::Fixed(width))
                .height(Length::Fill)
                .style(move |_| container::Style {
                    text_color: None,
                    background: Some(Background::Color(background)),
                    border: Border::default(),
                    shadow: PANEL_SHADOW,
                    snap: true,
                }),
        );

        let panel: Element<'a, Message> = Animate::enter(panel, visible)
            .opacity(1.0, 1.0)
            .translate((0.0, 2.0 * height), (0.0, 0.0))
            .enter_duration(APPEAR)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(DISAPPEAR)
            .leave_easing(Easing::EaseInQuad)
            .gate(true)
            .into();

        let panel = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Top);

        let waves: Element<'a, Message> = OverlayWaves::new(tokens)
            .shown(visible)
            .leaving(!visible)
            .band_width(width)
            .view();

        let waves = container(waves)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Top);

        let dismiss: Element<'a, Message> = match self.closed {
            Some(closed) => mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(closed)
                .into(),
            None => space().width(Length::Fill).height(Length::Fill).into(),
        };

        let root: Element<'a, Message> = stack![dismiss, waves, panel]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'a, Message> = opaque(root);

        let root: Element<'a, Message> = Animate::enter(root, visible)
            .opacity(1.0, 1.0)
            .enter_duration(APPEAR)
            .leave_duration(DISAPPEAR)
            .gate(true)
            .into();

        container(root)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size};

    use super::{OverlayPanel, OverlayWaves, WaveSheet};
    use crate::graphics::theme::Tokens;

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

    /// A closed panel is still laid out full-size so its state survives, but it
    /// gates all input and draws nothing.
    #[test]
    fn a_closed_panel_fills_the_window_without_drawing() {
        let closed: Element<'_, ()> =
            OverlayPanel::new(Tokens::default(), iced::widget::space()).view();

        assert_eq!(closed.as_widget().size_hint().width, Length::Fill);
        assert_eq!(closed.as_widget().size_hint().height, Length::Fill);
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
