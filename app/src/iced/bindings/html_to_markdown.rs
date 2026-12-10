// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

// The two callers this exists for — news and content — have not landed their
// binding modules yet; until one of them does, nothing here has a caller.
#![allow(dead_code)]

//! A changelog body arrives as HTML and is drawn by `iced::widget::markdown`,
//! which parses CommonMark and drops raw HTML. [`reduce`] is the step between the
//! two: the tags the markdown renderer can express become markdown, everything
//! else is stripped to the text it wraps, and the entities are decoded.
//!
//! # What this stands in for
//!
//! `ui/components/markdown/parse/html.rs` was 974 lines of tag soup into the
//! Slint engine's own document model, reached with `comrak` and
//! `SourceFormat::Html`: headings, paragraphs, quotes, nested lists, tables with
//! their head and cells, `<details>`/`<summary>` as a control, images, `sup`/`sub`
//! and alignment, all handed to a renderer that laid the text out itself. That
//! engine went with `ui/components/markdown/`, which `MIGRATION.md` calls
//! *replaced* rather than ported, so the body now reaches iced's renderer as
//! markdown — and the HTML semantics the engine restored have to be re-expressed
//! in it, which is all this file does.
//!
//! # What the reduction does not keep
//!
//! Each item below is something the Slint engine drew and this one cannot, listed
//! rather than dropped silently. A changelog is written as headings, paragraphs,
//! lists and links, which is why the list is short — but it is the loss.
//!
//! * **Tables.** `tr`/`td`/`th` keep their text and lose their boxes: a row reads
//!   as one line of cells and no header row is marked. A markdown table is an
//!   extension `MarkdownDocument` does not enable.
//! * **`<details>`/`<summary>`.** Stripped to the text they wrap, so a summary and
//!   its content read as consecutive prose. The engine made them a toggle;
//!   `MarkdownDocument` would keep one (it splits on the tag before parsing), but
//!   this reduction runs first and the news body never carries one — `body.rs`:
//!   "A changelog has no `<details>` and no images".
//! * **Inline images.** `<img>` is dropped rather than written as `![alt](src)`:
//!   drawing it needs a fetched handle the news body has none of, and the `.slint`
//!   body skipped image items for the same reason.
//! * **Deep list nesting.** A list nested two levels deep keeps its indent; an
//!   item's own second paragraph, a code block inside it, or a third level's
//!   structure collapses into the item's one line.
//! * **Inline colour and font styles.** `style` and `<font>` are dropped. The
//!   Slint `Inline` carried no colour either, so nothing the ported view could
//!   draw is lost — recorded because comrak's HTML path would have carried it.
//! * **Custom and presentational attributes.** Everything but `a`'s `href` and
//!   `ol`'s `start` is dropped, `title`, `id`, `class` and `align` included.
//! * **`sup`/`sub`.** Their text flows as ordinary text: CommonMark has no marker
//!   for either and the ported view draws neither.

/// The body as markdown, in the shape `MarkdownDocument::parse` reads.
pub fn reduce(html: &str) -> String {
    let mut reducer = Reducer::default();
    reducer.run(html);
    reducer.finish()
}

/// Elements that end the inline run before them and open a block of their own.
/// The two lists are not here: they have a marker and a nesting of their own.
const BLOCKS: [&str; 17] = [
    "p",
    "div",
    "section",
    "article",
    "header",
    "footer",
    "main",
    "aside",
    "figure",
    "dd",
    "dt",
    "address",
    "table",
    "tr",
    "details",
    "summary",
    "blockquote",
];

/// Elements dropped with their contents, as `parse/html.rs` dropped them: a
/// changelog's prose never wants a script's source or a page's title.
const DROPPED: [&str; 5] = ["script", "style", "head", "title", "noscript"];

