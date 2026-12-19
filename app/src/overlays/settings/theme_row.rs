// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/theme-row.slint`: the four Catppuccin theme tiles.
//!
//! Neither the blue outline nor the label is inside the 90 × 60 tile: the
//! outline is drawn 4px outside it and the label sits below. Slint relies on the
//! tile having no `clip` for both to show, which is why the radius is on the
//! image box — the one element that has to be rounded and cropped. The port
//! draws the outline as a 4px border around a 98 × 68 box, which is the same
//! ring, and lets the label sit under it.
//!
//! `dim = swatch-disabled ? 0.6 : 1.0` has no subtree form in iced, so each
//! element the tile draws carries it its own way: the preview through
//! `Image::opacity`, the outline and the label through their colours.
//!
//! The previews are `@image-url` bitmaps, which iced decodes at runtime, so the
//! caller hands them in as [`image::Handle`]s. A chosen tile also sets
//! `Theme.transitions-enabled = true` before writing the config; arming the
//! palette transition is the caller's, because it owns the theme.
//!
//! The labels are proper nouns and are not translated.

use iced::advanced::image;
use iced::border::Radius;
use iced::widget::{Column, Row, Space, container, image as image_widget, text};
use iced::{Border, Center, ContentFit, Element, Length, Padding};

use crate::graphics::theme::Tokens;

/// `width: 90px`, `height: 60px`, and the `border-radius: 6px` of the image box.
const TILE_WIDTH: f32 = 90.0;
const TILE_HEIGHT: f32 = 60.0;
const TILE_RADIUS: f32 = 6.0;

/// The selected outline: `x/y: -4px`, `width/height: +8px`, radius 10px, so a
/// 4px ring around the tile.
const OUTLINE: f32 = 4.0;
const OUTLINE_RADIUS: f32 = 10.0;
/// The tile plus the outline's overhang, which the row reserves so the ring
/// never changes the layout when a tile becomes selected.
const TILE_OUTER_WIDTH: f32 = TILE_WIDTH + 2.0 * OUTLINE;
const TILE_OUTER_HEIGHT: f32 = TILE_HEIGHT + 2.0 * OUTLINE;

/// `y: parent.width - 20px`: the label sits 70px below the tile's top, which is
/// 6px below the outer box that carries the outline's bottom overhang.
const LABEL_GAP: f32 = (TILE_WIDTH - 20.0) - (TILE_HEIGHT + OUTLINE);
const LABEL_SIZE: f32 = 12.3;

/// `transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;
/// `dim` for a disabled swatch.
const DISABLED_ALPHA: f32 = 0.6;

/// The row: `height: 120px`, and the tiles' 24px gap plus 18px top inset.
const ROW_HEIGHT: f32 = 120.0;
/// The outer boxes carry the outline's 4px overhang, so the row starts 14px down
/// and spaces them 16px apart; the tiles themselves land at 18px and 24px.
const ROW_PADDING_TOP: f32 = 18.0 - OUTLINE;
const ROW_SPACING: f32 = 24.0 - 2.0 * OUTLINE;
/// `group-radius`, on the two bottom corners when the row ends its group.
const GROUP_RADIUS: f32 = 8.0;

/// The four tiles, in the `.slint` order: the config value first, the label
/// second. `Frappe` is stored without its accent and drawn with it.
pub const THEMES: [(&str, &str); 4] = [
    ("Latte", "Latte"),
    ("Frappe", "Frappé"),
    ("Macchiato", "Macchiato"),
    ("Mocha", "Mocha"),
];

/// The four theme tiles, as a group's last row.
pub struct ThemeRow<'a> {
    selected: &'a str,
    swatches_disabled: bool,
    group_last: bool,
    previews: [Option<image::Handle>; 4],
}

impl<'a> Default for ThemeRow<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> ThemeRow<'a> {
    /// The row with no previews; each is the caller's to load.
    pub fn new() -> Self {
        Self {
            selected: "",
            swatches_disabled: false,
            group_last: true,
            previews: [None, None, None, None],
        }
    }

    /// The theme a tile is outlined for. With "follow system" on it is Mocha or
    /// Latte, whichever the system is.
    pub fn selected(mut self, selected: &'a str) -> Self {
        self.selected = selected;
        self
    }

    /// `swatches-disabled`: no tile can be chosen.
    pub fn swatches_disabled(mut self, swatches_disabled: bool) -> Self {
        self.swatches_disabled = swatches_disabled;
        self
    }

    /// Rounds the two bottom corners when this is the last row of its group.
    pub fn group_last(mut self, group_last: bool) -> Self {
        self.group_last = group_last;
        self
    }

