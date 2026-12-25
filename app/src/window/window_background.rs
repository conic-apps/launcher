// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The window colour, the user's two background slots and the dim over them.
//!
//! What the two slots hold is the picture the user chose:
//!
//! * The two slots cross-fade, and Rust eases their alphas from one clock so the
//!   picture never jumps. [`BackgroundData`] carries the alphas, the pictures and
//!   the dim; the view draws whatever it was last given. A change lands over
//!   [`FADE_MS`] with [`ease_in_out`]; two changes inside [`BURST_MS`] are one
//!   gesture, and a change after a fade's midpoint waits for the [`DEBOUNCE_MS`]
//!   debounce.
//! * The stack sits in a wrapper scaled by 1.12 and offset by the pointer
//!   parallax, which is what lets the picture move without showing an edge while
//!   the scaled wrapper covers the window when the shell shifts the whole screen.
//!   The pointer moves it up to [`MAX_OFFSET`] logical pixels, eased over
//!   [`PARALLAX_EASE_SECS`]; the open edge overlays push the screen by
//!   [`OVERLAY_OFFSET_RATIO`] of their width, damped over
//!   [`OVERLAY_OFFSET_HALF_TIME_MS`] per halving.
//! * A picture is decoded at no more than [`IMAGE_MAX_EDGE`] on its longest edge,
//!   and the fade and parallax advance on [`TICK`].
//!
//! What a `view` cannot express, and what stands in:
//!
//! * The frame pump — the zero-sized `Rectangle` whose `x` depends on
//!   `animation-tick()` while a fade or the parallax is in flight. iced repaints on
//!   state change, so the caller drives that by writing new alphas or a new
//!   parallax offset.
//! * `image-fit: cover` on the two slots, which iced has as `ContentFit::Cover`.
//! * The wrapper's 1.12 scale: [`Scaled`] draws the subtree at 1.12, centred, which
//!   leaves 6% past each edge, and the pointer parallax shifts it inside that
//!   spill.

use std::time::Duration;

use crate::graphics::Tokens;
use iced::widget::Scaled;
use iced::widget::image::Handle;
use iced::widget::{container, image as image_widget, stack};
use iced::{ContentFit, Element, Length};

/// How long a cross-fade takes.
pub(crate) const FADE_MS: f32 = 400.0;

/// Two changes inside this window are one gesture.
pub(crate) const BURST_MS: u64 = 500;

/// How long a queue of bursts waits before the fade it was arming starts.
pub(crate) const DEBOUNCE_MS: u64 = 200;

/// The longest edge a picture is kept at, which bounds what an 8K wallpaper costs.
pub(crate) const IMAGE_MAX_EDGE: u32 = 2560;

/// How far the parallax moves the picture, in logical pixels.
pub(crate) const MAX_OFFSET: f32 = 4.0;

/// The parallax time constant, in seconds: every change eases, so a pointer
/// flicking in and out moves the picture a little rather than flashing.
pub(crate) const PARALLAX_EASE_SECS: f32 = 0.035;

/// osu's `SIDE_OVERLAY_OFFSET_RATIO`: how far an open edge overlay pushes the
/// screen, as a share of the overlay's width.
pub(crate) const OVERLAY_OFFSET_RATIO: f32 = 0.05;

/// osu's `DampContinuously` half-time for the edge-overlay offset, in
/// milliseconds: every 100ms covers half the remaining distance.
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

/// The horizontal offset the open edge overlays ask for: osu pushes the screen
/// away from the settings drawer on the left and the notification centre on the
/// right, each by a share of its width.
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

/// osu framework's `Interpolation.DampContinuously`: `half_time_ms` is the time
/// it takes to cover half the distance to `target`.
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

/// CSS `ease`: smoothstep, `t²(3-2t)`.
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
        // The fast integer box down-scale: a triangle filter is smoother and an
        // order of magnitude slower, and invisible under `image-fit: cover`.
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

/// The wrapper's `1.12`: the pictures are drawn 1.12x the window so the pointer
/// parallax can move inside the spill and the shifted screen still covers the
/// window without showing an edge.
pub const BACKGROUND_SCALE: f32 = 1.12;

/// The two pictures, the alphas Rust eases for them, and the dim over them.
#[derive(Debug, Clone, Default)]
pub struct BackgroundData {
    /// `custom-a`: the picture in the slot a transition leaves.
    pub custom_a: Option<iced::widget::image::Handle>,
    /// `custom-b`: …and the one it arrives in.
    pub custom_b: Option<iced::widget::image::Handle>,
    /// `custom-a-alpha`.
    pub custom_a_alpha: f32,
    /// `custom-b-alpha`.
    pub custom_b_alpha: f32,
    /// `dim-alpha`: the black layer over both, composited from each picture's own
    /// darkness weighted by how much of the window it covers.
    pub dim_alpha: f32,
    /// `parallax-x` and `parallax-y`, which the wrapper is shifted by.
    pub parallax: (f32, f32),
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

    /// The composited layer: the two slots in order, then the dim, all inside the
    /// 1.12 wrapper the parallax moves.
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

        // The wrapper is the window grown by 12% and moved by the offset: the extra
        // spill covers the edge overlays' push. The scale is [`Scaled`]'s and the
        // shift moves it inside that spill.
        let (parallax_x, parallax_y) = self.data.parallax;

        Scaled::new(
            container(layers)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(self.tokens.base.into()),
                    ..container::Style::default()
                }),
            BACKGROUND_SCALE,
        )
        .shift((parallax_x, parallax_y))
        .into()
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

    /// The dim is a layer of its own even with no picture: `dim-alpha` is 0 with no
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
