// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/world-map.slint`: the live map of a save.
//!
//! Slint has no canvas, so the `.slint` was a `for` over `WorldMapState.tiles`:
//! one `Image` per tile, placed by the transform — `scale` pixels per block, and
//! `offset-x`/`offset-y` the screen position of block (0, 0). The caches, the
//! render queue and the fetch debounce were Rust all along, so the port keeps the
//! same shape: [`WorldMap`] draws the tiles it is handed at the transform it is
//! handed.
//!
//! A drag pans by the pointer delta, a precise (trackpad) scroll pans the view,
//! and a wheel notch zooms about the pointer through an eased glide owned by
//! [`super::world_map_data::WorldMapBinding`]. Tiles fade in over 100ms the
//! first time their image arrives, return from the cache at full strength,
//! magnify with nearest-neighbour filtering, and their range follows the
//! transform. Pinch and wheel-modifier acceleration remain without an iced
//! event counterpart.

use std::time::Duration;

use iced::Point as MapPoint;
use iced::animation::Easing;
use iced::widget::image::FilterMethod;
use iced::widget::{Animate, Space, container, image, mouse_area, row, stack, text};
use iced::{Background, Border, Color, ContentFit, Element, Length, Padding, Pixels, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Loading};

/// `border-radius: 8px`.
const RADIUS: f32 = 8.0;

/// The 8px between the status overlay's parts, and the spinner's own
/// `size: 22px` and `stroke-width: 5`.
const STATUS_SPACING: f32 = 8.0;
const SPINNER: f32 = 22.0;
const SPINNER_STROKE: f32 = 5.0;
const SPINNER_GAP: f32 = 2.0;

/// The error glyph's `size: 16px` and its `font-size: 12px`.
const ERROR_GLYPH: f32 = 16.0;
const ERROR_TEXT: f32 = 12.0;

/// The coordinates label: `font-size: 12px`, its 10px inset, 20px of width and
/// 8px of height around the text, an 8px `inset` from the map's own edges, a 6px
/// radius and a 1px hairline.
const COORDS_INSET: f32 = 8.0;
const COORDS_TEXT_SIZE: f32 = 12.0;
const COORDS_RADIUS: f32 = 6.0;
const COORDS_BORDER: f32 = 1.0;
const COORDS_FILL_ALPHA: f32 = 0.7;

/// One tile of the map, `WorldMapTile` in `ui/globals/worldmap.slint`.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    /// The tile's column and row, in tiles.
    pub tx: i32,
    pub tz: i32,
    /// The decoded tile, or `None` while its render is in flight.
    pub image: Option<image::Handle>,
    /// Nonzero while the tile is waiting for the frame that starts its 100ms
    /// entrance fade. A tile that has already appeared is at full strength.
    pub appear_ms: f32,
}

/// A save's live map: the tiles, the transform that places them, and the status
/// the renderer left the map in.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldMap {
    /// The save's folder name — the world's own identifier in the saves list.
    pub folder_name: String,
    /// The instance the save belongs to.
    pub instance_id: String,
    /// `(0, 0)` asks the renderer for the world's own spawn.
    pub center_x: i32,
    pub center_z: i32,
    /// A namespaced id, or `""` for the overworld.
    pub dimension: String,
    /// Blocks per tile edge.
    pub tile_size: i32,
    pub water: bool,
    pub shading: bool,
    pub altitude_shading: bool,
    /// The zoom limits, in pixels per block.
    pub min_scale: f32,
    pub max_scale: f32,
    pub show_cursor_coords: bool,
    /// `"bottom-center"` unless the overlay says otherwise.
    pub cursor_coordinates_position: String,
    /// Pixels per block, and the screen position of block (0, 0) — the two
    /// `in-out` properties the zoom glide and the drag wrote.
    pub scale: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    /// The size the caller laid the map out at, which the `.slint` read back off
    /// itself.
    pub width: f32,
    pub height: f32,
    /// The block the pointer is over, when the caller tracks it.
    pub cursor: Option<(i32, i32)>,
    tiles: Vec<Tile>,
    loading: bool,
    error: String,
}

