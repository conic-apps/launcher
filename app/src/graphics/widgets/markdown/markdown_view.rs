// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Draws a parsed markdown document.
//!
//! `iced::widget::markdown` parses a document into an item tree and lays it out,
//! so this module owns the palette and GitHub's `.markdown-body` type sizes and
//! margins. `<details>` sections, which iced's parser drops as raw HTML, are
//! split out of the source by [`MarkdownDocument`].
//!
//! Limitations: a table keeps iced's own separators and cannot restyle its cells
//! from outside the widget; summary-row reveal animations are not implemented;
//! and iced lays a document out at whatever width it is given, so the caller's
//! `scrollable` measures it.
//!
//! A click is the returned [`Element`]'s own [`MarkdownMessage`], so links and
//! sections are wired by mapping it:
//!
//! ```ignore
//! MarkdownView::new(tokens, &document)
//!     .view()
//!     .map(|message| match message {
//!         MarkdownMessage::Link(url) => Message::OpenLink(url),
//!         MarkdownMessage::SectionToggled(index) => Message::ToggleSection(index),
//!     })
//! ```

use std::collections::{HashMap, HashSet};

use iced::border::Radius;
use iced::widget::button;
use iced::widget::markdown;
use iced::widget::text::LineHeight;
use iced::widget::{canvas, column, container, image, mouse_area, rich_text, row, rule, text};
use iced::{
    Background, Border, Color, ContentFit, Element, Font, Length, Padding, Pixels, Point,
    Rectangle, Shadow, Theme, alignment, font, mouse, padding,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::markdown::markdown_types::MarkdownPalette;
use crate::graphics::widgets::{Loading, ScrollViewHorizontal};

/// The body size GitHub's stylesheet assumes.
const FONT_SIZE: f32 = 14.0;

/// The body line height.
const LINE_HEIGHT: f32 = 1.6;

/// Heading line height, tighter than the body's.
const HEADING_LINE_HEIGHT: f32 = 1.25;

/// Code line height.
const CODE_LINE_HEIGHT: f32 = 1.45;

/// A fenced block is set smaller than the body.
const CODE_SCALE: f32 = 0.85;

/// Heading sizes as factors of the body size.
const HEADING_SCALES: [f32; 6] = [2.0, 1.5, 1.25, 1.0, 0.83, 0.67];

/// Padding under `h1` and `h2`, relative to their own size, and the rule's
/// thickness.
const HEADING_RULE_PADDING: f32 = 0.3;
const HEADING_RULE_WIDTH: f32 = 1.0;

/// The vertical gap between blocks. One uniform gap gives the document its
/// vertical rhythm.
const BLOCK_SPACING: f32 = 16.0;

/// The horizontal rule's margin; the extra over [`BLOCK_SPACING`] is its own
/// padding.
const RULE_MARGIN: f32 = 24.0;

/// The horizontal rule's thickness.
const RULE_THICKNESS: f32 = 3.5;

/// The marker's column width, then the gap to the content.
const LIST_INDENT: f32 = 28.0;
const LIST_MARKER_GAP: f32 = 7.0;

/// The gap between list items.
const LIST_ITEM_SPACING: f32 = 3.5;

/// The task box's size, radius and hairline.
const TASK_MARKER_SIZE: f32 = 13.0;
const TASK_MARKER_RADIUS: f32 = 3.0;
const TASK_MARKER_BORDER: f32 = 1.0;

/// The quote bar width and horizontal padding.
const QUOTE_BAR_WIDTH: f32 = 3.5;
const QUOTE_PADDING_X: f32 = 14.0;

/// Fenced code block padding and radius.
const CODE_BLOCK_PADDING: f32 = 16.0;
const CODE_BLOCK_RADIUS: f32 = 8.0;

/// Inline code radius and padding as fractions of the chip's own size.
const CODE_RADIUS: f32 = 6.0;
const CODE_PADDING_X: f32 = 4.8;
const CODE_PADDING_Y: f32 = 2.4;

/// Image radius, which also pads a placeholder so it does not sit on the text.
const IMAGE_RADIUS: f32 = 8.0;
const IMAGE_LOADING_SPINNER: f32 = 20.0;
const IMAGE_LOADING_STROKE: f32 = 4.0;
const IMAGE_LOADING_GAP: f32 = 8.0;
const IMAGE_LOADING_PADDING: f32 = 12.0;

/// A section row is sized like a launcher settings row rather than a GitHub
/// summary.
const DETAILS_HEAD_SIZE: f32 = 13.0;

/// The details header's horizontal and vertical padding.
const DETAILS_HEAD_PADDING_X: f32 = 14.0;
const DETAILS_HEAD_PADDING_Y: f32 = 10.0;

/// The details header's corner radius.
const DETAILS_HEAD_RADIUS: f32 = 8.0;

/// The details marker's size and gap.
const DETAILS_MARKER_SIZE: f32 = 17.0;
const DETAILS_MARKER_GAP: f32 = 8.0;

/// The body of an open section is indented by this much and loses it from its
/// width.
const DETAILS_CONTENT_INSET: f32 = 14.0;

/// The space between a section row and the content it reveals.
const DETAILS_GAP: f32 = 8.0;

/// The width the markers are laid out in: [`LIST_INDENT`] less the gap that
/// separates them from the content.
const MARKER_COLUMN: f32 = LIST_INDENT - LIST_MARKER_GAP;

/// A parsed document, drawn in the design system's type and colors.
///
/// The document is borrowed rather than owned: parsing is the expensive part, and
/// a theme change has to be a repaint rather than a re-parse. A caller parses its
/// source once with [`MarkdownDocument::parse`] and keeps the result.
pub struct MarkdownView<'a> {
    document: &'a MarkdownDocument,
    sections_open: Option<&'a [bool]>,
    tokens: Tokens,
    palette: MarkdownPalette,
    family: Font,
    mono_family: Font,
    images: Option<&'a HashMap<markdown::Uri, image::Handle>>,
    loading_images: Option<&'a HashSet<markdown::Uri>>,
}

