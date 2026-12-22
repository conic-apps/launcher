// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/pagination.slint`: a remote list's page bar.
//!
//! One `PageNumber` per page, an ellipsis where the range is folded, and a 30px
//! arrow at each end that is disabled at the ends of the range. The bar is 82px
//! tall — 20px above, 32px below the 30px row — and collapses to nothing when
//! [`Pagination::shown`] is down, because a hidden bar would still take its 82px
//! in the scroller.
//!
//! `PageNumber` and `ArrowButton` are the `.slint` file's own rectangles, not
//! `controls/button.slint`, so their fills come from a style closure here rather
//! than from [`crate::graphics::widgets::Button`].
//!
//! One gap: `ArrowButton`'s chevron is `chevron-forward` turned a half turn, and
//! iced has no rotated glyph, so the port draws the set's `chevron-back`, whose
//! path is that same geometry.

use iced::widget::button;
use iced::widget::{container, row, text};
use iced::{
    Background, Border, Color, Element, Length, Padding, Pixels, alignment, alignment::Vertical,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;

/// The bar's `height: 82px`, its `padding-top: 20px` and `padding-bottom: 32px`,
/// and the 6px between two cells.
const BAR_HEIGHT: f32 = 82.0;
const BAR_TOP: f32 = 20.0;
const BAR_BOTTOM: f32 = 32.0;
const BAR_SPACING: f32 = 6.0;

/// A cell is one 30px square whether it holds a number or the ellipsis.
const CELL: f32 = 30.0;

/// `border-width: 1px`, `border-radius: 6px`.
const BORDER: f32 = 1.0;
const RADIUS: f32 = 6.0;

/// The label is `font-size: 12px`.
const LABEL_SIZE: f32 = 12.0;

/// `transparentize(0.1)` on an inactive number's ink.
const LABEL_ALPHA: f32 = 0.9;

/// `opacity: 0.4` on a disabled arrow.
const DISABLED_ALPHA: f32 = 0.4;

/// `AppIcon { size: 12px }`, aimed left at the start of the range.
const ARROW: f32 = 12.0;
const PREVIOUS_GLYPH: &str = "chevron-back";
const NEXT_GLYPH: &str = "chevron-forward";

/// One page button, `PageButton` from `globals/content.slint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageButton {
    /// `text`: the page number, or the ellipsis.
    pub text: String,
    /// `page`, and `-1` for an ellipsis.
    pub page: i32,
}

/// A remote list's page bar.
#[derive(Default)]
pub struct Pagination<'a> {
    pages: &'a [PageButton],
    current_page: i32,
    total_pages: i32,
    shown: bool,
    on_page_change: Option<Box<dyn Fn(i32) -> Message + 'a>>,
}

impl<'a> Pagination<'a> {
    /// `current-page: 1`, no pages, and the bar shown.
    pub fn new() -> Self {
        Self {
            current_page: 1,
            shown: true,
            ..Self::default()
        }
    }

    /// `pages`.
    pub fn pages(mut self, pages: &'a [PageButton]) -> Self {
        self.pages = pages;
        self
    }

    /// `current-page`.
    pub fn current_page(mut self, current_page: i32) -> Self {
        self.current_page = current_page;
        self
    }

    /// `total-pages`.
    pub fn total_pages(mut self, total_pages: i32) -> Self {
        self.total_pages = total_pages;
        self
    }

    /// `shown`: whether this list's bar is the one on screen.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// `page-change(int)`: a cell or an arrow asked for another page.
    pub fn on_page_change(mut self, on_page_change: impl Fn(i32) -> Message + 'a) -> Self {
        self.on_page_change = Some(Box::new(on_page_change));
        self
    }

    /// The first page the previous arrow asks for, and the last the next one
    /// does — the two ends both the `.slint` and a test read.
    pub fn previous_page(&self) -> i32 {
        self.current_page - 1
    }

    pub fn next_page(&self) -> i32 {
        self.current_page + 1
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        if !self.shown {
            return iced::widget::space().height(Length::Fixed(0.0)).into();
        }

        let mut cells = row![].spacing(BAR_SPACING).align_y(Vertical::Center);

        cells = cells.push(
            ArrowButton::new(true, self.current_page <= 1)
                .view(tokens, Message::PageChange(self.previous_page())),
        );

        for page in self.pages {
            if page.page < 0 {
                // A page cell is one 30px square whether it holds a number or the
                // ellipsis, so the row does not reflow as the pages change.
                cells = cells.push(
                    container(
                        text(page.text.clone())
                            .size(Pixels(LABEL_SIZE))
                            .line_height(1.0)
                            .font(tokens.body_font())
                            .color(tokens.subtext_0),
                    )
                    .width(Length::Fixed(CELL))
                    .height(Length::Fixed(CELL))
                    .align_x(alignment::Horizontal::Center)
                    .align_y(Vertical::Center),
                );
            } else {
                cells = cells.push(
                    PageNumber {
                        label: page.text.clone(),
                        active: page.page == self.current_page,
                    }
                    .view(tokens, Message::PageChange(page.page)),
                );
            }
        }

        cells = cells.push(
            ArrowButton::new(false, self.current_page >= self.total_pages)
                .view(tokens, Message::PageChange(self.next_page())),
        );

        container(cells)
            .width(Length::Fill)
            .height(Length::Fixed(BAR_HEIGHT))
            .padding(Padding {
                top: BAR_TOP,
                right: 0.0,
                bottom: BAR_BOTTOM,
                left: 0.0,
            })
            .align_x(alignment::Horizontal::Center)
            .align_y(Vertical::Top)
            .into()
    }
}

