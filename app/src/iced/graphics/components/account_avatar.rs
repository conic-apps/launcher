// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `graphics/display/account-avatar.slint`: the player head a profile shows.
//!
//! `skin` is the square head Rust cut out of the profile's skin (or the bundled
//! default); the placeholder disc with the per-account-type ring is what is left
//! when it is absent.
//!
//! The `.slint` file rounds the head in the pixels rather than clipping it,
//! because the account view casts a shadow blurred from the head's own alpha and
//! a clipped corner would leave a square shadow. iced's `image` widget takes the
//! radius itself and rounds the raster the same way, so the reason the corner is
//! cut in the pixels rather than by a clip is carried by `border_radius` here.
//!
//! One thing the `.slint` file does that this does not: the `AvatarMask` global
//! hands out a *new image* rounded and shadowed (`drop-shadow`), which is the
//! caller's job in iced — an image is drawn by the widget, so a blurred alpha
//! copy is a second element behind this one, not a property of it.

use crate::iced_frontend::i18n::tr;

use iced::widget::{container, image};
use iced::{Background, Border, Color, ContentFit, Element, Length, Shadow};

use crate::iced_frontend::graphics::theme::Tokens;

/// `size: 56px`.
const SIZE: f32 = 56.0;

/// `corner-radius: 10000px`: past half the head, which is the inscribed circle
/// (`AvatarMask` clamps the radius to half the shorter side).
const CORNER_RADIUS: f32 = 10_000.0;

/// `ring-width: 2px`.
const RING_WIDTH: f32 = 2.0;

/// `private property <length> inset: ring-width > 0px ? 4px : 0px`.
const RING_INSET: f32 = 4.0;

/// `Theme.overlay-0.with-alpha(0.4)`, the disc behind an unlogged profile.
const UNLOGGED_BACKDROP: f32 = 0.4;

/// A player head: a rounded image inside a ring tinted by the account type.
pub struct AccountAvatar {
    tokens: Tokens,
    size: f32,
    skin: Option<image::Handle>,
    kind: String,
    unlogged: bool,
    corner_radius: f32,
    ring_width: f32,
}

impl AccountAvatar {
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            size: SIZE,
            skin: None,
            kind: String::new(),
            unlogged: false,
            corner_radius: CORNER_RADIUS,
            ring_width: RING_WIDTH,
        }
    }

    /// `size`.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `skin`: the head image, or `None` for the placeholder disc.
    pub fn skin(mut self, skin: impl Into<Option<image::Handle>>) -> Self {
        self.skin = skin.into();
        self
    }

    /// `kind`: the account type the ring is tinted by.
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    /// `unlogged`.
    pub fn unlogged(mut self, unlogged: bool) -> Self {
        self.unlogged = unlogged;
        self
    }

    /// `corner-radius`: `10000px` insets the disc, `0px` leaves the head square.
    pub fn corner_radius(mut self, corner_radius: f32) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    /// `ring-width`: `0px` drops the ring and lets the head fill the whole box.
    pub fn ring_width(mut self, ring_width: f32) -> Self {
        self.ring_width = ring_width;
        self
    }

    /// `ring-color`: the account type's own color, `overlay-0` for anything the
    /// launcher does not know, and for a profile that is not logged in.
    fn ring_color(&self) -> Color {
        if self.unlogged {
            self.tokens.overlay_0
        } else {
            match self.kind.as_str() {
                "Microsoft" => self.tokens.green,
                "Yggdrasil" => self.tokens.yellow,
                "Offline" => self.tokens.red,
                _ => self.tokens.overlay_0,
            }
        }
    }

    /// `inset`: the ring is the frame around the head, so the gap exists to hold
    /// it — without a ring there is nothing to hold and the head takes the box.
    fn inset(&self) -> f32 {
        if self.ring_width > 0.0 {
            RING_INSET
        } else {
            0.0
        }
    }

    /// `AvatarMask.rounded` clamps the radius to half the shorter side, which is
    /// where a `10000px` corner radius becomes the inscribed circle.
    fn radius(&self, side: f32) -> f32 {
        self.corner_radius.clamp(0.0, side / 2.0)
    }

    /// The avatar owns everything it draws, so a caller can build it inline and
    /// hand the element on without keeping the struct alive.
    pub fn view<Message>(self) -> Element<'static, Message>
    where
        Message: 'static,
    {
        let tokens = self.tokens;
        let inset = self.inset();
        let head_side = (self.size - 2.0 * inset).max(0.0);
        let head_radius = self.radius(head_side);

        let head: Element<'static, Message> = match self.skin.clone() {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                // `image-rendering: pixelated`: a head is 8x8 pixels of skin
                // blown up, and smoothing it would blur the face.
                .filter_method(image::FilterMethod::Nearest)
                .border_radius(head_radius)
                .into(),
            // `if root.skin.width <= 0`: the placeholder is a plain disc.
            None => container(iced::widget::space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(tokens.surface_1)),
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: head_radius.into(),
                    },
                    ..container::Style::default()
                })
                .into(),
        };

        let backdrop = if self.unlogged {
            with_alpha(tokens.overlay_0, UNLOGGED_BACKDROP)
        } else {
            tokens.surface_0
        };
        let ring_color = self.ring_color();
        let ring_width = self.ring_width;
        let radius = self.radius(self.size);

        container(head)
            .width(Length::Fixed(self.size))
            .height(Length::Fixed(self.size))
            .padding(inset)
            .style(move |_| container::Style {
                background: Some(Background::Color(backdrop)),
                border: Border {
                    color: ring_color,
                    width: ring_width,
                    radius: radius.into(),
                },
                shadow: Shadow::default(),
                snap: true,
                ..container::Style::default()
            })
            .into()
    }
}

