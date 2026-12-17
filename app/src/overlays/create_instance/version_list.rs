// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The version list both choosers draw: a bordered box over a scrolled column
//! whose rows are all `row-height` tall.
//!
//! Both `.slint` files build only the visible slice plus two rows of slack —
//! building every row makes Slint's renderer give up past roughly 150 rows in a
//! frame — and keep the scroll content `row-height * count` tall with the rows
//! they do not build. The port does the same, with two spacers standing in for
//! the rows outside the slice.
//!
//! The offset is the scroll container's, not this module's: `content-y` and the
//! viewport's height come in from the caller and go out through `on_scroll`, so
//! a screen that wants the window has to feed them back.

use iced::widget::{Column, container, space};
use iced::{Border, Color, Element, Length};

use crate::graphics::components::scroll_view::{ScrollView, content_y};
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Faded;

/// `list.border-width` and `list.border-radius`, the box both choosers draw.
const LIST_BORDER: f32 = 1.0;
pub(super) const LIST_RADIUS: f32 = 8.0;

/// `list.border-color: #00000029`, a literal in both `.slint` files.
const LIST_BORDER_COLOR: Color = Color::from_rgba(0.0, 0.0, 0.0, 41.0 / 255.0);

/// The slack both `.slint` files keep above and below the visible slice, in
/// rows.
const SLACK_ROWS: f32 = 2.0;

/// The indices a list of `count` rows keeps built, from the scroll offset and
/// the viewport's height.
pub(super) fn visible_rows(
    count: usize,
    content_y: f32,
    viewport_height: f32,
    row_height: f32,
) -> (usize, usize) {
    let top = (-content_y - SLACK_ROWS * row_height).max(0.0);
    let bottom = -content_y + viewport_height + SLACK_ROWS * row_height;

    let first = ((top / row_height).floor() as usize).min(count);
    let last = (bottom / row_height).ceil() as usize;

    (first, last.clamp(first, count))
}

/// The list: `row` builds one row of the window, and `on_scroll` reports the
/// offset and the viewport height the next window is measured from.
pub(super) fn list<'a, Message, F, G>(
    tokens: Tokens,
    count: usize,
    window: (usize, usize),
    row_height: f32,
    mut row: F,
    on_scroll: G,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: FnMut(usize) -> Element<'a, Message>,
    G: Fn(f32, f32) -> Message + 'a,
{
    let (first, last) = window;
    let mut rows = Column::new().width(Length::Fill);

    if first > 0 {
        rows = rows.push(space().height(Length::Fixed(row_height * first as f32)));
    }

    for index in first..last {
        rows = rows.push(row(index));
    }

    if last < count {
        rows = rows.push(space().height(Length::Fixed(row_height * (count - last) as f32)));
    }

    let scroll = ScrollView::new(tokens, rows)
        .on_scroll(move |viewport| on_scroll(content_y(&viewport), viewport.bounds().height))
        .view();

    let list = container(scroll)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            border: Border {
                color: LIST_BORDER_COLOR,
                width: LIST_BORDER,
                radius: LIST_RADIUS.into(),
            },
            ..container::Style::default()
        });

    // The renderer's rounded group is the clip that actually follows the border
    // radius; a rectangular scissor would square every row fill at the corners.
    Faded::new(list, 1.0).radius(LIST_RADIUS).into()
}

#[cfg(test)]
mod tests {
    use super::{SLACK_ROWS, visible_rows};

    const ROW: f32 = 54.0;

    #[test]
    fn the_window_is_the_visible_slice_plus_its_slack() {
        assert_eq!(visible_rows(600, 0.0, 10.0 * ROW, ROW), (0, 12));
        assert_eq!(
            visible_rows(600, -100.0 * ROW, 10.0 * ROW, ROW),
            (98, 112),
            "two rows of slack above, and the same below"
        );
    }

    #[test]
    fn the_window_stops_at_the_ends_of_the_list() {
        assert_eq!(visible_rows(3, 0.0, 10.0 * ROW, ROW), (0, 3));
        assert_eq!(visible_rows(600, 0.0, 0.0, ROW), (0, SLACK_ROWS as usize));
        assert_eq!(visible_rows(0, 0.0, 10.0 * ROW, ROW), (0, 0));
    }
}
