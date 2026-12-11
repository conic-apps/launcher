// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `account-details/account-details-graph.slint`: the launch graph — a year of
//! days, GitHub-style, with the month captions above the grid and the less/more
//! legend below it.
//!
//! The grid is one `canvas`: its cells and captions are placed at
//! `column * 13px` / `16px + row * 13px`, and a canvas is the only iced element
//! that draws at a coordinate rather than in a flow. `column`/`row` come in with
//! each day because a year starts on an arbitrary weekday; nothing here does date
//! arithmetic.
//!
//! The `.slint` measures its content against the scroll viewport
//! (`width: max(graph-scroll.width, column-count * 13px)`) so a graph that fits
//! leaves no scrollable blank. A `view` cannot measure its viewport, so the canvas
//! is exactly `column_count * 13px` wide: a graph that fits is drawn left-aligned
//! with no scrollbar, which is the same picture the `.slint` ends up with.

use crate::iced_frontend::i18n::tr;

use std::borrow::Cow;

use iced::widget::canvas::{self, Canvas};
use iced::widget::{Space, column, container, row, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Point, Rectangle,
    Renderer, Size, Theme,
};

use crate::iced_frontend::graphics::components::ScrollViewHorizontal;
use crate::iced_frontend::graphics::theme::Tokens;

/// `cell: 11px`, and the 13px pitch its 2px gap makes.
const CELL: f32 = 11.0;
const PITCH: f32 = 13.0;
/// The grid's `height: 112px`, with the captions on the first 12px and the first
/// row of cells at `16px`.
const GRID_HEIGHT: f32 = 112.0;
const CAPTION_TOP: f32 = 0.0;
const ROWS_TOP: f32 = 16.0;
/// The weekday captions' `width: 26px`.
const WEEKDAY_WIDTH: f32 = 26.0;
/// A cell's `border-radius: 2px`.
const CELL_RADIUS: f32 = 2.0;

/// The card's `padding-left/right: 32px`, `padding-top/bottom: 16px`, and its
/// `border-radius: 8px` with the lavender it is mixed with.
const CARD_PADDING: Padding = Padding {
    top: 16.0,
    right: 32.0,
    bottom: 16.0,
    left: 32.0,
};
const CARD_TINT: f32 = 0.93;

/// The caption size and its alpha, the spacer under the grid, and the legend.
const CAPTION_SIZE: f32 = 10.0;
const CAPTION_ALPHA: f32 = 0.45;
const SPACER_HEIGHT: f32 = 12.0;
const LEGEND_SIZE: f32 = 12.0;
const LEGEND_ALPHA: f32 = 0.65;
const LEGEND_SWATCH: f32 = 10.0;

/// `@tr("AccountDetails" => "Less")` and `@tr("AccountDetails" => "More")`.
fn less() -> &'static str {
    tr(
        "AccountDetails",
        tr("AccountDetails", tr("AccountDetails", "Less")),
    )
}
fn more() -> &'static str {
    tr(
        "AccountDetails",
        tr("AccountDetails", tr("AccountDetails", "More")),
    )
}

/// `weekday-label(row)`: only rows 1, 3 and 5 are labelled, like GitHub's graph.
fn weekdays() -> [(usize, &'static str); 3] {
    [
        (1, tr("AccountDetails", "Mon")),
        (3, tr("AccountDetails", "Wed")),
        (5, tr("AccountDetails", "Fri")),
    ]
}

/// One day of the contribution graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountDay {
    /// 0 (none) through 4 (most), GitHub's own levels.
    pub level: i32,
    pub column: i32,
    pub row: i32,
}

/// A month caption above the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountMonthLabel {
    /// The column the caption starts at.
    pub column: i32,
    /// 1 through 12.
    pub month: i32,
}

/// The launch graph card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountDetailsGraph<'a> {
    /// `AccountDetailsState.days`.
    days: Cow<'a, [AccountDay]>,
    /// `AccountDetailsState.months`.
    months: Cow<'a, [AccountMonthLabel]>,
    /// `AccountDetailsState.column-count`.
    column_count: i32,
    /// `AccountDetailsState.total-launches`.
    total_launches: i32,
}

