// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The spectrum bars behind the footer
//! bar, and the idle baseline that stands in when nothing is playing.
//!
//! The bars are drawn, not composed: each is a rounded box filled with a linear
//! gradient that depends on its own level, its count is the laid-out width
//! divided by the minimum bar width, and both need the draw pass. The spectrum
//! arrives as one bar height per bar in `0..1` of the height — the caller
//! converts the analyser's bins.
//!
//! * [`Message::Resized`] carries the bar count on the first frame and whenever
//!   a layout changes it, since the analyser's resolution follows it.
//! * `update` asks for the next frame while `live` is set, so a new spectrum is
//!   drawn every tick.
//! * A parent that needs the footer's 30% opacity wraps this block in
//!   [`iced::widget::Faded`], which fades the bars as one picture.

use std::time::Duration;

/// The visualizer's frame rate: the analyser smooths on 60Hz and the visualizer
/// reads it once per frame.
pub(crate) const TICK: Duration = Duration::from_millis(16);

/// The mapping of the analyser's bins onto bar heights.
///
/// Every bar is normalised against the loudest bar of the frame, which needs a
/// pass over all of them first, and the decaying peak is state only a writer may
/// keep.
#[derive(Debug, Default)]
pub(crate) struct BarLevels {
    bar_count: usize,
    peak_level: f32,
}

impl BarLevels {
    const MIN_DB: f32 = -70.0;
    const PEAK_DECAY: f32 = 0.97;
    const MIN_PEAK_LEVEL: f32 = 0.05;
    const BINS_PER_BAR: usize = 4;
    const MIN_FFT_SIZE: usize = 256;
    const MAX_FFT_SIZE: usize = 16384;
    const MIN_FREQUENCY: f64 = 200.0;
    const MAX_FREQUENCY: f64 = 4000.0;

    /// The FFT size that keeps a roughly constant bins-per-bar ratio.
    pub(crate) fn fft_size_for_bars(bar_count: usize) -> usize {
        let bins = bar_count * Self::BINS_PER_BAR;
        let mut size = Self::MIN_FFT_SIZE;
        while size < bins * 2 {
            size *= 2;
        }

        size.min(Self::MAX_FFT_SIZE)
    }

    /// Sets the number of bars the next frame maps to.
    pub(crate) fn resize(&mut self, bar_count: usize) {
        self.bar_count = bar_count;
    }

    /// The number of bars the analyser currently maps to.
    pub(crate) fn bar_count(&self) -> usize {
        self.bar_count
    }

    /// One frame of bars: `bins` in dB turned into `bar_count` levels in `0..=1`.
    ///
    /// `out` is the caller's and is cleared first, so the same buffer can be
    /// reused every frame rather than allocating sixty times a second.
    pub(crate) fn sample(&mut self, bins: &[f32], sample_rate: f64, out: &mut Vec<f32>) {
        out.clear();
        if self.bar_count == 0 || bins.is_empty() || sample_rate <= 0.0 {
            return;
        }

        let nyquist = sample_rate / 2.0;
        let bin_count = bins.len();
        let max_bin = ((bin_count as f64) * (Self::MAX_FREQUENCY / nyquist))
            .round()
            .max(1.0) as usize;
        let min_bin = Self::min_bin(bin_count, nyquist, max_bin);
        let min_log_bin = min_bin.max(1);

        out.reserve(self.bar_count);
        let mut frame_max = 0.0f32;
        for bar in 0..self.bar_count {
            let ratio = bar as f64 / self.bar_count as f64;
            let position = min_log_bin as f64 * (max_bin as f64 / min_log_bin as f64).powf(ratio);
            let lower = (position.floor() as usize).min(max_bin);
            let upper = (lower + 1).min(max_bin);
            let fraction = (position - position.floor()) as f32;
            let low = bins.get(lower).copied().unwrap_or(f32::NEG_INFINITY);
            let high = bins.get(upper).copied().unwrap_or(f32::NEG_INFINITY);
            let db = if low.is_finite() && high.is_finite() {
                low + (high - low) * fraction
            } else if high.is_finite() {
                high
            } else {
                low
            };
            let value = if db <= Self::MIN_DB {
                0.0
            } else {
                (db - Self::MIN_DB) / -Self::MIN_DB
            };
            if value > frame_max {
                frame_max = value;
            }
            out.push(value);
        }

        self.peak_level = frame_max
            .max(self.peak_level * Self::PEAK_DECAY)
            .max(Self::MIN_PEAK_LEVEL);
        let scale = 1.0 / self.peak_level;
        for level in out.iter_mut() {
            *level = (*level * scale).min(1.0);
        }
    }