impl<'a> MarkdownView<'a> {
    pub fn new(tokens: Tokens, document: &'a MarkdownDocument) -> Self {
        Self {
            document,
            // The caller owns open state, so a re-layout keeps it.
            sections_open: None,
            tokens,
            // Every slot is bound from the theme; a view that did not would draw
            // the stylesheet's grey defaults in a dark window.
            palette: MarkdownPalette::from_tokens(&tokens),
            family: tokens.body_font(),
            mono_family: tokens.mono_font(),
            images: None,
            loading_images: None,
        }
    }

    /// Open state index-aligned with the document's sections. `None` keeps the
    /// `<details open>` each section was written with.
    pub fn sections_open(mut self, sections_open: &'a [bool]) -> Self {
        self.sections_open = Some(sections_open);
        self
    }

    /// The document palette.
    pub fn palette(mut self, palette: MarkdownPalette) -> Self {
        self.palette = palette;
        self
    }

    /// The body face. Defaults to the theme's embedded body face.
    pub fn family(mut self, family: Font) -> Self {
        self.family = family;
        self
    }

    /// The code face.
    pub fn mono_family(mut self, mono_family: Font) -> Self {
        self.mono_family = mono_family;
        self
    }

    /// The bitmaps the document's images draw, keyed by the URL each item carries.
    /// A URL that is not here draws a spinner while in `loading_images`, or the
    /// item's alt text once loading settles without a bitmap.
    pub fn images(mut self, images: &'a HashMap<markdown::Uri, image::Handle>) -> Self {
        self.images = Some(images);
        self
    }

    /// URLs currently being fetched, which render a loading spinner until resolved.
    pub fn loading_images(mut self, loading_images: &'a HashSet<markdown::Uri>) -> Self {
        self.loading_images = Some(loading_images);
        self
    }