impl<'a> AccountDetailsGraph<'a> {
    /// The `.slint` defaults: no days, no captions, no columns, no launches.
    pub fn new() -> Self {
        Self {
            days: Cow::Borrowed(&[]),
            months: Cow::Borrowed(&[]),
            column_count: 0,
            total_launches: 0,
        }
    }

    /// `AccountDetailsState.days`.
    pub fn days(mut self, days: impl Into<Cow<'a, [AccountDay]>>) -> Self {
        self.days = days.into();
        self
    }

    /// `AccountDetailsState.months`.
    pub fn months(mut self, months: impl Into<Cow<'a, [AccountMonthLabel]>>) -> Self {
        self.months = months.into();
        self
    }

    /// `AccountDetailsState.column-count`: how many 13px columns the year spans.
    pub fn column_count(mut self, column_count: i32) -> Self {
        self.column_count = column_count;
        self
    }

    /// `AccountDetailsState.total-launches`, for the sentence under the grid.
    pub fn total_launches(mut self, total_launches: i32) -> Self {
        self.total_launches = total_launches;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let content_width = (self.column_count.max(0) as f32) * PITCH;

        let grid = Canvas::new(GraphCanvas {
            days: self.days.as_ref(),
            months: self.months.as_ref(),
            font: tokens.body_font(),
            text_color: fade(tokens.default_text_color, CAPTION_ALPHA),
            colors: [
                level_color(tokens, 0),
                level_color(tokens, 1),
                level_color(tokens, 2),
                level_color(tokens, 3),
                level_color(tokens, 4),
            ],
        })
        .width(Length::Fixed(content_width))
        .height(Length::Fixed(GRID_HEIGHT));

        let body = row![
            weekday_column(tokens),
            column![ScrollViewHorizontal::new(tokens, grid).view()]
                .width(Length::Fill)
                .height(Length::Fixed(GRID_HEIGHT)),
        ]
        .width(Length::Fill)
        .height(Length::Fixed(GRID_HEIGHT))
        .spacing(4.0);

        let mut swatches = row![].spacing(4.0).align_y(Alignment::Center);
        for level in 0..=4 {
            swatches = swatches.push(
                container(Space::new())
                    .width(Length::Fixed(LEGEND_SWATCH))
                    .height(Length::Fixed(LEGEND_SWATCH))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(level_color(tokens, level))),
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: CELL_RADIUS.into(),
                        },
                        ..container::Style::default()
                    }),
            );
        }

        let legend = row![
            text(launched_sentence(self.total_launches))
                .size(Pixels(LEGEND_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LEGEND_ALPHA))
                .wrapping(iced::widget::text::Wrapping::None)
                .width(Length::Fill),
            text(less())
                .size(Pixels(CAPTION_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, CAPTION_ALPHA))
                .wrapping(iced::widget::text::Wrapping::None),
            swatches,
            text(more())
                .size(Pixels(CAPTION_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, CAPTION_ALPHA))
                .wrapping(iced::widget::text::Wrapping::None),
        ]
        .width(Length::Fill)
        .spacing(4.0)
        .align_y(Alignment::Center);

        container(
            column![
                body,
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_HEIGHT)),
                legend,
            ]
            .width(Length::Fill)
            .spacing(4.0)
            .align_x(Alignment::Start)
            .padding(CARD_PADDING),
        )
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(mix(
                tokens.base,
                tokens.lavender,
                CARD_TINT,
            ))),
            border: Border::default(),
            ..container::Style::default()
        })
        .into()
    }
}

impl Default for AccountDetailsGraph<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The card has no callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {}

/// The 26px weekday gutter: rows 1, 3 and 5 are labelled, the others are the
/// 13px pitch.
fn weekday_column<'a>(tokens: Tokens) -> Element<'a, Message> {
    let mut gutter = column![
        Space::new()
            .width(Length::Fill)
            .height(Length::Fixed(ROWS_TOP))
    ];

    for row in 0..7 {
        let label = weekdays()
            .iter()
            .find(|(labelled, _)| *labelled == row)
            .map(|(_, label)| *label);

        gutter = gutter.push(match label {
            Some(label) => container(
                text(label)
                    .size(Pixels(CAPTION_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, CAPTION_ALPHA))
                    .width(Length::Fill)
                    .align_x(Alignment::End),
            )
            .width(Length::Fill)
            .height(Length::Fixed(PITCH))
            .align_y(Alignment::Start)
            .into(),
            None => Element::from(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(PITCH)),
            ),
        });
    }

    container(gutter)
        .width(Length::Fixed(WEEKDAY_WIDTH))
        .height(Length::Fixed(GRID_HEIGHT))
        .into()
}