impl WorldMap {
    /// A map of `folder_name` in `instance_id`, 64-block tiles, every shading
    /// option on, at 1 pixel per block and the origin in the top-left corner.
    pub fn new(folder_name: String, instance_id: String) -> Self {
        Self {
            folder_name,
            instance_id,
            center_x: 0,
            center_z: 0,
            dimension: String::new(),
            tile_size: 64,
            water: true,
            shading: true,
            altitude_shading: true,
            min_scale: 0.15,
            max_scale: 64.0,
            show_cursor_coords: false,
            cursor_coordinates_position: "bottom-center".to_owned(),
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            width: 0.0,
            height: 0.0,
            cursor: None,
            tiles: Vec::new(),
            loading: false,
            error: String::new(),
        }
    }

    /// `center-x` and `center-z`: the spawn the map opens on.
    pub fn center(mut self, center_x: i32, center_z: i32) -> Self {
        self.center_x = center_x;
        self.center_z = center_z;
        self
    }

    /// `dimension`.
    pub fn dimension(mut self, dimension: String) -> Self {
        self.dimension = dimension;
        self
    }

    /// `tile-size`, `water` and the two shading options: the world identity and
    /// the render request, both of which the caller sends.
    pub fn render_options(
        mut self,
        tile_size: i32,
        water: bool,
        shading: bool,
        altitude_shading: bool,
    ) -> Self {
        self.tile_size = tile_size;
        self.water = water;
        self.shading = shading;
        self.altitude_shading = altitude_shading;
        self
    }

    /// `min-scale` and `max-scale`.
    pub fn zoom_limits(mut self, min_scale: f32, max_scale: f32) -> Self {
        self.min_scale = min_scale;
        self.max_scale = max_scale;
        self
    }

    /// `scale`, `offset-x` and `offset-y`.
    pub fn transform(mut self, scale: f32, offset_x: f32, offset_y: f32) -> Self {
        self.scale = scale;
        self.offset_x = offset_x;
        self.offset_y = offset_y;
        self
    }

    /// `width` and `height`: the box the caller laid the map out at.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// `show-cursor-coords` and `cursor-coordinates-position`.
    pub fn cursor_coordinates(mut self, position: impl Into<String>) -> Self {
        self.show_cursor_coords = true;
        self.cursor_coordinates_position = position.into();
        self
    }

    /// `cursor`: the block under the pointer, when it is over the map.
    pub fn cursor(mut self, cursor: Option<(i32, i32)>) -> Self {
        self.cursor = cursor;
        self
    }

    /// `WorldMapState.tiles`.
    pub fn tiles(mut self, tiles: impl Into<Vec<Tile>>) -> Self {
        self.tiles = tiles.into();
        self
    }

    /// `WorldMapState.loading` and `WorldMapState.error`, which share one status
    /// overlay.
    pub fn status(mut self, loading: bool, error: String) -> Self {
        self.loading = loading;
        self.error = error;
        self
    }

    /// A block's edge on screen, `tile-size * scale`.
    fn tile_edge(&self) -> f32 {
        self.tile_size as f32 * self.scale
    }

    /// `snap-x`: a tile boundary rounded to the pixel grid, so two tiles sharing
    /// an edge round to the same pixel instead of leaving a hairline.
    fn snap(&self, index: i32, origin: f32) -> f32 {
        (index as f32 * self.tile_edge() + origin).round()
    }

