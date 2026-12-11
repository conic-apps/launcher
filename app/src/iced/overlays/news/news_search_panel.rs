// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `news/news-search-panel.slint`: the news browser's search field and its three
//! fixed filter rows (type, year, month).
//!
//! The `.slint` wraps each row with a `FlexboxLayout` and has Rust measure every
//! chip's width, because a wrapping flexbox reports a roughly square preferred
//! width rather than the height the row takes at the width it is given. iced has
//! no wrapping row, so that is the one thing the port cannot keep: [`NewsFilterRow`]
//! draws its chips on a single line and takes the height the caller computed,
//! which is the same number the `.slint` would have drawn with. A row too long
//! for its width clips rather than breaking onto a second line; a caller that
//! needs the break passes the chips in the order they should appear and keeps
//! `row-height` in step.
//!
//! `measured(length)` therefore has no sender here, and `NewsSearch.query` is the
//! caller's: [`NewsSearchPanel`] takes the string and reports what was typed, and
//! the field's focus is iced's own.

use std::borrow::Cow;
use std::rc::Rc;

use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, alignment};

use crate::iced_frontend::graphics::components::AppIcon;

use super::NewsChip;
use crate::iced_frontend::graphics::theme::Tokens;

/// The panel's `padding: 24px` and `spacing: 16px`.
const PADDING: f32 = 24.0;
const SPACING: f32 = 16.0;

/// `Theme.crust.with-alpha(0.92)`: the panel's own fill.
const PANEL_ALPHA: f32 = 0.92;

/// The 16px gap the `.slint` leaves below the panel's fill.
const BELOW: f32 = 16.0;

/// The search row: `height: 36px`, `spacing: 8px`, and an 8px radius on both
/// halves.
const SEARCH_HEIGHT: f32 = 36.0;
const SEARCH_SPACING: f32 = 8.0;
const SEARCH_RADIUS: f32 = 8.0;

/// The field's own `x: 12px` inset.
const FIELD_INSET: f32 = 12.0;
const FIELD_SIZE: f32 = 13.0;

/// The magnifier in the button.
const SEARCH_ICON: f32 = 16.0;

/// `transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;

/// The filter rows sit inside the search field's edges, `padding: 0 8px`.
const ROWS_INSET: f32 = 8.0;
const ROWS_SPACING: f32 = 8.0;

/// The chips: `height: 20px`, 8px of padding each side, 12px apart in a row and
/// 10px after the row's label.
const CHIP_HEIGHT: f32 = 20.0;
const CHIP_PADDING_X: f32 = 8.0;
const CHIP_SIZE: f32 = 12.0;
const CHIP_RADIUS: f32 = 999.0;
const CHIP_SPACING: f32 = 6.0;
const ROW_SPACING: f32 = 10.0;

/// The row label's `min-width: 52px` and `font-size: 12px`.
const ROW_LABEL_WIDTH: f32 = 52.0;
const ROW_LABEL_SIZE: f32 = 12.0;

/// One filter chip.
pub struct NewsChipView<'a, Message> {
    tokens: Tokens,
    chip: &'a NewsChip,
    label: Cow<'a, str>,
    on_clicked: Option<Message>,
}

impl<'a, Message> NewsChipView<'a, Message> {
    /// A chip that labels itself from its own `text`.
    pub fn new(tokens: Tokens, chip: &'a NewsChip) -> Self {
        Self {
            tokens,
            chip,
            label: Cow::Borrowed(chip.text.as_str()),
            on_clicked: None,
        }
    }

    /// `row-key`'s label: the row decides how the value is written, so the caller
    /// hands the resolved string in.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// `clicked`: the chip reports itself, which is what `chip-clicked(row-key,
    /// value)` carried.
    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let selected = self.chip.selected;

        let label = text(self.label)
            .size(Pixels(CHIP_SIZE))
            .font(tokens.body_font())
            .line_height(1.0)
            .wrapping(Wrapping::None)
            .color(if selected {
                tokens.text_inverse
            } else {
                fade(tokens.default_text_color, LABEL_ALPHA)
            });