    fn min_bin(bin_count: usize, nyquist: f64, max_bin: usize) -> usize {
        let bin = ((bin_count as f64) * (Self::MIN_FREQUENCY / nyquist))
            .round()
            .max(0.0) as usize;

        bin.min(max_bin.saturating_sub(1))
    }
}

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::border::Radius;
use iced::gradient::{Gradient, Linear};
use iced::{
    Background, Border, Color, Element, Event, Length, Radians, Rectangle, Shadow, Size, Theme,
    mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::color_mix;

/// The block height when it does not fill its parent.
const HEIGHT: f32 = 48.0;

/// The block's corner radius.
const RADIUS: f32 = 8.0;

/// Bounds on the bar count.
const MIN_BAR_COUNT: usize = 32;
const MAX_BAR_COUNT: usize = 256;

/// The default minimum width given to one bar.
const MIN_BAR_WIDTH: f32 = 8.0;

/// The share of a bar's slot the gap takes, so widening it narrows the bars
/// without changing their count.
const GAP_RATIO: f32 = 0.5;

/// The floor that keeps a silent bar visible.
const MIN_BAR_HEIGHT: f32 = 1.0;

/// The idle baseline's height.
const IDLE_HEIGHT: f32 = 2.0;

/// This block's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The bar count the analyser's resolution follows.
    Resized(usize),
}

/// The spectrum bars, or the idle baseline when nothing plays.
#[derive(Debug, Clone, Copy)]
pub struct AudioVisualizer<'a> {
    fill: bool,
    transparent: bool,
    live: bool,
    levels: &'a [f32],
    min_bar_width: f32,
    opacity: f32,
}

impl<'a> AudioVisualizer<'a> {
    /// The defaults: a 48px block that draws its own
    /// background, the idle baseline, no bars and one bar per 8px.
    pub fn new() -> Self {
        Self {
            fill: false,
            transparent: false,
            live: false,
            levels: &[],
            min_bar_width: MIN_BAR_WIDTH,
            opacity: 1.0,
        }
    }

    /// Scales the painted bars' and background's alpha directly, avoiding an
    /// offscreen compositor group since the bars do not overlap.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Take the whole container and drop the block's own border radius.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Draw no background, keeping the radius.
    pub fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// Draw the spectrum rather than the idle baseline.
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// One bar height per bar, `0..1` of the block's height.
    pub fn levels(mut self, levels: &'a [f32]) -> Self {
        self.levels = levels;
        self
    }

    /// The container width divided by this is the bar count.
    #[cfg(test)]
    pub fn min_bar_width(mut self, min_bar_width: f32) -> Self {
        self.min_bar_width = min_bar_width;
        self
    }

    /// The block's box, as [`Widget::size`] reports it.
    fn extent(&self) -> Size<Length> {
        Size::new(
            Length::Fill,
            if self.fill {
                Length::Fill
            } else {
                Length::Fixed(HEIGHT)
            },
        )
    }

    /// The bar count for `width`, clamped to the design bounds.
    fn bar_count(&self, width: f32) -> usize {
        let count = (width / self.min_bar_width).floor();

        // A width that is not a number yet — the first layout of a filling block —
        // takes the floor.
        if count.is_finite() {
            (count as usize).clamp(MIN_BAR_COUNT, MAX_BAR_COUNT)
        } else {
            MIN_BAR_COUNT
        }
    }

    /// The gap between bars, never below a pixel.
    fn bar_gap(bar_width: f32) -> f32 {
        (bar_width * GAP_RATIO).floor().max(1.0)
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        Element::new(Bars {
            tokens,
            visualizer: *self,
        })
    }
}

impl Default for AudioVisualizer<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The block as a widget: it needs the draw pass for its gradients and its own
/// state for the bar count it last reported.
struct Bars<'a> {
    tokens: Tokens,
    visualizer: AudioVisualizer<'a>,
}

#[derive(Debug, Default)]
struct State {
    /// The count the last [`Message::Resized`] carried, so a redraw that did not
    /// change it reports nothing.
    reported: Option<usize>,
}

