// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/command-palette.slint`: the search palette that hangs out of the
//! title bar, with its results list and key hints.
//!
//! The `.slint` file reads `CommandPaletteState` for both its data and its
//! selection, and handles keys in a `FocusScope`. The port takes the data as
//! fields of [`CommandPaletteOverlay`], reports each interaction as its own
//! [`Message`], and leaves keys to the caller: iced has no ancestor key capture,
//! so an overlay's keys come from a `keyboard` subscription and are dispatched
//! into the same variants ([`Message::MoveSelection`], [`Message::Escape`],
//! [`Message::BackToRoot`], [`Message::Submit`]).
//!
//! # What is the caller's
//!
//! * **The phase machine.** The 16ms `starting` frame, the 150ms entrance and
//!   120ms leave of the panel, and the 200ms easing of `results-height`. iced
//!   expresses neither a per-element opacity nor a subtree scale, so the panel
//!   appears at full strength and does not grow out of the title bar; keep it
//!   mounted while [`CommandPaletteOverlay::visible`] says so and drive the
//!   fade with [`ease`](crate::graphics::motion) at the shell.
//! * **The 250ms search debounce.** A widget owns no timer; the caller starts one
//!   on [`Message::QueryChanged`] and runs the search when it fires.
//! * **The scroll into view.** `.slint`'s `reveal-selected` reads the list's own
//!   `content-y`; iced's scrollable keeps that offset inside its state, so the
//!   caller scrolls the list it owns.
//! * **The panel's width.** `width: max(600px, root.width - 500px)` needs the
//!   window width, which a widget cannot measure: pass the result in.
//! * **The catalogue.** Every `CommandText.*` and `ContentText.loader` call is
//!   `@tr()`, so the strings arrive resolved.

pub mod controller;

use std::time::Duration;

use iced::animation::Easing;
use iced::widget::{column, container, image, mouse_area, opaque, row, stack, text, text_input};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, Vector, alignment};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Loading, ScrollView};
use iced::widget::Animate;

const PANEL_ENTER: Duration = Duration::from_millis(150);
const PANEL_LEAVE: Duration = Duration::from_millis(120);
const PALETTE_LEAVE: Duration = Duration::from_millis(210);

fn panel_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

/// The panel's `y: 4px`, `border-radius: 12px` and the content box's 11px.
const PANEL_TOP: f32 = 4.0;
const PANEL_RADIUS: f32 = 12.0;
const CONTENT_RADIUS: f32 = 11.0;

/// `width: max(600px, root.width - 500px)`.
const PANEL_MIN_WIDTH: f32 = 600.0;
const PANEL_SIDE_INSET: f32 = 500.0;

/// `input-row`'s 41px, and the 1px divider at its bottom.
const INPUT_ROW_HEIGHT: f32 = 41.0;

/// `min(320px, … + 12px)`, the cap on the results list.
const RESULTS_MAX_HEIGHT: f32 = 320.0;
const RESULTS_PADDING: f32 = 12.0;

/// `empty-height: root.empty-kind == "searching" ? 72px : 61px`.
const EMPTY_SEARCHING_HEIGHT: f32 = 72.0;
const EMPTY_HEIGHT: f32 = 61.0;

/// The 24px spinner `Loading` is given in the empty state.
const EMPTY_SPINNER: f32 = 24.0;

/// `footer`'s `height: 31px`.
const FOOTER_HEIGHT: f32 = 31.0;

/// `PaletteRow`'s 8px top and bottom inset, 10px side padding, 10px spacing.
const ROW_INSET: f32 = 8.0;
const ROW_PADDING: f32 = 10.0;
const ROW_SPACING: f32 = 10.0;
const ROW_RADIUS: f32 = 8.0;

/// `icon-box`'s 24px with an 18px icon, and the 4px radius of a project image.
const ICON_BOX: f32 = 24.0;
const ROW_ICON: f32 = 18.0;
const IMAGE_RADIUS: f32 = 4.0;

/// The title's 13px, the author's 11px, the loader tags' 10px and the
/// subtitle's 12px.
const TITLE_SIZE: f32 = 13.0;
const AUTHOR_SIZE: f32 = 11.0;
const LOADER_SIZE: f32 = 10.0;
const SUBTITLE_SIZE: f32 = 12.0;

