// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `graphics/display/header-bar.slint`: the title bar of a panel, with the
//! source switcher on its right.
//!
//! The bar is 52px of `mantle` and the caller's `title-gap` sits *below* it, so
//! the root is taller than the bar and the bar is pinned to the top — a centred
//! bar would split the gap above and below.
//!
//! The switcher's buttons are iced [`button()`]s rather than a widget of their
//! own: the `.slint` `SourceButton` paints a different fill for hover, press and
//! active, and those are what [`iced::widget::button::Status`] reports. The active
//! button carries no message, so iced reports it `Disabled` and drops its pointer
//! state — the `.slint` file disables that button's `TouchArea` for the same
//! reason, so hovering the active source cannot shade it back to `surface-0/1`
//! over its `surface-2`.

use std::borrow::Cow;
use std::rc::Rc;

use crate::iced_frontend::graphics::widgets::button;
use iced::widget::text::Wrapping;
use iced::widget::{Row, Space, column, container, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Theme, alignment};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

/// `height: 52px`.
const HEIGHT: f32 = 52.0;

/// The layout's `padding-left` and `padding-right`.
const PADDING: f32 = 32.0;

/// The layout's `spacing`.
const SPACING: f32 = 8.0;

/// The default `icon-size`.
const ICON_SIZE: f32 = 20.0;

/// `Text.font-size`.
const TITLE_SIZE: f32 = 16.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const TITLE_ALPHA: f32 = 0.9;

/// `height: 32px` on the switcher, which without an explicit one would take its
/// parent's and run its buttons back over the title.
const SWITCHER_HEIGHT: f32 = 32.0;

/// The switcher's `spacing`.
const SWITCHER_SPACING: f32 = 4.0;

const SOURCE_WIDTH: f32 = 40.0;
const SOURCE_HEIGHT: f32 = 32.0;
const SOURCE_RADIUS: f32 = 4.0;

/// `size: 24px`, except for Modrinth: its 593-unit view box reads larger than the
/// 512-unit icons at the same size, so it is drawn at 18px.
const SOURCE_ICON: f32 = 24.0;
const SOURCE_ICON_MODRINTH: f32 = 18.0;

/// `Theme.default-text-color.transparentize(0.3)`, an inactive glyph's tint.
const SOURCE_TINT: f32 = 0.7;

/// A panel header: an icon, a title, and the switcher of the panel's sources.
pub struct HeaderBar<'a, Message> {
    tokens: Tokens,
    icon: &'a str,
    icon_size: f32,
    title: Cow<'a, str>,
    title_gap: f32,
    sources: &'a [String],
    active_source: &'a str,
    on_source_selected: Option<Rc<dyn Fn(String) -> Message + 'a>>,
}

