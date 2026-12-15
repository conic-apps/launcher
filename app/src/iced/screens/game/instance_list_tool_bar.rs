// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/instances-list-tool-bar.slint`: the search field and the two
//! selectors above the instance list.
//!
//! The panel is the surface-0 box the `.slint` draws with its two left corners
//! rounded, holding a 40px search row and the 25px dropdown row 12px below it.
//! Its two dropdowns are the caller's: the `.slint` builds them from
//! `GameState`, which a `view` may not read.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `opacity: root.intro-alpha` and `visible: root.intro-alpha > 0.01`: iced
//!   has no per-widget opacity (`with_layer` clips, it does not blend), so the
//!   panel is drawn whole once the entrance has passed [`INTRO_VISIBLE`] and not
//!   at all before it. The `x: root.intro-dx` slide is exact.
//! * `search-touch` above the field has no handler: it takes the press so the
//!   card underneath does not. iced's `button` is `Disabled` — and so draws the
//!   wrong fill with no hover or press — when it has no message, so the press
//!   is [`Message::SearchPressed`] and a screen ignores it.
//! * The field's placeholder is drawn by the `.slint` only while the field is
//!   empty *and* unfocused; iced's `text_input` draws its own whenever the value
//!   is empty, so it stays up while an empty field is being edited.
//! * `shield`'s `scroll-event => { accept }` keeps the list from scrolling under
//!   the panel. iced captures a wheel through a `MouseArea`'s scroll handler,
//!   which needs a message, so the wheel reports [`Message::WheelSwallowed`] and
//!   nothing acts on it.
//! * `changed clear-sequence => { input.clear-focus() }`: the `FocusManager`
//!   global is gone, and iced keeps focus in the widget tree. A press on the
//!   panel's own space reports [`Message::BackgroundPressed`], which is where a
//!   screen runs `operation::focusable::unfocus()`.

use crate::iced_frontend::graphics::widgets::button;
use iced::border::Radius;
use iced::widget::text_input::{self, TextInput};
use iced::widget::{MouseArea, column, container, row, space};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::AppIcon;

use super::instance_list_dropdown::{self, InstanceListDropdown};

/// `width: 400px`.
const WIDTH: f32 = 400.0;

/// `height: 112px`.
const HEIGHT: f32 = 112.0;

/// The `VerticalLayout`'s `padding`.
const PADDING: f32 = 16.0;

/// The `VerticalLayout`'s `spacing`.
const SPACING: f32 = 12.0;

/// `search-row.height`, and the search button's `width`.
const SEARCH_ROW: f32 = 40.0;

/// `other-row.height`.
const OTHER_ROW: f32 = 25.0;

/// `border-top-left-radius: 16px` and `border-bottom-left-radius: 16px`; the
/// right corners are square where the panel meets the list.
const PANEL_RADIUS: f32 = 16.0;

/// `border-top-left-radius: 8px` and `border-bottom-left-radius: 8px` on the
/// field, and the same two on the button's other side.
const FIELD_RADIUS: f32 = 8.0;

/// `font-size: 14px`, on the field and on the placeholder.
const TEXT_SIZE: f32 = 14.0;

/// The line height iced's `text_input` defaults to.
const LINE_HEIGHT: f32 = 1.3;

/// The padding that makes iced's `text_input` [`SEARCH_ROW`] tall, centred in
/// the row the `.slint` gives it.
const TEXT_PADDING_Y: f32 = (SEARCH_ROW - TEXT_SIZE * LINE_HEIGHT) / 2.0;

/// `padding-left: 16px` on the field's inner `HorizontalLayout`, which is where
/// the placeholder's `x: 16px` comes from.
const TEXT_INSET: f32 = 16.0;

/// `AppIcon { size: 20px }`, the search glyph.
const SEARCH_ICON: f32 = 20.0;

/// `Theme.default-text-color.with-alpha(0.3)`, the field's selection.
const SELECTION_ALPHA: f32 = 0.3;

/// `Theme.default-text-color.transparentize(0.4)`, the placeholder.
const PLACEHOLDER_ALPHA: f32 = 0.6;

/// `Theme.surface-0.transparentize(0.6)`, the panel's fill.
const PANEL_ALPHA: f32 = 0.4;

/// `Theme.surface-2.transparentize(0.2)`, the pressed-out search button's hover.
const SEARCH_HOVER_ALPHA: f32 = 0.8;

/// `visible: root.intro-alpha > 0.01`.
const INTRO_VISIBLE: f32 = 0.01;

/// This toolbar's messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `GameState.search-changed(self.text)`.
    SearchChanged(String),
    /// A press on the search button: the `.slint`'s `search-touch` has no
    /// handler, and this message exists so iced keeps its hover and press fills.
    SearchPressed,
    /// A press on the panel's own space, where the `.slint` clears the focus
    /// manager.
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
pub struct InstancesListToolBar<'a> {
    search_query: &'a str,
    search_placeholder: &'a str,
    sort_dropdown: InstanceListDropdown<'a>,
    group_dropdown: InstanceListDropdown<'a>,
    intro_dx: f32,
    intro_alpha: f32,
}