    /// The document as an [`Element`] that reports the link or the section row
    /// that was clicked.
    pub fn view<Renderer>(&self) -> Element<'a, MarkdownMessage, Theme, Renderer>
    where
        Renderer: iced::advanced::text::Renderer<Font = Font>
            + iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::graphics::geometry::Renderer
            + 'a,
    {
        let settings = self.settings();
        let viewer = PaletteViewer {
            tokens: self.tokens,
            palette: self.palette,
            settings,
            images: self.images,
            loading_images: self.loading_images,
        };

        let mut blocks: Vec<Element<'a, MarkdownMessage, Theme, Renderer>> = Vec::new();

        self.parts(&viewer, settings, &self.document.parts, &mut blocks);

        // Body text takes the palette's `text` slot; every other item either
        // inherits it or overrides it where its own slot differs.
        let text_color = self.palette.text;

        container(column(blocks).width(Length::Fill).spacing(settings.spacing))
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(text_color),
                ..container::Style::default()
            })
            .into()
    }

    /// Appends one run's elements, in document order.
    fn parts<Renderer>(
        &self,
        viewer: &PaletteViewer<'a>,
        settings: markdown::Settings,
        parts: &'a [Part],
        blocks: &mut Vec<Element<'a, MarkdownMessage, Theme, Renderer>>,
    ) where
        Renderer: iced::advanced::text::Renderer<Font = Font>
            + iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::graphics::geometry::Renderer
            + 'a,
    {
        for part in parts {
            match part {
                Part::Blocks(items) => {
                    for (index, item) in items.iter().enumerate() {
                        blocks.push(markdown::item(viewer, settings, item, index));
                    }
                }
                Part::Section {
                    id,
                    summary,
                    content,
                    open,
                } => {
                    let open = self
                        .sections_open
                        .and_then(|open| open.get(*id))
                        .copied()
                        .unwrap_or(*open);

                    blocks.push(self.section(viewer, settings, summary, content, open, *id));
                }
            }
        }
    }

    /// A `<details>`: its summary row, then the runs it hides while closed.
    fn section<Renderer>(
        &self,
        viewer: &PaletteViewer<'a>,
        settings: markdown::Settings,
        summary: &'a [markdown::Item],
        content: &'a [Part],
        open: bool,
        id: usize,
    ) -> Element<'a, MarkdownMessage, Theme, Renderer>
    where
        Renderer: iced::advanced::text::Renderer<Font = Font>
            + iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::graphics::geometry::Renderer
            + 'a,
    {
        let row = md_section_row(viewer, self.palette, settings, summary, open, id);

        let mut section = column([row]).spacing(DETAILS_GAP);

        if open {
            let mut hidden = Vec::new();
            self.parts(viewer, settings, content, &mut hidden);

            section = section.push(
                container(column(hidden).width(Length::Fill).spacing(settings.spacing))
                    .width(Length::Fill)
                    .padding(padding::left(DETAILS_CONTENT_INSET)),
            );
        }

        section.into()
    }

    fn settings(&self) -> markdown::Settings {
        let scale = |factor: f32| Pixels(FONT_SIZE * factor);

        markdown::Settings {
            text_size: Pixels(FONT_SIZE),
            h1_size: scale(HEADING_SCALES[0]),
            h2_size: scale(HEADING_SCALES[1]),
            h3_size: scale(HEADING_SCALES[2]),
            h4_size: scale(HEADING_SCALES[3]),
            h5_size: scale(HEADING_SCALES[4]),
            h6_size: scale(HEADING_SCALES[5]),
            code_size: scale(CODE_SCALE),
            spacing: Pixels(BLOCK_SPACING),
            style: markdown::Style {
                font: self.family,
                inline_code_highlight: markdown::Highlight {
                    background: Background::Color(self.palette.code_background),
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: Radius::from(CODE_RADIUS),
                    },
                },
                inline_code_padding: Padding {
                    top: CODE_PADDING_Y,
                    right: CODE_PADDING_X,
                    bottom: CODE_PADDING_Y,
                    left: CODE_PADDING_X,
                },
                inline_code_color: self.palette.code_text,
                inline_code_font: self.mono_family,
                code_block_font: self.mono_family,
                // A hovered link's 1px rule, per line, in this color: iced's rich
                // text draws it.
                link_color: self.palette.link,
            },
        }
    }
}

/// What a document's element reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownMessage {
    /// A link was clicked, with its URL.
    Link(markdown::Uri),
    /// A `<details>` row was pressed, with the id of its section.
    SectionToggled(usize),
}

/// A click is the caller's message, so a link's message is its URL.
fn link(url: markdown::Uri) -> MarkdownMessage {
    MarkdownMessage::Link(url)
}

/// A parsed document, split into the runs a view stacks.
///
/// The split exists because iced's parser drops raw HTML, and a `<details>` is
/// exactly that: without it a section's summary would vanish and its content would
/// read as ordinary prose. A `<details>` written without a `<summary>` is not a
/// control, so it stays prose.
///
/// Parsing happens once, here, rather than in a `view`: a theme change repaints,
/// it does not re-parse.
#[derive(Debug, Default)]
pub struct MarkdownDocument {
    parts: Vec<Part>,
}

impl MarkdownDocument {
    pub fn parse(source: &str) -> Self {
        let mut parts = split(source);
        let mut next = 0;
        number(&mut parts, &mut next);

        Self { parts }
    }

    /// How many `<details>` sections the document has.
    pub fn section_count(&self) -> usize {
        fn count(parts: &[Part]) -> usize {
            parts
                .iter()
                .map(|part| match part {
                    Part::Blocks(_) => 0,
                    Part::Section { content, .. } => 1 + count(content),
                })
                .sum()
        }
        count(&self.parts)
    }

    /// The URLs of the images the document embeds, in document order, deduped.
    pub fn image_urls(&self) -> Vec<String> {
        fn collect_items(items: &[markdown::Item], out: &mut Vec<String>) {
            for item in items {
                match item {
                    markdown::Item::Image { url, .. } => {
                        if !url.is_empty() && !out.contains(url) {
                            out.push(url.clone());
                        }
                    }
                    markdown::Item::Quote(items) => collect_items(items, out),
                    markdown::Item::List { bullets, .. } => {
                        for bullet in bullets {
                            match bullet {
                                markdown::Bullet::Point { items }
                                | markdown::Bullet::Task { items, .. } => collect_items(items, out),
                            }
                        }
                    }
                    markdown::Item::Table { columns, .. } => {
                        for column in columns {
                            collect_items(&column.header, out);
                        }
                    }
                    _ => {}
                }
            }
        }
        fn collect_parts(parts: &[Part], out: &mut Vec<String>) {
            for part in parts {
                match part {
                    Part::Blocks(items) => collect_items(items, out),
                    Part::Section {
                        summary, content, ..
                    } => {
                        collect_items(summary, out);
                        collect_parts(content, out);
                    }
                }
            }
        }
        let mut out = Vec::new();
        collect_parts(&self.parts, &mut out);
        out
    }

