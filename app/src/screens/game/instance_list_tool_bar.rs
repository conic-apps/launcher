// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The search field and the two selectors above the instance list.
//!
//! iced's `button` loses its hover and press fills without a message, so the
//! search button reports [`Message::SearchPressed`]. Capturing the wheel needs a
//! message, so it reports [`Message::WheelSwallowed`]. A press on the panel's own
//! space reports [`Message::BackgroundPressed`] so the screen can clear focus.

use std::time::Duration;

use iced::animation::Easing;
use iced::border::Radius;
use iced::widget::Animate;
use iced::widget::button;
use iced::widget::text_input::{self, TextInput};
use iced::widget::{MouseArea, column, container, row};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels};

use crate::graphics::Tokens;
use crate::graphics::widgets::AppIcon;

use super::instance_list_dropdown::{self, InstanceListDropdown};

pub const WIDTH: f32 = 400.0;

pub const HEIGHT: f32 = 112.0;

const PADDING: f32 = 16.0;

const SPACING: f32 = 12.0;

const SEARCH_ROW: f32 = 40.0;

const OTHER_ROW: f32 = 25.0;

const PANEL_RADIUS: f32 = 16.0;

const FIELD_RADIUS: f32 = 8.0;

const TEXT_SIZE: f32 = 14.0;

/// The line height iced's `text_input` defaults to.
const LINE_HEIGHT: f32 = 1.3;

/// The padding that makes iced's `text_input` [`SEARCH_ROW`] tall, centred in
/// the row.
const TEXT_PADDING_Y: f32 = (SEARCH_ROW - TEXT_SIZE * LINE_HEIGHT) / 2.0;

const TEXT_INSET: f32 = 16.0;

const SEARCH_ICON: f32 = 20.0;

const SELECTION_ALPHA: f32 = 0.3;

const PLACEHOLDER_ALPHA: f32 = 0.6;

const PANEL_ALPHA: f32 = 0.4;

const SEARCH_HOVER_ALPHA: f32 = 0.8;

/// This toolbar's messages.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    SearchChanged(String),
    /// A press on the search button: it has no handler, and this message exists so
    /// iced keeps its hover and press fills.
    SearchPressed,
    /// A press on the panel's own space, where focus is cleared.
    BackgroundPressed,
    /// The shield's `scroll-event => { accept }`, so the list does not scroll
    /// under the panel. Nothing acts on it.
    WheelSwallowed,
    /// The sort dropdown.
    Sort(instance_list_dropdown::Message),
    /// The group dropdown.
    Group(instance_list_dropdown::Message),
}

/// The search field and the two selectors above the instance list.
pub struct InstancesListToolBar {
    search_query: String,
    sort_dropdown: InstanceListDropdown,
    group_dropdown: InstanceListDropdown,
    intro_played: bool,
}

impl InstancesListToolBar {
    /// The defaults: an empty query and
    /// two empty dropdowns, at rest with no entrance left to play.
    pub fn new() -> Self {
        Self {
            search_query: String::new(),
            sort_dropdown: InstanceListDropdown::new(super::instance_list_dropdown::Kind::Sort),
            group_dropdown: InstanceListDropdown::new(super::instance_list_dropdown::Kind::Group),
            intro_played: true,
        }
    }

    pub fn search_query(mut self, search_query: impl Into<String>) -> Self {
        self.search_query = search_query.into();
        self
    }

    /// The sort dropdown.
    pub fn sort_dropdown(mut self, sort_dropdown: InstanceListDropdown) -> Self {
        self.sort_dropdown = sort_dropdown;
        self
    }

    /// The group dropdown.
    pub fn group_dropdown(mut self, group_dropdown: InstanceListDropdown) -> Self {
        self.group_dropdown = group_dropdown;
        self
    }

