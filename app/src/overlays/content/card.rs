// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Content card data types and shared geometry constants used by `card_grid`.

use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Renderer as _, Shaping, Text as TextLayout, Wrapping,
    paragraph,
};
use iced::widget::image;
use iced::{Color, Font, Pixels, Rectangle, Size};

use crate::graphics::layout::elide_one_line;
use crate::graphics::theme::Tokens;
use crate::overlays::content::model::{
    ActionKind, CardTagKind, GameMode, LoaderKind, RelativeTimeKind,
};

pub(crate) const DEFAULT_ICON_SIZE: f32 = 72.0;

pub(crate) const RADIUS: f32 = 8.0;

pub(crate) const ICON_BORDER: f32 = 2.0;
pub(crate) const INFO_OVERLAP: f32 = 8.0;

pub(crate) const INFO_PADDING: f32 = 12.0;
pub(crate) const INFO_TOP: f32 = 8.0;
pub(crate) const INFO_INSET: f32 = 16.0;
pub(crate) const NAME_LINE: f32 = 14.0;
pub(crate) const SUBTITLE_LINE_AUTHORS: f32 = 15.0;
pub(crate) const SUBTITLE_LINE_FOLDER: f32 = 18.0;
pub(crate) const DESCRIPTION_LINE: f32 = 14.0;
pub(crate) const TAG_LINE: f32 = 16.0;

pub(crate) const CARD_ALPHA: f32 = 0.4;

pub(crate) const NAME_SIZE: f32 = 14.0;
pub(crate) const SUBTITLE_SIZE: f32 = 11.0;

pub(crate) const SUBTITLE_FOLDER_SIZE: f32 = 10.0;
pub(crate) const DESCRIPTION_SIZE: f32 = 10.0;
pub(crate) const NAME_ALPHA: f32 = 0.9;
pub(crate) const SUBTITLE_ALPHA: f32 = 0.9;
pub(crate) const SUBTITLE_FOLDER_ALPHA: f32 = 0.6;
pub(crate) const DESCRIPTION_ALPHA: f32 = 0.6;

pub(crate) const FOLDER_HOVER_ALPHA: f32 = 0.4;

pub(crate) const ACTION_GLYPH: f32 = 14.0;
pub(crate) const ACTION_INSET: f32 = 12.0;
pub(crate) const ACTION_OFFSET: f32 = 18.0;

pub(crate) const SPINNER: f32 = 24.0;
pub(crate) const SPINNER_STROKE: f32 = 4.0;
pub(crate) const SPINNER_GAP: f32 = 8.0;

/// The subtitle style, one of two variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubtitleStyle {
    #[default]
    Authors,
    Folder,
}

/// One pill of a card's tag row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardTag {
    pub text: String,
    pub label: String,
    pub(crate) kind: CardTagKind,
    pub(crate) time_kind: RelativeTimeKind,
    pub time_hours: i32,
    pub time_month: i32,
    pub time_day: i32,
    pub time_year: i32,
}

impl CardTag {
    pub(crate) fn resolved(&self) -> String {
        format!("{}{}", self.label, self.text)
    }

    pub(crate) fn is_pill(&self) -> bool {
        !matches!(self.kind, CardTagKind::LastPlayed | CardTagKind::Plain)
    }

    pub(crate) fn margin_before(&self) -> f32 {
        match self.kind {
            CardTagKind::CommandEnabled | CardTagKind::LastPlayed => 4.0,
            _ => 0.0,
        }
    }

    pub(crate) fn margin_after(&self) -> f32 {
        match self.kind {
            CardTagKind::Version | CardTagKind::Loader(_) => 4.0,
            _ => 0.0,
        }
    }

    pub(crate) fn pill_color(&self, tokens: Tokens) -> Color {
        match self.kind {
            CardTagKind::Loader(LoaderKind::Fabric | LoaderKind::LiteLoader)
            | CardTagKind::CommandEnabled => tokens.yellow,
            CardTagKind::Loader(LoaderKind::Forge) => tokens.blue,
            CardTagKind::Loader(LoaderKind::Neoforge) => tokens.peach,
            CardTagKind::Loader(LoaderKind::Quilt) => tokens.mauve,
            CardTagKind::GameMode(GameMode::Survival) => tokens.green,
            CardTagKind::GameMode(GameMode::Creative) => tokens.mauve,
            CardTagKind::GameMode(GameMode::Adventure) => tokens.peach,
            CardTagKind::GameMode(GameMode::Spectator) => tokens.blue,
            _ => Color::TRANSPARENT,
        }
    }
}

