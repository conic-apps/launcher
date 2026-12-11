// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/graphics/markdown/markdown-view.slint`: the rows of a document's display
//! list, and the palette-slot resolver that coloured them.
//!
//! The `.slint` half of the renderer only drew. A Rust engine in `app/src/ui/`
//! measured every run, broke every line and handed these components positioned
//! boxes to paint; iced's markdown widget measures, breaks and places a document
//! itself, which is why [`crate::iced_frontend::graphics::components::markdown_view`] draws one with iced's
//! own widgets and never asks for a display list. The rows are ported anyway —
//! they are the `.slint` file's declarations, and a caller rendering a list of its
//! own has nothing else to paint it with.
//!
//! What the port cannot carry, and where each part went:
//!
//! * `x` and `y` — an item's place in the document. iced lays a widget out where
//!   its container puts it; a row therefore draws at the origin of the cell it is
//!   given, and the two coordinates are kept only so a caller mirroring the
//!   engine's list does not lose them.
//! * The absolute box of a *text* row. [`MdText`] lets its glyphs size it, the way
//!   every iced text does, and keeps the parts that are not geometry: `wrap:
//!   no-wrap` becomes [`Wrapping::None`], `overflow: clip` is the parent's clip,
//!   and `vertical-alignment: center` centres the glyphs in whatever height the
//!   cell has.
//! * The `kind` field of an item (`"text"` or `"rect"`). A display list needs it
//!   because one vector holds both; a widget tree does not, because the row's kind
//!   is its Rust type — [`MdText`] or [`MdRect`].
//! * `MdImage` and `MdSectionRow` are the view's own: they draw their content from
//!   a bitmap and a section, so they live beside the renderer in
//!   [`crate::iced_frontend::graphics::components::markdown_view`].
//!
//! [`MdText`] and [`MdRect`] stay what the `.slint` wrappers were: a run of glyphs
//! in one style, and a rounded box filled or outlined. [`MdLink`] is the transparent
//! box that takes a link's press and reveals its rule.

use iced::advanced::text::Wrapping;
use iced::border::Radius;
use iced::widget::{container, mouse_area, rule, space, text};
use iced::{
    Background, Border, Color, Element, Font, Length, Pixels, Theme, alignment, font, mouse,
    padding,
};

use crate::iced_frontend::graphics::components::markdown_types::MarkdownPalette;
use crate::iced_frontend::graphics::theme::Tokens;

/// The `.slint` link rule's `height: 1px`.
const RULE_THICKNESS: f32 = 1.0;

/// One item of the engine's display list, in paint order.
///
/// The engine emitted one of these per run and per box, in the order they paint.
/// Nothing here is animated and nothing is resolved: a row names the palette slot
/// it takes its colour from, and [`MarkdownColors::resolve`] turns the name into a
/// colour, so a theme change repaints a document instead of rebuilding it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MdItem<'a> {
    /// Where the run starts in the document.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// The glyphs of a text run, empty for a box.
    pub text: &'a str,
    pub font_size: f32,
    /// A CSS weight: the engine sets 400 for the body, 600 for a heading and 700
    /// for a bold run.
    pub font_weight: i32,
    pub font_italic: bool,
    /// Set with the code face rather than the body face.
    pub mono: bool,
    /// The palette slot this run takes its colour from.
    pub color: &'a str,
    pub radius: f32,
    /// Whether a box is filled at all; some cells are outline only.
    pub filled: bool,
    /// A box's outline width, drawn inside it.
    pub border_width: f32,
    /// The palette slot the outline takes its colour from.
    pub border_color: &'a str,
    /// On a box link: the URL the press opens.
    pub link_url: &'a str,
    /// Groups every piece of one link, so a hover covers all of its lines.
    pub link_id: &'a str,
    /// Where the hovered link's rule sits, from the top of the box.
    pub rule_offset: f32,
    /// Whether this link reveals a rule at all. False for a linked image, since a
    /// text decoration does not reach a replaced element.
    pub rule: bool,
}

/// The palette slot a run's `color` names.
///
/// The `.slint` view resolved the name the engine had written into an item; the
/// port keeps the same table, because a name is the one thing a display list can
/// carry that a theme can still change the meaning of. A name that resolves to
/// nothing falls back to the text colour, so a missing slot shows the wrong tint
/// rather than nothing.
pub struct MarkdownColors;

