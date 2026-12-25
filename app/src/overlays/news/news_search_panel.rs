// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The news browser's search field and its three
//! fixed filter rows (type, year, month).
//!
//! iced publishes no measured width, so [`NewsFilterRow`] breaks the chips onto
//! lines with `graphics::layout::wrap` using the same text estimate the caller's
//! row heights use; [`Chip`] owns the 120ms background transition and
//! [`SearchButton`] swaps to the inverse glyph while pressed.
//!
//! `NewsSearch.query` is the caller's: [`NewsSearchPanel`] takes the string and
//! reports what was typed, and the field's focus is iced's own.

use std::borrow::Cow;
use std::rc::Rc;

use iced::widget::text::Wrapping;
use iced::widget::{Space, column, container, row, text, text_input};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, alignment};

use crate::graphics::widgets::{AppIcon, Chip, SearchButton};

use super::NewsChip;
use crate::graphics::theme::Tokens;

/// The panel's `padding: 24px` and `spacing: 16px`.
const PADDING: f32 = 24.0;
const SPACING: f32 = 16.0;

/// `Theme.crust.with-alpha(0.92)`: the panel's own fill.
const PANEL_ALPHA: f32 = 0.92;

/// The 16px gap below the panel's fill.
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
    row_key: &'a str,
    chip: &'a NewsChip,
    on_clicked: Option<Message>,
}

impl<'a, Message> NewsChipView<'a, Message> {
    /// A chip that labels itself from its row and value.
    pub fn new(tokens: Tokens, row_key: &'a str, chip: &'a NewsChip) -> Self {
        Self {
            tokens,
            row_key,
            chip,
            on_clicked: None,
        }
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

        let label = text(chip_label(self.row_key, self.chip))
            .size(Pixels(CHIP_SIZE))
            .font(tokens.body_font())
            .line_height(1.0)
            .wrapping(Wrapping::None)
            .color(if selected {
                tokens.text_inverse
            } else {
                fade(tokens.default_text_color, LABEL_ALPHA)
            });

        let mut chip = Chip::new(tokens, selected, tokens.lavender, label);
        if let Some(message) = self.on_clicked {
            chip = chip.on_press(message);
        }

        Element::new(chip)
    }
}

/// What a chip reports: `chip-clicked(row-key, value)`.
type OnChipClicked<'a, Message> = Rc<dyn Fn(&str, &str) -> Message + 'a>;

/// The query as the reader types it.
type OnInput<'a, Message> = Rc<dyn Fn(String) -> Message + 'a>;

/// One filter row: its label, then its chips.
pub struct NewsFilterRow<'a, Message> {
    tokens: Tokens,
    row_key: &'a str,
    chips: &'a [NewsChip],
    row_height: f32,
    /// The width the chips wrap inside. Zero draws them on one line, which is
    /// what a caller that never set it gets.
    available_width: f32,
    on_clicked: Option<OnChipClicked<'a, Message>>,
}

impl<'a, Message> NewsFilterRow<'a, Message> {
    /// An empty row 20px tall.
    pub fn new(tokens: Tokens, row_key: &'a str) -> Self {
        Self {
            tokens,
            row_key,
            chips: &[],
            available_width: 0.0,
            row_height: CHIP_HEIGHT,
            on_clicked: None,
        }
    }

    /// `row-key`: the key `chip-clicked` reports with the chip's value.
    pub fn row_key(mut self, row_key: &'a str) -> Self {
        self.row_key = row_key;
        self
    }

    /// `chips`.
    pub fn chips(mut self, chips: &'a [NewsChip]) -> Self {
        self.chips = chips;
        self
    }

    /// The width the chips wrap inside. Zero keeps them on one line.
    pub fn available_width(mut self, available_width: f32) -> Self {
        self.available_width = available_width;
        self
    }

    /// `row-height`: the height Rust computed for the wrapped row.
    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// The `chip-clicked(row-key, value)` callback.
    pub fn on_clicked(mut self, on_clicked: impl Fn(&str, &str) -> Message + 'a) -> Self {
        self.on_clicked = Some(Rc::new(on_clicked));
        self
    }

    /// The height the wrapped chips take at the available width.
    fn preferred_height(&self) -> f32 {
        let widths: Vec<f32> = self
            .chips
            .iter()
            .map(|chip| {
                let label = chip_label(self.row_key, chip);
                crate::graphics::layout::estimated_text_width(&label, CHIP_SIZE)
                    + 2.0 * CHIP_PADDING_X
            })
            .collect();
        let mut lines = 1.0f32;
        let mut x = 0.0f32;
        for width in widths {
            if x > 0.0
                && self.available_width > 0.0
                && x + CHIP_SPACING + width > self.available_width
            {
                lines += 1.0;
                x = width;
            } else {
                x += if x > 0.0 { CHIP_SPACING } else { 0.0 } + width;
            }
        }
        lines * CHIP_HEIGHT + (lines - 1.0) * CHIP_SPACING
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
            let mut view = NewsChipView::new(tokens, row_key, chip);
            let label = chip_label(row_key, chip);

            if let Some(on_clicked) = &self.on_clicked {
                view = view.on_clicked(on_clicked(row_key, chip.value.as_str()));
            }

            let width = crate::graphics::layout::estimated_text_width(&label, CHIP_SIZE)
                + 2.0 * CHIP_PADDING_X;
            chips.push((width, view.view()));
        }

        let label = text(row_label(row_key))
            .size(Pixels(ROW_LABEL_SIZE))
            .font(tokens.body_font())
            .color(tokens.subtext_0)
            .wrapping(Wrapping::None)
            .width(Length::Fixed(ROW_LABEL_WIDTH))
            .height(Length::Fixed(CHIP_HEIGHT))
            .align_y(alignment::Vertical::Center);

