// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/components/card.slint`: one card of a content grid, shared by all
//! nine lists.
//!
//! Three overlapping boxes — the icon, the info block pulled 8px back over it,
//! and the action column on the trailing edge — plus the tag pills at the foot
//! of the info block.
//!
//! The `.slint` placed the card by hand (`x`, `y`, `width`, `height` from
//! [`ContentCard`]) because Rust computes the columns from the panel width. iced
//! has no absolute positioning: a grid stacks rows, so the four geometry fields
//! are kept and read as the card's size, and their position belongs to the
//! caller's layout.
//!
//! What lives in a `TouchArea` in the `.slint` is the caller's here:
//!
//! * `has-hover` — the pointer state that widens the info block by 16px, paints
//!   it `surface-1` and fades in the action column. iced's `mouse_area` reports
//!   on enter and leave, so a caller that wants the reveal tracks the pointer
//!   and hands it [`Card::hovered`]; the 200ms easings on those three are then
//!   the caller's too.
//! * `pressed`, which only tinted the action glyphs.
//! * The action column cannot be hit by position, so each glyph is its own
//!   `mouse_area` rather than being resolved from one card-wide click.
//! * `opacity: 0.7` on a disabled mod's card: iced has no per-element opacity,
//!   so the card dims through its own colors instead.
//!
//! The `@tr()` lookups the `TagChip` did (`ContentText.save-tag`, the
//! "last played:" label and `GameTime.last-played`) are the caller's: it hands
//! the finished words in [`CardTag::label`] and [`CardTag::text`].

use iced::widget::{Space, column, container, image, mouse_area, rich_text, row, span, text};
use iced::{Background, Border, Color, ContentFit, Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::components::{AppIcon, Loading};
use crate::iced_frontend::graphics::theme::Tokens;

/// The `.slint`'s `icon-size: 72px` default, and the saves' 64px.
const DEFAULT_ICON_SIZE: f32 = 72.0;

/// `border-radius: 8px` on the card, its info block and the icon's left corners.
const RADIUS: f32 = 8.0;

/// The 2px hairline the icon box gives up, and the 8px the info block is pulled
/// back over the image.
const ICON_BORDER: f32 = 2.0;
const INFO_OVERLAP: f32 = 8.0;

/// The info block's `padding`, the 16px it gains while hovered, and the 14/15/18
/// line boxes its three text rows take.
const INFO_PADDING: f32 = 12.0;
const INFO_INSET: f32 = 16.0;
const NAME_LINE: f32 = 14.0;
const SUBTITLE_LINE_AUTHORS: f32 = 15.0;
const SUBTITLE_LINE_FOLDER: f32 = 18.0;
const DESCRIPTION_LINE: f32 = 14.0;
const TAG_LINE: f32 = 16.0;

/// `background: card-background.transparentize(0.6)`, i.e. four tenths opaque.
const CARD_ALPHA: f32 = 0.4;

/// The name at 14px bold, the subtitle at 11px (10px for a folder) and the
/// description at 10px, each `default-text-color` at 90 / 90 / 60 percent.
const NAME_SIZE: f32 = 14.0;
const SUBTITLE_SIZE: f32 = 11.0;

/// `ContentText.disabled-prefix`: the marker before a disabled mod's name.
fn disabled_prefix() -> &'static str {
    crate::iced_frontend::i18n::tr("ContentText", "[Disabled] ")
}
const SUBTITLE_FOLDER_SIZE: f32 = 10.0;
const DESCRIPTION_SIZE: f32 = 10.0;
const NAME_ALPHA: f32 = 0.9;
const SUBTITLE_ALPHA: f32 = 0.9;
const SUBTITLE_FOLDER_ALPHA: f32 = 0.6;
const DESCRIPTION_ALPHA: f32 = 0.6;

/// `Image { opacity: hovered && subtitle-style == "folder" ? 0.4 : 1.0 }`.
const FOLDER_HOVER_ALPHA: f32 = 0.4;