/// `PageNumber`: the active page is filled with lavender and cannot be pressed
/// again.
struct PageNumber {
    label: String,
    active: bool,
}

impl PageNumber {
    fn view(&self, tokens: Tokens, message: Message) -> Element<'static, Message> {
        let active = self.active;

        let label = container(
            text(self.label.clone())
                .size(Pixels(LABEL_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(if active {
                    tokens.text_inverse
                } else {
                    fade(tokens.default_text_color, LABEL_ALPHA)
                }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(Vertical::Center);

        button(label)
            .width(Length::Fixed(CELL))
            .height(Length::Fixed(CELL))
            .padding(Padding::ZERO)
            .style(move |_, status| {
                let (background, border) = if active {
                    (tokens.lavender, tokens.lavender)
                } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                    (tokens.surface_2, tokens.surface_1)
                } else {
                    (tokens.surface_0, tokens.surface_1)
                };

                button::Style {
                    background: Some(Background::Color(background)),
                    text_color: Color::TRANSPARENT,
                    border: Border {
                        color: border,
                        width: BORDER,
                        radius: RADIUS.into(),
                    },
                    ..button::Style::default()
                }
            })
            .on_press_maybe(if active { None } else { Some(message) })
            .into()
    }
}

/// `ArrowButton`: 30px, and dimmed rather than unpainted at the ends.
struct ArrowButton {
    /// `flipped`: the chevron drawn a half turn. iced has no rotated glyph, so
    /// the set's own back-pointing chevron stands in for it.
    flipped: bool,
    /// `disabled`: the pointer is off and the glyph dimmed.
    disabled: bool,
}

impl ArrowButton {
    fn new(flipped: bool, disabled: bool) -> Self {
        Self { flipped, disabled }
    }

    fn view(&self, tokens: Tokens, message: Message) -> Element<'static, Message> {
        let enabled = !self.disabled;
        let glyph = if self.flipped {
            PREVIOUS_GLYPH
        } else {
            NEXT_GLYPH
        };

        let ink = fade(
            fade(tokens.default_text_color, LABEL_ALPHA),
            if enabled { 1.0 } else { DISABLED_ALPHA },
        );

        let icon = container(AppIcon::new(tokens, glyph).size(ARROW).color(ink))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(Vertical::Center);

        button(icon)
            .width(Length::Fixed(CELL))
            .height(Length::Fixed(CELL))
            .padding(Padding::ZERO)
            .style(move |_, status| {
                let fill = match status {
                    _ if !enabled => tokens.surface_0,
                    button::Status::Hovered | button::Status::Pressed => tokens.surface_2,
                    button::Status::Active | button::Status::Disabled => tokens.surface_0,
                };
                let fill = if enabled {
                    fill
                } else {
                    fade(fill, DISABLED_ALPHA)
                };
                let border = if enabled {
                    tokens.surface_1
                } else {
                    fade(tokens.surface_1, DISABLED_ALPHA)
                };

                button::Style {
                    background: Some(Background::Color(fill)),
                    text_color: Color::TRANSPARENT,
                    border: Border {
                        color: border,
                        width: BORDER,
                        radius: RADIUS.into(),
                    },
                    ..button::Style::default()
                }
            })
            .on_press_maybe(enabled.then_some(message))
            .into()
    }
}

/// `Pagination`'s one callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `page-change(page)`: the page the cell or arrow asked for.
    PageChange(i32),
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{Message, PageButton, Pagination};
    use crate::graphics::Tokens;

    fn pages() -> Vec<PageButton> {
        vec![
            PageButton {
                text: "1".to_owned(),
                page: 1,
            },
            PageButton {
                text: "…".to_owned(),
                page: -1,
            },
            PageButton {
                text: "9".to_owned(),
                page: 9,
            },
        ]
    }

    #[test]
    fn a_hidden_bar_takes_no_room() {
        let pages = pages();
        let bar = Pagination::new().pages(&pages).shown(false);
        let element: Element<'_, Message, Theme> = bar.view(Tokens::default());

        assert_eq!(element.as_widget().size_hint().height, Length::Fixed(0.0));
    }

    #[test]
    fn a_shown_bar_is_eighty_two_pixels_tall() {
        let pages = pages();
        let bar = Pagination::new()
            .pages(&pages)
            .current_page(1)
            .total_pages(9)
            .on_page_change(Message::PageChange);
        let element: Element<'_, Message, Theme> = bar.view(Tokens::default());

        assert_eq!(element.as_widget().size_hint().height, Length::Fixed(82.0));
    }

    #[test]
    fn the_arrows_step_one_page_each_way() {
        let bar = Pagination::new().current_page(3).total_pages(9);

        assert_eq!(bar.previous_page(), 2);
        assert_eq!(bar.next_page(), 4);
    }
}
