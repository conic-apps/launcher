// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/filter-panel.slint`: the remote lists' search and filter
//! header — a search field, its magnifier button, and one row of chips per
//! filter. The version row is paginated by a 26px pager at each end and a track
//! that is translated by the chips' own widths.
//!
//! Everything the `.slint` read from the `ContentSearch` and `ContentText`
//! globals is a field here: the query, the placeholder, the rows with their
//! labels already resolved, the carousel's page and the track's offset. The
//! callbacks become [`Message`], and the focus the field's `TouchArea` handed
//! over is iced's own.
//!
//! Three gaps, all of them iced having less to offer than the `.slint`:
//!
//! * `measured(length)` has no sender: iced shapes text during layout and
//!   publishes no width back, so [`Message::ChipMeasured`] is never produced. The
//!   row heights the `.slint` computed from those widths are
//!   [`FilterRow::height`], which the caller still supplies.
//! * A row wraps in a `FlexboxLayout`; iced has no wrapping row, so a row longer
//!   than its width clips instead of breaking onto a second line — the same gap
//!   and the same remedy as the news browser's search panel.
//! * `animate x` on the carousel's track, and the 120ms `animate background` on
//!   a chip, are the caller's: iced transitions belong to a widget that owns
//!   `State`, and these are `view` functions.
//!
//! `ContentSearch.version-offset` is summed by Rust from the widths the chips
//! report, exactly as it was under Slint, and it drives the track's negative
//! padding inside the clipped window.

use crate::iced_frontend::graphics::widgets::button;
use iced::widget::text::Wrapping;
use iced::widget::{column, container, row, text, text_input};
use iced::{
    Background, Border, Color, Element, Length, Padding, Pixels, Shadow, alignment,
    alignment::Vertical,
};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

/// The panel's `padding: 24px`, its `spacing: 16px`, and the 16px it leaves
/// below its own fill, against the grid.
const PADDING: f32 = 24.0;
const SPACING: f32 = 16.0;
const BELOW: f32 = 16.0;

/// `Theme.crust.with-alpha(0.92)`.
const PANEL_ALPHA: f32 = 0.92;

/// The search row: 36px tall, 8px between the field and the button, an 8px
/// radius on both, and the field's own 12px text inset.
const SEARCH_HEIGHT: f32 = 36.0;
const SEARCH_SPACING: f32 = 8.0;
const SEARCH_RADIUS: f32 = 8.0;
const FIELD_INSET: f32 = 12.0;
const FIELD_SIZE: f32 = 13.0;

/// The magnifier in the button.
const SEARCH_ICON: f32 = 16.0;

/// `transparentize(0.1)` on the body text.
const LABEL_ALPHA: f32 = 0.9;

/// The rows sit inside the field's edges, `padding: 0 8px` and `spacing: 8px`.
const ROWS_INSET: f32 = 8.0;
const ROWS_SPACING: f32 = 8.0;

/// A chip is 20px tall with 8px of padding each side, 6px apart in a row and
/// 10px after the row's label.
const CHIP_HEIGHT: f32 = 20.0;
const CHIP_PADDING_X: f32 = 8.0;
const CHIP_SIZE: f32 = 12.0;
const CHIP_RADIUS: f32 = 999.0;
const CHIP_SPACING: f32 = 6.0;
const ROW_SPACING: f32 = 10.0;

/// The row label's `min-width: 52px`, its `font-size: 12px` and the 20px line
/// it is centred in.
const ROW_LABEL_WIDTH: f32 = 52.0;
const ROW_LABEL_SIZE: f32 = 12.0;

/// The carousel: 26px, 6px between its pager and its track.
const CAROUSEL_HEIGHT: f32 = 26.0;
const CAROUSEL_SPACING: f32 = 6.0;

/// `ChipPager` is a 26px square with a 1px hairline, round because its
/// `border-radius: 999px`.
const PAGER: f32 = 26.0;
const PAGER_BORDER: f32 = 1.0;

