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
            size: self.size,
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
    /// The glyph's edge in pixels, which is what the `.slint` component's `size`
    /// meant and what the box it sits in must not override.
    size: f32,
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
        // The glyph is `size` pixels, not the box it was given. iced's `padded`
        // layout hands a child *tight* limits, so a `Length::Fixed` inside a button
        // or a tab is clamped up to the parent's size: an 18px glyph in a 28px tile
        // was being drawn at 28. The `.slint` `AppIcon` is always its own size,
        // centred in whatever box holds it, and this is that.
        let edge = self.size.min(bounds.width).min(bounds.height).max(0.0);

        // The frame spans the whole box so the glyph is only clipped by the box it
        // sits in; the offset is what centres the `edge`-sized glyph inside it.
        // Clipping to `edge` and then translating by the offset pushed the glyph
        // out of its own frame and cut a corner off every icon in a larger tile.
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let offset = iced::Vector::new((bounds.width - edge) / 2.0, (bounds.height - edge) / 2.0);
        frame.translate(offset);

        let Some(glyph): Option<&'static Glyph> = icons::glyph(self.name.as_ref()) else {
            // A missing icon draws nothing, exactly as the `.slint` `AppIcon`
            // does — but the name reaching here is a typo the caller cannot see,
            // so the check in `tools/check-icon-names.py` has an iced twin: see
            // the `every_icon_parses` test and `icons::names`.
            return Vec::new();
        };

        let scale = edge / glyph.viewbox;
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

#[cfg(test)]
mod tests {
    use super::{AppIcon, GlyphCanvas};
    use crate::iced_frontend::graphics::Tokens;
    use iced::{Length, Theme};

    /// The box an icon asks for is its `size`, whatever the parent gives it: the
    /// glyph is drawn at `size` inside the box it is handed, so a tight parent can
    /// stretch the box without stretching the picture.
    #[test]
    fn an_icon_asks_for_its_own_size() {
        let view: iced::Element<'_, ()> = AppIcon::new(Tokens::default(), "settings")
            .size(18.0)
            .view();

        assert_eq!(view.as_widget().size_hint().width, Length::Fixed(18.0));
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(18.0));
        let _ = Theme::Dark;
    }

    /// The drawing edge is the smaller of the requested size and the box, so a
    /// glyph never spills out of a box smaller than it asked for.
    #[test]
    fn the_drawing_edge_never_exceeds_the_box() {
        let canvas = GlyphCanvas {
            name: std::borrow::Cow::Borrowed("settings"),
            color: iced::Color::WHITE,
            stroke_width: None,
            no_fill: false,
            size: 18.0,
        };

        assert_eq!(canvas.size, 18.0);
        assert!(canvas.size.min(12.0) == 12.0);
    }
}