impl MarkdownColors {
    /// The colour `name` resolves to in `palette`.
    pub fn resolve(palette: &MarkdownPalette, name: &str) -> Color {
        match name {
            "heading" => palette.heading,
            "link" => palette.link,
            "code-text" => palette.code_text,
            "code-background" => palette.code_background,
            "code-block-text" => palette.code_block_text,
            "code-block-background" => palette.code_block_background,
            "quote-text" => palette.quote_text,
            "quote-bar" => palette.quote_bar,
            "table-border" => palette.table_border,
            "table-head-text" => palette.table_head_text,
            "table-head-background" => palette.table_head_background,
            "rule" => palette.rule,
            "strike" => palette.strike,
            "marker" => palette.marker,
            "placeholder" => palette.placeholder,
            "details-head" => palette.details_head,
            "details-head-hover" => palette.details_head_hover,
            "details-head-active" => palette.details_head_active,
            "details-marker" => palette.details_marker,
            _ => palette.text,
        }
    }
}

/// A run of glyphs in one style.
///
/// The `.slint` component's `text` was the engine's line, already broken; the iced
/// one is given the same string and told not to break it either.
pub struct MdText<'a> {
    item: MdItem<'a>,
    text_color: Color,
    family: Font,
    mono_family: Font,
}

impl<'a> MdText<'a> {
    pub fn new(tokens: Tokens, item: MdItem<'a>) -> Self {
        Self {
            item,
            // `text-color: black`, the `.slint` property's own default: the view
            // that draws a document resolves `item.color` against its palette and
            // passes the result here.
            text_color: Color::BLACK,
            // `family: ""` stands for the window's default face and
            // `mono-family: "monospace"` for the code one; the theme registers
            // both, so that is what "default" means here.
            family: tokens.body_font(),
            mono_family: tokens.mono_font(),
        }
    }

    /// `text-color`.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = color;
        self
    }

    /// `family`: the face a `mono` run does not use.
    pub fn family(mut self, family: Font) -> Self {
        self.family = family;
        self
    }

    /// `mono-family`: the face a `mono` run uses.
    pub fn mono_family(mut self, mono_family: Font) -> Self {
        self.mono_family = mono_family;
        self
    }

    pub fn view<Message, Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced::advanced::text::Renderer<Font = Font> + 'a,
    {
        let item = self.item;
        let face = if item.mono {
            self.mono_family
        } else {
            self.family
        };

        text(item.text)
            .size(Pixels(item.font_size))
            .font(Font {
                weight: weight(item.font_weight),
                style: if item.font_italic {
                    font::Style::Italic
                } else {
                    font::Style::Normal
                },
                ..face
            })
            .color(self.text_color)
            // `wrap: no-wrap` and `horizontal-alignment: left`.
            .wrapping(Wrapping::None)
            .align_x(alignment::Horizontal::Left)
            // `vertical-alignment: center`.
            .align_y(alignment::Vertical::Center)
            .into()
    }
}

/// A rounded box, filled or outlined.
///
/// Unlike a text row this one has no content to take a size from: the engine sized
/// it, so the port keeps the box it was given.
pub struct MdRect<'a> {
    item: MdItem<'a>,
    fill: Color,
    outline: Color,
}

impl<'a> MdRect<'a> {
    /// `fill` and `outline` default to transparent, as the `.slint` properties do:
    /// a box that is neither filled nor outlined is a clip, not a paint.
    pub fn new(item: MdItem<'a>) -> Self {
        Self {
            item,
            fill: Color::TRANSPARENT,
            outline: Color::TRANSPARENT,
        }
    }

    /// `fill`: the colour a `filled` box paints with.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = fill;
        self
    }

    /// `outline`: the colour of `border-width`, drawn inside the box.
    pub fn outline(mut self, outline: Color) -> Self {
        self.outline = outline;
        self
    }

    pub fn view<Message, Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: iced::advanced::Renderer + 'a,
    {
        let item = self.item;
        let fill = self.fill;
        let outline = self.outline;

        container(space())
            .width(Length::Fixed(item.width))
            .height(Length::Fixed(item.height))
            // `background: item.filled ? fill : transparent`, and `clip: true`.
            .clip(true)
            .style(move |_| container::Style {
                background: item.filled.then_some(Background::Color(fill)),
                border: Border {
                    color: outline,
                    width: item.border_width,
                    radius: Radius::from(item.radius),
                },
                ..container::Style::default()
            })
            .into()
    }
}

/// The transparent box that takes a link's press, and the rule it reveals.
///
/// The engine emitted one per line of a link, all sharing a `link-id`, and the view
/// owned `hovered-link` so every piece of the link underlines at once. The port
/// keeps both halves: `hovered-id` is the caller's, and `on-hover-changed` reports
/// the pointer entering and leaving so it can be updated.
pub struct MdLink<'a, Message> {
    box_item: MdItem<'a>,
    link_color: Color,
    hovered_id: &'a str,
    on_hover_changed: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    on_link_clicked: Option<Message>,
}