#[derive(Default)]
struct Reducer {
    out: String,
    /// The block being written. Its marker and indent are kept apart from the
    /// text so a heading and a list item come out as one line each.
    line: String,
    marker: String,
    indent: String,
    /// The open link's target; `None` when no `[` was written for it.
    link: Option<String>,
    lists: Vec<List>,
    quotes: usize,
    /// `<pre>`'s contents, which keep their whitespace and their tags.
    pre: Option<String>,
    /// The element whose contents are being skipped, and how deep it nests.
    skip: Option<(String, usize)>,
}

struct List {
    ordered: bool,
    next: u32,
}

enum Tag<'a> {
    /// A comment, a doctype or a processing instruction: nothing is drawn.
    Ignored,
    Open {
        name: String,
        attrs: &'a str,
        self_closing: bool,
    },
    Close(String),
}

impl Reducer {
    fn run(&mut self, html: &str) {
        let bytes = html.as_bytes();
        let mut index = 0;
        let mut text = 0;

        while index < bytes.len() {
            if bytes[index] != b'<' {
                index += 1;
                continue;
            }

            let Some((end, tag)) = tag_at(html, index) else {
                // A `<` that closes no tag is text, as in `a < b`.
                index += 1;
                continue;
            };

            self.write_text(&html[text..index]);
            match tag {
                Tag::Ignored => {}
                Tag::Open {
                    name,
                    attrs,
                    self_closing,
                } => self.open(&name, attrs, self_closing),
                Tag::Close(name) => self.close(&name),
            }
            index = end;
            text = end;
        }

        self.write_text(&html[text..]);
    }

    fn open(&mut self, name: &str, attrs: &str, self_closing: bool) {
        if let Some((skipped, depth)) = &mut self.skip {
            if name == skipped && !self_closing {
                *depth += 1;
            }
            return;
        }
        if DROPPED.contains(&name) {
            if !self_closing {
                self.skip = Some((name.to_owned(), 1));
            }
            return;
        }
        // `<pre>` keeps its contents verbatim, so nothing inside it is markup.
        if self.pre.is_some() {
            return;
        }

        if BLOCKS.contains(&name) {
            self.flush();
            if name == "blockquote" {
                self.quotes += 1;
            }
            return;
        }

        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.flush();
                let level = name.as_bytes()[1] - b'0';
                self.marker = format!("{} ", "#".repeat(level as usize));
            }
            "hr" => {
                self.flush();
                self.out.push_str("---\n\n");
            }
            "br" => self.line.push('\n'),
            "ul" | "ol" => {
                self.flush();
                self.lists.push(List {
                    ordered: name == "ol",
                    next: attr(attrs, "start")
                        .and_then(|start| start.parse().ok())
                        .unwrap_or(1),
                });
            }
            "li" => {
                self.flush();
                self.indent = "  ".repeat(self.lists.len().saturating_sub(1));
                self.marker = match self.lists.last_mut() {
                    Some(list) if list.ordered => {
                        let index = list.next;
                        list.next += 1;
                        format!("{index}. ")
                    }
                    _ => "- ".to_owned(),
                };
            }
            "pre" => {
                self.flush();
                self.pre = Some(String::new());
            }
            "code" => self.line.push('`'),
            "strong" | "b" => self.line.push_str("**"),
            "em" | "i" => self.line.push('*'),
            "del" | "s" | "strike" => self.line.push_str("~~"),
            "a" => {
                let href = attr(attrs, "href").unwrap_or_default();
                // A link with nowhere to go keeps its text and loses its brackets.
                if !href.is_empty() {
                    self.line.push('[');
                    self.link = Some(href.to_owned());
                }
            }
            // `img` and every tag not named above: see the module's gap list.
            _ => {}
        }
    }

    fn close(&mut self, name: &str) {
        if let Some((skipped, depth)) = &mut self.skip {
            if name == skipped {
                *depth -= 1;
                if *depth == 0 {
                    self.skip = None;
                }
            }
            return;
        }

        if name == "pre" {
            if let Some(code) = self.pre.take() {
                self.out.push_str("```\n");
                self.out.push_str(code.trim_end());
                self.out.push_str("\n```\n\n");
            }
            return;
        }
        if self.pre.is_some() {
            return;
        }

        if BLOCKS.contains(&name) {
            self.flush();
            if name == "blockquote" {
                self.quotes = self.quotes.saturating_sub(1);
            }
            return;
        }

        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" => self.flush(),
            "td" | "th" => self.line.push(' '),
            "code" => self.line.push('`'),
            "strong" | "b" => self.line.push_str("**"),
            "em" | "i" => self.line.push('*'),
            "del" | "s" | "strike" => self.line.push_str("~~"),
            "a" => {
                if let Some(href) = self.link.take() {
                    self.line.push_str("](");
                    self.line.push_str(&href);
                    self.line.push(')');
                }
            }
            _ => {}
        }
    }

    fn write_text(&mut self, raw: &str) {
        if raw.is_empty() || self.skip.is_some() {
            return;
        }

        let decoded = unescape(raw);

        if let Some(code) = &mut self.pre {
            code.push_str(&decoded);
            return;
        }

        // HTML folds whitespace to one space, which is also what stops the source's
        // own indentation from reading as a code block. The space is written as it
        // arrives so a tag boundary does not lose the one before it.
        for character in decoded.chars() {
            if matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
                if !self.line.is_empty() && !self.line.ends_with(' ') {
                    self.line.push(' ');
                }
                continue;
            }
            self.line.push(character);
        }
    }

    /// Writes the block being built, if it has any text, and starts an empty one.
    fn flush(&mut self) {
        let text = self.line.trim();

        if !text.is_empty() {
            for _ in 0..self.quotes {
                self.out.push_str("> ");
            }
            self.out.push_str(&self.indent);
            self.out.push_str(&self.marker);
            self.out.push_str(text);
            self.out.push_str("\n\n");
        }

        self.line.clear();
        self.marker.clear();
        self.indent.clear();
    }

    fn finish(mut self) -> String {
        self.flush();

        self.out.trim_end().to_owned()
    }
}