/// One card's data, placed by the caller's grid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContentCard {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Whether the card is drawn; a grid only builds the rows in view.
    pub in_view: bool,
    /// What `select` reports: a project id, a local path or a save folder name.
    pub id: String,
    /// The URL a remote card's link button opens.
    pub link: String,
    pub title: String,
    pub subtitle: String,
    /// A card without a subtitle omits the row rather than drawing it empty.
    pub has_subtitle: bool,
    pub description: String,
    pub tags: Vec<CardTag>,
    /// The decoded icon, and the spinner that stands in while it is fetched.
    pub icon: Option<image::Handle>,
    pub icon_loading: bool,
    pub(crate) action_kind: ActionKind,
    pub favorited: bool,
    /// A disabled local mod: struck-through name, dimmed card.
    pub mod_disabled: bool,
}

impl ContentCard {
    #[cfg(test)]
    pub fn new(title: impl Into<String>, width: f32, height: f32) -> Self {
        Self {
            in_view: true,
            title: title.into(),
            width,
            height,
            ..Self::default()
        }
    }

    pub(crate) fn action_shown(&self) -> bool {
        self.action_kind != ActionKind::None
    }
}

pub(crate) struct LineState {
    source: String,
    full_width: f32,
    /// `f32::INFINITY` when `paragraph` holds the un-elided full text.
    fitted_width_bits: u32,
    size_bits: u32,
    weight: iced::font::Weight,
    pub(crate) paragraph:
        paragraph::Plain<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>,
}

impl Default for LineState {
    fn default() -> Self {
        Self {
            source: String::new(),
            full_width: 0.0,
            fitted_width_bits: f32::NAN.to_bits(),
            size_bits: 0,
            weight: iced::font::Weight::Normal,
            paragraph: paragraph::Plain::default(),
        }
    }
}

impl std::fmt::Debug for LineState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LineState")
            .field("source", &self.source)
            .field("full_width", &self.full_width)
            .finish()
    }
}

impl LineState {
    pub(crate) fn update(
        &mut self,
        source: &str,
        font: Font,
        size: f32,
        width: f32,
        line_height: f32,
    ) {
        let width_bits = width.to_bits();
        let size_bits = size.to_bits();
        let unelided_bits = f32::INFINITY.to_bits();
        let same_content =
            self.source == source && self.size_bits == size_bits && self.weight == font.weight;

        if same_content {
            if self.fitted_width_bits == width_bits {
                return;
            }
            if self.fitted_width_bits == unelided_bits && self.full_width <= width {
                return;
            }
        } else {
            self.source.clear();
            self.source.push_str(source);
            self.size_bits = size_bits;
            self.weight = font.weight;

            let _ = self.paragraph.update(TextLayout {
                content: source,
                bounds: Size::new(1_000_000.0, line_height),
                size: Pixels(size),
                line_height: LineHeight::Relative(1.0),
                font,
                align_x: Alignment::Left,
                align_y: iced::alignment::Vertical::Center,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
            self.full_width = self.paragraph.min_width();
            if self.full_width <= width {
                self.fitted_width_bits = unelided_bits;
                return;
            }
        }

        if self.full_width <= width {
            let _ = self.paragraph.update(TextLayout {
                content: source,
                bounds: Size::new(1_000_000.0, line_height),
                size: Pixels(size),
                line_height: LineHeight::Relative(1.0),
                font,
                align_x: Alignment::Left,
                align_y: iced::alignment::Vertical::Center,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
            self.fitted_width_bits = unelided_bits;
            return;
        }

        let shown = elide_one_line::<iced::Renderer>(source, font, size, 1.0, width);
        self.fitted_width_bits = width_bits;

        let _ = self.paragraph.update(TextLayout {
            content: shown.as_str(),
            bounds: Size::new(width.max(0.0), line_height),
            size: Pixels(size),
            line_height: LineHeight::Relative(1.0),
            font,
            align_x: Alignment::Left,
            align_y: iced::alignment::Vertical::Center,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        });
    }
}

pub(crate) fn mix_color(from: Color, to: Color, value: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * value,
        g: from.g + (to.g - from.g) * value,
        b: from.b + (to.b - from.b) * value,
        a: from.a + (to.a - from.a) * value,
    }
}

pub(crate) fn subtitle_metrics(subtitle_style: SubtitleStyle) -> (f32, f32, f32) {
    match subtitle_style {
        SubtitleStyle::Authors => (SUBTITLE_SIZE, SUBTITLE_LINE_AUTHORS, SUBTITLE_ALPHA),
        SubtitleStyle::Folder => (
            SUBTITLE_FOLDER_SIZE,
            SUBTITLE_LINE_FOLDER,
            SUBTITLE_FOLDER_ALPHA,
        ),
    }
}

pub(crate) fn draw_line(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    line: &LineState,
    color: Color,
    clip: Rectangle,
) {
    let paragraph = line.paragraph.raw();
    let anchor = bounds.anchor(
        paragraph.min_bounds(),
        paragraph.align_x(),
        paragraph.align_y(),
    );
    renderer.fill_paragraph(paragraph, anchor, color, clip);
}

pub(crate) fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}
