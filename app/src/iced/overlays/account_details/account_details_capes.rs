// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `account-details/account-details-capes.slint`: the cape picker, led by a "no
//! cape" entry and sliding sideways when the list outgrows the card.
//!
//! A cape is a 44×72 tile: a 2px blue frame when it is the active one, a 40×68
//! texture inside a 44×72 box otherwise, and — for the leading "no cape" entry —
//! a ban glyph inside a dashed ring. The ring is one `canvas`, because neither
//! Slint's `Rectangle` nor iced's `Border` draws a dashed border.
//!
//! Three things the `.slint` animates and iced cannot, each one handed to the
//! caller or dropped with its consequence stated:
//!
//! * `opacity: cape-loading ? 0.4 : 1.0` on the tiles. There is no per-element
//!   opacity, and a texture cannot be dimmed through a colour, so the tiles keep
//!   their full strength while a change is in flight; the badge below the card is
//!   what says a change is.
//! * The badge's 220ms `ease-out-back` entrance and its 160ms leave, over
//!   `opacity` and `transform-scale`. iced expresses neither, so the badge is
//!   either in the tree at full size or not there at all. A caller that wants the
//!   beat keeps it mounted for the fade and passes [`AccountDetailsCapes::loading`]
//!   itself.
//! * `TouchArea.enabled: !cape-loading`: the tiles simply have no press area while
//!   [`AccountDetailsCapes::loading`] is set, which is the same thing.

use crate::iced_frontend::i18n::tr;

use std::borrow::Cow;

use iced::widget::canvas::{self, Canvas};
use iced::widget::{Space, column, container, image, mouse_area, row, stack, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Pixels, Point,
    Rectangle, Renderer, Size, Theme,
};

use crate::iced_frontend::graphics::components::{AppIcon, Loading, ScrollViewHorizontal};
use crate::iced_frontend::graphics::theme::Tokens;

/// The tile's `width: 44px`, `height: 72px`, `border-radius: 8px`, and the 2px
/// frame the selected one takes.
const TILE_SIZE: Size = Size::new(44.0, 72.0);
const TILE_RADIUS: f32 = 8.0;
const SELECTED_BORDER: f32 = 2.0;
/// `Image { x: 2px; y: 2px; width: 40px; height: 68px }` with
/// `AvatarMask.rounded(cape.image, 6px, 40px)`.
const TEX_OFFSET: f32 = 2.0;
const TEX_SIZE: Size = Size::new(40.0, 68.0);
const TEX_RADIUS: f32 = 6.0;

/// The capes' `padding: 16px`, `spacing: 12px`, and the card's lavender fill.
const TILES_PADDING: f32 = 16.0;
const TILES_SPACING: f32 = 12.0;
const BOX_TINT: f32 = 0.9;
const BOX_RADIUS: f32 = 8.0;

/// The heading, the empty line, the ban glyph and the spinner badge.
const HEADING_SIZE: f32 = 13.5;
const HEADING_ALPHA: f32 = 0.9;
const EMPTY_SIZE: f32 = 12.0;
const EMPTY_ALPHA: f32 = 0.509;
const BAN_SIZE: f32 = 26.0;
const BADGE_SIZE: f32 = 40.0;
const BADGE_RADIUS: f32 = 10.0;
const SPINNER_SIZE: f32 = 18.0;
const SPINNER_STROKE: f32 = 4.0;
const SPINNER_GAP: f32 = 6.0;

/// `@tr("AccountDetails" => "Select cape")`.
fn heading() -> &'static str {
    tr("AccountDetails", "Select cape")
}

/// `@tr("AccountDetails" => "No capes available")`.
fn empty() -> &'static str {
    tr("AccountDetails", "No capes available")
}

/// The `.slint`'s dashed ring: one path of 2px segments around a 44×72 box.
const RING_COMMANDS: &str = "M8.0 1.0L12.0 1.0M16.0 1.0L20.0 1.0M24.0 1.0L28.0 1.0M32.0 1.0L36.0 1.0M39.8 2.1L42.4 5.1M43.0 9.0L43.0 13.0M43.0 17.0L43.0 21.0M43.0 25.0L43.0 29.0M43.0 33.0L43.0 37.0M43.0 41.0L43.0 45.0M43.0 49.0L43.0 53.0M43.0 57.0L43.0 61.0M42.9 65.0L41.3 68.6M37.9 70.7L34.0 71.0M30.0 71.0L26.0 71.0M22.0 71.0L18.0 71.0M14.0 71.0L10.0 71.0M6.0 70.7L2.7 68.5M1.1 64.9L1.0 61.0M1.0 57.0L1.0 53.0M1.0 49.0L1.0 45.0M1.0 41.0L1.0 37.0M1.0 33.0L1.0 29.0M1.0 25.0L1.0 21.0M1.0 17.0L1.0 13.0M1.0 9.0L1.7 5.1M4.3 2.1L8.0 1.0";
/// Its `stroke-width: 2px`.
const RING_WIDTH: f32 = 2.0;