/// `level-color(level)`: five steps from a faint outline to solid green.
fn level_color(tokens: Tokens, level: i32) -> Color {
    match level {
        i32::MIN..=0 => fade(tokens.overlay_0, 0.2),
        1 => fade(tokens.green, 0.25),
        2 => fade(tokens.green, 0.45),
        3 => fade(tokens.green, 0.7),
        _ => tokens.green,
    }
}

/// `@tr("AccountDetails" => "Launched this account {} times in the past year",
/// total-launches)`.
fn launched_sentence(total_launches: i32) -> String {
    tr(
        "AccountDetails",
        "Launched this account {} times in the past year",
    )
    .replace("{}", &total_launches.to_string())
}

/// `@tr("AccountDetails" => "{}月", month)`: the caption is Chinese in the source
/// text, so the月份 numbering is not a translated pattern.
fn month_label(month: i32) -> String {
    tr("AccountDetails", "{}月").replace("{}", &month.to_string())
}

/// The cells and their month captions, placed by column and row.
struct GraphCanvas<'a> {
    days: &'a [AccountDay],
    months: &'a [AccountMonthLabel],
    font: iced::Font,
    text_color: Color,
    /// `level-color`, indexed by level 0..=4.
    colors: [Color; 5],
}

impl canvas::Program<Message> for GraphCanvas<'_> {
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

        for label in self.months.iter() {
            frame.fill_text(canvas::Text {
                content: month_label(label.month),
                position: Point::new(label.column as f32 * PITCH, CAPTION_TOP),
                color: self.text_color,
                size: Pixels(CAPTION_SIZE),
                font: self.font,
                ..canvas::Text::default()
            });
        }

        for day in self.days.iter() {
            let level = day.level.clamp(0, 4) as usize;
            let x = day.column as f32 * PITCH;
            let y = ROWS_TOP + day.row as f32 * PITCH;

            frame.fill_rectangle(Point::new(x, y), Size::new(CELL, CELL), self.colors[level]);
        }

        vec![frame.into_geometry()]
    }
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
    use iced::{Element, Theme};

    use super::{AccountDay, AccountDetailsGraph, AccountMonthLabel, level_color, month_label};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn a_graph_with_a_year_of_days_builds() {
        let days: Vec<AccountDay> = (0..364)
            .map(|index| AccountDay {
                level: index % 5,
                column: index % 52,
                row: index % 7,
            })
            .collect();
        let months = [AccountMonthLabel {
            column: 4,
            month: 2,
        }];
        let graph = AccountDetailsGraph::new()
            .days(&days)
            .months(&months)
            .column_count(53)
            .total_launches(1234);

        let element: Element<'_, super::Message, Theme> = graph.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }

    #[test]
    fn the_five_levels_run_from_faint_to_solid_green() {
        let tokens = Tokens::default();
        assert_eq!(level_color(tokens, 0), level_color(tokens, -3));
        assert_eq!(level_color(tokens, 5), tokens.green);
        assert!(level_color(tokens, 4).a > level_color(tokens, 3).a);
        assert!(level_color(tokens, 3).a > level_color(tokens, 2).a);
        assert!(level_color(tokens, 2).a > level_color(tokens, 1).a);
        assert!(level_color(tokens, 1).a > level_color(tokens, 0).a);
    }

    #[test]
    fn a_month_caption_is_the_month_number_and_its_unit() {
        // The unit is the catalogue's: Chinese carries 月, English the number alone.
        assert_eq!(
            month_label(2),
            super::tr("AccountDetails", "{}月").replace("{}", "2")
        );
        assert!(month_label(2).starts_with('2'));
    }
}