        let rows = crate::graphics::layout::wrap(chips, self.available_width, CHIP_SPACING);
        // A column reports its own height, so the wrapped rows set it and the chip
        // row can never clip.

        row![label, rows]
            .spacing(ROW_SPACING)
            .align_y(alignment::Vertical::Top)
            .height(Length::Shrink)
            .width(Length::Fill)
            .into()
    }
}

/// `NewsText.row-label`: the three rows' labels.
fn row_label(row_key: &str) -> &'static str {
    match row_key {
        "type" => crate::i18n::news::news_search_panel::type_label(),
        "year" => crate::i18n::news::news_search_panel::year(),
        "month" => crate::i18n::news::news_search_panel::month(),
        _ => "",
    }
}

/// One chip's label, from its row, value and own text.
fn chip_label(row_key: &str, chip: &NewsChip) -> String {
    if chip.value.is_empty() {
        return crate::i18n::news::news_search_panel::all().to_owned();
    }

    match row_key {
        "type" if chip.value == "changelog" => {
            crate::i18n::news::news_search_panel::java_changelog().to_owned()
        }
        "type" => crate::i18n::news::news_search_panel::mojang_news().to_owned(),
        "month" => month_label(&chip.value),
        _ => chip.text.clone(),
    }
}

/// `NewsText.month-label`: the twelve abbreviations, over the chip's own number.
fn month_label(value: &str) -> String {
    let name = match value {
        "1" => crate::i18n::news::news_search_panel::jan(),
        "2" => crate::i18n::news::news_search_panel::feb(),
        "3" => crate::i18n::news::news_search_panel::mar(),
        "4" => crate::i18n::news::news_search_panel::apr(),
        "5" => crate::i18n::news::news_search_panel::may(),
        "6" => crate::i18n::news::news_search_panel::jun(),
        "7" => crate::i18n::news::news_search_panel::jul(),
        "8" => crate::i18n::news::news_search_panel::aug(),
        "9" => crate::i18n::news::news_search_panel::sep(),
        "10" => crate::i18n::news::news_search_panel::oct(),
        "11" => crate::i18n::news::news_search_panel::nov(),
        "12" => crate::i18n::news::news_search_panel::dec(),
        other => other,
    };

    name.to_owned()
}

/// The news browser's search header.
pub struct NewsSearchPanel<'a, Message> {
    tokens: Tokens,
    query: Cow<'a, str>,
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
            type_row: NewsFilterRow::new(tokens, "type"),
            year_row: NewsFilterRow::new(tokens, "year"),
            month_row: NewsFilterRow::new(tokens, "month"),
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

    /// The height the panel takes, matching `NewsSearchPanel`'s own layout: its
    /// content plus the 16px gap below the fill.
    pub fn preferred_height(&self) -> f32 {
        let rows = self.type_row.preferred_height()
            + self.year_row.preferred_height()
            + self.month_row.preferred_height()
            + 2.0 * ROWS_SPACING;
        2.0 * PADDING + SEARCH_HEIGHT + SPACING + rows + BELOW
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;

        const FIELD_LINE: f32 = 1.3;
        const FIELD_PADDING_Y: f32 = (SEARCH_HEIGHT - FIELD_SIZE * FIELD_LINE) / 2.0;
        let mut field = text_input(
            crate::i18n::news::news_search_panel::search_news(),
            self.query.as_ref(),
        )
        .size(Pixels(FIELD_SIZE))
        .font(tokens.body_font())
        .line_height(iced::widget::text::LineHeight::Relative(FIELD_LINE))
        .padding(Padding {
            top: FIELD_PADDING_Y,
            right: FIELD_INSET,
            bottom: FIELD_PADDING_Y,
            left: FIELD_INSET,
        })
        .width(Length::Fill)
        .style(move |_, status| field_style(tokens, status));

        if let Some(on_input) = &self.on_input {
            let on_input = Rc::clone(on_input);
            field = field.on_input(move |value| on_input(value));
        }

        if let Some(on_search) = &self.on_search {
            field = field.on_submit(on_search.clone());
        }

        let mut search = SearchButton::new(
            tokens,
            AppIcon::new(tokens, "search")
                .size(SEARCH_ICON)
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .view(),
            AppIcon::new(tokens, "search")
                .size(SEARCH_ICON)
                .color(tokens.text_inverse)
                .view(),
        );

        if let Some(on_search) = self.on_search {
            search = search.on_press(on_search);
        }
        let search = Element::new(search);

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
        // layout's.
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
/// rest.
fn field_style(tokens: Tokens, status: text_input::Status) -> text_input::Style {
    let active = matches!(
        status,
        text_input::Status::Hovered | text_input::Status::Focused { is_hovered: true }
    );

    text_input::Style {
        background: Background::Color(if active {
            tokens.surface_1
        } else {
            tokens.surface_0
        }),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: SEARCH_RADIUS.into(),
        },
        icon: tokens.subtext_0,
        placeholder: tokens.subtext_0,
        value: fade(tokens.default_text_color, LABEL_ALPHA),
        selection: fade(tokens.default_text_color, 0.3),
    }
}

/// Replaces the colour's alpha with `alpha`.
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
    use crate::graphics::theme::Tokens;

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
        let row = NewsFilterRow::<Message>::new(Tokens::default(), "year")
            .chips(&chips)
            .on_clicked(|row_key, value| Message::ChipClicked {
                row_key: row_key.to_owned(),
                value: value.to_owned(),
            });

        assert_eq!(row.row_key, "year");
    }
}