/// One cape in the "Select cape" list.
#[derive(Debug, Clone, PartialEq)]
pub struct CapeItem {
    /// The cape's front face, already cut to its rounded corners in the pixels.
    /// `None` for the leading "no cape" entry.
    pub image: Option<image::Handle>,
    /// The leading entry: no cape.
    pub none: bool,
    /// The Mojang cape UUID; empty for the "no cape" entry.
    pub id: String,
    /// Whether this is the account's active cape (or the active "no cape").
    pub selected: bool,
}

/// The cape picker.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountDetailsCapes<'a> {
    /// `AccountDetailsState.capes`.
    capes: Cow<'a, [CapeItem]>,
    /// `AccountDetailsState.cape-loading`.
    loading: bool,
}

impl<'a> AccountDetailsCapes<'a> {
    /// The `.slint` defaults: no capes, nothing in flight.
    pub fn new() -> Self {
        Self {
            capes: Cow::Borrowed(&[]),
            loading: false,
        }
    }

    /// `AccountDetailsState.capes`.
    pub fn capes(mut self, capes: impl Into<Cow<'a, [CapeItem]>>) -> Self {
        self.capes = capes.into();
        self
    }

    /// `AccountDetailsState.cape-loading`: a change is in flight, so the tiles
    /// take no press and the badge is drawn.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let mut tiles = row![]
            .padding(TILES_PADDING)
            .spacing(TILES_SPACING)
            .align_y(Alignment::Center);

        if self.capes.is_empty() {
            tiles = tiles.push(
                text(empty())
                    .size(Pixels(EMPTY_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, EMPTY_ALPHA)),
            );
        }

        for (index, cape) in self.capes.iter().enumerate() {
            tiles = tiles.push(self.tile(tokens, index, cape));
        }

        let scroller = ScrollViewHorizontal::new(tokens, tiles)
            .scrollbar_left(16.0)
            .scrollbar_right(16.0)
            .view();

        let content: Element<'_, Message> = if self.loading {
            stack![
                scroller,
                container(badge(tokens))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            ]
            .into()
        } else {
            scroller
        };

        let boxed = container(content)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(mix(
                    tokens.setting_item_background,
                    tokens.lavender,
                    BOX_TINT,
                ))),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: BOX_RADIUS.into(),
                },
                ..container::Style::default()
            });

        column![
            text(heading())
                .size(Pixels(HEADING_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HEADING_ALPHA)),
            boxed,
        ]
        .width(Length::Fill)
        .spacing(10.0)
        .align_x(Alignment::Start)
        .into()
    }

    /// One 44×72 tile: the frame, the texture or ban glyph, and — for the leading
    /// entry while it is not selected — the dashed ring.
    fn tile(&self, tokens: Tokens, index: usize, cape: &CapeItem) -> Element<'_, Message> {
        let frame = if cape.selected {
            tokens.blue
        } else {
            Color::TRANSPARENT
        };

        let face: Element<'_, Message> = if cape.none {
            AppIcon::new(tokens, "ban")
                .size(BAN_SIZE)
                .color(if cape.selected {
                    tokens.blue
                } else {
                    fade(tokens.default_text_color, EMPTY_ALPHA)
                })
                .into()
        } else {
            match &cape.image {
                Some(handle) => image(handle.clone())
                    .width(Length::Fixed(TEX_SIZE.width))
                    .height(Length::Fixed(TEX_SIZE.height))
                    .content_fit(ContentFit::Fill)
                    .filter_method(image::FilterMethod::Nearest)
                    .border_radius(TEX_RADIUS)
                    .into(),
                None => Space::new()
                    .width(Length::Fixed(TEX_SIZE.width))
                    .height(Length::Fixed(TEX_SIZE.height))
                    .into(),
            }
        };

        let face = container(face)
            .width(Length::Fixed(TEX_SIZE.width))
            .height(Length::Fixed(TEX_SIZE.height))
            .center_x(Length::Fixed(TEX_SIZE.width))
            .center_y(Length::Fixed(TEX_SIZE.height));

        let mut layers: Vec<Element<'_, Message>> = Vec::new();

        if cape.none && !cape.selected {
            layers.push(
                Canvas::new(CapeRing {
                    color: fade(tokens.default_text_color, EMPTY_ALPHA),
                })
                .width(Length::Fixed(TILE_SIZE.width))
                .height(Length::Fixed(TILE_SIZE.height))
                .into(),
            );
        }

        layers.push(face.into());

        let tile = container(stack(layers))
            .width(Length::Fixed(TILE_SIZE.width))
            .height(Length::Fixed(TILE_SIZE.height))
            .padding(Padding {
                top: TEX_OFFSET,
                right: TEX_OFFSET,
                bottom: TEX_OFFSET,
                left: TEX_OFFSET,
            })
            .center_x(Length::Fixed(TILE_SIZE.width))
            .center_y(Length::Fixed(TILE_SIZE.height))
            .style(move |_| container::Style {
                background: None,
                border: Border {
                    color: frame,
                    width: if frame == Color::TRANSPARENT {
                        0.0
                    } else {
                        SELECTED_BORDER
                    },
                    radius: TILE_RADIUS.into(),
                },
                ..container::Style::default()
            });

        if self.loading {
            tile.into()
        } else {
            mouse_area(tile)
                .on_release(Message::SelectCape(index))
                .into()
        }
    }
}