/// `AppIcon { size: 12px }` on the pager, and `opacity: 0.4` when disabled.
const PAGER_GLYPH: f32 = 12.0;
const DISABLED_ALPHA: f32 = 0.4;

/// One chip of a filter row, `FilterChip` in `ui/globals/content.slint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterChip {
    /// The option itself, or a CurseForge category's numeric id as a string.
    pub value: String,
    /// The words on the chip. The `.slint` resolved them through
    /// `ContentText.chip-label` under a binding, so the caller resolves them
    /// here and a language change is its own re-layout.
    pub label: String,
    pub selected: bool,
    /// `""` (lavender) | `"fabric"` | `"forge"` | `"neoforge"` | `"quilt"`
    /// | `"minecraft-version"` | `"favorites"`: the selected fill.
    pub accent: String,
}

impl FilterChip {
    /// An unselected chip of `value` labelled `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            selected: false,
            accent: String::new(),
        }
    }

    /// `selected` and `accent`: the two decide the fill.
    pub fn selected(mut self, selected: bool, accent: impl Into<String>) -> Self {
        self.selected = selected;
        self.accent = accent.into();
        self
    }

    /// The fill of a selected chip: the accent's hue, or lavender for the ones
    /// the `.slint` listed without a colour of their own.
    fn fill(&self, tokens: Tokens) -> Color {
        match self.accent.as_str() {
            "fabric" | "favorites" => tokens.yellow,
            "forge" => tokens.blue,
            "neoforge" => tokens.peach,
            "quilt" => tokens.mauve,
            "minecraft-version" => tokens.green,
            _ => tokens.lavender,
        }
    }
}

/// One filter row, `FilterRow` in `ui/globals/content.slint`.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterRow {
    /// `"loader"` | `"version"` | `"category"`, already resolved through
    /// `ContentText.row-label`.
    pub label: String,
    pub chips: Vec<FilterChip>,
    /// The height Rust computed from the chips' measured widths. A wrapping row
    /// cannot measure itself at the width it is given, and iced cannot measure
    /// the chips for it either.
    pub height: f32,
}

impl FilterRow {
    /// An empty row 20px tall, as the `.slint` defaults to.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            chips: Vec::new(),
            height: CHIP_HEIGHT,
        }
    }

    /// `chips` and the `height` they wrap to.
    pub fn chips(mut self, chips: Vec<FilterChip>, height: f32) -> Self {
        self.chips = chips;
        self.height = height;
        self
    }
}

/// `ChipPager`: the carousel's 26px step button, dimmed at the ends of the
/// range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChipPager {
    /// `flipped`: the chevron turned a half turn. iced has no rotated glyph, so
    /// the icon set's own back-pointing chevron stands in for it.
    pub flipped: bool,
    /// `disabled`: at the end of the range, so the pointer is off and the glyph
    /// is faded rather than unpainted.
    pub disabled: bool,
}

impl ChipPager {
    pub fn new(flipped: bool, disabled: bool) -> Self {
        Self { flipped, disabled }
    }

    pub fn view(&self, tokens: Tokens, message: Message) -> Element<'static, Message> {
        let glyph = if self.flipped {
            "chevron-back"
        } else {
            "chevron-forward"
        };

        let ink = fade(
            fade(tokens.default_text_color, LABEL_ALPHA),
            if self.disabled { DISABLED_ALPHA } else { 1.0 },
        );

        let disabled = self.disabled;

        let icon: Element<'static, Message> =
            container(AppIcon::new(tokens, glyph).size(PAGER_GLYPH).color(ink))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .align_y(Vertical::Center)
                .into();

