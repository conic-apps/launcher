// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/audio-visualizer.slint`: the spectrum bars behind the footer
//! bar, and the idle baseline that stands in when nothing is playing.
//!
//! The bars are drawn, not composed: each is a rounded box filled with a linear
//! gradient that depends on its own level, its count is the laid-out width
//! divided by `min-bar-width`, and both need the draw pass. The spectrum itself
//! arrives as `levels`, one bar height per bar in `0..1` of the height — the
//! conversion from the analyser's bins is the caller's, as it is in the `.slint`
//! file, where `globals/music.slint` holds what Rust pushed.
//!
//! What the `.slint` file has that a widget does not:
//!
//! * `resized(bar-count)` becomes [`Message::Resized`]. The `.slint` fires it on
//!   `init` and on `changed bar-count`; here it is published on the first frame
//!   and whenever a layout gave the block another bar count, since the analyser's
//!   resolution follows it.
//! * The zero-sized frame pump (`if root.visible && root.live`) asked Slint for a
//!   frame per tick, so Rust could push a new spectrum every frame. `update` asks
//!   for the next frame for as long as `live` is set, which is the same request.
//! * `opacity: 0.3` on the footer's copy: iced has no per-subtree opacity, so the
//!   value is a property here and multiplies into every fill this block draws.
//! * `animation-tick()` is not in the port: the live bars are drawn from the
//!   levels they were handed, which is what the `.slint` file drew too — the tick
//!   only existed to schedule the frames.

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::widget::canvas;
use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
    window,
};

use crate::iced_frontend::graphics::Tokens;

/// The height `states [ block when !root.fill { height: 48px } ]` gives the block
/// when it does not fill its parent.
const HEIGHT: f32 = 48.0;

/// `border-radius: root.fill ? 0 : 8px`.
const RADIUS: f32 = 8.0;

/// `clamp(floor(width / min-bar-width), 32, 256)`.
const MIN_BAR_COUNT: usize = 32;
const MAX_BAR_COUNT: usize = 256;

/// `min-bar-width`'s default: the width one bar is given, at least.
const MIN_BAR_WIDTH: f32 = 8.0;

/// `gap-ratio`: the share of a bar's slot the gap takes, so widening it narrows
/// the bars without changing their count.
const GAP_RATIO: f32 = 0.5;

/// The floor that keeps a silent bar visible.
const MIN_BAR_HEIGHT: f32 = 1.0;

/// The idle baseline's `height`.
const IDLE_HEIGHT: f32 = 2.0;

/// This block's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `resized(bar-count)`: the count the analyser's resolution follows.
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
    /// The `.slint` component's defaults: a 48px block that draws its own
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

    /// `fill`: take the whole container and drop the block's own border radius.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// `transparent`: draw no background, keeping the radius.
    pub fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// `live`: the spectrum rather than the idle baseline.
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// `levels`: one bar height per bar, `0..1` of the block's height.
    pub fn levels(mut self, levels: &'a [f32]) -> Self {
        self.levels = levels;
        self
    }

    /// `min-bar-width`: the container width divided by this is the bar count.
    pub fn min_bar_width(mut self, min_bar_width: f32) -> Self {
        self.min_bar_width = min_bar_width;
        self
    }

    /// The alpha every fill takes. The `.slint` file's footer sets `opacity: 0.3`
    /// on this block; iced has no subtree opacity, so it is carried per colour.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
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

    /// `clamp(floor(width / min-bar-width), 32, 256)`.
    fn bar_count(&self, width: f32) -> usize {
        let count = (width / self.min_bar_width).floor();

        // A width that is not a number yet — the first layout of a filling block —
        // takes the floor, as the `.slint` file's `init` does.
        if count.is_finite() {
            (count as usize).clamp(MIN_BAR_COUNT, MAX_BAR_COUNT)
        } else {
            MIN_BAR_COUNT
        }
    }

    /// `bar-gap: max(1px, floor(bar-width * gap-ratio / 1px) * 1px)`.
    fn bar_gap(bar_width: f32) -> f32 {
        (bar_width * GAP_RATIO).floor().max(1.0)
    }

    /// The colours carry the caller's opacity, since neither renderer fades a
    /// subtree.
    fn faded(&self, mut color: Color) -> Color {
        color.a *= self.opacity;
        color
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
    Renderer: iced::advanced::Renderer + geometry::Renderer,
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

        // `background: (fill || transparent) ? transparent : Theme.mantle`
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
                visualizer.faded(tokens.mantle),
            );
        }

        // Nothing to draw bars into.
        if bounds.width < 1.0 || bounds.height < 1.0 {
            return;
        }

        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let count = visualizer.bar_count(bounds.width);
        let bar_width = bounds.width / count as f32;
        let width = (bar_width - AudioVisualizer::bar_gap(bar_width)).max(0.0);
        let height = bounds.height;
        let radius = |height: f32| width.min(height) / 2.0;

        if visualizer.live {
            // One bar per level, at the slot `bar-width` gives its index; a level
            // past `0..1` stands as it is, and the frame's bounds clip it.
            for (index, level) in visualizer.levels.iter().enumerate() {
                let bar_height = (level * height).max(MIN_BAR_HEIGHT);
                let top = height - bar_height;

                let path = canvas::Path::rounded_rectangle(
                    Point::new((index as f32 * bar_width).floor(), top),
                    Size::new(width, bar_height),
                    radius(bar_height).into(),
                );

                // `@linear-gradient(0deg, lavender 0%, lavender.mix(blue, level)
                // 100%)`: from the bar's bottom to its top, so the taller the
                // level the bluer its cap.
                let gradient =
                    canvas::gradient::Linear::new(Point::new(0.0, height), Point::new(0.0, top))
                        .add_stop(0.0, visualizer.faded(tokens.lavender))
                        .add_stop(
                            1.0,
                            visualizer.faded(mix(tokens.lavender, tokens.blue, *level)),
                        );

                frame.fill(&path, gradient);
            }
        } else {
            for index in 0..count {
                let path = canvas::Path::rounded_rectangle(
                    Point::new((index as f32 * bar_width).floor(), height - IDLE_HEIGHT),
                    Size::new(width, IDLE_HEIGHT),
                    radius(IDLE_HEIGHT).into(),
                );

                frame.fill(&path, visualizer.faded(tokens.surface_2));
            }
        }

        let geometry = frame.into_geometry();

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    }
}

impl<'a> From<Bars<'a>> for Element<'a, Message> {
    fn from(bars: Bars<'a>) -> Self {
        Self::new(bars)
    }
}

/// `Color.mix(other, factor)`, which Slint takes towards `other` by `factor`.
fn mix(from: Color, to: Color, factor: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * factor,
        g: from.g + (to.g - from.g) * factor,
        b: from.b + (to.b - from.b) * factor,
        a: from.a + (to.a - from.a) * factor,
    }
}

#[cfg(test)]
mod tests {
    use super::{AudioVisualizer, MAX_BAR_COUNT, MIN_BAR_COUNT};
    use crate::iced_frontend::graphics::Tokens;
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

    /// `bar-gap: max(1px, floor(bar-width * 0.5) * 1px)`: half of the slot,
    /// never below a pixel.
    #[test]
    fn the_gap_is_half_a_slot_with_a_floor_of_one_pixel() {
        assert_eq!(AudioVisualizer::bar_gap(1.0), 1.0);
        assert_eq!(AudioVisualizer::bar_gap(5.0), 2.0);
        assert_eq!(AudioVisualizer::bar_gap(8.0), 4.0);
    }

    /// The `.slint` component is 48px tall unless `fill` makes it take the box it
    /// is given.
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