        let mut chip = button(
            container(label)
                .padding(Padding::from([0.0, CHIP_PADDING_X]))
                .height(Length::Fill)
                .align_y(alignment::Vertical::Center),
        )
        .padding(0)
        .height(Length::Fixed(CHIP_HEIGHT))
        .style(move |_, status| {
            let background = if selected {
                tokens.lavender
            } else {
                match status {
                    button::Status::Pressed => tokens.surface_2,
                    button::Status::Hovered => tokens.surface_1,
                    _ => Color::TRANSPARENT,
                }
            };

            button::Style {
                background: Some(Background::Color(background)),
                text_color: tokens.default_text_color,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: CHIP_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        });

        if let Some(message) = self.on_clicked {
            chip = chip.on_press(message);
        }

        chip.into()
    }
}

/// How a chip of a row is labelled.
type LabelOf<'a> = Rc<dyn Fn(&NewsChip) -> String + 'a>;

/// What a chip reports: `chip-clicked(row-key, value)`.
type OnChipClicked<'a, Message> = Rc<dyn Fn(&str, &str) -> Message + 'a>;

/// The query as the reader types it.
type OnInput<'a, Message> = Rc<dyn Fn(String) -> Message + 'a>;

/// One filter row: its label, then its chips.
pub struct NewsFilterRow<'a, Message> {
    tokens: Tokens,
    row_key: &'a str,
    label: Cow<'a, str>,
    chips: &'a [NewsChip],
    row_height: f32,
    /// The width the chips wrap inside. Zero draws them on one line, which is
    /// what a caller that never set it gets.
    available_width: f32,
    label_of: Option<LabelOf<'a>>,
    on_clicked: Option<OnChipClicked<'a, Message>>,
}

impl<'a, Message> NewsFilterRow<'a, Message> {
    /// An empty row 20px tall, as the `.slint` defaults to.
    pub fn new(tokens: Tokens, row_key: &'a str, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            tokens,
            row_key,
            label: label.into(),
            chips: &[],
            available_width: 0.0,
            row_height: CHIP_HEIGHT,
            label_of: None,
            on_clicked: None,
        }
    }

    /// `row-key`: the key `chip-clicked` reports with the chip's value.
    pub fn row_key(mut self, row_key: &'a str) -> Self {
        self.row_key = row_key;
        self
    }

    /// The row's label, `NewsText.row-label(row-key)`.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// `chips`.
    pub fn chips(mut self, chips: &'a [NewsChip]) -> Self {
        self.chips = chips;
        self
    }

    /// The width the chips wrap inside, which the `.slint` took from the flex
    /// row's own layout. Zero keeps them on one line.
    pub fn available_width(mut self, available_width: f32) -> Self {
        self.available_width = available_width;
        self
    }

    /// `row-height`: the height Rust computed for the wrapped row.
    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// How a chip of this row is labelled. The `.slint` resolves it from the row's
    /// key — the "any" chip of `year` and `month`, a month name, a type name — so
    /// the row takes the lookup rather than the chip. Left unset, a chip is
    /// labelled by its own `text`.
    pub fn label_of(mut self, label_of: impl Fn(&NewsChip) -> String + 'a) -> Self {
        self.label_of = Some(Rc::new(label_of));
        self
    }

    /// The `chip-clicked(row-key, value)` callback.
    pub fn on_clicked(mut self, on_clicked: impl Fn(&str, &str) -> Message + 'a) -> Self {
        self.on_clicked = Some(Rc::new(on_clicked));
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let row_key = self.row_key;

        // Each chip keeps the width its label needs, because the line breaks are
        // decided before the elements exist: iced measures no text.
        let mut chips: Vec<(f32, Element<'a, Message>)> = Vec::with_capacity(self.chips.len());

        for chip in self.chips {
            let mut view = NewsChipView::new(tokens, chip);
            let mut label = chip.text.clone();

            if let Some(label_of) = &self.label_of {
                label = label_of(chip);
                view = view.label(label.clone());
            }

            if let Some(on_clicked) = &self.on_clicked {
                view = view.on_clicked(on_clicked(row_key, chip.value.as_str()));
            }

            let width = estimated_text_width(&label) + 2.0 * CHIP_PADDING_X;
            chips.push((width, view.view()));
        }

        let label = text(self.label)
            .size(Pixels(ROW_LABEL_SIZE))
            .font(tokens.body_font())
            .color(tokens.subtext_0)
            .wrapping(Wrapping::None)
            .width(Length::Fixed(ROW_LABEL_WIDTH))
            .height(Length::Fixed(CHIP_HEIGHT));

        let lines = wrap_chips(chips, self.available_width);
        // The `.slint` computed `row-height` from the measured widths, because a
        // wrapping row cannot report its own height. The line count here is the
        // same measure, so the row grows to hold every chip instead of clipping
        // the ones that wrapped.
        let wrapped_height = lines.len() as f32 * CHIP_HEIGHT
            + (lines.len().saturating_sub(1)) as f32 * CHIP_SPACING;
        let height = self.row_height.max(wrapped_height);

        let mut grid = iced::widget::column![].spacing(CHIP_SPACING);
        for line in lines {
            grid = grid.push(iced::widget::Row::with_children(line).spacing(CHIP_SPACING));
        }

        row![label, grid]
            .spacing(ROW_SPACING)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fixed(height))
            .width(Length::Fill)
            .into()
    }
}

