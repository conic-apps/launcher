// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/window-background.slint`: the window colour, the hyperbola sky, the 3D
//! world's picture, the user's own two background slots and the dim over them.
//!
//! The `.slint` composites; Rust eases the alphas from one clock so a custom
//! background change cross-fades the two slots and the picture never jumps. The
//! port keeps that split: [`BackgroundData`] carries the alphas and the parallax
//! offset, and the view draws whatever it was last given.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * The frame pump — the zero-sized `Rectangle` whose `x` depends on
//!   `animation-tick()` while the camera moves. iced repaints on state change, so
//!   the caller drives that by writing new alphas or a new parallax offset.
//! * `visible:` on the sky and the world. The `.slint` uses `visible` rather than an
//!   opacity so a covered world is never uploaded; iced's `Image` draws only when
//!   it is in the tree, which is the same saving, so the two are left out of it
//!   instead.
//! * `image-fit: cover` on the two custom backgrounds and `fill` on the sky and the
//!   world: iced has both content fits, so nothing is approximated here.
//! * The wrapper's 1.08 scale, which is what lets a parallax offset move without
//!   showing an edge: `Scaled` draws the subtree at 1.08,
//!   centred, which is the same spill of 4% past each edge.

use crate::iced_frontend::graphics::Scaled;
use crate::iced_frontend::graphics::Tokens;
use iced::widget::{container, image, stack};
use iced::{ContentFit, Element, Length};

/// The wrapper's `1.08`: the pictures are drawn 1.08x the window so a parallax
/// offset can move inside the spill rather than showing an edge.
const BACKGROUND_SCALE: f32 = 1.08;

/// `globals/background.slint`, as a value: the four pictures and the alphas Rust
/// eases for them.
#[derive(Debug, Clone, Default)]
pub struct BackgroundData {
    /// `sky-image`, drawn at `fill` while the world is shown or software-only.
    pub sky_image: Option<iced::widget::image::Handle>,
    /// `world-image`, drawn at `fill` while the world is shown.
    pub world_image: Option<iced::widget::image::Handle>,
    /// `custom-a`: the user's picture in the fading-out slot, drawn at `cover`.
    pub custom_a: Option<iced::widget::image::Handle>,
    /// `custom-b`: …and in the fading-in slot.
    pub custom_b: Option<iced::widget::image::Handle>,
    /// `custom-a-alpha`.
    pub custom_a_alpha: f32,
    /// `custom-b-alpha`.
    pub custom_b_alpha: f32,
    /// `dim-alpha`: the black layer over everything.
    pub dim_alpha: f32,
    /// `world-shown`: whether the 3D world has a picture to draw.
    pub world_shown: bool,
    /// `software-only`: no GPU, so the sky is the whole background.
    pub software_only: bool,
    /// `parallax-x` and `parallax-y`, the offset the camera gives the wrapper. A
    /// `view` has no pointer to follow, so the caller moves the wrapper.
    #[allow(dead_code)]
    pub parallax: (f32, f32),
}

impl BackgroundData {
    /// Whether the sky belongs in the stack: it stays up while the world is off
    /// screen, and is the whole background without a GPU.
    fn sky_shown(&self) -> bool {
        self.world_shown || self.software_only
    }

    /// Whether the world's picture belongs in the stack.
    fn world_stack_shown(&self) -> bool {
        self.world_shown
    }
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

    /// The composited layer: the pictures in the `.slint`'s order, then the dim,
    /// all inside the 1.08 wrapper the parallax moves.
    pub fn view(self) -> Element<'a, ()> {
        // `stack!` shrinks unless told otherwise, and a shrinking stack clamps its
        // layers to the base layer's intrinsic size: a `Fill` picture would have
        // none. The `.slint` layer covers the window.
        let mut layers = stack![].width(Length::Fill).height(Length::Fill);

        if let Some(sky) = self
            .data
            .sky_image
            .clone()
            .filter(|_| self.data.sky_shown())
        {
            layers = layers.push(
                container(image(sky).content_fit(ContentFit::Fill))
                    .width(Length::Fill)
                    .height(Length::Fill),
            );
        }

        if let Some(world) = self
            .data
            .world_image
            .clone()
            .filter(|_| self.data.world_stack_shown())
        {
            layers = layers.push(
                container(image(world).content_fit(ContentFit::Fill))
                    .width(Length::Fill)
                    .height(Length::Fill),
            );
        }

        if let Some(custom) = self.data.custom_a.clone() {
            layers = layers.push(
                container(
                    image(custom)
                        .content_fit(ContentFit::Cover)
                        .opacity(self.data.custom_a_alpha),
                )
                .width(Length::Fill)
                .height(Length::Fill),
            );
        }

        if let Some(custom) = self.data.custom_b.clone() {
            layers = layers.push(
                container(
                    image(custom)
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

        // Centred, so the 1.08 scaling spills 4% past each edge — which is the
        // room the parallax offset moves in.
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
        .into()
    }
}
