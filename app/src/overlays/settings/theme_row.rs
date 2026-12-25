// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The four Catppuccin theme tiles.
//!
//! The outline sits outside the image and the label below it. iced has no
//! subtree opacity, so a disabled tile carries its alpha on each element. The
//! previews arrive as [`image::Handle`]s, and the labels are proper nouns.

use iced::advanced::image;
use iced::border::Radius;
use iced::widget::{Column, Row, Space, container, image as image_widget, text};
use iced::{Border, Center, ContentFit, Element, Length, Padding};

use crate::graphics::theme::{Flavor, Tokens};

const TILE_WIDTH: f32 = 90.0;
const TILE_HEIGHT: f32 = 60.0;
const TILE_RADIUS: f32 = 6.0;

const OUTLINE: f32 = 4.0;
const OUTLINE_RADIUS: f32 = 10.0;
/// Includes the outline's overhang, so selecting a tile never changes the layout.
const TILE_OUTER_WIDTH: f32 = TILE_WIDTH + 2.0 * OUTLINE;
const TILE_OUTER_HEIGHT: f32 = TILE_HEIGHT + 2.0 * OUTLINE;

const LABEL_GAP: f32 = (TILE_WIDTH - 20.0) - (TILE_HEIGHT + OUTLINE);
const LABEL_SIZE: f32 = 12.3;

const LABEL_ALPHA: f32 = 0.9;
const DISABLED_ALPHA: f32 = 0.6;

const ROW_HEIGHT: f32 = 120.0;
const ROW_PADDING_TOP: f32 = 18.0 - OUTLINE;
const ROW_SPACING: f32 = 24.0 - 2.0 * OUTLINE;
const GROUP_RADIUS: f32 = 8.0;

/// The four tiles, in order: the flavor first, the label second.
pub const THEMES: [(Flavor, &str); 4] = [
    (Flavor::Latte, "Latte"),
    (Flavor::Frappe, "Frappé"),
    (Flavor::Macchiato, "Macchiato"),
    (Flavor::Mocha, "Mocha"),
];

/// The four theme tiles, as a group's last row.
pub struct ThemeRow {
    selected: Option<Flavor>,
    swatches_disabled: bool,
    group_last: bool,
    previews: [Option<image::Handle>; 4],
}

impl Default for ThemeRow {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeRow {
    /// The row with no previews; each is the caller's to load.
    pub fn new() -> Self {
        Self {
            selected: None,
            swatches_disabled: false,
            group_last: true,
            previews: [None, None, None, None],
        }
    }

    /// The flavor a tile is outlined for.
    pub fn selected(mut self, selected: Flavor) -> Self {
        self.selected = Some(selected);
        self
    }

    /// No tile can be chosen.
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

    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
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
                value: *value,
                label,
                selected: self.selected == Some(*value),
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
    value: Flavor,
    label: &'static str,
    selected: bool,
    disabled: bool,
    preview: Option<image::Handle>,
}

impl ThemeSwatch {
    fn view(&self, tokens: Tokens, ink: iced::Color, dim: f32) -> Element<'static, Message> {
        let tile: Element<'static, Message> = match self.preview.clone() {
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

        // The outer box is the same size whether outlined or not, so changing
        // the selected tile never shifts the row.
        let boxed: Element<'static, Message> = container(tile)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// The chosen flavor.
    Chosen(Flavor),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{Message, THEMES, ThemeRow};
    use crate::graphics::theme::{Flavor, Tokens};

    /// The row is a full-width block with a fixed height.
    #[test]
    fn the_row_fills_its_width() {
        let row = ThemeRow::new().selected(Flavor::Mocha);
        let section: Element<'_, Message> = row.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The four tiles are the Catppuccin flavors, with `Frappé` accented only in
    /// its label.
    #[test]
    fn the_tiles_are_the_four_catppuccin_flavours() {
        let values: Vec<Flavor> = THEMES.iter().map(|(value, _)| *value).collect();

        assert_eq!(
            values,
            [
                Flavor::Latte,
                Flavor::Frappe,
                Flavor::Macchiato,
                Flavor::Mocha
            ]
        );
        assert_eq!(THEMES[1].1, "Frappé");
    }

    /// A disabled row draws its tiles without a click target.
    #[test]
    fn a_disabled_row_still_draws() {
        let row = ThemeRow::new().swatches_disabled(true);
        let _: Element<'_, Message> = row.view(Tokens::default());
    }
}