impl<'a, Message> HeaderBar<'a, Message> {
    /// An empty `icon` and `active-source`, no sources, and no gap below the bar.
    pub fn new(tokens: Tokens, title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            tokens,
            icon: "",
            icon_size: ICON_SIZE,
            title: title.into(),
            title_gap: 0.0,
            sources: &[],
            active_source: "",
            on_source_selected: None,
        }
    }

    /// `icon`: the name of the panel's glyph in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `icon-size`.
    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    /// `title-gap`: only the saves panel sets a gap below the bar.
    pub fn title_gap(mut self, title_gap: f32) -> Self {
        self.title_gap = title_gap;
        self
    }

    /// `sources`: empty for a single-source panel, otherwise `"local"`,
    /// `"modrinth"` and `"curseforge"`.
    pub fn sources(mut self, sources: &'a [String]) -> Self {
        self.sources = sources;
        self
    }

    /// `active-source`: the source whose button is lit and inert.
    pub fn active_source(mut self, active_source: &'a str) -> Self {
        self.active_source = active_source;
        self
    }

    /// `source-selected`: the source whose button was clicked. Nothing is
    /// reported for the active one.
    pub fn on_source_selected(
        mut self,
        on_source_selected: impl Fn(String) -> Message + 'a,
    ) -> Self {
        self.on_source_selected = Some(Rc::new(on_source_selected));
        self
    }

    pub fn view(&self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;

        let switcher = self.switcher();

        let bar = Row::new()
            .padding(
                Padding::default()
                    .top(0.0)
                    .bottom(0.0)
                    .left(PADDING)
                    .right(PADDING),
            )
            .spacing(SPACING)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fixed(HEIGHT))
            .push(AppIcon::new(tokens, self.icon).size(self.icon_size))
            .push(
                text(self.title.clone())
                    .size(Pixels(TITLE_SIZE))
                    .font(tokens.body_font())
                    .color(with_alpha(tokens.default_text_color, TITLE_ALPHA))
                    .wrapping(Wrapping::None),
            )
            // The title takes what the buttons leave; the spacer pushes them
            // right.
            .push(Space::new().width(Length::Fill))
            .push(switcher);

        let bar = container(bar)
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .clip(true)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.mantle)),
                ..container::Style::default()
            });

        if self.title_gap > 0.0 {
            column![bar, Space::new().height(Length::Fixed(self.title_gap))]
                .width(Length::Fill)
                .into()
        } else {
            bar.into()
        }
    }

    fn switcher(&self) -> Row<'a, Message>
    where
        Message: Clone + 'a,
    {
        let mut switcher = Row::new()
            .spacing(SWITCHER_SPACING)
            .height(Length::Fixed(SWITCHER_HEIGHT));

        for source in self.sources {
            let active = source == self.active_source;
            let on_press = self
                .on_source_selected
                .as_ref()
                .filter(|_| !active)
                .map(|on_source_selected| on_source_selected(source.clone()));

            switcher = switcher.push(
                SourceButton::new(self.tokens, source.as_str())
                    .active(active)
                    .on_press(on_press)
                    .view(),
            );
        }

        switcher
    }
}

/// One button of the source switcher, tinted by its source and lit while active.
struct SourceButton<'a, Message> {
    tokens: Tokens,
    source: &'a str,
    active: bool,
    on_press: Option<Message>,
}

impl<'a, Message> SourceButton<'a, Message> {
    fn new(tokens: Tokens, source: &'a str) -> Self {
        Self {
            tokens,
            source,
            active: false,
            on_press: None,
        }
    }

    fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    fn on_press(mut self, on_press: Option<Message>) -> Self {
        self.on_press = on_press;
        self
    }

    /// `!active ? default-text-color 70% : source == "local" ? blue
    ///   : source == "modrinth" ? green : peach`.
    fn tint(&self) -> Color {
        if !self.active {
            return with_alpha(self.tokens.default_text_color, SOURCE_TINT);
        }

        match self.source {
            "local" => self.tokens.blue,
            "modrinth" => self.tokens.green,
            _ => self.tokens.peach,
        }
    }

    /// `name: source == "local" ? "file-tray-full-outline"
    ///   : source == "modrinth" ? "modrinth" : "curseforge"`.
    fn icon(&self) -> &'static str {
        match self.source {
            "local" => "file-tray-full-outline",
            "modrinth" => "modrinth",
            _ => "curseforge",
        }
    }

    fn icon_size(&self) -> f32 {
        if self.source == "modrinth" {
            SOURCE_ICON_MODRINTH
        } else {
            SOURCE_ICON
        }
    }

    fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let active = self.active;

        // The `.slint` `AppIcon` is a bare child of the button, so it sits at the
        // button's own origin; an iced button with no padding places its content
        // in the same corner.
        let icon = AppIcon::new(tokens, self.icon())
            .size(self.icon_size())
            .color(self.tint());

        let mut source_button = button(icon)
            .width(Length::Fixed(SOURCE_WIDTH))
            .height(Length::Fixed(SOURCE_HEIGHT))
            .padding(0)
            .style(move |_theme: &Theme, status| button::Style {
                background: Some(Background::Color(source_background(tokens, active, status))),
                text_color: tokens.default_text_color,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: SOURCE_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            });

        if let Some(message) = self.on_press {
            source_button = source_button.on_press(message);
        }

        source_button.into()
    }
}

