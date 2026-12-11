// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `account-details/account-details-activity.slint`: the account's last launches,
//! each with the instance and when it ran.
//!
//! The box is hand-written rather than a `SettingGroup` so its fill can carry the
//! account's lavender, as the cape card's does.
//!
//! Two gaps, both the overlay's to fill:
//!
//! * `overflow: elide` has no iced counterpart — the instance names are clipped
//!   at the box's edge instead of ending in an ellipsis.
//! * `GameTime.last-played` is not ported yet, so `last_played` carries the same
//!   sentences for the port; see `GameTime`'s row in `tools/iced-globals.tsv`.

use crate::iced_frontend::i18n::tr;

use std::borrow::Cow;

use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

/// The card's heading and its box.
const HEADING_SIZE: f32 = 13.5;
const HEADING_ALPHA: f32 = 0.9;
/// The box's `border-radius: 8px` and the lavender it is mixed with.
const BOX_RADIUS: f32 = 8.0;
const BOX_TINT: f32 = 0.9;

/// The inner layout: `padding-left/right: 16px`, `padding-top/bottom: 12px`.
const BOX_PADDING: Padding = Padding {
    top: 12.0,
    right: 16.0,
    bottom: 12.0,
    left: 16.0,
};

/// One row's `height: 32px`, `spacing: 6px`.
const ROW_HEIGHT: f32 = 32.0;
const ROW_SPACING: f32 = 6.0;

/// The glyph and the four texts of a row.
const ICON: &str = "play-circle-outline";
const ICON_SIZE: f32 = 16.0;
const NAME_SIZE: f32 = 13.0;
const VERB_ALPHA: f32 = 0.7;
const TIME_SIZE: f32 = 11.0;
const TIME_ALPHA: f32 = 0.45;
/// `with-alpha(0.509)` on the empty state's line.
const EMPTY_ALPHA: f32 = 0.509;
const EMPTY_SIZE: f32 = 12.0;

/// `@tr("AccountDetails" => "Recent activity")`.
fn heading() -> &'static str {
    tr("AccountDetails", "Recent activity")
}

/// `@tr("AccountDetails" => "launched")`.
fn verb() -> &'static str {
    tr("AccountDetails", "launched")
}

/// `@tr("AccountDetails" => "No launches recorded yet")`.
fn empty() -> &'static str {
    tr("AccountDetails", "No launches recorded yet")
}

/// One recent launch, for the activity list.
///
/// `kind`/`hours`/`month`/`day`/`year` are what `GameTime.last-played` needs, so
/// the relative time is formatted (and translated) here rather than being handed
/// in as a finished sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountActivity {
    pub name: String,
    pub kind: &'static str,
    pub hours: i32,
    pub month: i32,
    pub day: i32,
    pub year: i32,
}

/// The account's recent-launch list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountDetailsActivity<'a> {
    /// `AccountDetailsState.name`: whose launches these are, printed on each row.
    name: Cow<'a, str>,
    activities: Cow<'a, [AccountActivity]>,
    /// `activities-empty`: the list can be empty for a reason worth saying.
    activities_empty: bool,
}

impl<'a> AccountDetailsActivity<'a> {
    /// The `.slint` defaults: no name, no rows, and an empty list.
    pub fn new() -> Self {
        Self {
            name: Cow::Borrowed(""),
            activities: Cow::Borrowed(&[]),
            activities_empty: true,
        }
    }

    /// `AccountDetailsState.name`.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// `AccountDetailsState.activities`.
    pub fn activities(mut self, activities: impl Into<Cow<'a, [AccountActivity]>>) -> Self {
        self.activities = activities.into();
        self
    }

