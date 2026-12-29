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
use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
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

/// The two pictures, the alphas eased for them, and the dim over them.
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
    /// Whether pointer parallax is enabled for the background picture.
    pub parallax_enabled: bool,
}

/// The background layer.
pub struct WindowBackground<'a> {
    tokens: Tokens,
    data: BackgroundData,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> WindowBackground<'a> {
    /// The layer for `data`, over the window colour `tokens` carries.
    pub fn new(tokens: Tokens, data: BackgroundData) -> Self {
        Self {
            tokens,
            data,
            _marker: std::marker::PhantomData,
        }
    }

    /// The two slots in order, then the dim, inside the scaled wrapper the
    /// parallax moves.
    pub fn view(self) -> Element<'a, ()> {
        // `stack!` shrinks unless told otherwise, and a shrinking stack clamps its
        // layers to the base layer's intrinsic size: a `Fill` picture would have
        // none. Each layer covers the window.
        let mut layers = stack![].width(Length::Fill).height(Length::Fill);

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

        // The extra spill from the scale covers the edge overlays' push; the
        // widget drives pointer parallax directly on `RedrawRequested` without
        // round-tripping mouse events through `App::update` / `App::view`.
        let has_picture = self.data.custom_a.is_some() || self.data.custom_b.is_some();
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
    use iced::{Element, Length, Theme};

    use super::{
        BURST_MS, BackgroundData, DEBOUNCE_MS, FADE_MS, OVERLAY_OFFSET_RATIO, WindowBackground,
        damp_continuously, ease_in_out, overlay_offset_target, parallax_target,
    };
    use crate::graphics::Tokens;

    #[test]
    fn an_empty_background_draws_the_window_colour() {
        let view: Element<'_, ()> =
            WindowBackground::new(Tokens::default(), BackgroundData::default()).view();

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    /// The dim is a layer of its own even with no picture: its alpha is 0 with no
    /// background set.
    #[test]
    fn the_dim_layer_is_always_there() {
        let data = BackgroundData {
            dim_alpha: 0.0,
            ..BackgroundData::default()
        };
        let view: Element<'_, ()> = WindowBackground::new(Tokens::default(), data).view();

        assert_eq!(view.as_widget().size_hint().height, Length::Fill);
        let _ = Theme::Dark;
    }
    #[test]
    fn the_burst_window_is_the_design_ones() {
        assert_eq!(BURST_MS, 500);
        assert_eq!(DEBOUNCE_MS, 200);
        assert_eq!(FADE_MS, 400.0);
    }

    #[test]
    fn the_ease_is_smoothstep() {
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(0.5), 0.5);
        assert_eq!(ease_in_out(1.0), 1.0);
    }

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
}
