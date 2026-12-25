// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The rows of a document's display list and the palette-slot resolver that
//! colours them.
//!
//! [`crate::graphics::widgets::markdown::markdown_view`] draws a document with
//! iced's markdown widget and does not use these rows; they are for callers
//! rendering a display list of their own.
//!
//! iced lays a widget out where its container puts it, so a row draws at the
//! origin of the cell it is given and keeps its `x`/`y` only for callers that
//! mirror a display list. [`MdText`] lets its glyphs size it, supports no-wrap
//! via [`Wrapping::None`], and centres the glyphs in the cell's height.
//! [`MdText`] and [`MdRect`] are a run of glyphs in one style and a rounded box
//! filled or outlined; [`MdLink`] takes a link's press and reveals its rule.

use iced::advanced::text::Wrapping;
use iced::border::Radius;
use iced::widget::{container, mouse_area, rule, space, text};
use iced::{
    Background, Border, Color, Element, Font, Length, Pixels, Theme, alignment, font, mouse,
    padding,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::markdown::markdown_types::MarkdownPalette;

/// The link rule's thickness.
const RULE_THICKNESS: f32 = 1.0;

/// The palette slot a run or box takes its colour from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkdownColor {
    Heading,
    Link,
    CodeText,
    CodeBackground,
    CodeBlockText,
    CodeBlockBackground,
    QuoteText,
    QuoteBar,
    TableBorder,
    TableHeadText,
    TableHeadBackground,
    Rule,
    Strike,
    Marker,
    Placeholder,
    DetailsHead,
    DetailsHeadHover,
    DetailsHeadActive,
    DetailsMarker,
    #[default]
    Text,
}

/// One item of a document's display list, in paint order.
///
/// Nothing here is animated or resolved: a row names the palette slot it takes
/// its colour from, and [`MarkdownColors::resolve`] turns the slot into a colour,
/// so a theme change repaints a document instead of rebuilding it.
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
    /// A CSS weight: 400 for the body, 600 for a heading and 700 for a bold run.
    pub font_weight: i32,
    pub font_italic: bool,
    /// Set with the code face rather than the body face.
    pub mono: bool,
    /// The palette slot this run takes its colour from.
    pub color: MarkdownColor,
    pub radius: f32,
    /// Whether a box is filled at all; some cells are outline only.
    pub filled: bool,
    /// A box's outline width, drawn inside it.
    pub border_width: f32,
    /// The palette slot the outline takes its colour from.
    pub border_color: MarkdownColor,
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

/// Resolves palette slots to colours.
pub struct MarkdownColors;

impl MarkdownColors {
    /// The colour `slot` resolves to in `palette`.
    pub fn resolve(palette: &MarkdownPalette, slot: MarkdownColor) -> Color {
        match slot {
            MarkdownColor::Heading => palette.heading,
            MarkdownColor::Link => palette.link,
            MarkdownColor::CodeText => palette.code_text,
            MarkdownColor::CodeBackground => palette.code_background,
            MarkdownColor::CodeBlockText => palette.code_block_text,
            MarkdownColor::CodeBlockBackground => palette.code_block_background,
            MarkdownColor::QuoteText => palette.quote_text,
            MarkdownColor::QuoteBar => palette.quote_bar,
            MarkdownColor::TableBorder => palette.table_border,
            MarkdownColor::TableHeadText => palette.table_head_text,
            MarkdownColor::TableHeadBackground => palette.table_head_background,
            MarkdownColor::Rule => palette.rule,
            MarkdownColor::Strike => palette.strike,
            MarkdownColor::Marker => palette.marker,
            MarkdownColor::Placeholder => palette.placeholder,
            MarkdownColor::DetailsHead => palette.details_head,
            MarkdownColor::DetailsHeadHover => palette.details_head_hover,
            MarkdownColor::DetailsHeadActive => palette.details_head_active,
            MarkdownColor::DetailsMarker => palette.details_marker,
            MarkdownColor::Text => palette.text,
        }
    }
}

/// A run of glyphs in one style.
///
/// The text is the line already broken and is told not to break it again.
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
            // The view resolves the item's color role against its palette and passes the
            // result here.
            text_color: Color::BLACK,
            family: tokens.body_font(),
            mono_family: tokens.mono_font(),
        }
    }

    /// The text colour.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = color;
        self
    }

    /// The face a `mono` run does not use.
    pub fn family(mut self, family: Font) -> Self {
        self.family = family;
        self
    }

    /// The face a `mono` run uses.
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
            .wrapping(Wrapping::None)
            .align_x(alignment::Horizontal::Left)
            .align_y(alignment::Vertical::Center)
            .into()
    }
}

/// A rounded box, filled or outlined.
///
/// Unlike a text row this one has no content to take a size from, so it keeps the
/// box it was given.
pub struct MdRect<'a> {
    item: MdItem<'a>,
    fill: Color,
    outline: Color,
}

impl<'a> MdRect<'a> {
    /// `fill` and `outline` default to transparent: a box that is neither filled
    /// nor outlined is a clip, not a paint.
    pub fn new(item: MdItem<'a>) -> Self {
        Self {
            item,
            fill: Color::TRANSPARENT,
            outline: Color::TRANSPARENT,
        }
    }

    /// The colour a `filled` box paints with.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = fill;
        self
    }

    /// The colour of `border_width`, drawn inside the box.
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

/// The transparent box that takes a link's press and reveals its rule.
///
/// One link is drawn as several boxes sharing a `link_id`; the caller passes the
/// `hovered_id` of the link the pointer is inside and is told when the pointer
/// enters or leaves this box.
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
            // The view that draws a document passes its palette's link colour.
            link_color: Color::BLACK,
            hovered_id: "",
            on_hover_changed: None,
            on_link_clicked: None,
        }
    }

    /// The rule's colour.
    pub fn link_color(mut self, color: Color) -> Self {
        self.link_color = color;
        self
    }

    /// The id of the link the pointer is inside; empty draws no rule.
    pub fn hovered_id(mut self, hovered_id: &'a str) -> Self {
        self.hovered_id = hovered_id;
        self
    }

    /// The pointer entered or left this link.
    pub fn on_hover_changed(mut self, on_hover_changed: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_hover_changed = Some(Box::new(on_hover_changed));
        self
    }

    /// The press, with the message the caller built from the URL.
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

/// A CSS font weight, rounded to the nearest face iced names.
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
    use super::{MarkdownColor, MarkdownColors, MdItem, weight};
    use crate::graphics::theme::Tokens;
    use crate::graphics::widgets::markdown::markdown_types::MarkdownPalette;
    use iced::font;

    #[test]
    fn a_palette_slot_takes_its_colour() {
        let palette = MarkdownPalette::from_tokens(&Tokens::default());

        assert_eq!(
            MarkdownColors::resolve(&palette, MarkdownColor::DetailsHead),
            palette.details_head
        );
        assert_eq!(
            MarkdownColors::resolve(&palette, MarkdownColor::Link),
            palette.link
        );
        assert_eq!(
            MarkdownColors::resolve(&palette, MarkdownColor::Text),
            palette.text
        );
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
    fn the_weights_the_design_uses_map_to_iced_faces() {
        assert_eq!(weight(400), font::Weight::Normal);
        assert_eq!(weight(600), font::Weight::Semibold);
        assert_eq!(weight(700), font::Weight::Bold);
    }
}