/// `Color.with-alpha` sets the alpha channel rather than multiplying it, which is
/// what the `.slint` file asks for everywhere it uses it.
fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::Color;

    use super::*;
    use crate::iced_frontend::graphics::theme::Flavor;

    fn avatar() -> AccountAvatar {
        AccountAvatar::new(Tokens::default())
    }

    /// The default corner radius is past half the head, so the head arrives as
    /// the inscribed circle and the clamp is what keeps it there.
    #[test]
    fn the_default_head_is_the_inscribed_circle() {
        let avatar = avatar();

        assert_eq!(avatar.size, 56.0);
        assert_eq!(avatar.ring_width, 2.0);
        assert_eq!(avatar.inset(), 4.0);
        assert_eq!(avatar.radius(avatar.size), 28.0);
        assert_eq!(avatar.radius(48.0), 24.0);
    }

    /// `0px` drops the ring and the head fills the box: the 4px gap exists only
    /// to hold a ring.
    #[test]
    fn a_head_without_a_ring_takes_the_whole_box() {
        let avatar = avatar().ring_width(0.0);

        assert_eq!(avatar.inset(), 0.0);
        assert_eq!(avatar.radius(56.0), 28.0);
    }

    #[test]
    fn a_square_head_keeps_its_corners() {
        assert_eq!(avatar().corner_radius(0.0).radius(56.0), 0.0);
    }

    #[test]
    fn the_ring_is_tinted_by_the_account_type() {
        let tokens = Tokens::new(Flavor::Mocha, false);
        let ring = |kind: &str| AccountAvatar::new(tokens).kind(kind).ring_color();

        assert_eq!(ring(""), tokens.overlay_0);
        assert_eq!(ring("Microsoft"), tokens.green);
        assert_eq!(ring("Yggdrasil"), tokens.yellow);
        assert_eq!(ring("Offline"), tokens.red);
        assert_eq!(ring("Other"), tokens.overlay_0);
    }

    /// The unknown type is `overlay-0` even when the profile is logged in; the
    /// unlogged ring is the same colour, so the two cannot drift apart.
    #[test]
    fn an_unlogged_ring_wins_over_the_account_type() {
        let tokens = Tokens::default();

        assert_eq!(
            avatar().kind("Microsoft").unlogged(true).ring_color(),
            tokens.overlay_0
        );
    }

    #[test]
    fn the_unlogged_backdrop_is_the_overlay_at_four_tenths() {
        assert_eq!(Color::WHITE.a, 1.0);
        assert_eq!(with_alpha(Color::WHITE, 0.4).a, 0.4);
    }
}