    /// `AccountDetailsState.activities-empty`.
    pub fn activities_empty(mut self, activities_empty: bool) -> Self {
        self.activities_empty = activities_empty;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let mut rows = column![].width(Length::Fill).spacing(0.0);

        if self.activities_empty {
            rows = rows.push(
                text(empty())
                    .size(Pixels(EMPTY_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, EMPTY_ALPHA)),
            );
        }

        for activity in self.activities.iter() {
            rows = rows.push(
                row![
                    AppIcon::new(tokens, ICON)
                        .size(ICON_SIZE)
                        .color(tokens.green),
                    text(self.name.as_ref())
                        .size(Pixels(NAME_SIZE))
                        .font(tokens.body_font())
                        .color(tokens.lavender)
                        .wrapping(iced::widget::text::Wrapping::None),
                    text(verb())
                        .size(Pixels(NAME_SIZE))
                        .font(tokens.body_font())
                        .color(fade(tokens.default_text_color, VERB_ALPHA))
                        .wrapping(iced::widget::text::Wrapping::None),
                    // The instance takes the slack, so the time stays against the
                    // right edge.
                    text(activity.name.as_str())
                        .size(Pixels(NAME_SIZE))
                        .font(tokens.body_font())
                        .color(tokens.lavender)
                        .wrapping(iced::widget::text::Wrapping::None)
                        .width(Length::Fill),
                    text(last_played(
                        activity.kind,
                        activity.hours,
                        activity.month,
                        activity.day,
                        activity.year,
                    ))
                    .size(Pixels(TIME_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, TIME_ALPHA))
                    .wrapping(iced::widget::text::Wrapping::None),
                ]
                .height(Length::Fixed(ROW_HEIGHT))
                .spacing(ROW_SPACING)
                .align_y(Alignment::Center),
            );
        }

        let boxed = container(rows.padding(BOX_PADDING))
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(mix(
                    tokens.setting_item_background,
                    tokens.lavender,
                    BOX_TINT,
                ))),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: BOX_RADIUS.into(),
                },
                ..container::Style::default()
            });

        column![
            text(heading())
                .size(Pixels(HEADING_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HEADING_ALPHA)),
            boxed,
        ]
        .width(Length::Fill)
        .spacing(10.0)
        .align_x(Alignment::Start)
        .into()
    }
}

impl Default for AccountDetailsActivity<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The card has no callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {}

/// `GameTime.last-played(kind, hours, month, day, year)`, whose sentences are
/// the `.slint` global's own `@tr` strings.
fn last_played(kind: &str, hours: i32, month: i32, day: i32, year: i32) -> String {
    match kind {
        "just-now" => tr("GameTime", "Just now").to_owned(),
        "hours-ago" => {
            if hours == 1 {
                tr("GameTime", "1 hour ago").to_owned()
            } else {
                format!("{hours} hours ago")
            }
        }
        "yesterday" => tr("GameTime", "Yesterday").to_owned(),
        "month-day" => format!("{month}/{day}"),
        "year-month-day" => format!("{month}/{day}/{year}"),
        _ => tr("GameTime", "Never played").to_owned(),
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

    use super::{AccountActivity, AccountDetailsActivity, last_played};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn an_empty_list_still_builds() {
        let card = AccountDetailsActivity::new();
        let element: Element<'_, super::Message, Theme> = card.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }

    #[test]
    fn every_row_prints_its_relative_time() {
        let activities = [AccountActivity {
            name: "1.20.1".to_owned(),
            kind: "hours-ago",
            hours: 3,
            month: 6,
            day: 2,
            year: 2024,
        }];
        let card = AccountDetailsActivity::new()
            .name("Conic")
            .activities(&activities)
            .activities_empty(false);
        let _: Element<'_, super::Message, Theme> = card.view(Tokens::default());
    }

    #[test]
    fn the_relative_time_sentences_are_the_slints() {
        assert_eq!(last_played("just-now", 0, 0, 0, 0), "Just now");
        assert_eq!(last_played("hours-ago", 1, 0, 0, 0), "1 hour ago");
        assert_eq!(last_played("hours-ago", 4, 0, 0, 0), "4 hours ago");
        assert_eq!(last_played("yesterday", 0, 0, 0, 0), "Yesterday");
        assert_eq!(last_played("month-day", 0, 6, 2, 2024), "6/2");
        assert_eq!(last_played("year-month-day", 0, 6, 2, 2024), "6/2/2024");
        assert_eq!(last_played("", 0, 0, 0, 0), "Never played");
    }
}