/// The action column's `14px` glyphs, its `12px` inset and its `18px` offset from
/// the trailing edge.
const ACTION_GLYPH: f32 = 14.0;
const ACTION_INSET: f32 = 12.0;
const ACTION_OFFSET: f32 = 18.0;

/// `Loading { size: 24px; stroke-width: 4; gap: 8 }` in the icon box.
const SPINNER: f32 = 24.0;
const SPINNER_STROKE: f32 = 4.0;
const SPINNER_GAP: f32 = 8.0;

/// The `.slint`'s `subtitle-style`, a plain string there because the two variants
/// are the only values Rust ever assigned it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubtitleStyle {
    /// `"authors"`: content lists, whose subtitle names a project's authors.
    #[default]
    Authors,
    /// `"folder"`: the saves, whose subtitle names the folder the save lives in.
    Folder,
}

/// One pill of a card's tag row, `CardTag` in `ui/globals/content.slint`.
///
/// `kind` carries the `.slint` string verbatim (`"loader-forge"`, `"version"`,
/// `"game-mode-survival"`, `"last-played"`, …) because it picks both the pill's
/// colour and whether it is a pill at all.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardTag {
    /// The tag's own text, e.g. `"1.21.1"`.
    pub text: String,
    /// A dimmed prefix drawn with no gap, such as the saves' "last played:".
    pub label: String,
    /// The `.slint` `kind` string.
    pub kind: String,
    /// When `kind` is `"last-played"`, the parts the caller formats from.
    pub time_kind: String,
    pub time_hours: i32,
    pub time_month: i32,
    pub time_day: i32,
    pub time_year: i32,
}

impl CardTag {
    /// A tag of `kind` carrying `text`.
    pub fn new(kind: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            text: text.into(),
            ..Self::default()
        }
    }

    /// The `.slint`'s `resolved`: `label + text`, the label the caller translated.
    fn resolved(&self) -> String {
        format!("{}{}", self.label, self.text)
    }

    /// A loader, version and game-mode tag is a pill; a last-played or plain tag
    /// is bare text on the card's own surface.
    fn is_pill(&self) -> bool {
        !matches!(self.kind.as_str(), "last-played" | "plain")
    }

    fn margin_before(&self) -> f32 {
        match self.kind.as_str() {
            "command-enabled" | "last-played" => 4.0,
            _ => 0.0,
        }
    }

    fn margin_after(&self) -> f32 {
        match self.kind.as_str() {
            "version" | "loader-fabric" | "loader-forge" | "loader-neoforge" | "loader-quilt"
            | "loader-liteloader" => 4.0,
            _ => 0.0,
        }
    }

    fn pill_color(&self, tokens: Tokens) -> Color {
        match self.kind.as_str() {
            "loader-fabric" | "loader-liteloader" | "command-enabled" => tokens.yellow,
            "loader-forge" => tokens.blue,
            "loader-neoforge" => tokens.peach,
            "loader-quilt" => tokens.mauve,
            "game-mode-survival" => tokens.green,
            "game-mode-creative" => tokens.mauve,
            "game-mode-adventure" => tokens.peach,
            "game-mode-spectator" => tokens.blue,
            _ => Color::TRANSPARENT,
        }
    }
}

/// `ContentCard` in `ui/globals/content.slint`: one card's data, placed by the
/// caller's grid.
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
    /// The trailing action column: `""`, `"favorite"` (heart + link) or `"file"`
    /// (folder + trash).
    pub action_kind: String,
    pub favorited: bool,
    /// A disabled local mod: struck-through name, dimmed card.
    pub mod_disabled: bool,
}

impl ContentCard {
    /// A visible card of `width` × `height` titled `title`.
    pub fn new(title: impl Into<String>, width: f32, height: f32) -> Self {
        Self {
            in_view: true,
            title: title.into(),
            width,
            height,
            ..Self::default()
        }
    }

    fn action_shown(&self) -> bool {
        !self.action_kind.is_empty()
    }
}

/// One card of a content grid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Card {
    card: ContentCard,
    icon_size: f32,
    interactive: bool,
    subtitle_style: SubtitleStyle,
    hovered: bool,
}