/// The tag starting at `start`, and where the text after it begins.
fn tag_at(html: &str, start: usize) -> Option<(usize, Tag<'_>)> {
    let rest = &html[start..];

    if rest.starts_with("<!--") {
        let end = rest.find("-->").map_or(html.len(), |end| start + end + 3);
        return Some((end, Tag::Ignored));
    }
    if rest.starts_with("<!") || rest.starts_with("<?") {
        let end = rest.find('>').map_or(html.len(), |end| start + end + 1);
        return Some((end, Tag::Ignored));
    }

    let end = tag_end(html, start)?;
    let inner = &html[start + 1..end - 1];
    let (closing, inner) = match inner.strip_prefix('/') {
        Some(closing) => (true, closing),
        None => (false, inner),
    };
    let name_end = inner
        .find(|character: char| character.is_whitespace() || character == '/')
        .unwrap_or(inner.len());
    let name = &inner[..name_end];

    // `<3` and `a < b` are text: a tag's name starts with a letter.
    if !name.starts_with(|character: char| character.is_ascii_alphabetic()) {
        return None;
    }

    let name = name.to_ascii_lowercase();
    if closing {
        return Some((end, Tag::Close(name)));
    }

    let attrs = &inner[name_end..];

    Some((
        end,
        Tag::Open {
            name,
            attrs,
            self_closing: attrs.trim_end().ends_with('/'),
        },
    ))
}

/// The index just past the `>` that closes the tag at `start`; a `>` inside a
/// quoted attribute value does not close it.
fn tag_end(html: &str, start: usize) -> Option<usize> {
    let mut quote = None;

    for (offset, character) in html[start..].char_indices() {
        match (quote, character) {
            (Some(open), character) if character == open => quote = None,
            (None, quote_character @ ('"' | '\'')) => quote = Some(quote_character),
            (None, '>') => return Some(start + offset + 1),
            _ => {}
        }
    }

    None
}

