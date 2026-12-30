// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The player head a profile shows: the cropped skin, or a placeholder disc
//! tinted by account type when no skin is available.

use iced::widget::{container, image};
use iced::{Background, Border, Color, ContentFit, Element, Length, Shadow};

use crate::graphics::theme::Tokens;

const SIZE: f32 = 56.0;
const CORNER_RADIUS: f32 = 10_000.0;
const RING_WIDTH: f32 = 2.0;
const RING_INSET: f32 = 4.0;
const UNLOGGED_BACKDROP: f32 = 0.4;

/// The account type an avatar's ring is tinted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AccountKind {
    Microsoft,
    Yggdrasil,
    #[default]
    Offline,
}

impl AccountKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Microsoft => "Microsoft",
            Self::Yggdrasil => "Yggdrasil",
            Self::Offline => "Offline",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Microsoft" => Some(Self::Microsoft),
            "Yggdrasil" => Some(Self::Yggdrasil),
            "Offline" => Some(Self::Offline),
            _ => None,
        }
    }
}

/// A player head: a rounded image inside a ring tinted by the account type.
pub struct AccountAvatar {
    tokens: Tokens,
    size: f32,
    skin: Option<image::Handle>,
    kind: Option<AccountKind>,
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
            kind: None,
            unlogged: false,
            corner_radius: CORNER_RADIUS,
            ring_width: RING_WIDTH,
        }
    }

    /// The head's side length in logical pixels.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The head image, or `None` for the placeholder disc.
    pub fn skin(mut self, skin: impl Into<Option<image::Handle>>) -> Self {
        self.skin = skin.into();
        self
    }

    /// The account type the ring is tinted by.
    pub fn kind(mut self, kind: AccountKind) -> Self {
        self.kind = Some(kind);
        self
    }

    pub fn unlogged(mut self, unlogged: bool) -> Self {
        self.unlogged = unlogged;
        self
    }

    /// The head's corner radius; zero leaves it square.
    pub fn corner_radius(mut self, corner_radius: f32) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    /// The ring width; zero drops the ring and lets the head fill the whole box.
    pub fn ring_width(mut self, ring_width: f32) -> Self {
        self.ring_width = ring_width;
        self
    }

    fn ring_color(&self) -> Color {
        if self.unlogged {
            self.tokens.overlay_0
        } else {
            match self.kind {
                Some(AccountKind::Microsoft) => self.tokens.green,
                Some(AccountKind::Yggdrasil) => self.tokens.yellow,
                Some(AccountKind::Offline) => self.tokens.red,
                None => self.tokens.overlay_0,
            }
        }
    }

    /// The gap between the ring and the head; the ring needs it, and without a
    /// ring the head takes the whole box.
    fn inset(&self) -> f32 {
        if self.ring_width > 0.0 {
            RING_INSET
        } else {
            0.0
        }
    }

    /// iced clamps the border radius to half the shorter side.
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
                // A head is 8x8 pixels of skin blown up; smoothing would blur it.
                .filter_method(image::FilterMethod::Nearest)
                .border_radius(head_radius)
                .into(),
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

/// Sets the alpha channel rather than multiplying it.
fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