    /// The initial open state of every section, in id order: `<details open>`
    /// starts open and a bare `<details>` starts closed.
    pub fn default_sections(&self) -> Vec<bool> {
        fn collect(parts: &[Part], out: &mut Vec<bool>) {
            for part in parts {
                if let Part::Section {
                    id, content, open, ..
                } = part
                {
                    if out.len() <= *id {
                        out.resize(*id + 1, false);
                    }
                    out[*id] = *open;
                    collect(content, out);
                }
            }
        }
        let mut out = Vec::new();
        collect(&self.parts, &mut out);
        out
    }
}

/// Gives every section its id, in the order a reader meets them: a section's own
/// id comes before the ids of the sections nested in it.
fn number(parts: &mut [Part], next: &mut usize) {
    for part in parts {
        if let Part::Section { id, content, .. } = part {
            *id = *next;
            *next += 1;

            number(content, next);
        }
    }
}

/// One run of a document: prose, or a section the reader can open.
#[derive(Debug)]
enum Part {
    Blocks(Vec<markdown::Item>),
    Section {
        /// The section's position among the document's sections, so a caller's
        /// open/closed list stays aligned whatever is drawn.
        id: usize,
        /// The `<summary>`'s text, as parsed markdown; never empty.
        summary: Vec<markdown::Item>,
        content: Vec<Part>,
        /// `<details open>`.
        open: bool,
    },
}

const DETAILS_OPEN: &str = "<details";
const DETAILS_CLOSE: &str = "</details>";
const SUMMARY_OPEN: &str = "<summary";
const SUMMARY_CLOSE: &str = "</summary>";

/// Splits `source` at its `<details>` regions, recursively: a section inside a
/// section is a control of its own, and its content is split the same way.
///
/// The split has to happen here rather than in the parser, because iced's parser
/// drops raw HTML: left alone, a section's summary would vanish and its content
/// would be swallowed by the tag that hides it.
fn split(source: &str) -> Vec<Part> {
    // Tags are case-insensitive, and `source`'s own indices are unchanged by an
    // ASCII lowering, so one lowered copy is all the search needs.
    let tags = source.to_ascii_lowercase();
    let mut parts = Vec::new();
    let mut cursor = 0;

    while let Some(start) = tags[cursor..].find(DETAILS_OPEN).map(|at| cursor + at) {
        let Some(tag_end) = tags[start..].find('>').map(|at| start + at) else {
            break;
        };
        let Some(close) = matching_close(&tags, tag_end + 1) else {
            break;
        };

        push_blocks(&mut parts, &source[cursor..start]);

        let open = tags[start..tag_end].contains(" open");
        parts.push(parse_section(&source[tag_end + 1..close], open));

        cursor = close + DETAILS_CLOSE.len();
    }

    push_blocks(&mut parts, &source[cursor..]);
    parts
}

/// The `</details>` that closes the tag whose body starts at `from`, counting the
/// `<details>` opened inside it — otherwise the first nested section would end its
/// parent.
fn matching_close(tags: &str, from: usize) -> Option<usize> {
    let mut depth = 1;
    let mut cursor = from;

    while depth > 0 {
        let close = tags[cursor..].find(DETAILS_CLOSE).map(|at| cursor + at)?;
        let open = tags[cursor..]
            .find(DETAILS_OPEN)
            .map(|at| cursor + at)
            .filter(|open| *open < close);

        match open {
            Some(open) => {
                depth += 1;
                cursor = open + DETAILS_OPEN.len();
            }
            None => {
                depth -= 1;

                if depth == 0 {
                    return Some(close);
                }

                cursor = close + DETAILS_CLOSE.len();
            }
        }
    }

    None
}

fn push_blocks(parts: &mut Vec<Part>, source: &str) {
    if source.trim().is_empty() {
        return;
    }

    parts.push(Part::Blocks(markdown::parse(source).collect()));
}

/// The inside of one `<details>`: its summary, then what it hides.
fn parse_section(body: &str, open: bool) -> Part {
    let tags = body.to_ascii_lowercase();

    let Some(summary_at) = tags.find(SUMMARY_OPEN) else {
        return Part::Blocks(markdown::parse(body).collect());
    };
    let Some(title_start) = tags[summary_at..].find('>').map(|end| summary_at + end + 1) else {
        return Part::Blocks(markdown::parse(body).collect());
    };
    let Some(title_end) = tags[title_start..]
        .find(SUMMARY_CLOSE)
        .map(|end| title_start + end)
    else {
        return Part::Blocks(markdown::parse(body).collect());
    };

    let summary: Vec<markdown::Item> =
        markdown::parse(body[title_start..title_end].trim()).collect();

    let hidden = &body[title_end + SUMMARY_CLOSE.len()..];

    if summary.is_empty() {
        // A row with nothing written on it is not a control.
        let mut blocks: Vec<markdown::Item> = markdown::parse(&body[..summary_at]).collect();
        blocks.extend(markdown::parse(hidden));

        return Part::Blocks(blocks);
    }

    // Whatever sits before and after the summary is the section's body: joined back
    // into one source, so a list spanning the two is not broken in half.
    let content = split(&[&body[..summary_at], hidden].concat());

    Part::Section {
        id: 0,
        summary,
        content,
        open,
    }
}