    /// The tile range on screen, which is what the caller asks the renderer to
    /// fill.
    pub fn visible_range(&self) -> (i32, i32, i32, i32) {
        let edge = self.tile_edge();

        if edge <= 0.0 {
            return (0, 0, 0, 0);
        }

        (
            (-self.offset_x / edge).floor() as i32,
            ((self.width - self.offset_x) / edge).floor() as i32,
            (-self.offset_y / edge).floor() as i32,
            ((self.height - self.offset_y) / edge).floor() as i32,
        )
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut layers: Vec<Element<'static, Message>> = Vec::with_capacity(self.tiles.len() + 1);

        for tile in &self.tiles {
            layers.push(self.tile(tile));
        }

        if self.loading || !self.error.is_empty() {
            layers.push(self.status_overlay(tokens));
        }

        if let (true, Some((x, z))) = (self.show_cursor_coords, self.cursor) {
            layers.push(self.coordinates(tokens, x, z));
        }

        let frame = container(stack(layers).width(Length::Fill).height(Length::Fill))
            .width(Length::Fixed(self.width))
            .height(Length::Fixed(self.height))
            .clip(true)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.base)),
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        // The three gestures the `.slint`'s `TouchArea` reported: where the
        // pointer is, when a drag starts and stops, and how far the wheel turned.
        mouse_area(frame)
            .on_move(Message::Hover)
            .on_exit(Message::Left)
            .on_press(Message::Pressed)
            .on_release(Message::Released)
            .on_scroll(|delta| match delta {
                // A wheel notch works as 60 pixels of wheel travel; a precise
                // (trackpad) delta is motion and pans the view.
                iced::mouse::ScrollDelta::Lines { y, .. } => Message::Scrolled(y * 60.0),
                iced::mouse::ScrollDelta::Pixels { x, y } => Message::Panned { dx: x, dy: y },
            })
            .into()
    }

    /// One tile, at the pixel the transform puts it on. iced has no absolute
    /// positioning, so the offset is the container's own padding inside a
    /// full-size layer.
    fn tile(&self, tile: &Tile) -> Element<'static, Message> {
        let left = self.snap(tile.tx, self.offset_x);
        let top = self.snap(tile.tz, self.offset_y);
        let width = (self.snap(tile.tx + 1, self.offset_x) - left).max(0.0);
        let height = (self.snap(tile.tz + 1, self.offset_y) - top).max(0.0);

        let content: Element<'static, Message> = match &tile.image {
            Some(handle) => image(handle.clone())
                .filter_method(FilterMethod::Nearest)
                .width(Length::Fixed(width))
                .height(Length::Fixed(height))
                .content_fit(ContentFit::Fill)
                .into(),
            None => Space::new()
                .width(Length::Fixed(width))
                .height(Length::Fixed(height))
                .into(),
        };
        let target = if tile.appear_ms > 0.0 {
            0.0
        } else {
            f32::from(tile.image.is_some())
        };
        let content: Element<'static, Message> = Animate::new(content, target)
            .opacity(0.0, 1.0)
            .duration(Duration::from_millis(100))
            .easing(Easing::Linear)
            .gate(true)
            .into();

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top,
                left,
                bottom: 0.0,
                right: 0.0,
            })
            .align_x(alignment::Horizontal::Left)
            .align_y(alignment::Vertical::Top)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                ..container::Style::default()
            })
            .into()
    }

    /// The spinner and the error share one element, centred 22px tall.
    fn status_overlay(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut parts = row![]
            .spacing(STATUS_SPACING)
            .align_y(alignment::Vertical::Center);

        if self.loading {
            parts = parts.push(
                Loading::new(tokens)
                    .size(SPINNER)
                    .stroke_width(SPINNER_STROKE)
                    .gap(SPINNER_GAP)
                    .icon_color(tokens.subtext_0),
            );
        }

        if !self.error.is_empty() {
            parts = parts.push(
                AppIcon::new(tokens, "xmark")
                    .size(ERROR_GLYPH)
                    .color(tokens.red)
                    .view(),
            );
            parts = parts.push(
                text(self.error.clone())
                    .size(Pixels(ERROR_TEXT))
                    .font(tokens.body_font())
                    .color(tokens.red),
            );
        }

        container(parts)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.base)),
                ..container::Style::default()
            })
            .into()
    }

    /// The block under the pointer, pinned to one of the nine positions the
    /// overlay named.
    fn coordinates(&self, tokens: Tokens, x: i32, z: i32) -> Element<'static, Message> {
        let position = self.cursor_coordinates_position.as_str();
        let horizontal = if position.ends_with("left") {
            alignment::Horizontal::Left
        } else if position.ends_with("right") {
            alignment::Horizontal::Right
        } else {
            alignment::Horizontal::Center
        };
        let vertical = if position.starts_with("top") {
            alignment::Vertical::Top
        } else if position.starts_with("bottom") {
            alignment::Vertical::Bottom
        } else {
            alignment::Vertical::Center
        };

        container(
            container(
                text(format!("x: {x}, z: {z}"))
                    .size(Pixels(COORDS_TEXT_SIZE))
                    .font(tokens.body_font())
                    .color(tokens.text),
            )
            .padding(Padding::from([4.0, 10.0]))
            .style(move |_| container::Style {
                background: Some(Background::Color(fade(tokens.mantle, COORDS_FILL_ALPHA))),
                border: Border {
                    color: tokens.surface_0,
                    width: COORDS_BORDER,
                    radius: COORDS_RADIUS.into(),
                },
                ..container::Style::default()
            }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: if matches!(vertical, alignment::Vertical::Top) {
                COORDS_INSET
            } else {
                0.0
            },
            right: if matches!(horizontal, alignment::Horizontal::Right) {
                COORDS_INSET
            } else {
                0.0
            },
            bottom: if matches!(vertical, alignment::Vertical::Bottom) {
                COORDS_INSET
            } else {
                0.0
            },
            left: if matches!(horizontal, alignment::Horizontal::Left) {
                COORDS_INSET
            } else {
                0.0
            },
        })
        .align_x(horizontal)
        .align_y(vertical)
        .into()
    }
}