/// `background: pressed ? surface-1 : hovered ? surface-0
///   : (active ? surface-2 : transparent)`.
fn source_background(tokens: Tokens, active: bool, status: button::Status) -> Color {
    match status {
        button::Status::Pressed => tokens.surface_1,
        button::Status::Hovered => tokens.surface_0,
        button::Status::Active | button::Status::Disabled => {
            if active {
                tokens.surface_2
            } else {
                Color::TRANSPARENT
            }
        }
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header<'a>() -> HeaderBar<'a, ()> {
        HeaderBar::new(Tokens::default(), "Mods").icon("package")
    }

    #[test]
    fn the_bar_is_a_panel_header_with_no_gap_by_default() {
        let header = header();

        assert_eq!(header.icon, "package");
        assert_eq!(header.icon_size, ICON_SIZE);
        assert_eq!(header.title_gap, 0.0);
        assert!(header.sources.is_empty());
        assert_eq!(header.active_source, "");
    }

    /// The switcher is as tall as its buttons and no wider than they are.
    #[test]
    fn the_switcher_is_one_button_tall() {
        assert_eq!(SWITCHER_HEIGHT, SOURCE_HEIGHT);
        assert_eq!(SWITCHER_SPACING, 4.0);
        assert_eq!((SOURCE_WIDTH, SOURCE_HEIGHT), (40.0, 32.0));
    }

    #[test]
    fn a_source_names_its_own_glyph_and_size() {
        let tokens = Tokens::default();

        assert_eq!(
            SourceButton::<()>::new(tokens, "local").icon(),
            "file-tray-full-outline"
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, "modrinth").icon(),
            "modrinth"
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, "curseforge").icon(),
            "curseforge"
        );

        assert_eq!(SourceButton::<()>::new(tokens, "local").icon_size(), 24.0);
        assert_eq!(
            SourceButton::<()>::new(tokens, "modrinth").icon_size(),
            18.0
        );
    }

    /// The tint is the source's own color only while it is the active one; an
    /// inactive glyph is the text color at 70%.
    #[test]
    fn an_active_source_is_tinted_by_its_own_color() {
        let tokens = Tokens::default();

        assert_eq!(
            SourceButton::<()>::new(tokens, "local").active(true).tint(),
            tokens.blue
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, "modrinth")
                .active(true)
                .tint(),
            tokens.green
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, "curseforge")
                .active(true)
                .tint(),
            tokens.peach
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, "local").tint(),
            with_alpha(tokens.default_text_color, SOURCE_TINT)
        );
    }

    /// An active button carries no message, so iced reports it `Disabled` — the
    /// counterpart of the `.slint` file's disabled `TouchArea` — and its fill is
    /// the active one. An inactive one is transparent until the pointer reaches it.
    #[test]
    fn the_active_button_ignores_the_pointer() {
        let tokens = Tokens::default();

        assert_eq!(
            source_background(tokens, true, button::Status::Disabled),
            tokens.surface_2
        );
        assert_eq!(
            source_background(tokens, true, button::Status::Active),
            tokens.surface_2
        );

        assert_eq!(
            source_background(tokens, false, button::Status::Active),
            Color::TRANSPARENT
        );
        assert_eq!(
            source_background(tokens, false, button::Status::Hovered),
            tokens.surface_0
        );
        assert_eq!(
            source_background(tokens, false, button::Status::Pressed),
            tokens.surface_1
        );
    }

    /// The bar is 52px of `mantle`; the caller's gap is added below it, which is
    /// why that case is a column and the bare one is not.
    #[test]
    fn the_bar_is_one_strip_and_the_gap_sits_below_it() {
        let bare: Element<'_, (), Theme, iced::Renderer> = header().view();
        assert_eq!(bare.as_widget().size().height, Length::Fixed(HEIGHT));

        let gapped: Element<'_, (), Theme, iced::Renderer> = header().title_gap(12.0).view();
        assert_eq!(gapped.as_widget().size().height, Length::Shrink);
    }

    #[test]
    fn a_source_switcher_builds_one_button_per_source() {
        let sources = ["local".to_owned(), "curseforge".to_owned()];
        let element: Element<'_, String, Theme, iced::Renderer> =
            HeaderBar::new(Tokens::default(), "Mods")
                .sources(&sources)
                .active_source("local")
                .on_source_selected(std::convert::identity)
                .view();

        assert_eq!(element.as_widget().size().height, Length::Fixed(HEIGHT));
    }
}
