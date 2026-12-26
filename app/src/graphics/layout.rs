// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A wrapping row, which iced does not provide.
//!
//! Line breaks are decided before the elements exist, from an estimate of each
//! label's width, because iced measures no text. The estimate is a fraction of
//! the font size per glyph: 0.62 for an ASCII character and the whole size for a
//! non-ASCII one.

use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Shaping, Text as TextLayout, Wrapping,
};
use iced::widget::Row;
use iced::{Element, Font, Length, Pixels, Size, alignment};

/// A label's width at `size` points, which stands in for a measurement.
pub fn estimated_text_width(label: &str, size: f32) -> f32 {
    label
        .chars()
        .map(|character| {
            if character.is_ascii() {
                0.62 * size
            } else {
                size
            }
        })
        .sum()
}

/// The items laid out in rows no wider than `available`, each row as wide as its
/// contents and the rows stacked with `spacing` between them.
///
/// An `available` of zero, or items that fit, is one row. An item wider than the
/// row still gets a row to itself rather than being dropped — clipping a chip is
/// the failure this exists to avoid.
pub fn wrap<'a, Message: 'a>(
    items: Vec<(f32, Element<'a, Message>)>,
    available: f32,
    spacing: f32,
) -> Element<'a, Message> {
    let mut lines = iced::widget::column![].spacing(spacing);
    let mut line: Vec<Element<'a, Message>> = Vec::new();
    let mut used = 0.0;

    for (width, item) in items {
        let needed = if line.is_empty() {
            width
        } else {
            width + spacing
        };

        if available > 0.0 && used + needed > available && !line.is_empty() {
            lines = lines.push(row(std::mem::take(&mut line), spacing));
            used = 0.0;
        }

        used += if line.is_empty() {
            width
        } else {
            width + spacing
        };
        line.push(item);
    }

    if !line.is_empty() {
        lines = lines.push(row(line, spacing));
    }

    lines.width(Length::Fill).into()
}

fn row<'a, Message: 'a>(items: Vec<Element<'a, Message>>, spacing: f32) -> Element<'a, Message> {
    Row::with_children(items)
        .spacing(spacing)
        .align_y(alignment::Vertical::Center)
        .into()
}

/// Fits `text` on one line inside `width`, ending the result with `…` when it
/// does not. The ellipsis itself has to fit; a width narrower than one glyph
/// draws nothing rather than overflowing.
pub fn elide_one_line<Renderer>(
    text: &str,
    font: Font,
    size: f32,
    line_height: f32,
    width: f32,
) -> String
where
    Renderer: iced::advanced::text::Renderer<Font = Font>,
{
    elide_with(text, width, |candidate| {
        let paragraph =
            <Renderer::Paragraph as iced::advanced::text::Paragraph>::with_text(TextLayout {
                content: candidate,
                bounds: Size::new(1_000_000.0, 1_000_000.0),
                size: Pixels(size),
                line_height: LineHeight::Relative(line_height),
                font,
                align_x: Alignment::Left,
                align_y: alignment::Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
        paragraph.min_width()
    })
}

/// Fits `text` inside `width` using `measure`, appending `…` when truncated.
pub fn elide_with(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> String {
    if width <= 0.0 {
        return String::new();
    }
    if measure(text) <= width {
        return text.to_owned();
    }

    let ellipsis = "…";
    if measure(ellipsis) > width {
        return String::new();
    }

    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0usize, chars.len());
    while low < high {
        let middle = (low + high).div_ceil(2);
        let mut candidate: String = chars[..middle].iter().collect();
        candidate.push_str(ellipsis);

        if measure(&candidate) <= width {
            low = middle;
        } else {
            high = middle - 1;
        }
    }

    let mut fitted: String = chars[..low].iter().collect();
    fitted.push_str(ellipsis);
    fitted
}

#[cfg(test)]
mod tests {
    use super::{estimated_text_width, wrap};

    #[test]
    fn a_latin_glyph_is_a_little_over_half_its_size() {
        assert!((estimated_text_width("abc", 10.0) - 18.6).abs() < 0.01);
    }

    #[test]
    fn a_cjk_glyph_is_its_size() {
        assert!((estimated_text_width("月", 10.0) - 10.0).abs() < 0.01);
        assert!((estimated_text_width("10月", 10.0) - 22.4).abs() < 0.01);
    }

    #[test]
    fn nothing_available_is_one_row() {
        let element = wrap(Vec::<(f32, iced::Element<'_, ()>)>::new(), 0.0, 6.0);

        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }

    #[test]
    fn elide_with_truncates_with_ellipsis_when_wider_than_available() {
        let measure = |candidate: &str| candidate.chars().count() as f32 * 8.0;

        assert_eq!(super::elide_with("short", 80.0, measure), "short");
        assert_eq!(
            super::elide_with("very long mod title", 64.0, measure),
            "very lo…"
        );
        assert_eq!(super::elide_with("text", 4.0, measure), "");
    }
}