impl<'a> InstancesListToolBar<'a> {
    /// The `.slint` component's defaults: an empty query, no placeholder and
    /// two empty dropdowns, at rest with no entrance left to play.
    pub fn new() -> Self {
        Self {
            search_query: "",
            search_placeholder: "",
            sort_dropdown: InstanceListDropdown::new(&[]),
            group_dropdown: InstanceListDropdown::new(&[]),
            intro_dx: 0.0,
            intro_alpha: 1.0,
        }
    }

    /// `GameState.search-query`.
    pub fn search_query(mut self, search_query: &'a str) -> Self {
        self.search_query = search_query;
        self
    }

    /// `@tr(tr("InstancesListToolBar", "Search..."))`, drawn while the field is empty.
    pub fn search_placeholder(mut self, search_placeholder: &'a str) -> Self {
        self.search_placeholder = search_placeholder;
        self
    }

    /// The `InstanceListDropdown` the `.slint` fills with `sort-options`.
    pub fn sort_dropdown(mut self, sort_dropdown: InstanceListDropdown<'a>) -> Self {
        self.sort_dropdown = sort_dropdown;
        self
    }

    /// The `InstanceListDropdown` the `.slint` fills with `group-options`.
    pub fn group_dropdown(mut self, group_dropdown: InstanceListDropdown<'a>) -> Self {
        self.group_dropdown = group_dropdown;
        self
    }

    /// `intro-dx`: `GameIntro.played ? 0px : 100px`.
    pub fn intro_dx(mut self, intro_dx: f32) -> Self {
        self.intro_dx = intro_dx;
        self
    }

    /// `intro-alpha`: `GameIntro.played ? 1.0 : 0.0`.
    pub fn intro_alpha(mut self, intro_alpha: f32) -> Self {
        self.intro_alpha = intro_alpha;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        // `visible: root.intro-alpha > 0.01`: the box the panel sits in is the
        // list's to keep, so an invisible entrance takes no space of its own.
        if self.intro_alpha <= INTRO_VISIBLE {
            return space().into();
        }

        let body =
            container(column![self.search_row(tokens), self.other_row(tokens)].spacing(SPACING))
                .width(Length::Fixed(WIDTH))
                .height(Length::Fixed(HEIGHT))
                .padding(Padding::from(PADDING));

        // `body`: one element, so the background slides in with the controls.
        let body = container(body)
            .width(Length::Fixed(WIDTH))
            .height(Length::Fixed(HEIGHT))
            .style(move |_| panel(tokens));

        // `shield`: a bare `Rectangle` takes no pointer events, so the presses
        // on the panel's own space are swallowed here.
        let shielded = MouseArea::new(body)
            .on_press(Message::BackgroundPressed)
            .on_scroll(|_| Message::WheelSwallowed);

        // `x: root.intro-dx`, and the panel keeps its width rather than
        // narrowing: it overhangs the box the way the `.slint` element does.
        row![space().width(Length::Fixed(self.intro_dx)), shielded,]
            .height(Length::Fixed(HEIGHT))
            .into()
    }

    /// The field and the search button, 40px tall.
    fn search_row(&self, tokens: Tokens) -> Element<'a, Message> {
        let field = TextInput::new(self.search_placeholder, self.search_query)
            // The `.slint`'s inner `HorizontalLayout` pads the field on the left
            // only, so the text may run to the button.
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

        // `search-touch` is declared inside the button, so the press lights the
        // button and goes no further.
        let button = button(glyph)
            .width(Length::Fixed(SEARCH_ROW))
            .height(Length::Fixed(SEARCH_ROW))
            .padding(0)
            .style(move |_, status| search_button(tokens, status))
            .on_press(Message::SearchPressed);

        row![field, button].height(Length::Fixed(SEARCH_ROW)).into()
    }

    /// `sort` and `group`, each with half the row.
    fn other_row(&self, tokens: Tokens) -> Element<'a, Message> {
        row![
            self.sort_dropdown.view(tokens).map(Message::Sort),
            self.group_dropdown.view(tokens).map(Message::Group),
        ]
        .spacing(SPACING)
        .height(Length::Fixed(OTHER_ROW))
        .into()
    }
}

impl Default for InstancesListToolBar<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `body`: `Theme.surface-0.transparentize(0.6)` with its two left corners
/// rounded.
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

/// `search-touch.pressed ? Theme.surface-2 : search-touch.has-hover ?
/// Theme.surface-2.transparentize(0.2) : Theme.surface-1`.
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

/// The `.slint`'s `TextInput` sits in the field's own box, so iced's field
/// paints nothing and keeps only the text and the selection.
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