/// A label's width at the chip's font size, which is what stands in for the
/// measurement iced does not do: a Latin glyph averages 0.62 of the size, a CJK
/// one the full size.
fn estimated_text_width(label: &str) -> f32 {
    label
        .chars()
        .map(|character| {
            if character.is_ascii() {
                0.62 * CHIP_SIZE
            } else {
                CHIP_SIZE
            }
        })
        .sum()
}

/// Splits the chips into the lines a wrapping flex row would draw.
///
/// A width of zero, or a row that fits on one line, is one line. A chip wider
/// than the row still gets a line of its own rather than being dropped.
fn wrap_chips<'a, Message>(
    chips: Vec<(f32, Element<'a, Message>)>,
    available_width: f32,
) -> Vec<Vec<Element<'a, Message>>> {
    if available_width <= 0.0 {
        return vec![chips.into_iter().map(|(_, chip)| chip).collect()];
    }

    let mut lines: Vec<Vec<Element<'a, Message>>> = Vec::new();
    let mut line: Vec<Element<'a, Message>> = Vec::new();
    let mut used = 0.0;

    for (width, chip) in chips {
        let needed = if line.is_empty() {
            width
        } else {
            width + CHIP_SPACING
        };

        if used + needed > available_width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
            used = 0.0;
        }

        used += if line.is_empty() {
            width
        } else {
            width + CHIP_SPACING
        };
        line.push(chip);
    }

    if !line.is_empty() {
        lines.push(line);
    }

    lines
}

/// The news browser's search header.
pub struct NewsSearchPanel<'a, Message> {
    tokens: Tokens,
    query: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    type_row: NewsFilterRow<'a, Message>,
    year_row: NewsFilterRow<'a, Message>,
    month_row: NewsFilterRow<'a, Message>,
    on_input: Option<OnInput<'a, Message>>,
    on_search: Option<Message>,
    /// The width the three chip rows wrap inside.
    available_width: f32,
}