/// `main-height`: the title line, plus 17px for the tag row when there are tags.
const MAIN_LINE: f32 = 13.0;
const MAIN_WITH_TAGS: f32 = 30.0;

/// A loader tag's `height: 14px` and 4px radius, with 10px of padding.
const TAG_HEIGHT: f32 = 14.0;
const TAG_RADIUS: f32 = 4.0;
const TAG_PADDING: f32 = 5.0;

/// The section heading's `height: 11px` at `y: 6px`, inset 10px each side.
const SECTION_SIZE: f32 = 11.0;
const SECTION_INSET: f32 = 10.0;

/// `KeyCap`'s `height: 13px`, 4px radius and 11px glyph, plus its 5px sides.
const KEYCAP_HEIGHT: f32 = 13.0;
const KEYCAP_RADIUS: f32 = 4.0;
const KEYCAP_SIZE: f32 = 11.0;
const KEYCAP_PADDING: f32 = 5.0;

/// The footer's `x: 12px`, `height: 14px`, and the 12px breadcrumb and hints.
const FOOTER_INSET: f32 = 12.0;
const FOOTER_LINE: f32 = 14.0;
const FOOTER_SIZE: f32 = 12.0;

/// The search glyph in the input row and the chevron on a drillable row.
const SEARCH_ICON: f32 = 16.0;
const CHEVRON_ICON: f32 = 14.0;
const ACTION_ICON: f32 = 14.0;

/// `transparentize(0.9)` on the panel border and `transparentize(0.8)` on the two
/// dividers, which keeps 90% and 80% of the color.
const PANEL_BORDER_ALPHA: f32 = 0.9;
const DIVIDER_ALPHA: f32 = 0.8;

/// `transparentize(0.15)` on both icon inks, and `transparentize(0.2)` /
/// `transparentize(0.5)` In the input row.
const ICON_ALPHA: f32 = 0.85;
const SEARCH_ALPHA: f32 = 0.8;
const PLACEHOLDER_ALPHA: f32 = 0.5;

/// `drop-shadow-color: #00000071; drop-shadow-blur: 50px`.
const PANEL_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x71 as f32 / 255.0,
};
const PANEL_SHADOW_BLUR: f32 = 50.0;

/// `selection-background-color: Theme.default-text-color.with-alpha(0.3)`.
const SELECTION_ALPHA: f32 = 0.3;

/// `@tr("Search")`, the fallback placeholder when the caller resolves none.
const SEARCH: &str = "Search";

/// Slint's `Color.transparentize`.
fn transparentize(color: Color, amount: f32) -> Color {
    Color {
        a: color.a * (1.0 - amount),
        ..color
    }
}

/// One result: `PaletteItem` in `globals/command-palette.slint`.
///
/// `title-kind`, `subtitle-kind` and `section-kind` are kept beside the text
/// they classify because the `.slint` resolves them through `CommandText`; the
/// port renders what the caller already resolved and keeps the kinds for the
/// caller's own use.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaletteItem {
    key: String,
    title: String,
    title_kind: String,
    author: String,
    loaders: Vec<String>,
    subtitle: String,
    subtitle_kind: String,
    icon: String,
    icon_is_brand: bool,
    icon_image: Option<image::Handle>,
    has_icon_image: bool,
    has_children: bool,
    row_height: f32,
    label_height: f32,
    section_kind: String,
}