    pub fn intro_played(mut self, played: bool) -> Self {
        self.intro_played = played;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let body =
            container(column![self.search_row(tokens), self.other_row(tokens)].spacing(SPACING))
                .width(Length::Fixed(WIDTH))
                .height(Length::Fixed(HEIGHT))
                .padding(Padding::from(PADDING));

        let body = container(body)
            .width(Length::Fixed(WIDTH))
            .height(Length::Fixed(HEIGHT))
            .style(move |_| panel(tokens));

        let shielded = MouseArea::new(body)
            .on_press(Message::BackgroundPressed)
            .on_scroll(|_| Message::WheelSwallowed);

        Animate::enter(shielded, self.intro_played)
            .offset(100.0, 0.0)
            .duration(Duration::from_millis(500))
            .delay(Duration::from_millis(50))
            .easing(Easing::EaseOutQuart)
            .into()
    }

    fn search_row(&self, tokens: Tokens) -> Element<'static, Message> {
        let field = TextInput::new(
            crate::localization::game::instances_list_tool_bar::search(),
            &self.search_query,
        )
        // The field is padded on the left only, so the text may run to the
        // button.
        .padding(Padding {
            top: TEXT_PADDING_Y,
            right: 0.0,
            bottom: TEXT_PADDING_Y,
            left: TEXT_INSET,
        })
        .size(Pixels(TEXT_SIZE))
        .font(tokens.body_font())
        .style(move |_, _| field_style(tokens))
        .on_input(Message::SearchChanged);

        let field = container(field)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| {
                filled(
                    tokens.surface_0,
                    Radius {
                        top_left: FIELD_RADIUS,
                        bottom_left: FIELD_RADIUS,
                        ..Radius::default()
                    },
                )
            });

        let glyph = AppIcon::new(tokens, "search").size(SEARCH_ICON).view();

        let button = button(glyph)
            .width(Length::Fixed(SEARCH_ROW))
            .height(Length::Fixed(SEARCH_ROW))
            .padding(0)
            .style(move |_, status| search_button(tokens, status))
            .on_press(Message::SearchPressed);

        row![field, button].height(Length::Fixed(SEARCH_ROW)).into()
    }

    /// The two selectors, each with half the row.
    fn other_row(&self, tokens: Tokens) -> Element<'static, Message> {
        row![
            self.sort_dropdown.view(tokens).map(Message::Sort),
            self.group_dropdown.view(tokens).map(Message::Group),
        ]
        .spacing(SPACING)
        .height(Length::Fixed(OTHER_ROW))
        .into()
    }
}

impl Default for InstancesListToolBar {
    fn default() -> Self {
        Self::new()
    }
}

fn panel(tokens: Tokens) -> iced::widget::container::Style {
    filled(
        alpha(tokens.surface_0, PANEL_ALPHA),
        Radius {
            top_left: PANEL_RADIUS,
            bottom_left: PANEL_RADIUS,
            ..Radius::default()
        },
    )
}

fn search_button(tokens: Tokens, status: button::Status) -> button::Style {
    let fill = match status {
        button::Status::Pressed => tokens.surface_2,
        button::Status::Hovered => alpha(tokens.surface_2, SEARCH_HOVER_ALPHA),
        button::Status::Active | button::Status::Disabled => tokens.surface_1,
    };

    button::Style {
        background: Some(Background::Color(fill)),
        text_color: tokens.default_text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius {
                top_right: FIELD_RADIUS,
                bottom_right: FIELD_RADIUS,
                ..Radius::default()
            },
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

/// iced's field paints nothing and keeps only the text and the selection.
fn field_style(tokens: Tokens) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        icon: tokens.default_text_color,
        placeholder: alpha(tokens.default_text_color, PLACEHOLDER_ALPHA),
        value: tokens.default_text_color,
        selection: alpha(tokens.default_text_color, SELECTION_ALPHA),
    }
}

fn filled(color: Color, radius: Radius) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius,
        },
        ..iced::widget::container::Style::default()
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