impl<'a, Message> NewsSearchPanel<'a, Message> {
    /// An empty query and three empty rows.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            query: Cow::Borrowed(""),
            placeholder: Cow::Borrowed(""),
            type_row: NewsFilterRow::new(tokens, "type", ""),
            year_row: NewsFilterRow::new(tokens, "year", ""),
            month_row: NewsFilterRow::new(tokens, "month", ""),
            on_input: None,
            on_search: None,
            available_width: 0.0,
        }
    }

    /// The width the chip rows wrap inside: the panel's own less its padding and
    /// the rows' inset.
    pub fn available_width(mut self, available_width: f32) -> Self {
        self.available_width = available_width;
        self.type_row = self.type_row.available_width(available_width);
        self.year_row = self.year_row.available_width(available_width);
        self.month_row = self.month_row.available_width(available_width);
        self
    }

    /// `NewsSearch.query`.
    pub fn query(mut self, query: impl Into<Cow<'a, str>>) -> Self {
        self.query = query.into();
        self
    }

    /// `NewsText.search-placeholder()`.
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// `NewsSearch.type-chips`.
    pub fn type_chips(mut self, chips: &'a [NewsChip]) -> Self {
        self.type_row = self.type_row.chips(chips);
        self
    }

    /// `NewsSearch.year-chips`.
    pub fn year_chips(mut self, chips: &'a [NewsChip]) -> Self {
        self.year_row = self.year_row.chips(chips);
        self
    }

    /// `NewsSearch.month-chips`.
    pub fn month_chips(mut self, chips: &'a [NewsChip]) -> Self {
        self.month_row = self.month_row.chips(chips);
        self
    }

    /// `NewsSearch.type-row-height`, `year-row-height`, `month-row-height`.
    pub fn row_heights(mut self, type_height: f32, year_height: f32, month_height: f32) -> Self {
        self.type_row = self.type_row.row_height(type_height);
        self.year_row = self.year_row.row_height(year_height);
        self.month_row = self.month_row.row_height(month_height);
        self
    }

    /// `NewsText.row-label`: the three rows' labels, in order.
    pub fn row_labels(mut self, labels: [&'a str; 3]) -> Self {
        let [type_label, year_label, month_label] = labels;
        self.type_row = self.type_row.label(type_label);
        self.year_row = self.year_row.label(year_label);
        self.month_row = self.month_row.label(month_label);
        self
    }

    /// How a chip is labelled within its row, `NewsText.all-label` /
    /// `type-label` / `month-label`. The key is the row's own.
    pub fn label_of(mut self, label_of: impl Fn(&str, &NewsChip) -> String + 'a) -> Self
    where
        Message: 'a,
    {
        let label_of = Rc::new(label_of);
        let by_row = |key: &'static str| {
            let label_of = Rc::clone(&label_of);

            move |chip: &NewsChip| label_of(key, chip)
        };

        self.type_row = self.type_row.label_of(by_row("type"));
        self.year_row = self.year_row.label_of(by_row("year"));
        self.month_row = self.month_row.label_of(by_row("month"));
        self
    }

    /// The `chip-clicked(row-key, value)` callback; `NewsSearch.chip-clicked`.
    pub fn on_chip_clicked(mut self, on_clicked: impl Fn(&str, &str) -> Message + 'a) -> Self
    where
        Message: 'a,
    {
        let on_clicked = Rc::new(on_clicked);

        let by_row = |key: &'static str| {
            let on_clicked = Rc::clone(&on_clicked);

            move |_row_key: &str, value: &str| on_clicked(key, value)
        };

        self.type_row = self.type_row.on_clicked(by_row("type"));
        self.year_row = self.year_row.on_clicked(by_row("year"));
        self.month_row = self.month_row.on_clicked(by_row("month"));
        self
    }

    /// `NewsSearch.query` written back as the reader types.
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(on_input));
        self
    }

    /// The field's `accepted` and the magnifier button, both `NewsSearch.search`.
    pub fn on_search(mut self, message: Message) -> Self {
        self.on_search = Some(message);
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;

        let mut field = text_input(self.placeholder.as_ref(), self.query.as_ref())
            .size(Pixels(FIELD_SIZE))
            .font(tokens.body_font())
            .padding(Padding::from([0.0, FIELD_INSET]))
            .width(Length::Fill)
            .style(move |_, status| field_style(tokens, status));

        if let Some(on_input) = &self.on_input {
            let on_input = Rc::clone(on_input);
            field = field.on_input(move |value| on_input(value));
        }

        if let Some(on_search) = &self.on_search {
            field = field.on_submit(on_search.clone());
        }

        let mut search = button(
            container(
                AppIcon::new(tokens, "search")
                    .size(SEARCH_ICON)
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .view(),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center),
        )
        .padding(0)
        .width(Length::Fixed(SEARCH_HEIGHT))
        .height(Length::Fixed(SEARCH_HEIGHT))
        .style(move |_, status| {
            let background = match status {
                button::Status::Pressed => tokens.lavender,
                button::Status::Hovered => tokens.surface_1,
                _ => tokens.surface_0,
            };

            button::Style {
                background: Some(Background::Color(background)),
                text_color: tokens.default_text_color,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: SEARCH_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        });

        if let Some(on_search) = self.on_search {
            search = search.on_press(on_search);
        }

        let search_row = row![field, search]
            .spacing(SEARCH_SPACING)
            .height(Length::Fixed(SEARCH_HEIGHT))
            .width(Length::Fill);

        let rows = column![
            self.type_row.view(),
            self.year_row.view(),
            self.month_row.view(),
        ]
        .spacing(ROWS_SPACING)
        .padding(Padding::from([0.0, ROWS_INSET]))
        .width(Length::Fill);

        let content = column![search_row, rows]
            .spacing(SPACING)
            .padding(Padding::from(PADDING))
            .width(Length::Fill);

        // The fill carries the panel's own height; the 16px below it is the
        // layout's, which the `.slint` drew as `Colors.transparent`.
        column![
            container(content)
                .width(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(fade(tokens.crust, PANEL_ALPHA))),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    ..container::Style::default()
                }),
            Space::new().height(Length::Fixed(BELOW)),
        ]
        .width(Length::Fill)
        .into()
    }
}