impl PaletteItem {
    /// An entry with no title, no icon and a zero height, as the struct's own
    /// defaults are.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            ..Self::default()
        }
    }

    /// `key`, what [`CommandPaletteOverlay::selected_key`] is compared against.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// `title`, already resolved from `title-kind` when there is one.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `title-kind`: the command key the title names, or `""` for data titles.
    pub fn title_kind(mut self, title_kind: impl Into<String>) -> Self {
        self.title_kind = title_kind.into();
        self
    }

    /// `author`, or `""`.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = author.into();
        self
    }

    /// `loaders`: the mod loader slugs the tag row shows.
    pub fn loaders(mut self, loaders: Vec<String>) -> Self {
        self.loaders = loaders;
        self
    }

    /// `subtitle`, the text on the right of the title line.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// `subtitle-kind`, resolved to `subtitle` by the caller.
    pub fn subtitle_kind(mut self, subtitle_kind: impl Into<String>) -> Self {
        self.subtitle_kind = subtitle_kind.into();
        self
    }

    /// `icon`: an `AppIcon` name, or the site an online result came from.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `icon-is-brand`: the icon is a site mark, which is inked differently.
    pub fn icon_is_brand(mut self, icon_is_brand: bool) -> Self {
        self.icon_is_brand = icon_is_brand;
        self
    }

    /// `icon-image`, the project's own image, already decoded.
    pub fn icon_image(mut self, icon_image: image::Handle) -> Self {
        self.icon_image = Some(icon_image);
        self
    }

    /// `has-icon-image`.
    pub fn has_icon_image(mut self, has_icon_image: bool) -> Self {
        self.has_icon_image = has_icon_image;
        self
    }

    /// `has-children`: the row opens a sub-menu, so it carries a chevron.
    pub fn has_children(mut self, has_children: bool) -> Self {
        self.has_children = has_children;
        self
    }

    /// `row-height`, measured by the caller so the row never measures itself.
    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    /// `label-height`: the section heading above this row, `0` except on a
    /// section's first row.
    pub fn label_height(mut self, label_height: f32) -> Self {
        self.label_height = label_height;
        self
    }

    /// `section-kind`, resolved to the heading drawn above the row.
    pub fn section_kind(mut self, section_kind: impl Into<String>) -> Self {
        self.section_kind = section_kind.into();
        self
    }
}

/// A keyboard key cap: `KeyCap` in the `.slint` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyCap {
    text: &'static str,
}

impl KeyCap {
    /// A cap for `text`; the `.slint` file only ever gives it a literal.
    pub fn new(text: &'static str) -> Self {
        Self { text }
    }

    /// `text`.
    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    /// The cap does not measure its glyph — `width: key-text.width + 10px` has no
    /// iced equivalent — so it pads the text instead, which keeps a one-glyph cap
    /// close to the `.slint` width.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        container(text(self.text).size(KEYCAP_SIZE).color(tokens.subtext_0))
            .height(Length::Fixed(KEYCAP_HEIGHT))
            .padding(Padding::ZERO.horizontal(KEYCAP_PADDING))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    radius: KEYCAP_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }
}

/// One row of the result list: `PaletteRow` in the `.slint` file.
#[derive(Debug, Clone, PartialEq)]
pub struct PaletteRow {
    item: PaletteItem,
    selected: bool,
    hovered: bool,
    index: usize,
}

impl PaletteRow {
    /// A row with the `.slint` defaults: neither selected nor hovered.
    pub fn new(item: PaletteItem) -> Self {
        Self {
            item,
            selected: false,
            hovered: false,
            index: 0,
        }
    }

    /// `item`.
    pub fn item(mut self, item: PaletteItem) -> Self {
        self.item = item;
        self
    }

    /// `selected`: the keyboard selection, drawn with `surface-1`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// `hovered`: the pointer's row, drawn with `surface-0`.
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// `index`, reported back by both callbacks.
    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    /// `pointer-moved` and `pressed`, as a `mouse_area`'s move and press.
    pub fn view(
        self,
        tokens: Tokens,
        on_press: Message,
        on_move: Message,
    ) -> Element<'static, Message> {
        let item = self.item;
        let row = Self::content(&item, tokens);
        let background = if self.selected {
            tokens.surface_1
        } else if self.hovered {
            tokens.surface_0
        } else {
            Color::TRANSPARENT
        };