/// A bitmap, clipped to its radius and drawn undistorted in its box, taking the
/// press when the image is itself a link. A URL no bitmap backs draws its alt text
/// instead, which is what a browser does and what the palette's `placeholder`
/// slot is for.
fn md_image<'a, Renderer>(
    tokens: Tokens,
    palette: MarkdownPalette,
    images: Option<&'a HashMap<markdown::Uri, image::Handle>>,
    loading_images: Option<&'a HashSet<markdown::Uri>>,
    settings: markdown::Settings,
    url: &'a markdown::Uri,
    alt: &markdown::Text,
) -> Element<'a, MarkdownMessage, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Font = Font>
        + iced::advanced::image::Renderer<Handle = image::Handle>
        + iced::advanced::graphics::geometry::Renderer
        + 'a,
{
    let Some(handle) = images.and_then(|images| images.get(url)).cloned() else {
        if loading_images.is_some_and(|loading| loading.contains(url)) {
            let bg = palette.code_background;

            return container(
                Loading::new(tokens)
                    .size(IMAGE_LOADING_SPINNER)
                    .stroke_width(IMAGE_LOADING_STROKE)
                    .gap(IMAGE_LOADING_GAP),
            )
            .padding(IMAGE_LOADING_PADDING)
            .style(move |_| container::Style {
                background: Some(Background::Color(bg)),
                border: Border {
                    radius: IMAGE_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into();
        }

        let color = palette.placeholder;

        return container(
            rich_text(alt.spans(settings.style))
                .size(settings.text_size)
                .on_link_click(link),
        )
        .padding(IMAGE_RADIUS)
        .style(move |_| container::Style {
            text_color: Some(color),
            ..container::Style::default()
        })
        .into();
    };

    let picture = image(handle)
        .content_fit(ContentFit::Contain)
        .border_radius(IMAGE_RADIUS);

    // A linked image takes the press like any other link, but reveals no rule:
    // a text decoration does not reach a replaced element.
    match enclosing_link(alt, settings.style) {
        Some(target) => mouse_area(picture)
            .interaction(mouse::Interaction::Pointer)
            .on_press(MarkdownMessage::Link(target))
            .into(),
        None => picture.into(),
    }
}

/// A `<details>` summary row: the disclosure marker, the summary, and the press
/// that opens the section. Its fill is the three settings-row surfaces by status.
fn md_section_row<'a, Renderer>(
    viewer: &PaletteViewer<'a>,
    palette: MarkdownPalette,
    settings: markdown::Settings,
    summary: &'a [markdown::Item],
    open: bool,
    id: usize,
) -> Element<'a, MarkdownMessage, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Font = Font>
        + iced::advanced::image::Renderer<Handle = image::Handle>
        + iced::advanced::graphics::geometry::Renderer
        + 'a,
{
    let head = markdown::Settings {
        text_size: Pixels(DETAILS_HEAD_SIZE),
        spacing: Pixels(LIST_ITEM_SPACING),
        ..settings
    };

    let chevron = canvas(Chevron {
        color: palette.details_marker,
        open,
    })
    .width(DETAILS_MARKER_SIZE)
    .height(DETAILS_MARKER_SIZE);

    button(
        row![chevron, markdown::items(viewer, head, summary)]
            .spacing(DETAILS_MARKER_GAP)
            .align_y(alignment::Vertical::Center),
    )
    .width(Length::Fill)
    .padding([DETAILS_HEAD_PADDING_Y, DETAILS_HEAD_PADDING_X])
    .on_press(MarkdownMessage::SectionToggled(id))
    .style(move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Pressed => palette.details_head_active,
            button::Status::Hovered => palette.details_head_hover,
            _ => palette.details_head,
        })),
        text_color: palette.text,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(DETAILS_HEAD_RADIUS),
        },
        shadow: Shadow::default(),
        snap: true,
    })
    .into()
}

/// The link an image sits inside, which `Item::Image` does not carry: the parser
/// marks the alt text's spans instead, so `[![alt](img)](url)` leaves its URL
/// there and a plain image leaves none.
fn enclosing_link(alt: &markdown::Text, style: markdown::Style) -> Option<markdown::Uri> {
    alt.spans(style).iter().find_map(|span| span.link.clone())
}

