// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A row that wraps, which iced does not have and Slint's `FlexboxLayout` did.
//!
//! Two surfaces needed one — the news panel's three chip rows and the content
//! manager's filters — and both had the same workaround to invent, so it lives
//! here: the line breaks are decided before the elements exist, from an estimate
//! of each label's width, because iced measures no text.
//!
//! The estimate is a fraction of the font size per glyph: 0.62 for a Latin
//! character, the whole size for a CJK one. It is close enough to the `.slint`'s
//! own wrapping that the same chips land on the same lines, and it is wrong in the
//! same way for both callers rather than differently in each.

use iced::Element;
use iced::widget::Row;
use iced::{Length, alignment};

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
}