    /// The four previews, in [`THEMES`] order.
    pub fn previews(mut self, previews: [Option<image::Handle>; 4]) -> Self {
        self.previews = previews;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let (ink, dim) = {
            let mut ink = tokens.default_text_color;
            ink.a = LABEL_ALPHA;
            (
                ink,
                if self.swatches_disabled {
                    DISABLED_ALPHA
                } else {
                    1.0
                },
            )
        };

        let mut tiles = Row::new()
            .spacing(ROW_SPACING)
            .align_y(iced::alignment::Vertical::Top)
            .push(Space::new().width(Length::Fill));

        for (index, (value, label)) in THEMES.iter().enumerate() {
            let tile = ThemeSwatch {
                value,
                label,
                selected: self.selected == *value,
                disabled: self.swatches_disabled,
                preview: self.previews[index].clone(),
            };
            tiles = tiles.push(tile.view(tokens, ink, dim));
        }

        tiles = tiles.push(Space::new().width(Length::Fill));

        let radius = if self.group_last {
            Radius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_right: GROUP_RADIUS,
                bottom_left: GROUP_RADIUS,
            }
        } else {
            Radius::default()
        };
        let background = tokens.setting_item_background;

        container(tiles)
            .width(Length::Fill)
            .height(Length::Fixed(ROW_HEIGHT))
            .padding(Padding {
                top: ROW_PADDING_TOP,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            })
            .style(move |_| container::Style {
                background: Some(background.into()),
                border: Border {
                    radius,
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }
}

/// One tile: the outlined, rounded preview above its label.
struct ThemeSwatch {
    value: &'static str,
    label: &'static str,
    selected: bool,
    disabled: bool,
    preview: Option<image::Handle>,
}

impl ThemeSwatch {
    fn view<'b>(&self, tokens: Tokens, ink: iced::Color, dim: f32) -> Element<'b, Message> {
        let tile: Element<'b, Message> = match self.preview.clone() {
            Some(handle) => image_widget(handle)
                .width(Length::Fixed(TILE_WIDTH))
                .height(Length::Fixed(TILE_HEIGHT))
                .content_fit(ContentFit::Contain)
                .border_radius(TILE_RADIUS)
                .opacity(dim)
                .into(),
            None => container(
                Space::new()
                    .width(Length::Fixed(TILE_WIDTH))
                    .height(Length::Fixed(TILE_HEIGHT)),
            )
            .into(),
        };

        let mut outline = tokens.blue;
        outline.a *= dim;
        let selected = self.selected;

        // The tile's outer box is laid out at 98x68 for every tile, selected or
        // not, so the 4px ring sits outside the image and changing the selected
        // tile never shifts the row. The disabled state has no subtree opacity in
        // iced; each part carries it on its own.
        let boxed: Element<'b, Message> = container(tile)
            .width(Length::Fixed(TILE_OUTER_WIDTH))
            .height(Length::Fixed(TILE_OUTER_HEIGHT))
            .padding(OUTLINE)
            .style(move |_| container::Style {
                border: if selected {
                    Border {
                        color: outline,
                        width: OUTLINE,
                        radius: OUTLINE_RADIUS.into(),
                    }
                } else {
                    Border::default()
                },
                ..container::Style::default()
            })
            .into();

        let mut label_ink = ink;
        label_ink.a *= dim;

        let column = Column::new()
            .width(Length::Fixed(TILE_OUTER_WIDTH))
            .spacing(LABEL_GAP)
            .align_x(Center)
            .push(boxed)
            .push(
                text(self.label)
                    .size(LABEL_SIZE)
                    .color(label_ink)
                    .align_x(Center),
            );

        if self.disabled {
            return column.into();
        }

        iced::widget::mouse_area(column)
            .on_press(Message::Chosen(self.value))
            .into()
    }
}

/// `ThemeRow`'s one callback, with what `AppConfig.theme` is set to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// `ThemeSwatch.chosen`: the theme's `AppConfig.theme` value.
    Chosen(&'static str),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{Message, THEMES, ThemeRow};
    use crate::graphics::theme::Tokens;

    /// The row is a full-width block with a fixed height.
    #[test]
    fn the_row_fills_its_width() {
        let row = ThemeRow::new().selected("Mocha");
        let section: Element<'_, Message> = row.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The four tiles are stored under the `.slint` names, `Frappe` without its
    /// accent.
    #[test]
    fn the_tiles_are_the_four_catppuccin_flavours() {
        let values: Vec<&str> = THEMES.iter().map(|(value, _)| *value).collect();

        assert_eq!(values, ["Latte", "Frappe", "Macchiato", "Mocha"]);
        assert_eq!(THEMES[1].1, "Frappé");
    }

    /// A disabled row draws its tiles without a click target.
    #[test]
    fn a_disabled_row_still_draws() {
        let row = ThemeRow::new().swatches_disabled(true);
        let _: Element<'_, Message> = row.view(Tokens::default());
    }
}