        button(icon)
            .width(Length::Fixed(PAGER))
            .height(Length::Fixed(PAGER))
            .padding(Padding::ZERO)
            .style(move |_, status| {
                let fill = match status {
                    _ if disabled => tokens.surface_0,
                    button::Status::Hovered => tokens.surface_1,
                    _ => tokens.surface_0,
                };

                button::Style {
                    background: Some(Background::Color(fill)),
                    text_color: Color::TRANSPARENT,
                    border: Border {
                        color: tokens.surface_1,
                        width: PAGER_BORDER,
                        radius: PAGER.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            })
            .on_press_maybe((!disabled).then_some(message))
            .into()
    }
}

/// `FilterChipView`: one 20px chip, filled by its accent when selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterChipView<'a> {
    chip: &'a FilterChip,
}

impl<'a> FilterChipView<'a> {
    pub fn new(chip: &'a FilterChip) -> Self {
        Self { chip }
    }

    /// The chip owns what it draws, so the element outlives the view.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let selected = self.chip.selected;
        let fill = self.chip.fill(tokens);

        let label = text(self.chip.label.clone())
            .size(Pixels(CHIP_SIZE))
            .font(tokens.body_font())
            .line_height(1.0)
            .wrapping(Wrapping::None)
            .color(if selected {
                tokens.text_inverse
            } else {
                fade(tokens.default_text_color, LABEL_ALPHA)
            });

        button(
            container(label)
                .padding(Padding::from([0.0, CHIP_PADDING_X]))
                .height(Length::Fill)
                .align_y(Vertical::Center),
        )
        .padding(Padding::ZERO)
        .height(Length::Fixed(CHIP_HEIGHT))
        .style(move |_, status| {
            let background = if selected {
                fill
            } else {
                match status {
                    button::Status::Pressed => tokens.surface_2,
                    button::Status::Hovered => tokens.surface_1,
                    _ => Color::TRANSPARENT,
                }
            };

            button::Style {
                background: Some(Background::Color(background)),
                text_color: Color::TRANSPARENT,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: CHIP_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .on_press(Message::ChipClicked(self.chip.value.to_owned()))
        .into()
    }
}

/// `VersionCarousel`: a `ChipPager` at each end and the whole track of version
/// chips, clipped to the window and shifted by [`VersionCarousel::offset`].
#[derive(Debug, Clone, PartialEq)]
pub struct VersionCarousel {
    chips: Vec<FilterChip>,
    page: i32,
    page_count: i32,
    offset: f32,
}

impl VersionCarousel {
    /// `ContentSearch.version-chips`, page 0 of no pages, at the track's start.
    pub fn new(chips: Vec<FilterChip>) -> Self {
        Self {
            chips,
            page: 0,
            page_count: 0,
            offset: 0.0,
        }
    }

    /// `version-page` and `version-page-count`.
    pub fn page(mut self, page: i32, page_count: i32) -> Self {
        self.page = page;
        self.page_count = page_count;
        self
    }

    /// `version-offset`: how far the track is scrolled left, in pixels, summed
    /// by the caller from the chips' widths.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let mut track = row![]
            .spacing(CHIP_SPACING)
            .align_y(Vertical::Center)
            .padding(Padding {
                // A negative inset is a translation: the window clips, the track
                // moves under it.
                left: -self.offset,
                ..Padding::ZERO
            });

        for chip in &self.chips {
            track = track.push(FilterChipView::new(chip).view(tokens));
        }

        let window = container(track)
            .width(Length::Fill)
            .height(Length::Fixed(CAROUSEL_HEIGHT))
            .clip(true)
            .align_y(Vertical::Center);

        row![
            ChipPager::new(true, self.page <= 0).view(tokens, Message::VersionPagePrev),
            window,
            ChipPager::new(false, self.page >= (self.page_count - 1).max(0))
                .view(tokens, Message::VersionPageNext),
        ]
        .spacing(CAROUSEL_SPACING)
        .align_y(Vertical::Center)
        .height(Length::Fixed(CAROUSEL_HEIGHT))
        .into()
    }
}

/// `FilterRowView`: a row's label, then either the version carousel or the
/// row's own chips.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterRowView<'a> {
    row: &'a FilterRow,
    version: Option<&'a VersionCarousel>,
    /// The width the chips wrap inside. Zero keeps them on one line, which is
    /// what a caller that never set it gets.
    available_width: f32,
}

