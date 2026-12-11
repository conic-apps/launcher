// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `graphics/display/app-icon.slint`: one glyph from the icon set, drawn as a
//! vector path.
//!
//! The geometry is the SVG's, converted once by `build.rs`; nothing is
//! rasterized, so an icon is crisp at any size.

use iced::widget::canvas;
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::iced_frontend::graphics::icons::{self, Glyph};
use crate::iced_frontend::graphics::theme::Tokens;

/// An icon from the set, tinted and scaled to the size asked for.
pub struct AppIcon<'a, Message> {
    tokens: Tokens,
    name: std::borrow::Cow<'a, str>,
    size: f32,
    color: Option<Color>,
    stroke_width: Option<f32>,
    no_fill: bool,
    /// `view` is generic over the message so an icon can sit anywhere in a tree;
    /// nothing here produces one.
    _message: std::marker::PhantomData<Message>,
}

impl<'a, Message> AppIcon<'a, Message> {
    pub fn new(tokens: Tokens, name: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        Self {
            tokens,
            name: name.into(),
            size: 20.0,
            color: None,
            stroke_width: None,
            no_fill: false,
            _message: std::marker::PhantomData,
        }
    }

    /// Icon edge in pixels. The `.slint` component's default is 20px.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `icon-color`: the tint of both passes.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the stroke width the icon's own file declares, in view-box
    /// units. `0` draws no stroke at all, which is `TitleBarActionButton`'s
    /// default.
    pub fn stroke_width_units(mut self, width: f32) -> Self {
        self.stroke_width = Some(width);
        self
    }

    /// `no-fill`: drops the fill pass and keeps the stroke, which is what a few
    /// icons need to read as an outline at small sizes.
    pub fn no_fill(mut self, no_fill: bool) -> Self {
        self.no_fill = no_fill;
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let color = self
            .color
            .unwrap_or_else(|| opaque(self.tokens.default_text_color, 0.9));

        canvas(GlyphCanvas {
            name: self.name,
            color,
            stroke_width: self.stroke_width,
            no_fill: self.no_fill,
        })
        .width(Length::Fixed(self.size))
        .height(Length::Fixed(self.size))
        .into()
    }
}

struct GlyphCanvas<'a> {
    name: std::borrow::Cow<'a, str>,
    color: Color,
    stroke_width: Option<f32>,
    no_fill: bool,
}

impl<Message> canvas::Program<Message> for GlyphCanvas<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let Some(glyph): Option<&'static Glyph> = icons::glyph(self.name.as_ref()) else {
            // A missing icon draws nothing, exactly as the `.slint` `AppIcon`
            // does — but the name reaching here is a typo the caller cannot see,
            // so the check in `tools/check-icon-names.py` has an iced twin: see
            // the `every_icon_parses` test and `icons::names`.
            return Vec::new();
        };

        let scale = frame.width() / glyph.viewbox;
        frame.scale(scale);

        if !self.no_fill {
            frame.fill(&glyph.fill, self.color);
        }

        // A caller's width wins over the file's: `TitleBarActionButton` passes the
        // title bar's constant, and 0 means "no stroke".
        //
        // The file's widths are in view-box units — Ionicons are 512 across with a
        // 32-unit stroke — while a stroke is drawn in the frame's own pixels, after
        // the scale above. Passing the view-box number through unscaled drew a
        // 20px glyph with a 32px stroke: a solid blob.
        let width = self
            .stroke_width
            .or_else(|| glyph.stroke_width.map(|width| width * scale));

        if let Some(width) = width.filter(|width| *width > 0.0) {
            frame.stroke(
                &glyph.stroke,
                canvas::Stroke::default()
                    .with_color(self.color)
                    .with_width(width)
                    .with_line_cap(canvas::LineCap::Round)
                    .with_line_join(canvas::LineJoin::Round),
            );
        }

        vec![frame.into_geometry()]
    }
}

/// The size an icon is drawn at, for callers that need to lay it out twice.
pub fn icon_size(size: f32) -> Size {
    Size::new(size, size)
}

fn opaque(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

impl<'a, Message> From<AppIcon<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(icon: AppIcon<'a, Message>) -> Self {
        icon.view()
    }
}

/// The empty point list a program without state reports, so the import of
/// [`Point`] is not dead when the drawing code changes.
#[allow(dead_code)]
const ORIGIN: Point = Point::ORIGIN;