impl<Renderer> Widget<Message, Theme, Renderer> for Bars<'_>
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        self.visualizer.extent()
    }

    fn size_hint(&self) -> Size<Length> {
        self.visualizer.extent()
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let extent = self.visualizer.extent();

        layout::atomic(limits, extent.width, extent.height)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(_)) = event else {
            return;
        };

        // The frame pump: a live spectrum is pushed by the caller frame by frame,
        // so this block asks for every frame while it is showing one.
        if self.visualizer.live {
            shell.request_redraw();
        }

        let count = self.visualizer.bar_count(layout.bounds().width);
        let state = tree.state.downcast_mut::<State>();

        if state.reported != Some(count) {
            state.reported = Some(count);
            shell.publish(Message::Resized(count));
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let visualizer = &self.visualizer;
        let tokens = self.tokens;
        let opacity = visualizer.opacity;
        if opacity <= 0.0 {
            return;
        }
        let fade = |mut color: Color| {
            color.a *= opacity;
            color
        };

        if !visualizer.fill && !visualizer.transparent {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: RADIUS.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                fade(tokens.mantle),
            );
        }

        // Nothing to draw bars into.
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }

        let count = visualizer.bar_count(bounds.width);
        let bar_width = bounds.width / count as f32;
        let width = (bar_width - AudioVisualizer::bar_gap(bar_width)).max(0.0);
        let height = bounds.height;
        let radius = |height: f32| width.min(height) / 2.0;

        if visualizer.live {
            let base_color = fade(tokens.lavender);
            for (index, level) in visualizer.levels.iter().enumerate() {
                let bar_height = (level * height).max(MIN_BAR_HEIGHT);
                let top = (height - bar_height).max(0.0);
                let bar_height = height - top;
                if bar_height <= 0.0 || width <= 0.0 {
                    continue;
                }

                let gradient = Linear::new(Radians(0.0))
                    .add_stop(0.0, base_color)
                    .add_stop(1.0, fade(color_mix(tokens.lavender, tokens.blue, *level)));

                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: bounds.x + (index as f32 * bar_width).floor(),
                            y: bounds.y + top,
                            width,
                            height: bar_height,
                        },
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: Radius::from(radius(bar_height)),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    },
                    Background::Gradient(Gradient::Linear(gradient)),
                );
            }
        } else {
            let idle_color = fade(tokens.surface_2);
            for index in 0..count {
                let bar_height = IDLE_HEIGHT;
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: bounds.x + (index as f32 * bar_width).floor(),
                            y: bounds.y + height - bar_height,
                            width,
                            height: bar_height,
                        },
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: Radius::from(radius(bar_height)),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    },
                    idle_color,
                );
            }
        }
    }
}

impl<'a> From<Bars<'a>> for Element<'a, Message> {
    fn from(bars: Bars<'a>) -> Self {
        Self::new(bars)
    }
}

#[cfg(test)]
mod tests {
    use super::{AudioVisualizer, MAX_BAR_COUNT, MIN_BAR_COUNT};
    use crate::graphics::Tokens;
    use iced::{Element, Length};

    #[test]
    fn the_bar_count_follows_the_width_and_stops_at_both_ends() {
        let visualizer = AudioVisualizer::new();

        // 100 / 8 = 12, under the floor of 32.
        assert_eq!(visualizer.bar_count(100.0), MIN_BAR_COUNT);
        // 400 / 8 = 50.
        assert_eq!(visualizer.bar_count(400.0), 50);
        // 4000 / 8 = 500, over the cap of 256.
        assert_eq!(visualizer.bar_count(4000.0), MAX_BAR_COUNT);
    }

    #[test]
    fn a_narrower_min_bar_width_asks_for_more_bars() {
        let visualizer = AudioVisualizer::new().min_bar_width(2.0);

        assert_eq!(visualizer.bar_count(400.0), 200);
    }

    /// Half of the slot, never below a pixel.
    #[test]
    fn the_gap_is_half_a_slot_with_a_floor_of_one_pixel() {
        assert_eq!(AudioVisualizer::bar_gap(1.0), 1.0);
        assert_eq!(AudioVisualizer::bar_gap(5.0), 2.0);
        assert_eq!(AudioVisualizer::bar_gap(8.0), 4.0);
    }

    /// The block is 48px tall unless `fill` makes it take the box it is given.
    #[test]
    fn a_block_that_does_not_fill_is_forty_eight_pixels_tall() {
        let element: Element<'_, super::Message> = AudioVisualizer::new().view(Tokens::default());
        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fixed(48.0));

        let element: Element<'_, super::Message> =
            AudioVisualizer::new().fill(true).view(Tokens::default());

        assert_eq!(element.as_widget().size_hint().height, Length::Fill);
    }
}