        let body = container(row)
            .width(Length::Fill)
            .height(Length::Fixed(item.row_height.max(0.0)))
            .padding(Padding {
                top: ROW_INSET,
                bottom: ROW_INSET,
                left: ROW_PADDING,
                right: ROW_PADDING,
            })
            .style(move |_| container::Style {
                background: Some(Background::Color(background)),
                border: Border {
                    radius: ROW_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        mouse_area(body)
            .on_press(on_press)
            .on_move(move |_| on_move.clone())
            .into()
    }

    /// `HorizontalLayout`: the icon, the title block, the subtitle and the
    /// chevron.
    fn content(item: &PaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let main_height = if item.loaders.is_empty() {
            MAIN_LINE
        } else {
            MAIN_WITH_TAGS
        };

        let mut main = column![Self::title_line(item, tokens)]
            .width(Length::Fill)
            .height(Length::Fixed(main_height));

        if !item.loaders.is_empty() {
            main = main.push(Self::tag_row(item, tokens));
        }

        let mut line = row![Self::icon_box(item, tokens), main]
            .spacing(ROW_SPACING)
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill);

        if !item.subtitle_kind.is_empty() || !item.subtitle.is_empty() {
            line = line.push(
                text(item.subtitle.clone())
                    .size(SUBTITLE_SIZE)
                    .color(tokens.subtext_0),
            );
        }

        if item.has_children {
            line = line.push(
                AppIcon::new(tokens, "chevron-forward")
                    .size(CHEVRON_ICON)
                    .color(tokens.overlay_1),
            );
        }

        container(line)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }

    /// `icon-box`: a project image, a glyph, or nothing.
    fn icon_box(item: &PaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let box_ = container(iced::widget::space())
            .width(Length::Fixed(ICON_BOX))
            .height(Length::Fixed(ICON_BOX));

        if let Some(handle) = item.icon_image.clone().filter(|_| item.has_icon_image) {
            let picture = image(handle)
                .width(Length::Fixed(ROW_ICON))
                .height(Length::Fixed(ROW_ICON));

            return container(
                container(picture)
                    .width(Length::Fixed(ROW_ICON))
                    .height(Length::Fixed(ROW_ICON))
                    .clip(true)
                    .style(|_| container::Style {
                        border: Border {
                            radius: IMAGE_RADIUS.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
            )
            .width(Length::Fixed(ICON_BOX))
            .height(Length::Fixed(ICON_BOX))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into();
        }

        if !item.has_icon_image && !item.icon.is_empty() {
            let ink = if item.icon_is_brand {
                transparentize(tokens.text, 1.0 - ICON_ALPHA)
            } else {
                transparentize(tokens.default_text_color, 1.0 - ICON_ALPHA)
            };

            return container(
                AppIcon::new(tokens, item.icon.clone())
                    .size(ROW_ICON)
                    .color(ink),
            )
            .width(Length::Fixed(ICON_BOX))
            .height(Length::Fixed(ICON_BOX))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into();
        }

        box_.into()
    }

    /// The title line: the title, then the author, then the slack that keeps the
    /// author against the title.
    fn title_line(item: &PaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let mut line = row![
            text(item.title.clone())
                .size(TITLE_SIZE)
                .color(tokens.default_text_color)
        ]
        .spacing(6.0)
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill);

        if !item.author.is_empty() {
            line = line.push(
                text(item.author.clone())
                    .size(AUTHOR_SIZE)
                    .color(tokens.subtext_0),
            );
        }

        line.into()
    }

    /// The loader tags, `height: 14px` each at `font-size: 10px`.
    fn tag_row(item: &PaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let mut tags = row![].spacing(4.0).align_y(alignment::Vertical::Center);

        for loader in &item.loaders {
            tags = tags.push(
                container(
                    text(loader.clone())
                        .size(LOADER_SIZE)
                        .color(tokens.subtext_1),
                )
                .height(Length::Fixed(TAG_HEIGHT))
                .padding(Padding::ZERO.horizontal(TAG_PADDING))
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center)
                .style(move |_| container::Style {
                    background: Some(Background::Color(tokens.surface_0)),
                    border: Border {
                        radius: TAG_RADIUS.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            );
        }

        tags.height(Length::Fixed(TAG_HEIGHT)).into()
    }
}

/// The state the palette draws while its list is empty, from the `.slint`'s
/// `empty-kind` chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyKind {
    /// Nothing to say: a sub-mode query that matched, or a mode with its own.
    None,
    /// The spinner, the online search is still running.
    Searching,
    /// Online, the query is empty, so there is nothing to search for.
    TypeToSearch,
    /// Online, the search failed.
    Failed,
    /// An instance sub-menu whose query matched none of its operations.
    NoMatches,
}

/// The command palette.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPaletteOverlay {
    visible: bool,
    mode: String,
    query: String,
    placeholder: String,
    breadcrumb: String,
    back_hint: String,
    close_hint: String,
    action: String,
    empty_text: String,
    items: Vec<PaletteItem>,
    items_content_height: f32,
    selected_key: String,
    hovered_key: String,
    selected_action_kind: String,
    online_searching: bool,
    online_error: bool,
    query_empty: bool,
    panel_width: Option<f32>,
}

impl CommandPaletteOverlay {
    /// The `.slint` default: closed, at the root mode.
    pub fn new() -> Self {
        Self::default()
    }

    /// `CommandPaletteState.visible`, and with it whether the overlay is drawn.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `CommandPaletteState.mode`: `"root"`, `"launch"`, `"instance-actions"` or
    /// `"search-online"`.
    pub fn mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = mode.into();
        self
    }

    /// `CommandPaletteState.query`.
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    /// `CommandText.placeholder(mode, source)`, resolved.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// `CommandText.breadcrumb(mode, source, target-name)`, resolved.
    pub fn breadcrumb(mut self, breadcrumb: impl Into<String>) -> Self {
        self.breadcrumb = breadcrumb.into();
        self
    }

    /// `CommandText.back-hint()`, resolved.
    pub fn back_hint(mut self, back_hint: impl Into<String>) -> Self {
        self.back_hint = back_hint.into();
        self
    }

    /// `CommandText.close-hint()`, resolved.
    pub fn close_hint(mut self, close_hint: impl Into<String>) -> Self {
        self.close_hint = close_hint.into();
        self
    }

    /// `CommandText.action(selected-action-kind)`, resolved.
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = action.into();
        self
    }

    /// `CommandText.empty(empty-kind, source)`, resolved.
    pub fn empty_text(mut self, empty_text: impl Into<String>) -> Self {
        self.empty_text = empty_text.into();
        self
    }

    /// `CommandPaletteState.items`, each carrying its own heading height.
    pub fn items(mut self, items: Vec<PaletteItem>) -> Self {
        self.items = items;
        self
    }

    /// `CommandPaletteState.items-content-height`.
    pub fn items_content_height(mut self, items_content_height: f32) -> Self {
        self.items_content_height = items_content_height;
        self
    }

    /// `CommandPaletteState.selected-key`.
    pub fn selected_key(mut self, selected_key: impl Into<String>) -> Self {
        self.selected_key = selected_key.into();
        self
    }

    /// `CommandPaletteState.hovered-key`.
    pub fn hovered_key(mut self, hovered_key: impl Into<String>) -> Self {
        self.hovered_key = hovered_key.into();
        self
    }

    /// `CommandPaletteState.selected-action-kind`, `""` when the selection has
    /// no action to offer.
    pub fn selected_action_kind(mut self, selected_action_kind: impl Into<String>) -> Self {
        self.selected_action_kind = selected_action_kind.into();
        self
    }

    /// `CommandPaletteState.online-searching`.
    pub fn online_searching(mut self, online_searching: bool) -> Self {
        self.online_searching = online_searching;
        self
    }

    /// `CommandPaletteState.online-error`.
    pub fn online_error(mut self, online_error: bool) -> Self {
        self.online_error = online_error;
        self
    }

    /// `CommandPaletteState.query-empty`.
    pub fn query_empty(mut self, query_empty: bool) -> Self {
        self.query_empty = query_empty;
        self
    }

    /// `width: max(600px, root.width - 500px)`. Without it, 600px stands alone;
    /// a widget cannot measure the window it is given.
    pub fn window_width(mut self, window_width: f32) -> Self {
        self.panel_width = Some(PANEL_MIN_WIDTH.max(window_width - PANEL_SIDE_INSET));
        self
    }

    /// The `.slint`'s `empty-kind` chain, in the order it tests.
    pub fn empty_kind(&self) -> EmptyKind {
        if self.mode == "instance-actions" && self.items.is_empty() {
            return EmptyKind::NoMatches;
        }

        if self.mode != "search-online" {
            return EmptyKind::None;
        }

        if self.online_searching {
            return EmptyKind::Searching;
        }

        if self.query_empty {
            return EmptyKind::TypeToSearch;
        }

        if self.online_error {
            return EmptyKind::Failed;
        }

        EmptyKind::None
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let visible = self.visible;

        let empty_height = if self.empty_kind() == EmptyKind::Searching {
            EMPTY_SEARCHING_HEIGHT
        } else {
            EMPTY_HEIGHT
        };
        let results_height =
            RESULTS_MAX_HEIGHT.min(self.items_content_height.max(empty_height) + RESULTS_PADDING);

        let panel = container(column![
            self.input_row(tokens),
            self.results(tokens, results_height),
            self.footer(tokens),
        ])
        .width(Length::Fixed(self.panel_width.unwrap_or(PANEL_MIN_WIDTH)))
        .height(Length::Fixed(
            INPUT_ROW_HEIGHT + results_height + FOOTER_HEIGHT + 2.0,
        ))
        .padding(1)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.base)),
            border: Border {
                radius: PANEL_RADIUS.into(),
                width: 1.0,
                color: transparentize(tokens.surface_1, 1.0 - PANEL_BORDER_ALPHA),
            },
            shadow: Shadow {
                color: PANEL_SHADOW,
                offset: Vector::ZERO,
                blur_radius: PANEL_SHADOW_BLUR,
            },
            ..container::Style::default()
        });

        let panel: Element<'static, Message> = Animate::enter(opaque(panel), visible)
            .opacity(0.0, 1.0)
            .scale(0.96, 1.0)
            .enter_duration(PANEL_ENTER)
            .enter_easing(Easing::Custom(panel_enter_curve))
            .leave_duration(PANEL_LEAVE)
            .leave_easing(Easing::EaseOutQuad)
            .into();

        let placement = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .align_y(alignment::Vertical::Top)
            .padding(Padding {
                top: PANEL_TOP,
                ..Padding::ZERO
            });

        // The scrim is beneath: `opaque` keeps a press on the panel from closing
        // it, and a press on the scrim (`clicked`) closes the palette.
        let scrim = mouse_area(
            iced::widget::space()
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::Close);

        let root: Element<'static, Message> = stack![scrim, placement]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'static, Message> = opaque(root);

        Animate::enter(root, visible)
            .opacity(1.0, 1.0)
            .enter_duration(PANEL_ENTER)
            .leave_duration(PALETTE_LEAVE)
            .gate(true)
            .into()
    }

    /// `input-row`: the search glyph, the placeholder and the text field.
    fn input_row(&self, tokens: Tokens) -> Element<'static, Message> {
        let placeholder = if self.placeholder.is_empty() {
            SEARCH.to_owned()
        } else {
            self.placeholder.clone()
        };
        let query = self.query.clone();

        let field = text_input(&placeholder, &query)
            .on_input(Message::QueryChanged)
            .on_submit(Message::Submit)
            .size(15.0)
            .padding(0)
            .width(Length::Fill)
            .style(move |_, _| text_input::Style {
                background: Background::Color(Color::TRANSPARENT),
                border: Border::default(),
                icon: tokens.default_text_color,
                placeholder: transparentize(tokens.default_text_color, 1.0 - PLACEHOLDER_ALPHA),
                value: tokens.default_text_color,
                selection: Color {
                    a: SELECTION_ALPHA,
                    ..tokens.default_text_color
                },
            });

        let line = row![
            container(
                AppIcon::new(tokens, "search")
                    .size(SEARCH_ICON)
                    .color(transparentize(
                        tokens.default_text_color,
                        1.0 - SEARCH_ALPHA
                    ))
            )
            .width(Length::Fixed(42.0))
            .padding(Padding::ZERO.horizontal(16.0))
            .align_y(alignment::Vertical::Center),
            field,
        ]
        .spacing(0.0)
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill);

        container(line)
            .width(Length::Fill)
            .height(Length::Fixed(INPUT_ROW_HEIGHT))
            .padding(Padding::ZERO.horizontal(16.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    width: 0.0,
                    color: transparentize(tokens.surface_1, 1.0 - DIVIDER_ALPHA),
                    radius: 0.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    }

    /// `results`: the row list, or the empty state.
    fn results(&self, tokens: Tokens, height: f32) -> Element<'static, Message> {
        let mut list = column![].width(Length::Fill).spacing(0.0);

        for (index, item) in self.items.iter().enumerate() {
            list = list.push(self.row_slot(tokens, item, index));
        }

        if self.items.is_empty() && self.empty_kind() != EmptyKind::None {
            list = list.push(self.empty_state(tokens));
        }

        let body = ScrollView::new(tokens, list)
            .height(Length::Fixed(height - RESULTS_PADDING))
            .view();

        container(body)
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .padding(Padding::ZERO.horizontal(6.0))
            .into()
    }

    /// One `row-slot`: the section heading a row carries, then the row itself.
    fn row_slot(
        &self,
        tokens: Tokens,
        item: &PaletteItem,
        index: usize,
    ) -> Element<'static, Message> {
        let row = PaletteRow::new(item.clone())
            .selected(item.key == self.selected_key)
            .hovered(item.key == self.hovered_key)
            .index(index)
            .view(tokens, Message::Press(index), Message::Hover(index));

        let mut slot = column![].width(Length::Fill).spacing(0.0);

        if item.label_height > 0.0 {
            slot = slot.push(
                container(
                    text(item.section_kind.clone())
                        .size(SECTION_SIZE)
                        .color(tokens.subtext_0),
                )
                .width(Length::Fill)
                .height(Length::Fixed(item.label_height))
                .padding(Padding::ZERO.horizontal(SECTION_INSET))
                .align_y(alignment::Vertical::Center),
            );
        }

        container(slot.push(row))
            .width(Length::Fill)
            .height(Length::Fixed(item.label_height + item.row_height))
            .into()
    }

    /// The spinner or the single line of text the empty state draws.
    fn empty_state(&self, tokens: Tokens) -> Element<'static, Message> {
        let height = if self.empty_kind() == EmptyKind::Searching {
            EMPTY_SEARCHING_HEIGHT
        } else {
            EMPTY_HEIGHT
        };

        let body: Element<'static, Message> = if self.empty_kind() == EmptyKind::Searching {
            Loading::new(tokens).size(EMPTY_SPINNER).into()
        } else {
            text(self.empty_text.clone())
                .size(TITLE_SIZE)
                .color(tokens.subtext_0)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .into()
        };

        container(body)
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .padding(Padding::ZERO.horizontal(16.0))
            .into()
    }

    /// `footer`: the breadcrumb on the left, the key hints on the right.
    fn footer(&self, tokens: Tokens) -> Element<'static, Message> {
        let breadcrumb = text(self.breadcrumb.clone())
            .size(FOOTER_SIZE)
            .color(tokens.subtext_0)
            .width(Length::Fill);

        let mut hints = row![].spacing(12.0).align_y(alignment::Vertical::Center);

        hints = hints.push(
            row![KeyCap::new("↑").view(tokens), KeyCap::new("↓").view(tokens),]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
        );

        if self.mode != "root" {
            hints = hints.push(
                row![
                    KeyCap::new("⌫").view(tokens),
                    text(self.back_hint.clone())
                        .size(FOOTER_SIZE)
                        .color(tokens.subtext_0),
                ]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
            );
        } else {
            hints = hints.push(
                row![
                    KeyCap::new("esc").view(tokens),
                    text(self.close_hint.clone())
                        .size(FOOTER_SIZE)
                        .color(tokens.subtext_0),
                ]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
            );
        }

        if !self.selected_action_kind.is_empty() {
            hints = hints.push(
                row![
                    text(self.action.clone())
                        .size(FOOTER_SIZE)
                        .color(tokens.default_text_color),
                    AppIcon::new(tokens, "corner-down-left")
                        .size(ACTION_ICON)
                        .color(tokens.default_text_color),
                ]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
            );
        }

        container(
            row![breadcrumb, hints]
                .spacing(12.0)
                .align_y(alignment::Vertical::Center)
                .height(Length::Fixed(FOOTER_LINE)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(FOOTER_HEIGHT))
        .padding(Padding {
            top: 8.0,
            left: FOOTER_INSET,
            right: FOOTER_INSET,
            bottom: 0.0,
        })
        .style(move |_| container::Style {
            border: Border {
                width: 1.0,
                color: transparentize(tokens.surface_1, 1.0 - DIVIDER_ALPHA),
                radius: CONTENT_RADIUS.into(),
            },
            ..container::Style::default()
        })
        .into()
    }
}

