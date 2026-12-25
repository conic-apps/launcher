// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A panel header with a title and an optional source switcher.
//!
//! The bar is fixed at 52px and the caller's gap sits below it.
//! A source button reports hover, press and active through [`iced::widget::button::Status`];
//! the active button carries no message so iced treats it as disabled.

use std::borrow::Cow;
use std::rc::Rc;

use iced::widget::button;
use iced::widget::text::Wrapping;
use iced::widget::{Row, Space, column, container, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Theme, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;

const HEIGHT: f32 = 52.0;
const PADDING: f32 = 32.0;
const SPACING: f32 = 8.0;
const ICON_SIZE: f32 = 20.0;
const TITLE_SIZE: f32 = 16.0;
const TITLE_ALPHA: f32 = 0.9;
const SWITCHER_HEIGHT: f32 = 32.0;
const SWITCHER_SPACING: f32 = 4.0;

const SOURCE_WIDTH: f32 = 40.0;
const SOURCE_HEIGHT: f32 = 32.0;
const SOURCE_RADIUS: f32 = 4.0;

const SOURCE_ICON: f32 = 24.0;
const SOURCE_ICON_MODRINTH: f32 = 18.0;
const SOURCE_TINT: f32 = 0.7;

/// A content source a panel can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentSource {
    #[default]
    Local,
    Modrinth,
    CurseForge,
}

impl ContentSource {
    /// The stable key used in configuration and persisted state.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Modrinth => "modrinth",
            Self::CurseForge => "curseforge",
        }
    }

    /// Parses a persisted or environment key.
    pub const fn from_key(key: &str) -> Option<Self> {
        match key.as_bytes() {
            b"local" => Some(Self::Local),
            b"modrinth" => Some(Self::Modrinth),
            b"curseforge" => Some(Self::CurseForge),
            _ => None,
        }
    }
}

/// A panel header: an icon, a title, and the switcher of the panel's sources.
pub struct HeaderBar<'a, Message> {
    tokens: Tokens,
    icon: &'a str,
    icon_size: f32,
    title: Cow<'a, str>,
    title_gap: f32,
    sources: &'a [ContentSource],
    active_source: Option<ContentSource>,
    on_source_selected: Option<Rc<dyn Fn(ContentSource) -> Message + 'a>>,
}

impl<'a, Message> HeaderBar<'a, Message> {
    /// An empty icon, no sources, and no gap below the bar.
    pub fn new(tokens: Tokens, title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            tokens,
            icon: "",
            icon_size: ICON_SIZE,
            title: title.into(),
            title_gap: 0.0,
            sources: &[],
            active_source: None,
            on_source_selected: None,
        }
    }

    /// The name of the panel's glyph in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    /// Only the saves panel sets a gap below the bar.
    pub fn title_gap(mut self, title_gap: f32) -> Self {
        self.title_gap = title_gap;
        self
    }

    /// The sources the switcher offers; empty hides it.
    pub fn sources(mut self, sources: &'a [ContentSource]) -> Self {
        self.sources = sources;
        self
    }

    /// The source whose button is lit and inert.
    pub fn active_source(mut self, active_source: ContentSource) -> Self {
        self.active_source = Some(active_source);
        self
    }

    /// Reports the clicked source; the active one reports nothing.
    pub fn on_source_selected(
        mut self,
        on_source_selected: impl Fn(ContentSource) -> Message + 'a,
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
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .push(AppIcon::new(tokens, self.icon).size(self.icon_size))
            .push(
                text(self.title.clone())
                    .size(Pixels(TITLE_SIZE))
                    .font(tokens.body_font())
                    .color(with_alpha(tokens.default_text_color, TITLE_ALPHA))
                    .wrapping(Wrapping::None),
            )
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

        for source in self.sources.iter().copied() {
            let active = self.active_source == Some(source);
            let on_press = self
                .on_source_selected
                .as_ref()
                .filter(|_| !active)
                .map(|on_source_selected| on_source_selected(source));

            switcher = switcher.push(
                SourceButton::new(self.tokens, source)
                    .active(active)
                    .on_press(on_press)
                    .view(),
            );
        }

        switcher
    }
}

/// One button of the source switcher, tinted by its source and lit while active.
struct SourceButton<Message> {
    tokens: Tokens,
    source: ContentSource,
    active: bool,
    on_press: Option<Message>,
}

impl<Message> SourceButton<Message> {
    fn new(tokens: Tokens, source: ContentSource) -> Self {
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

    fn tint(&self) -> Color {
        if !self.active {
            return with_alpha(self.tokens.default_text_color, SOURCE_TINT);
        }

        match self.source {
            ContentSource::Local => self.tokens.blue,
            ContentSource::Modrinth => self.tokens.green,
            ContentSource::CurseForge => self.tokens.peach,
        }
    }

    fn icon(&self) -> &'static str {
        match self.source {
            ContentSource::Local => "file-tray-full-outline",
            ContentSource::Modrinth => "modrinth",
            ContentSource::CurseForge => "curseforge",
        }
    }

    fn icon_size(&self) -> f32 {
        if self.source == ContentSource::Modrinth {
            SOURCE_ICON_MODRINTH
        } else {
            SOURCE_ICON
        }
    }

    fn view<'a>(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let active = self.active;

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
        assert_eq!(header.active_source, None);
    }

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
            SourceButton::<()>::new(tokens, ContentSource::Local).icon(),
            "file-tray-full-outline"
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::Modrinth).icon(),
            "modrinth"
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::CurseForge).icon(),
            "curseforge"
        );

        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::Local).icon_size(),
            24.0
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::Modrinth).icon_size(),
            18.0
        );
    }

    #[test]
    fn an_active_source_is_tinted_by_its_own_color() {
        let tokens = Tokens::default();

        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::Local)
                .active(true)
                .tint(),
            tokens.blue
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::Modrinth)
                .active(true)
                .tint(),
            tokens.green
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::CurseForge)
                .active(true)
                .tint(),
            tokens.peach
        );
        assert_eq!(
            SourceButton::<()>::new(tokens, ContentSource::Local).tint(),
            with_alpha(tokens.default_text_color, SOURCE_TINT)
        );
    }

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

    #[test]
    fn the_bar_is_one_strip_and_the_gap_sits_below_it() {
        let bare: Element<'_, (), Theme, iced::Renderer> = header().view();
        assert_eq!(bare.as_widget().size().height, Length::Fixed(HEIGHT));

        let gapped: Element<'_, (), Theme, iced::Renderer> = header().title_gap(12.0).view();
        assert_eq!(gapped.as_widget().size().height, Length::Shrink);
    }

    #[test]
    fn a_source_switcher_builds_one_button_per_source() {
        let sources = [ContentSource::Local, ContentSource::CurseForge];
        let element: Element<'_, ContentSource, Theme, iced::Renderer> =
            HeaderBar::new(Tokens::default(), "Mods")
                .sources(&sources)
                .active_source(ContentSource::Local)
                .on_source_selected(std::convert::identity)
                .view();

        assert_eq!(element.as_widget().size().height, Length::Fixed(HEIGHT));
    }
}