/// The per-item rendering [`MarkdownView`] asks for. iced's own viewer takes its
/// colors from the iced theme; this one takes them from the palette the view was
/// given, and its geometry from the values above.
struct PaletteViewer<'a> {
    tokens: Tokens,
    palette: MarkdownPalette,
    settings: markdown::Settings,
    images: Option<&'a HashMap<markdown::Uri, image::Handle>>,
    loading_images: Option<&'a HashSet<markdown::Uri>>,
}

impl<'a> PaletteViewer<'a> {
    /// A list marker: the bullet or the number, right-aligned in the marker
    /// column the way a user agent places it.
    fn marker<'b, Renderer>(
        &self,
        number: Option<u64>,
    ) -> Element<'b, MarkdownMessage, Theme, Renderer>
    where
        Renderer: iced::advanced::text::Renderer<Font = Font> + 'b,
    {
        let label = match number {
            Some(number) => format!("{number}."),
            None => "\u{2022}".to_owned(),
        };

        text(label)
            .size(Pixels(FONT_SIZE))
            .line_height(LineHeight::Relative(LINE_HEIGHT))
            .color(self.palette.marker)
            .into()
    }

    /// A task item's box. Drawn rather than given to `iced::widget::checkbox`,
    /// which fills the box it checks with the same color it ticks in instead of
    /// drawing an outline with the tick inside it.
    fn task_marker<'b, Renderer>(&self, done: bool) -> Element<'b, MarkdownMessage, Theme, Renderer>
    where
        Renderer: iced::advanced::text::Renderer<Font = Font> + 'b,
    {
        let color = self.palette.marker;
        let tick = if done { "\u{2713}" } else { "" };

        container(
            text(tick)
                .size(Pixels(TASK_MARKER_SIZE * 0.9))
                .font(Font {
                    weight: font::Weight::Bold,
                    ..self.settings.style.font
                })
                .color(color),
        )
        .width(TASK_MARKER_SIZE)
        .height(TASK_MARKER_SIZE)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            border: Border {
                color,
                width: TASK_MARKER_BORDER,
                radius: Radius::from(TASK_MARKER_RADIUS),
            },
            ..container::Style::default()
        })
        .into()
    }

    /// One list item: its marker in a fixed column, then its blocks.
    fn item<'b, Renderer>(
        &self,
        number: Option<u64>,
        done: Option<bool>,
        items: &'b [markdown::Item],
    ) -> Element<'b, MarkdownMessage, Theme, Renderer>
    where
        Renderer: iced::advanced::text::Renderer<Font = Font>
            + iced::advanced::image::Renderer<Handle = image::Handle>
            + iced::advanced::graphics::geometry::Renderer
            + 'b,
        'a: 'b,
    {
        let marker = match done {
            Some(done) => self.task_marker(done),
            None => self.marker(number),
        };

        // A list's own blocks are tight: the gap between them is the item
        // spacing, not the document's paragraph margin.
        let settings = markdown::Settings {
            spacing: Pixels(LIST_ITEM_SPACING),
            ..self.settings
        };

        row![
            container(marker)
                .width(MARKER_COLUMN)
                .align_x(alignment::Horizontal::Right),
            markdown::items(self, settings, items),
        ]
        .spacing(LIST_MARKER_GAP)
        .into()
    }
}