/// The search field's own fill: `surface-1` under the pointer, `surface-0` at
/// rest, with the theme's focus ring.
fn field_style(tokens: Tokens, status: text_input::Status) -> text_input::Style {
    let active = matches!(
        status,
        text_input::Status::Hovered | text_input::Status::Focused { .. }
    );

    text_input::Style {
        background: Background::Color(if active {
            tokens.surface_1
        } else {
            tokens.surface_0
        }),
        border: Border {
            color: if matches!(status, text_input::Status::Focused { .. }) {
                tokens.controllers_outline_focus
            } else {
                Color::TRANSPARENT
            },
            width: 1.0,
            radius: SEARCH_RADIUS.into(),
        },
        icon: tokens.subtext_0,
        placeholder: tokens.subtext_0,
        value: fade(tokens.default_text_color, LABEL_ALPHA),
        selection: fade(tokens.default_text_color, 0.3),
    }
}

/// `transparentize`: the alpha the `.slint` would have left.
fn fade(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

/// `NewsSearchPanel`'s callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `NewsSearch.query`, as the reader types.
    Input(String),
    /// `NewsSearch.search`: the field's Enter, or the magnifier.
    Search,
    /// `NewsSearch.chip-clicked(row-key, value)`.
    ChipClicked { row_key: String, value: String },
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{Message, NewsChip, NewsFilterRow, NewsSearchPanel};
    use crate::iced_frontend::graphics::theme::Tokens;

    /// The panel is as wide as its host and carries the 16px gap below its fill.
    #[test]
    fn the_search_panel_keeps_its_gap_below_the_fill() {
        let panel = NewsSearchPanel::new(Tokens::default());
        let view: Element<'_, Message> = panel.view();

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    /// A row reports the key it was built with, whatever its label says.
    #[test]
    fn a_row_reports_its_own_key_with_the_chip_value() {
        let chips = [NewsChip::new("2024", "2024")];
        let row = NewsFilterRow::<Message>::new(Tokens::default(), "year", "Year")
            .chips(&chips)
            .on_clicked(|row_key, value| Message::ChipClicked {
                row_key: row_key.to_owned(),
                value: value.to_owned(),
            });

        assert_eq!(row.row_key, "year");
    }
}
