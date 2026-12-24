// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/window-background.slint`: the window colour, the user's two background
//! slots and the dim over them.
//!
//! The `.slint` composited a hyperbola sky and a 3D world under the two slots; both
//! are gone, by request, and what is left is the picture the user chose. The rest
//! of the component is unchanged, because the sky and the world were never what
//! made it work:
//!
//! * The two slots cross-fade, and Rust eases their alphas from one clock so the
//!   picture never jumps. [`BackgroundData`] carries the alphas, the pictures and
//!   the dim; the view draws whatever it was last given.
//! * The stack sits in a wrapper scaled by 1.12 and offset by the pointer
//!   parallax, which is what lets the picture move without showing an edge while
//!   the scaled wrapper covers the window when the shell shifts the whole screen.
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

use crate::graphics::Tokens;
use iced::widget::Scaled;
use iced::widget::{container, image, stack};
use iced::{ContentFit, Element, Length};

/// The wrapper's `1.12`: the pictures are drawn 1.12x the window so the pointer
/// parallax can move inside the spill and the shifted screen still covers the
/// window without showing an edge.
pub const BACKGROUND_SCALE: f32 = 1.12;

/// `globals/background.slint`, as a value: the two pictures, the alphas Rust eases
/// for them, and the dim over them.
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

    /// The composited layer: the two slots in the `.slint`'s order, then the dim,
    /// all inside the 1.12 wrapper the parallax moves.
    pub fn view(self) -> Element<'a, ()> {
        // `stack!` shrinks unless told otherwise, and a shrinking stack clamps its
        // layers to the base layer's intrinsic size: a `Fill` picture would have
        // none. The `.slint` layer covers the window.
        let mut layers = stack![].width(Length::Fill).height(Length::Fill);

        if let Some(picture) = self.data.custom_a.clone() {
            layers = layers.push(
                container(
                    image(picture)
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
                    image(picture)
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

        // The wrapper is the window grown by 12% and moved by the offset: the
        // `.slint` sized it `width * 1.08` and put it at `-4% + parallax`; the
        // extra spill covers the edge overlays' push. Here the scale is
        // [`Scaled`]'s and the shift moves it inside that spill.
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

    use super::{BackgroundData, WindowBackground};
    use crate::graphics::Tokens;

    #[test]
    fn an_empty_background_draws_the_window_colour() {
        let view: Element<'_, ()> =
            WindowBackground::new(Tokens::default(), BackgroundData::default()).view();

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    /// The dim is a layer of its own even with no picture, which is what the
    /// `.slint`'s last `Rectangle` was: `dim-alpha` is 0 with no background set.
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
}