/// The overlay's interactions, one variant per `CommandPaletteState` or
/// `Navigation` call.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `CommandPaletteState.close`, from the scrim.
    Close,
    /// `CommandPaletteState.move-selection`: `↑` is `-1`, `↓` is `1`.
    MoveSelection(i32),
    /// `CommandPaletteState.back-to-root`, on a Backspace at the root of a
    /// sub-mode or an Escape after the query was cleared.
    BackToRoot,
    /// `CommandPaletteState.clear-query`, on an Escape with text in the field.
    ClearQuery,
    /// `Navigation.escape`, on an Escape at the root mode.
    Escape,
    /// `CommandPaletteState.query-changed`: the field's new value.
    QueryChanged(String),
    /// `CommandPaletteState.perform-selected`, on Enter.
    Submit,
    /// `CommandPaletteState.hover`: the row the pointer entered.
    Hover(usize),
    /// `CommandPaletteState.click`: the row pressed.
    Press(usize),
}

/// The palette controller message for one overlay press, if it has one.
pub fn binding_message(message: Message) -> Option<controller::Message> {
    use controller::Message as Binding;

    match message {
        Message::Close => Some(Binding::Close),
        Message::MoveSelection(delta) => Some(Binding::MoveSelection(delta)),
        Message::BackToRoot => Some(Binding::BackToRoot),
        Message::ClearQuery => Some(Binding::ClearQuery),
        Message::Escape => Some(Binding::Escape),
        Message::QueryChanged(query) => Some(Binding::QueryChanged(query)),
        Message::Submit | Message::Hover(_) | Message::Press(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn tokens() -> Tokens {
        Tokens::new(Flavor::Mocha, false)
    }

    #[test]
    fn a_hidden_palette_draws_nothing() {
        let palette = CommandPaletteOverlay::new();

        assert!(!palette.visible);
        let _: Element<'_, Message> = palette.view(tokens());
    }

    #[test]
    fn the_root_mode_has_no_empty_state() {
        let palette = CommandPaletteOverlay::new().mode("root").visible(true);

        assert_eq!(palette.empty_kind(), EmptyKind::None);
        let _: Element<'_, Message> = palette.view(tokens());
    }

    #[test]
    fn an_instance_sub_menu_reports_its_own_empty_kind() {
        let palette = CommandPaletteOverlay::new().mode("instance-actions");

        assert_eq!(palette.empty_kind(), EmptyKind::NoMatches);
    }

    #[test]
    fn the_online_modes_tests_run_in_the_sources_order() {
        let searching = CommandPaletteOverlay::new()
            .mode("search-online")
            .online_searching(true)
            .query_empty(true)
            .online_error(true);
        let empty = CommandPaletteOverlay::new()
            .mode("search-online")
            .query_empty(true)
            .online_error(true);
        let failed = CommandPaletteOverlay::new()
            .mode("search-online")
            .online_error(true);

        assert_eq!(searching.empty_kind(), EmptyKind::Searching);
        assert_eq!(empty.empty_kind(), EmptyKind::TypeToSearch);
        assert_eq!(failed.empty_kind(), EmptyKind::Failed);
    }

    #[test]
    fn every_row_is_drawn_with_its_selection() {
        let palette = CommandPaletteOverlay::new()
            .visible(true)
            .mode("root")
            .selected_key("launch-instance")
            .items(vec![
                PaletteItem::new("launch-instance")
                    .title("Launch")
                    .row_height(45.0)
                    .label_height(17.0)
                    .section_kind("Commands"),
                PaletteItem::new("add-account")
                    .title("Add account")
                    .row_height(45.0),
            ]);

        let _: Element<'_, Message> = palette.view(tokens());
    }

    #[test]
    fn the_panel_width_is_at_least_six_hundred() {
        let narrow = CommandPaletteOverlay::new().window_width(900.0);
        let wide = CommandPaletteOverlay::new().window_width(1600.0);

        assert_eq!(narrow.panel_width, Some(PANEL_MIN_WIDTH));
        assert_eq!(wide.panel_width, Some(1100.0));
    }
}