impl<'a, Renderer> markdown::Viewer<'a, MarkdownMessage, Theme, Renderer> for PaletteViewer<'a>
where
    Renderer: iced::advanced::text::Renderer<Font = Font>
        + iced::advanced::image::Renderer<Handle = image::Handle>
        + iced::advanced::graphics::geometry::Renderer
        + 'a,
{
    fn on_link_click(url: markdown::Uri) -> MarkdownMessage {
        link(url)
    }

    fn paragraph(
        &self,
        settings: markdown::Settings,
        text: &markdown::Text,
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        rich_text(text.spans(settings.style))
            .size(settings.text_size)
            .line_height(LineHeight::Relative(LINE_HEIGHT))
            .on_link_click(link)
            .into()
    }

    fn heading(
        &self,
        settings: markdown::Settings,
        level: &'a markdown::HeadingLevel,
        text: &markdown::Text,
        _index: usize,
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        let size = match level {
            markdown::HeadingLevel::H1 => settings.h1_size,
            markdown::HeadingLevel::H2 => settings.h2_size,
            markdown::HeadingLevel::H3 => settings.h3_size,
            markdown::HeadingLevel::H4 => settings.h4_size,
            markdown::HeadingLevel::H5 => settings.h5_size,
            markdown::HeadingLevel::H6 => settings.h6_size,
        };

        // A heading is semibold and inherits everything else from the body face.
        let style = markdown::Style {
            font: Font {
                weight: font::Weight::Semibold,
                ..settings.style.font
            },
            ..settings.style
        };

        let color = self.palette.heading;
        let body = container(
            rich_text(text.spans(style))
                .size(size)
                .line_height(LineHeight::Relative(HEADING_LINE_HEIGHT))
                .on_link_click(link),
        )
        .style(move |_| container::Style {
            text_color: Some(color),
            ..container::Style::default()
        });

        // Only `h1` and `h2` carry a rule below them.
        let rule_color = self.palette.rule;
        match level {
            markdown::HeadingLevel::H1 | markdown::HeadingLevel::H2 => column![
                container(body).padding(padding::bottom(Pixels(size.0 * HEADING_RULE_PADDING))),
                rule::horizontal(HEADING_RULE_WIDTH).style(move |_| rule::Style {
                    color: rule_color,
                    radius: Radius::from(0.0),
                    fill_mode: rule::FillMode::Full,
                    snap: true,
                }),
            ]
            .into(),
            _ => body.into(),
        }
    }

    fn code_block(
        &self,
        settings: markdown::Settings,
        _language: Option<&'a str>,
        _code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        // A fenced block is monospaced throughout, and its runs take the palette's
        // code-block text rather than the body color.
        let style = markdown::Style {
            font: settings.style.code_block_font,
            ..settings.style
        };

        let tokens = self.tokens;
        let content = column(lines.iter().map(|line| {
            rich_text(line.spans(style))
                .size(settings.code_size)
                .line_height(LineHeight::Relative(CODE_LINE_HEIGHT))
                .on_link_click(link)
                .into()
        }));

        let background = self.palette.code_block_background;
        let text_color = self.palette.code_block_text;

        container(ScrollViewHorizontal::new(tokens, content).view())
            .width(Length::Fill)
            .padding(CODE_BLOCK_PADDING)
            .style(move |_| container::Style {
                text_color: Some(text_color),
                background: Some(Background::Color(background)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius::from(CODE_BLOCK_RADIUS),
                },
                ..container::Style::default()
            })
            .into()
    }

    fn unordered_list(
        &self,
        _settings: markdown::Settings,
        bullets: &'a [markdown::Bullet],
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        let items = bullets.iter().map(|bullet| match bullet {
            markdown::Bullet::Point { items } => self.item(None, None, items),
            markdown::Bullet::Task { items, done } => self.item(None, Some(*done), items),
        });

        column(items)
            .width(Length::Fill)
            .spacing(LIST_ITEM_SPACING)
            .into()
    }

    fn ordered_list(
        &self,
        _settings: markdown::Settings,
        start: u64,
        bullets: &'a [markdown::Bullet],
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        let items = bullets.iter().enumerate().map(|(index, bullet)| {
            let number = Some(start + index as u64);

            match bullet {
                markdown::Bullet::Point { items } => self.item(number, None, items),
                markdown::Bullet::Task { items, done } => self.item(number, Some(*done), items),
            }
        });

        column(items)
            .width(Length::Fill)
            .spacing(LIST_ITEM_SPACING)
            .into()
    }

    fn quote(
        &self,
        settings: markdown::Settings,
        contents: &'a [markdown::Item],
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        let bar = self.palette.quote_bar;
        let text_color = self.palette.quote_text;

        row![
            rule::vertical(QUOTE_BAR_WIDTH).style(move |_| rule::Style {
                color: bar,
                radius: Radius::from(0.0),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),
            container(markdown::items(self, settings, contents)).style(move |_| {
                container::Style {
                    text_color: Some(text_color),
                    ..container::Style::default()
                }
            }),
        ]
        .spacing(QUOTE_PADDING_X)
        .into()
    }

    fn rule(&self, _settings: markdown::Settings) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        let color = self.palette.rule;

        container(
            rule::horizontal(RULE_THICKNESS).style(move |_| rule::Style {
                color,
                radius: Radius::from(0.0),
                fill_mode: rule::FillMode::Full,
                snap: true,
            }),
        )
        // The rule's margin is larger than a block's, and the column already
        // contributes [`BLOCK_SPACING`].
        .padding(padding::vertical((RULE_MARGIN - BLOCK_SPACING) / 2.0))
        .into()
    }

    fn image(
        &self,
        settings: markdown::Settings,
        url: &'a markdown::Uri,
        _title: &'a str,
        alt: &markdown::Text,
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        md_image(
            self.tokens,
            self.palette,
            self.images,
            self.loading_images,
            settings,
            url,
            alt,
        )
    }

    // A table keeps iced's own: `markdown::Row` hides its cells, so a cell cannot
    // be given a header surface or a border color from outside the widget. Its
    // separators come from the iced theme, which is the active flavor's.
    fn table(
        &self,
        settings: markdown::Settings,
        columns: &'a [markdown::Column],
        rows: &'a [markdown::Row],
    ) -> Element<'a, MarkdownMessage, Theme, Renderer> {
        markdown::table(self, settings, columns, rows)
    }
}

/// The disclosure marker: a filled chevron, a quarter turn clockwise while its
/// section is open. Drawn rather than typed because the body face has no
/// disclosure glyph.
struct Chevron {
    color: Color,
    open: bool,
}

