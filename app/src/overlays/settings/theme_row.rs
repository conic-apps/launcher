// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The four Catppuccin theme tiles.
//!
//! Each tile draws a miniature Conic Launcher window directly from the flavor's
//! [`Tokens`] over the active session's geometric background preset, so the
//! previews stay crisp at every DPI and reflect the launcher's actual palette.

use iced::border::Radius;
use iced::widget::{Column, Row, Space, canvas, container, text};
use iced::{Border, Center, Color, Element, Length, Padding, Rectangle, Renderer, Theme, mouse};

use crate::graphics::geometric_background::{GeometricSpec, draw_launcher_preview};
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
    geometric: GeometricSpec,
}

impl Default for ThemeRow {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeRow {
    /// The row using the default geometric preset until overridden.
    pub fn new() -> Self {
        Self {
            selected: None,
            swatches_disabled: false,
            group_last: true,
            geometric: GeometricSpec::default(),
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

    /// The active session's geometric background preset shown inside each
    /// miniature launcher preview.
    pub fn geometric(mut self, geometric: GeometricSpec) -> Self {
        self.geometric = geometric;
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

        for (value, label) in THEMES {
            let tile = ThemeSwatch {
                value,
                label,
                selected: self.selected == Some(value),
                disabled: self.swatches_disabled,
                geometric: self.geometric,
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

/// One tile: the outlined, rounded miniature launcher window above its label.
struct ThemeSwatch {
    value: Flavor,
    label: &'static str,
    selected: bool,
    disabled: bool,
    geometric: GeometricSpec,
}

impl ThemeSwatch {
    fn view(&self, tokens: Tokens, ink: Color, dim: f32) -> Element<'static, Message> {
        let preview_tokens = Tokens::new(self.value, tokens.high_contrast);
        let tile: Element<'static, Message> = canvas(ThemePreviewCanvas {
            tokens: preview_tokens,
            host_background: tokens.setting_item_background,
            geometric: self.geometric,
            alpha: dim,
        })
        .width(Length::Fixed(TILE_WIDTH))
        .height(Length::Fixed(TILE_HEIGHT))
        .into();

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
                    .font(tokens.body_font())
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

struct ThemePreviewCanvas {
    tokens: Tokens,
    host_background: Color,
    geometric: GeometricSpec,
    alpha: f32,
}

impl canvas::Program<Message> for ThemePreviewCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        draw_launcher_preview(
            &mut frame,
            bounds.size(),
            self.tokens,
            self.host_background,
            self.geometric,
            TILE_RADIUS,
            self.alpha,
        );
        vec![frame.into_geometry()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// The chosen flavor.
    Chosen(Flavor),
}