/// `WorldMap`'s callbacks.
///
/// The `.slint` had none — every gesture went through the `WorldMapState` global
/// from a `TouchArea` of its own — so a map reports the three a caller needs to
/// drive its transform and takes the transform back as a field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Message {
    /// The pointer moved, in the map's own coordinates.
    Hover(MapPoint),
    /// A press started a drag. The position is the last [`Message::Hover`], which
    /// is why a caller that wants to pan keeps one.
    Pressed,
    /// The drag ended.
    Released,
    /// The pointer left the map.
    Left,
    /// A wheel notch over the map: the vertical travel in wheel pixels, positive
    /// away from the reader.
    Scrolled(f32),
    /// A precise (trackpad) scroll over the map: the view follows the fingers by
    /// this many pixels.
    Panned { dx: f32, dy: f32 },
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{Message, Tile, WorldMap};
    use crate::graphics::Tokens;

    #[test]
    fn the_map_takes_the_size_the_caller_laid_it_out_at() {
        let map = WorldMap::new("World".to_owned(), "instance".to_owned()).size(320.0, 200.0);
        let view: Element<'_, Message, Theme> = map.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fixed(320.0));
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(200.0));
    }

    #[test]
    fn the_visible_range_follows_the_transform() {
        // Two 64px tiles across 128px, with the origin in the top-left corner.
        let map = WorldMap::new("World".to_owned(), "instance".to_owned()).size(128.0, 128.0);
        assert_eq!(map.visible_range(), (0, 2, 0, 2));

        // Panned half a tile left, so the tile at column 0 half shows and column
        // 2 comes into view.
        let map = map.transform(1.0, -32.0, 0.0);
        assert_eq!(map.visible_range(), (0, 2, 0, 2));
    }

    #[test]
    fn tiles_and_a_status_overlay_still_draw() {
        let tiles = vec![Tile {
            tx: 0,
            tz: 0,
            image: None,
            appear_ms: 0.0,
        }];
        let map = WorldMap::new("World".to_owned(), "instance".to_owned())
            .size(64.0, 64.0)
            .tiles(tiles.clone())
            .status(true, String::new());
        let _: Element<'_, Message, Theme> = map.view(Tokens::default());
    }
}