impl Card {
    /// The `.slint` defaults: a 72px icon, interactive, the authors' subtitle.
    pub fn new(card: ContentCard) -> Self {
        Self {
            card,
            icon_size: DEFAULT_ICON_SIZE,
            interactive: true,
            subtitle_style: SubtitleStyle::Authors,
            hovered: false,
        }
    }

    /// `icon-size`: 72px for the content lists, 64px for the saves.
    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    /// `interactive`: the empty-state placeholder that covers an empty grid turns
    /// the card's own input off.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// `subtitle-style`.
    pub fn subtitle_style(mut self, subtitle_style: SubtitleStyle) -> Self {
        self.subtitle_style = subtitle_style;
        self
    }

    /// `hover-area.has-hover`, which the `.slint` read from its own `TouchArea`.
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let glyphs = row![self.icon_box(tokens), self.info(tokens)]
            .width(Length::Fixed(self.width()))
            .height(Length::Fixed(self.height()));

        // The column sits on the trailing edge rather than in the row: the info
        // block is pulled over it, exactly as the three boxes overlapped.
        let body: Element<'static, Message> = if self.card.action_shown() {
            iced::widget::stack![
                glyphs,
                container(self.actions(tokens))
                    .width(Length::Fill)
                    .height(Length::Fixed(self.height()))
                    .align_x(iced::alignment::Horizontal::Right),
            ]
            .into()
        } else {
            glyphs.into()
        };

        let card = container(body)
            .width(Length::Fixed(self.width()))
            .height(Length::Fixed(self.height()))
            .style(move |_| container::Style {
                background: Some(Background::Color(fade(tokens.surface_0, CARD_ALPHA))),
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        // The name and the info block are the select target; the action glyphs
        // are their own areas on top of it.
        if self.interactive {
            mouse_area(card).on_press(Message::Select).into()
        } else {
            card.into()
        }
    }

    fn width(&self) -> f32 {
        self.card.width
    }

    fn height(&self) -> f32 {
        self.card.height
    }

    fn icon_box(&self, tokens: Tokens) -> Element<'static, Message> {
        let inner_width = self.icon_size - 2.0 * ICON_BORDER;
        let inner_height = self.height() - 2.0 * ICON_BORDER;

        let icon: Element<'_, Message> = if self.card.icon_loading {
            container(
                Loading::new(tokens)
                    .size(SPINNER)
                    .stroke_width(SPINNER_STROKE)
                    .gap(SPINNER_GAP),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
        } else {
            match &self.card.icon {
                // Only the saves dim their icon on hover, and iced carries that
                // alpha on the image's own container: `Image { opacity }` has no
                // counterpart.
                Some(handle) => image(handle.clone())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(ContentFit::Fill)
                    .opacity(
                        if self.hovered && self.subtitle_style == SubtitleStyle::Folder {
                            FOLDER_HOVER_ALPHA
                        } else {
                            1.0
                        },
                    )
                    .into(),
                None => Space::new().into(),
            }
        };

        container(icon)
            .width(Length::Fixed(inner_width))
            .height(Length::Fixed(inner_height))
            .style(move |_| container::Style {
                border: Border {
                    color: tokens.surface_0,
                    width: 0.0,
                    radius: iced::border::Radius {
                        top_left: RADIUS,
                        bottom_left: RADIUS,
                        ..iced::border::Radius::default()
                    },
                },
                ..container::Style::default()
            })
            .into()
    }

    fn info(&self, tokens: Tokens) -> Element<'static, Message> {
        let surface = if self.hovered {
            tokens.surface_1
        } else {
            tokens.surface_0
        };

        let mut lines: Vec<Element<'static, Message>> = Vec::new();

        // `[Disabled] ` in front of a disabled mod's name, struck through: the
        // `.slint` had no text decoration and drew a hairline over the drawn
        // width, so the strike here is the glyphs' own.
        let name = if self.card.mod_disabled {
            format!("{}{}", disabled_prefix(), self.card.title)
        } else {
            self.card.title.clone()
        };

        // A `Text` carries no decoration in iced; a `Span` does, which is why a
        // disabled row is drawn as rich text and an enabled one as plain.
        let ink = fade(tokens.default_text_color, NAME_ALPHA);
        let font = iced::Font {
            weight: tokens.font_weight_bold,
            ..tokens.body_font()
        };

        let title: Element<'static, Message> = if self.card.mod_disabled {
            rich_text::<(), Message, _, _>(vec![
                span(name)
                    .size(Pixels(NAME_SIZE))
                    .font(font)
                    .color(ink)
                    .strikethrough(true),
            ])
            .size(Pixels(NAME_SIZE))
            .font(font)
            .color(ink)
            .width(Length::Fill)
            .height(Length::Fixed(NAME_LINE))
            .into()
        } else {
            text(name)
                .size(Pixels(NAME_SIZE))
                .font(font)
                .color(ink)
                .width(Length::Fill)
                .height(Length::Fixed(NAME_LINE))
                .into()
        };

        lines.push(title);

        if self.card.has_subtitle {
            let (size, line, alpha) = match self.subtitle_style {
                SubtitleStyle::Authors => (SUBTITLE_SIZE, SUBTITLE_LINE_AUTHORS, SUBTITLE_ALPHA),
                SubtitleStyle::Folder => (
                    SUBTITLE_FOLDER_SIZE,
                    SUBTITLE_LINE_FOLDER,
                    SUBTITLE_FOLDER_ALPHA,
                ),
            };
            lines.push(
                text(self.card.subtitle.clone())
                    .size(Pixels(size))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, alpha))
                    .width(Length::Fill)
                    .height(Length::Fixed(line))
                    .into(),
            );
        }

        if !self.card.description.is_empty() {
            lines.push(
                text(self.card.description.clone())
                    .size(Pixels(DESCRIPTION_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, DESCRIPTION_ALPHA))
                    .width(Length::Fill)
                    .height(Length::Fixed(DESCRIPTION_LINE))
                    .into(),
            );
        }

        if !self.card.tags.is_empty() {
            let mut tags = row![].height(Length::Fixed(TAG_LINE));
            for tag in &self.card.tags {
                tags = tags.push(tag_chip(tag, tokens));
            }
            lines.push(tags.into());
        }

        let block = column(lines)
            .spacing(0.0)
            .width(Length::Fill)
            .height(Length::Fixed(self.height()));

        let hover_inset = if self.hovered { INFO_INSET } else { 0.0 };
        let width = (self.width() - self.icon_size + INFO_OVERLAP - hover_inset).max(0.0);

        container(block)
            .width(Length::Fixed(width))
            .height(Length::Fixed(self.height()))
            .padding(Padding {
                top: INFO_PADDING / 1.5,
                right: INFO_PADDING,
                bottom: INFO_PADDING / 1.5,
                left: INFO_PADDING,
            })
            .style(move |_| container::Style {
                background: Some(Background::Color(surface)),
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }

    fn actions(&self, tokens: Tokens) -> Element<'static, Message> {
        let favorite = self.card.action_kind == "favorite";
        let (first_glyph, first_message) = if favorite {
            (
                if self.card.favorited {
                    "heart"
                } else {
                    "heart-outline"
                },
                Message::ToggleFavorite,
            )
        } else {
            ("folder-outline", Message::OpenPath)
        };
        let (second_glyph, second_message) = if favorite {
            ("link", Message::OpenLink)
        } else {
            ("trash", Message::Delete)
        };

        let ink = fade(tokens.default_text_color, 0.9);
        let glyph = |name: &'static str, color: Color| action_button(tokens, name, color);

        let first_color = if favorite && self.card.favorited {
            tokens.red
        } else {
            ink
        };

        // The column only draws while the pointer is on the card; `shown` was an
        // `opacity` there, which iced cannot express.
        let column_ = if self.hovered {
            column![
                mouse_area(glyph(first_glyph, first_color)).on_press(first_message),
                Space::new(),
                mouse_area(glyph(second_glyph, ink)).on_press(second_message),
            ]
        } else {
            column![Space::new(), Space::new()]
        };

        container(column_.spacing(0.0).height(Length::Fill))
            .width(Length::Fixed(ACTION_GLYPH))
            .height(Length::Fixed(self.height()))
            .padding(Padding {
                top: ACTION_INSET,
                right: ACTION_OFFSET - ACTION_GLYPH,
                bottom: ACTION_INSET,
                left: 0.0,
            })
            .align_y(iced::alignment::Vertical::Top)
            .into()
    }
}