/// The value of `key` in a tag's attribute text, quoted either way.
fn attr<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let mut rest = attrs;

    loop {
        let at = rest.find(key)?;
        let namesake = at > 0 && !rest.as_bytes()[at - 1].is_ascii_whitespace();
        let value = rest[at + key.len()..].strip_prefix('=');

        if let (false, Some(value)) = (namesake, value) {
            let value = value.trim_start();

            return Some(match value.as_bytes().first() {
                Some(&quote @ (b'"' | b'\'')) => {
                    let inner = &value[1..];
                    inner.find(quote as char).map_or(inner, |end| &inner[..end])
                }
                _ => value
                    .find(char::is_whitespace)
                    .map_or(value, |end| &value[..end]),
            });
        }

        rest = &rest[at + key.len()..];
    }
}

/// The named entities a changelog carries — the table
/// `ui/components/markdown/parse/html.rs` decodes with.
const ENTITIES: [(&str, &str); 53] = [
    ("amp", "&"),
    ("lt", "<"),
    ("gt", ">"),
    ("quot", "\""),
    ("apos", "'"),
    ("nbsp", "\u{a0}"),
    ("ensp", "\u{2002}"),
    ("emsp", "\u{2003}"),
    ("thinsp", "\u{2009}"),
    ("copy", "©"),
    ("reg", "®"),
    ("trade", "™"),
    ("hellip", "…"),
    ("mdash", "—"),
    ("ndash", "–"),
    ("lsquo", "‘"),
    ("rsquo", "’"),
    ("ldquo", "“"),
    ("rdquo", "”"),
    ("laquo", "«"),
    ("raquo", "»"),
    ("lsaquo", "‹"),
    ("rsaquo", "›"),
    ("bull", "•"),
    ("middot", "·"),
    ("deg", "°"),
    ("plusmn", "±"),
    ("times", "×"),
    ("divide", "÷"),
    ("frac12", "½"),
    ("frac14", "¼"),
    ("frac34", "¾"),
    ("sup2", "²"),
    ("sup3", "³"),
    ("micro", "µ"),
    ("para", "¶"),
    ("sect", "§"),
    ("dagger", "†"),
    ("euro", "€"),
    ("pound", "£"),
    ("yen", "¥"),
    ("cent", "¢"),
    ("larr", "←"),
    ("rarr", "→"),
    ("harr", "↔"),
    ("darr", "↓"),
    ("uarr", "↑"),
    ("infin", "∞"),
    ("ne", "≠"),
    ("le", "≤"),
    ("ge", "≥"),
    ("check", "✓"),
    ("star", "★"),
];

/// Decodes `&name;` and `&#…;` references. An unknown reference is left as
/// written, the way a browser leaves it.
fn unescape(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }

    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];

        // A reference is a handful of characters; a longer run is an ampersand of
        // its own.
        let Some(end) = rest[..rest.len().min(12)].find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };

        match entity(&rest[1..end]) {
            Some(replacement) => {
                out.push_str(&replacement);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }

    out.push_str(rest);

    out
}