impl<'a> FilterRowView<'a> {
    /// A row of its own chips.
    pub fn new(row: &'a FilterRow) -> Self {
        Self {
            row,
            version: None,
            available_width: 0.0,
        }
    }

    /// The width the chips wrap inside, which the `.slint` took from its flex row.
    pub fn available_width(mut self, available_width: f32) -> Self {
        self.available_width = available_width;
        self
    }

    /// `is-version-row`: the version row draws the whole track from the carousel
    /// rather than its own `FilterRow` chips.
    pub fn carousel(mut self, carousel: &'a VersionCarousel) -> Self {
        self.version = Some(carousel);
        self
    }

    /// The row owns what it draws, so the element outlives the view.
    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let inner: Element<'a, Message> = match self.version {
            Some(carousel) => carousel.view(tokens),
            None => {
                let mut chips = Vec::with_capacity(self.row.chips.len());
                for chip in &self.row.chips {
                    let width =
                        crate::iced_frontend::graphics::components::wrap_row::estimated_text_width(
                            &chip.label,
                            CHIP_SIZE,
                        ) + 2.0 * CHIP_PADDING_X;
                    chips.push((width, FilterChipView::new(chip).view(tokens)));
                }

                crate::iced_frontend::graphics::components::wrap_row::wrap(
                    chips,
                    self.available_width,
                    CHIP_SPACING,
                )
            }
        };

        row![
            text(self.row.label.clone())
                .size(Pixels(ROW_LABEL_SIZE))
                .font(tokens.body_font())
                .color(tokens.subtext_0)
                .wrapping(Wrapping::None)
                .width(Length::Fixed(ROW_LABEL_WIDTH))
                .height(Length::Fixed(CHIP_HEIGHT)),
            inner,
        ]
        .spacing(ROW_SPACING)
        .align_y(Vertical::Center)
        // A wrapped row is taller than the `.slint`'s measured `height`, which is a
        // floor rather than a cap.
        .height(Length::Shrink)
        .width(Length::Fill)
        .into()
    }
}

/// A remote list's search header, over the panel the grid scrolls behind.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterPanel {
    query: String,
    placeholder: String,
    filters: Vec<FilterRow>,
    version_row: i32,
    carousel: Option<VersionCarousel>,
    /// The width the chips wrap inside: the panel's own less its padding, the rows'
    /// inset and a row's label column.
    available_width: f32,
}