impl<Message, Theme, Renderer> canvas::Program<Message, Theme, Renderer> for Chevron
where
    Renderer: iced::advanced::graphics::geometry::Renderer,
{
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<Renderer>> {
        // The chevron's path, as fractions of the marker's box.
        const PATH: [(f32, f32); 6] = [
            (0.36, 0.22),
            (0.66, 0.5),
            (0.36, 0.78),
            (0.26, 0.68),
            (0.46, 0.5),
            (0.26, 0.32),
        ];

        let (width, height) = (bounds.width, bounds.height);
        let angle = if self.open {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        };
        let (sin, cos) = angle.sin_cos();
        let turn = |(x, y): (f32, f32)| {
            let (x, y) = (width * x, height * y);
            let (x, y) = (x - width / 2.0, y - height / 2.0);

            Point::new(
                width / 2.0 + x * cos - y * sin,
                height / 2.0 + x * sin + y * cos,
            )
        };

        let path = canvas::Path::new(|builder| {
            let mut points = PATH.into_iter().map(turn);

            if let Some(first) = points.next() {
                builder.move_to(first);
            }

            for point in points {
                builder.line_to(point);
            }

            builder.close();
        });

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        frame.fill(&path, self.color);

        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::{MarkdownDocument, Part, markdown};
    use iced::Theme;

    fn parts(source: &str) -> Vec<Part> {
        MarkdownDocument::parse(source).parts
    }

    /// The text an item tree draws, so a test can name what a run contains
    /// without depending on how the parser split it into spans.
    fn text(items: &[markdown::Item]) -> String {
        let style = markdown::Style::from(&Theme::Dark);

        items
            .iter()
            .flat_map(|item| match item {
                markdown::Item::Paragraph(text) | markdown::Item::Heading(_, text) => text
                    .spans(style)
                    .iter()
                    .map(|span| span.text.to_string())
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            })
            .collect()
    }

    fn prose(part: &Part) -> String {
        match part {
            Part::Blocks(items) => text(items),
            Part::Section { .. } => panic!("prose was expected"),
        }
    }

    fn section(part: &Part) -> (&[markdown::Item], &[Part], bool) {
        match part {
            Part::Section {
                summary,
                content,
                open,
                ..
            } => (summary, content, *open),
            Part::Blocks(_) => panic!("a section was expected"),
        }
    }

    #[test]
    fn prose_without_a_section_is_one_run() {
        let parts = parts("# Title\n\nText.\n");

        assert_eq!(parts.len(), 1);
        assert_eq!(prose(&parts[0]), "TitleText.");
    }

    #[test]
    fn a_section_keeps_its_summary_and_the_blocks_it_hides() {
        let parts =
            parts("before\n<details>\n<summary>More</summary>\n\nhidden\n</details>\nafter\n");

        assert_eq!(parts.len(), 3);

        let (summary, content, open) = section(&parts[1]);
        assert_eq!(text(summary), "More");
        assert_eq!(prose(&content[0]), "hidden");
        assert!(!open);

        assert_eq!(prose(&parts[2]), "after");
    }

    #[test]
    fn an_open_details_starts_open() {
        let parts = parts("<details open>\n<summary>More</summary>\nhidden\n</details>\n");

        assert!(section(&parts[0]).2);
    }

    #[test]
    fn a_details_without_a_summary_is_prose() {
        let parts = parts("<details>\nhidden\n</details>\n");

        assert_eq!(parts.len(), 1);
        assert_eq!(prose(&parts[0]), "hidden");
    }

    #[test]
    fn tags_are_matched_whatever_their_case() {
        let parts = parts("<DETAILS>\n<SUMMARY>More</SUMMARY>\nhidden\n</DETAILS>\n");

        assert_eq!(text(section(&parts[0]).0), "More");
    }

    #[test]
    fn a_nested_section_is_a_control_inside_its_parent() {
        let parts = parts(
            "<details>\n<summary>Outer</summary>\n<details>\n<summary>Inner</summary>\ninner\n</details>\n</details>\n",
        );

        assert_eq!(parts.len(), 1);

        let (summary, content, _) = section(&parts[0]);
        assert_eq!(text(summary), "Outer");

        let (summary, content, _) = section(&content[0]);
        assert_eq!(text(summary), "Inner");
        assert_eq!(prose(&content[0]), "inner");
    }

    #[test]
    fn sections_are_numbered_in_the_order_a_reader_meets_them() {
        let parts = parts(
            "<details>\n<summary>One</summary>\n<details>\n<summary>Two</summary>\nx\n</details>\n</details>\n<details>\n<summary>Three</summary>\nx\n</details>\n",
        );

        let id = |part: &Part| match part {
            Part::Section { id, .. } => *id,
            Part::Blocks(_) => panic!("a section was expected"),
        };

        assert_eq!(id(&parts[0]), 0);
        assert_eq!(id(&section(&parts[0]).1[0]), 1);
        assert_eq!(id(&parts[1]), 2);
    }
}