impl<'a, Message> MdLink<'a, Message> {
    pub fn new(box_item: MdItem<'a>) -> Self {
        Self {
            box_item,
            // `link-color: black`, the `.slint` property's default; the view that
            // draws a document passes its palette's `link` slot here.
            link_color: Color::BLACK,
            // `hovered-id: ""`: nothing is hovered, so no rule is drawn.
            hovered_id: "",
            on_hover_changed: None,
            on_link_clicked: None,
        }
    }

    /// `link-color`: the rule's colour.
    pub fn link_color(mut self, color: Color) -> Self {
        self.link_color = color;
        self
    }

    /// `hovered-id`: the id of the link the pointer is inside. Empty draws no rule.
    pub fn hovered_id(mut self, hovered_id: &'a str) -> Self {
        self.hovered_id = hovered_id;
        self
    }

    /// `hover-changed(bool)`: the pointer entered or left this link. The id is this
    /// box's own, which the caller passed in.
    pub fn on_hover_changed(mut self, on_hover_changed: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_hover_changed = Some(Box::new(on_hover_changed));
        self
    }

    /// `link-clicked`: the press, with the URL the caller built the message from.
    pub fn on_link_clicked(mut self, message: Message) -> Self {
        self.on_link_clicked = Some(message);
        self
    }

    pub fn view<Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::Renderer + 'a,
    {
        let item = self.box_item;
        let link_color = self.link_color;

        // `visible: box-item.rule && hovered-id != "" && hovered-id == link-id`.
        let hovered = item.rule && !self.hovered_id.is_empty() && self.hovered_id == item.link_id;

        let rule: Element<'a, Message, Theme, Renderer> = rule::horizontal(RULE_THICKNESS)
            .style(move |_| rule::Style {
                color: link_color,
                radius: Radius::from(0.0),
                fill_mode: rule::FillMode::Full,
                snap: true,
            })
            .into();

        let inside: Element<'a, Message, Theme, Renderer> =
            if hovered { rule } else { space().into() };

        // The box the engine placed, with the rule at the offset it asked for: a
        // link has no shape of its own, so the box and the hand cursor are the
        // whole of it.
        let mut area = mouse_area(
            container(inside)
                .width(Length::Fixed(item.width))
                .height(Length::Fixed(item.height))
                .padding(padding::top(item.rule_offset)),
        )
        .interaction(mouse::Interaction::Pointer);

        if let Some(on_hover_changed) = &self.on_hover_changed {
            area = area
                .on_enter(on_hover_changed(true))
                .on_exit(on_hover_changed(false));
        }

        if let Some(message) = self.on_link_clicked.clone() {
            area = area.on_press(message);
        }

        area.into()
    }
}

/// A CSS `font-weight`, rounded to the nearest face iced names.
fn weight(value: i32) -> font::Weight {
    match value {
        ..=149 => font::Weight::Thin,
        150..=249 => font::Weight::ExtraLight,
        250..=349 => font::Weight::Light,
        350..=449 => font::Weight::Normal,
        450..=549 => font::Weight::Medium,
        550..=649 => font::Weight::Semibold,
        650..=749 => font::Weight::Bold,
        750..=849 => font::Weight::ExtraBold,
        _ => font::Weight::Black,
    }
}

#[cfg(test)]
mod tests {
    use super::{MarkdownColors, MdItem, weight};
    use crate::iced_frontend::graphics::components::markdown_types::MarkdownPalette;
    use crate::iced_frontend::graphics::theme::Tokens;
    use iced::font;

    #[test]
    fn a_named_slot_takes_its_palette_colour() {
        let palette = MarkdownPalette::from_tokens(&Tokens::default());

        assert_eq!(
            MarkdownColors::resolve(&palette, "details-head"),
            palette.details_head
        );
        assert_eq!(MarkdownColors::resolve(&palette, "link"), palette.link);
    }

    #[test]
    fn an_unknown_slot_falls_back_to_the_text_colour() {
        let palette = MarkdownPalette::from_tokens(&Tokens::default());

        assert_eq!(
            MarkdownColors::resolve(&palette, "no-such-slot"),
            palette.text
        );
        assert_eq!(MarkdownColors::resolve(&palette, ""), palette.text);
    }

    #[test]
    fn an_item_defaults_to_nothing_drawn() {
        let item = MdItem::default();

        assert_eq!(item.text, "");
        assert_eq!(item.font_size, 0.0);
        assert!(!item.filled);
        assert!(!item.rule);
    }

    #[test]
    fn the_weights_the_engine_emits_are_the_three_the_design_uses() {
        assert_eq!(weight(400), font::Weight::Normal);
        assert_eq!(weight(600), font::Weight::Semibold);
        assert_eq!(weight(700), font::Weight::Bold);
    }
}