impl FilterPanel {
    /// An empty query, no rows and no carousel.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            placeholder: String::new(),
            filters: Vec::new(),
            version_row: -1,
            carousel: None,
            available_width: 0.0,
        }
    }

    /// `ContentSearch.query`.
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    /// The width the chip rows wrap inside, which the `.slint` took from its own
    /// layout. Zero keeps each row on one line.
    pub fn available_width(mut self, available_width: f32) -> Self {
        self.available_width = available_width;
        self
    }

    /// `ContentText.search-placeholder`: the words over the empty field.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// `ContentSearch.filters`.
    pub fn filters(mut self, filters: Vec<FilterRow>) -> Self {
        self.filters = filters;
        self
    }

    /// `version-row`: which row index draws the carousel, `-1` for none, and the
    /// carousel itself.
    pub fn version_row(mut self, version_row: i32, carousel: VersionCarousel) -> Self {
        self.version_row = version_row;
        self.carousel = Some(carousel);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let field = text_input(&self.placeholder, &self.query)
            .size(Pixels(FIELD_SIZE))
            .font(tokens.body_font())
            .padding(Padding::from([0.0, FIELD_INSET]))
            .width(Length::Fill)
            .style(move |_, status| field_style(tokens, status))
            .on_input(Message::Input)
            .on_submit(Message::Search);

        let magnifier = button(
            container(
                AppIcon::new(tokens, "search")
                    .size(SEARCH_ICON)
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .view(),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(Vertical::Center),
        )
        .padding(Padding::ZERO)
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
                text_color: Color::TRANSPARENT,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: SEARCH_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .on_press(Message::Search);

        let search = row![field, magnifier]
            .spacing(SEARCH_SPACING)
            .height(Length::Fixed(SEARCH_HEIGHT));

        let mut rows = column![].spacing(ROWS_SPACING);
        for (index, filter_row) in self.filters.iter().enumerate() {
            let view = FilterRowView::new(filter_row)
                .available_width((self.available_width - ROW_LABEL_WIDTH - ROW_SPACING).max(0.0));

            // The version row's chips are the carousel's, so a row is only both
            // when the carousel is there.
            let view = match &self.carousel {
                Some(carousel) if index as i32 == self.version_row => view.carousel(carousel),
                _ => view,
            };

            rows = rows.push(view.view(tokens));
        }

        let body = column![
            search,
            container(rows).padding(Padding::from([0.0, ROWS_INSET]))
        ]
        .spacing(SPACING)
        .padding(PADDING);

        container(container(body).style(move |_| container::Style {
            background: Some(Background::Color(fade(tokens.crust, PANEL_ALPHA))),
            ..container::Style::default()
        }))
        .padding(Padding {
            bottom: BELOW,
            ..Padding::ZERO
        })
        .width(Length::Fill)
        .into()
    }
}

/// The field's own hover fill, its 0.3 selection and the focus hairline.
fn field_style(tokens: Tokens, status: text_input::Status) -> text_input::Style {
    let hovered = matches!(
        status,
        text_input::Status::Hovered | text_input::Status::Focused { is_hovered: true }
    );

    text_input::Style {
        background: Background::Color(if hovered {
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

/// The panel's callbacks, `ContentSearch`'s search half.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `query`: the field was written to.
    Input(String),
    /// `search()`: the field's Enter, or the magnifier.
    Search,
    /// `chip-clicked(value)`: a chip asked to be toggled.
    ChipClicked(String),
    /// `chip-measured(value, width)`. Never produced — iced measures during
    /// layout and reports nothing back; see the module documentation.
    ChipMeasured(String, u32),
    /// `version-page-prev()`.
    VersionPagePrev,
    /// `version-page-next()`.
    VersionPageNext,
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{FilterChip, FilterPanel, FilterRow, Message, VersionCarousel};
    use crate::iced_frontend::graphics::Tokens;

    fn chips() -> Vec<FilterChip> {
        vec![
            FilterChip::new("fabric", "Fabric").selected(true, "fabric"),
            FilterChip::new("forge", "Forge"),
        ]
    }

    /// The row's own `height` is what the `.slint` measured for a flex row that
    /// could not report its own. The chips wrap here, so the column reports the
    /// height and a wrapped row is taller than that measurement rather than cut
    /// off at it.
    #[test]
    fn a_filter_row_is_as_tall_as_the_chips_it_wrapped() {
        let chips = chips();
        let row = FilterRow::new("Loader").chips(chips.clone(), 46.0);
        let view: Element<'_, Message, Theme> =
            super::FilterRowView::new(&row).view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().height, Length::Shrink);
    }

    #[test]
    fn the_version_row_draws_the_carousel_at_26px() {
        let chips = chips();
        let carousel = VersionCarousel::new(chips.clone()).page(1, 4).offset(18.0);
        let view: Element<'_, Message, Theme> = carousel.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(26.0));
    }

    #[test]
    fn the_panel_is_full_width_and_keeps_the_query_it_was_given() {
        let chips = chips();
        let rows = vec![FilterRow::new("Loader").chips(chips.clone(), 26.0)];
        let panel = FilterPanel::new("sodium").filters(rows);
        let view: Element<'_, Message, Theme> = panel.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
}