fn entity(name: &str) -> Option<String> {
    if let Some((_, value)) = ENTITIES.iter().find(|(key, _)| *key == name) {
        return Some((*value).to_owned());
    }

    let digits = name.strip_prefix('#')?;
    let code = match digits.strip_prefix(['x', 'X']) {
        Some(hexadecimal) => u32::from_str_radix(hexadecimal, 16).ok()?,
        None => digits.parse().ok()?,
    };

    char::from_u32(code).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::reduce;

    #[test]
    fn headings_become_atx_headings() {
        assert_eq!(reduce("<h1>Big</h1><h3>Small</h3>"), "# Big\n\n### Small");
        assert_eq!(
            reduce("<h6>The last level</h6>"),
            "###### The last level".to_owned()
        );
    }

    #[test]
    fn paragraphs_are_blocks_with_a_blank_line_between_them() {
        assert_eq!(reduce("<p>One.</p><p>Two.</p>"), "One.\n\nTwo.".to_owned());
    }

    #[test]
    fn a_break_stays_inside_its_paragraph() {
        assert_eq!(reduce("<p>One<br>Two</p>"), "One\nTwo".to_owned());
    }

    #[test]
    fn lists_become_markers_and_a_nested_list_indents() {
        assert_eq!(
            reduce("<ul><li>a</li><li>b</li></ul>"),
            "- a\n\n- b".to_owned()
        );
        assert_eq!(
            reduce("<ol start=\"3\"><li>c</li><li>d</li></ol>"),
            "3. c\n\n4. d".to_owned()
        );
        assert_eq!(
            reduce("<ul><li>a<ul><li>b</li></ul></li></ul>"),
            "- a\n\n  - b".to_owned()
        );
    }

    #[test]
    fn emphasis_and_code_become_their_markers() {
        assert_eq!(
            reduce("<p><strong>bold</strong> and <em>slanted</em></p>"),
            "**bold** and *slanted*".to_owned()
        );
        assert_eq!(
            reduce("<p>the <code>value</code></p>"),
            "the `value`".to_owned()
        );
        assert_eq!(
            reduce("<pre><code>let x = 1;\n</code></pre>"),
            "```\nlet x = 1;\n```".to_owned()
        );
    }

    #[test]
    fn a_link_carries_its_text_and_its_target() {
        assert_eq!(
            reduce("<p>see <a href=\"https://example.com\">the notes</a></p>"),
            "see [the notes](https://example.com)".to_owned()
        );
        // A link with no target keeps its text and drops the brackets.
        assert_eq!(
            reduce("<p><a href=\"\">the notes</a></p>"),
            "the notes".to_owned()
        );
    }

    #[test]
    fn a_rule_is_a_horizontal_rule() {
        assert_eq!(
            reduce("<p>above</p><hr><p>below</p>"),
            "above\n\n---\n\nbelow"
        );
    }

    #[test]
    fn entities_are_decoded_and_an_unknown_one_is_left_alone() {
        assert_eq!(reduce("<p>a &amp; b &mdash; c</p>"), "a & b — c".to_owned());
        assert_eq!(reduce("<p>&#65;&#x42;</p>"), "AB".to_owned());
        assert_eq!(reduce("<p>&notanentity;</p>"), "&notanentity;".to_owned());
        // A non-breaking space is not one of the ones HTML folds away.
        assert_eq!(reduce("<p>a&nbsp;b</p>"), "a\u{a0}b".to_owned());
    }

    #[test]
    fn an_unknown_tag_is_transparent_and_a_script_is_dropped_with_its_text() {
        assert_eq!(
            reduce("<p>one <span class=\"x\">two</span></p>"),
            "one two".to_owned()
        );
        assert_eq!(
            reduce("<script>let hidden = 1;</script><p>visible</p>"),
            "visible".to_owned()
        );
    }

    #[test]
    fn the_source_own_indentation_does_not_read_as_a_code_block() {
        assert_eq!(
            reduce("<div>\n    <p>the text\n        continues</p>\n</div>"),
            "the text continues".to_owned()
        );
    }

    #[test]
    fn a_table_row_keeps_its_text_and_loses_its_cells() {
        assert_eq!(
            reduce(
                "<table><tr><th>name</th><th>value</th></tr><tr><td>a</td><td>1</td></tr></table>"
            ),
            "name value\n\na 1".to_owned()
        );
    }

    #[test]
    fn an_image_is_dropped_and_a_quote_is_prefixed() {
        assert_eq!(
            reduce("<p>before <img src=\"a.png\" alt=\"a\"> after</p>"),
            "before after".to_owned()
        );
        assert_eq!(
            reduce("<blockquote><p>quoted</p></blockquote>"),
            "> quoted".to_owned()
        );
    }
}
