// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/graphics/markdown/markdown-types.slint`: the data a `MarkdownView` draws.
//!
//! The `.slint` file is a data crate: it declares the palette and the disclosure
//! icon, and the layout engine that fills a document in is Rust on the other side.
//! Both types survive the port unchanged; the display list the view painted does
//! not, because iced's markdown widget lays the document out itself.

use iced::Color;

use crate::iced_frontend::graphics::theme::Tokens;

/// The colors a `MarkdownView` draws a document in.
///
/// One field per role the renderer could ask for: a theme switch repaints, and
/// nothing about the document has to be parsed or measured again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkdownPalette {
    pub text: Color,
    /// Heading text. `markdown-body.slint` points this at the body color, which is
    /// GitHub's own choice.
    pub heading: Color,
    /// The text of a link, and the rule a hovered one gets.
    pub link: Color,
    /// Inline code's glyphs and the chip behind them.
    pub code_text: Color,
    pub code_background: Color,
    /// A fenced block's glyphs and its fill.
    pub code_block_text: Color,
    pub code_block_background: Color,
    pub quote_text: Color,
    pub quote_bar: Color,
    /// A table keeps iced's own separators and cannot paint a header surface, so
    /// nothing reads these three; the active theme's `table` style fills in.
    pub table_border: Color,
    pub table_head_text: Color,
    pub table_head_background: Color,
    /// `---`, and the rule under `h1` and `h2`.
    pub rule: Color,
    /// iced draws a strikethrough in the text's own color, so this slot is unused.
    pub strike: Color,
    /// A list marker, an ordered marker, a task box and its tick.
    pub marker: Color,
    /// An inline image that could not be fetched, drawn as its alt text.
    pub placeholder: Color,
    /// A `<details>` row at rest, under the pointer, and pressed.
    pub details_head: Color,
    pub details_head_hover: Color,
    pub details_head_active: Color,
    pub details_marker: Color,
}

impl MarkdownPalette {
    /// What `markdown-body.slint` binds: the launcher's own colors, rather than
    /// the GitHub defaults below. The `details-*` slots are the settings row's
    /// surface, so an expanded section reads as a control.
    pub fn from_tokens(tokens: &Tokens) -> Self {
        Self {
            text: tokens.text,
            heading: tokens.text,
            link: tokens.blue,
            code_text: tokens.text,
            code_background: tokens.surface_1,
            code_block_text: tokens.text,
            code_block_background: tokens.mantle,
            quote_text: tokens.overlay_2,
            quote_bar: tokens.surface_1,
            table_border: tokens.surface_1,
            table_head_text: tokens.text,
            table_head_background: tokens.mantle,
            rule: tokens.surface_1,
            // The text color, not GitHub's red.
            strike: tokens.text,
            marker: tokens.text,
            placeholder: tokens.text,
            details_head: tokens.setting_item_background,
            details_head_hover: tokens.setting_item_background_hover,
            details_head_active: tokens.setting_item_background_active,
            details_marker: with_alpha(tokens.default_text_color, 0.9),
        }
    }
}

impl Default for MarkdownPalette {
    /// The `.slint` field defaults: GitHub's light `.markdown-body`, which is what
    /// a view with no caller-supplied palette falls back to.
    fn default() -> Self {
        Self {
            text: Color::BLACK,
            heading: Color::BLACK,
            link: Color::from_rgb8(0x00, 0x00, 0xee),
            code_text: Color::BLACK,
            code_background: Color::from_rgb8(0xcc, 0xcc, 0xcc),
            code_block_text: Color::BLACK,
            code_block_background: Color::from_rgb8(0xee, 0xee, 0xee),
            quote_text: Color::from_rgb8(0x55, 0x55, 0x55),
            quote_bar: Color::from_rgb8(0x88, 0x88, 0x88),
            table_border: Color::from_rgb8(0xaa, 0xaa, 0xaa),
            table_head_text: Color::BLACK,
            table_head_background: Color::from_rgb8(0xdd, 0xdd, 0xdd),
            rule: Color::from_rgb8(0x88, 0x88, 0x88),
            strike: Color::BLACK,
            marker: Color::BLACK,
            placeholder: Color::BLACK,
            details_head: Color::WHITE,
            details_head_hover: Color::from_rgb8(0xf0, 0xf0, 0xf0),
            details_head_active: Color::from_rgb8(0xe0, 0xe0, 0xe0),
            details_marker: Color::from_rgb8(0x44, 0x44, 0x44),
        }
    }
}

/// The disclosure marker, as an icon set draws one.
///
/// SVG path data at its own view box, which is what the launcher's `Icons` holds.
/// A `viewbox` of zero means the built-in path, which is what keeps the crate
/// usable with nothing but a palette. Nothing draws this yet: `MarkdownView` always
/// draws the built-in chevron.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MdIconPath {
    /// The path data, in `viewbox` units.
    pub commands: String,
    /// The view box the path is authored at — 512 for the launcher's icons.
    pub viewbox: i32,
    /// The stroke width, in the same units.
    pub stroke_width: i32,
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