/// The `.slint`'s `ActionButton`: one 14px action glyph of the trailing column.
///
/// The component's `opacity` and `transform-scale` (0.8 → 1.0 on the pointer,
/// 0 → 50% while the column is hidden) have no iced counterpart, so the caller
/// paints the glyph at full strength and [`Card::view`] decides whether the
/// column exists at all.
fn action_button(tokens: Tokens, glyph: &'static str, color: Color) -> Element<'static, Message> {
    container(AppIcon::new(tokens, glyph).size(ACTION_GLYPH).color(color))
        .width(Length::Fixed(ACTION_GLYPH))
        .height(Length::Fixed(ACTION_GLYPH))
        .into()
}

/// The `.slint`'s `TagChip`: a 13px pill centred in a 16px line, or bare text.
fn tag_chip(tag: &CardTag, tokens: Tokens) -> Element<'static, Message> {
    let pill = tag.is_pill();
    let words = tag.resolved();
    let kind = tag.kind.clone();
    let pill_color = tag.pill_color(tokens);
    let border_width = if tag.kind == "version" { 1.0 } else { 0.0 };

    let color = if !pill || kind == "version" {
        let alpha = if pill { SUBTITLE_ALPHA } else { 0.7 };
        fade(tokens.default_text_color, alpha)
    } else {
        tokens.text_inverse
    };

    let label = text(words)
        .size(Pixels(if pill { 9.0 } else { 10.0 }))
        .font(iced::Font {
            weight: if pill {
                iced::font::Weight::Medium
            } else {
                tokens.font_weight_normal
            },
            ..tokens.body_font()
        })
        .color(color);

    let inner: Element<'static, Message> = if pill {
        container(label)
            .padding(Padding {
                top: 1.5,
                right: 6.0,
                bottom: 1.5,
                left: 6.0,
            })
            .style(move |_| container::Style {
                background: Some(Background::Color(pill_color)),
                border: Border {
                    color: tokens.sky,
                    width: border_width,
                    radius: 100.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    } else {
        label.into()
    };

    container(inner)
        .height(Length::Fixed(TAG_LINE))
        .padding(Padding {
            top: 0.0,
            right: tag.margin_after(),
            bottom: 0.0,
            left: tag.margin_before(),
        })
        .into()
}

/// `Card`'s five callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `select`: the card's details are opened.
    Select,
    /// `open-path`: the card's file is revealed in the file manager.
    OpenPath,
    /// `delete`: the card's file is removed, after the caller's confirmation.
    Delete,
    /// `toggle-favorite`.
    ToggleFavorite,
    /// `open-link`: the card's URL is opened in the browser.
    OpenLink,
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{Card, ContentCard, Message, SubtitleStyle};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn a_card_draws_at_the_size_the_grid_gave_it() {
        let card = Card::new(ContentCard::new("Create", 260.0, 88.0));
        let view: Element<'_, Message, Theme> = card.view(Tokens::default());
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fixed(260.0));
        assert_eq!(size.height, Length::Fixed(88.0));
    }

    #[test]
    fn a_folder_subtitle_and_a_favorite_column_keep_the_slint_shape() {
        let mut card = ContentCard::new("World", 300.0, 64.0);
        card.has_subtitle = true;
        card.subtitle = "saves/World".into();
        card.action_kind = "favorite".into();
        let card = Card::new(card)
            .subtitle_style(SubtitleStyle::Folder)
            .icon_size(64.0)
            .hovered(true);
        let view: Element<'_, Message, Theme> = card.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(64.0));
    }
}