impl Default for AccountDetailsCapes<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `AccountDetailsCapes`'s one callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `select-cape(index)`: the cape that was picked.
    SelectCape(usize),
}

/// The 40×40 crust disc the spinner sits in.
fn badge<'a>(tokens: Tokens) -> Element<'a, Message> {
    container(
        Loading::new(tokens)
            .size(SPINNER_SIZE)
            .stroke_width(SPINNER_STROKE)
            .gap(SPINNER_GAP)
            .icon_color(tokens.text),
    )
    .width(Length::Fixed(BADGE_SIZE))
    .height(Length::Fixed(BADGE_SIZE))
    .center_x(Length::Fixed(BADGE_SIZE))
    .center_y(Length::Fixed(BADGE_SIZE))
    .style(move |_| container::Style {
        background: Some(Background::Color(tokens.crust)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: BADGE_RADIUS.into(),
        },
        ..container::Style::default()
    })
    .into()
}

/// The dashed ring of the "no cape" entry.
struct CapeRing {
    color: Color,
}

impl canvas::Program<Message> for CapeRing {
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

        let path = ring_path();
        frame.stroke(
            &path,
            canvas::Stroke::default()
                .with_color(self.color)
                .with_width(RING_WIDTH)
                .with_line_cap(canvas::LineCap::Round),
        );

        vec![frame.into_geometry()]
    }
}

/// The `.slint`'s `commands` string as a canvas path. It only uses `M`/`L`, so a
/// pair of coordinates follows every command letter.
fn ring_path() -> canvas::Path {
    let segments = ring_segments(RING_COMMANDS);

    canvas::Path::new(|builder| {
        for ((x1, y1), (x2, y2)) in segments {
            builder.move_to(Point::new(x1, y1));
            builder.line_to(Point::new(x2, y2));
        }
    })
}

/// Parses the ring's `commands` into the segments it draws, in order.
fn ring_segments(commands: &str) -> Vec<((f32, f32), (f32, f32))> {
    let mut segments = Vec::new();
    let mut command: Option<char> = None;
    let mut start = Point::ORIGIN;
    let mut numbers: Vec<f32> = Vec::new();

    let mut flush = |command: Option<char>, numbers: &mut Vec<f32>, start: &mut Point| {
        if command == Some('L') && numbers.len() >= 2 {
            let end = Point::new(numbers[0], numbers[1]);
            segments.push(((start.x, start.y), (end.x, end.y)));
            *start = end;
        } else if command == Some('M') && numbers.len() >= 2 {
            *start = Point::new(numbers[0], numbers[1]);
        }

        numbers.clear();
    };

    let mut token = String::new();

    for character in commands.chars() {
        if character.is_ascii_alphabetic() {
            if !token.is_empty() {
                if let Ok(value) = token.parse::<f32>() {
                    numbers.push(value);
                }

                token.clear();
            }

            flush(command, &mut numbers, &mut start);
            command = Some(character);
        } else if character == '.' || character == '-' || character.is_ascii_digit() {
            token.push(character);
        } else if !token.is_empty() {
            if let Ok(value) = token.parse::<f32>() {
                numbers.push(value);
            }

            token.clear();
        }
    }

    if !token.is_empty()
        && let Ok(value) = token.parse::<f32>()
    {
        numbers.push(value);
    }

    flush(command, &mut numbers, &mut start);

    segments
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{AccountDetailsCapes, CapeItem, RING_COMMANDS, ring_segments};
    use crate::iced_frontend::graphics::Tokens;

    fn capes() -> Vec<CapeItem> {
        vec![
            CapeItem {
                image: None,
                none: true,
                id: String::new(),
                selected: false,
            },
            CapeItem {
                image: None,
                none: false,
                id: "migrator".to_owned(),
                selected: true,
            },
        ]
    }

    #[test]
    fn the_picker_builds_with_and_without_capes() {
        let empty = AccountDetailsCapes::new();
        let element: Element<'_, super::Message, Theme> = empty.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);

        let capes = capes();
        let picker = AccountDetailsCapes::new().capes(&capes).loading(true);
        let _: Element<'_, super::Message, Theme> = picker.view(Tokens::default());
    }

    #[test]
    fn the_dashed_ring_is_the_slints_own_segments() {
        let segments = ring_segments(RING_COMMANDS);

        // The ring closes on its first point, and every dash stays inside the
        // 44x72 box the `.slint` draws it in.
        let (first_start, _) = segments[0];
        let (_, last_end) = segments[segments.len() - 1];
        assert_eq!(first_start, last_end);

        assert_eq!(segments.len(), 27);
        assert!(
            segments
                .iter()
                .all(|((x, y), _)| (0.0..=44.0).contains(x) && (0.0..=72.0).contains(y))
        );
    }
}
