// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The command palette overlay: input, results list, footer and panel animation.
//!
//! A widget owns no timer, so the search debounce and the scroll into view belong to the caller.

pub mod controller;
pub(crate) mod search;

use controller::{Mode, Source};

use std::time::Duration;

use iced::advanced::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{
    Alignment as TextAlignment, LineHeight, Paragraph as _, Shaping, Text as TextLayout, Wrapping,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::Instant;
use iced::widget::{column, container, image, mouse_area, opaque, row, stack, text, text_input};
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Padding, Pixels, Point,
    Rectangle, Shadow, Size, Theme, Transformation, Vector, alignment, mouse, window,
};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Loading, ScrollView};

pub const INPUT_ID: &str = "command-palette-input";
pub const LIST_ID: &str = "command-palette-results";

const PANEL_ENTER: Duration = Duration::from_millis(150);
const PANEL_LEAVE: Duration = Duration::from_millis(120);
const RESULTS_EASE: Duration = Duration::from_millis(200);

fn panel_scale_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

fn results_curve(x: f32) -> f32 {
    cubic_bezier(0.215, 0.61, 0.355, 1.0, x)
}

const PANEL_TOP: f32 = 4.0;
const PANEL_RADIUS: f32 = 12.0;
const CONTENT_RADIUS: f32 = 11.0;

const PANEL_MIN_WIDTH: f32 = 600.0;
const PANEL_SIDE_INSET: f32 = 500.0;

const PANEL_HEIGHT_BASE: f32 = 76.0;

const INPUT_ROW_HEIGHT: f32 = 41.0;
const INPUT_TOP: f32 = 12.0;
const INPUT_FIELD_HEIGHT: f32 = 16.0;
const INPUT_LEFT: f32 = 16.0;
const INPUT_RIGHT: f32 = 16.0;
const INPUT_SPACING: f32 = 10.0;

const RESULTS_MAX_HEIGHT: f32 = 320.0;
const RESULTS_PADDING: f32 = 12.0;
const RESULTS_INSET: f32 = 6.0;

const EMPTY_SEARCHING_HEIGHT: f32 = 72.0;
const EMPTY_HEIGHT: f32 = 61.0;

const EMPTY_SPINNER: f32 = 24.0;

const FOOTER_HEIGHT: f32 = 31.0;
const FOOTER_TOP: f32 = 8.0;

const ROW_INSET: f32 = 8.0;
const ROW_PADDING: f32 = 10.0;
const ROW_SPACING: f32 = 10.0;
const ROW_RADIUS: f32 = 8.0;

const ICON_BOX: f32 = 24.0;
const ROW_ICON: f32 = 18.0;
const IMAGE_RADIUS: f32 = 4.0;

const TITLE_SIZE: f32 = 13.0;
const AUTHOR_SIZE: f32 = 11.0;
const LOADER_SIZE: f32 = 10.0;
const SUBTITLE_SIZE: f32 = 12.0;

const MAIN_LINE: f32 = 13.0;
const MAIN_WITH_TAGS: f32 = 30.0;
const TAG_TOP: f32 = 16.0;
const TITLE_GAP: f32 = 6.0;

const TAG_HEIGHT: f32 = 14.0;
const TAG_RADIUS: f32 = 4.0;
const TAG_PADDING: f32 = 5.0;

const SECTION_SIZE: f32 = 11.0;
const SECTION_INSET: f32 = 10.0;
const SECTION_TOP: f32 = 6.0;
const SECTION_LINE: f32 = 11.0;

const KEYCAP_HEIGHT: f32 = 13.0;
const KEYCAP_RADIUS: f32 = 4.0;
const KEYCAP_SIZE: f32 = 11.0;
const KEYCAP_PADDING: f32 = 5.0;

const FOOTER_INSET: f32 = 12.0;
const FOOTER_LINE: f32 = 14.0;
const FOOTER_SIZE: f32 = 12.0;

const SEARCH_ICON: f32 = 16.0;
const CHEVRON_ICON: f32 = 14.0;
const ACTION_ICON: f32 = 14.0;

const PANEL_BORDER_ALPHA: f32 = 0.9;
const DIVIDER_ALPHA: f32 = 0.8;

const ICON_ALPHA: f32 = 0.85;
const SEARCH_ALPHA: f32 = 0.8;
const PLACEHOLDER_ALPHA: f32 = 0.5;

const PANEL_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x71 as f32 / 255.0,
};
const PANEL_SHADOW_BLUR: f32 = 50.0;

const SELECTION_ALPHA: f32 = 0.3;

const SEARCH: &str = "Search";

/// Scales the alpha by `1 - amount`.
fn transparentize(color: Color, amount: f32) -> Color {
    Color {
        a: color.a * (1.0 - amount),
        ..color
    }
}

/// The translated title a row carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TitleKind {
    #[default]
    None,
    LaunchInstance,
    CreateInstance,
    AddAccount,
    SearchModrinth,
    SearchCurseForge,
    InstanceLaunch,
    InstanceSettings,
    InstanceSaves,
    InstanceMods,
    InstanceResourcepacks,
}

/// The translated project type a row's subtitle names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubtitleKind {
    #[default]
    None,
    Mod,
    Modpack,
    Resourcepack,
    Shader,
}

/// The footer hint a row offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActionKind {
    #[default]
    None,
    Open,
    Launch,
}

/// The heading drawn above a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SectionKind {
    #[default]
    None,
    Commands,
    Instances,
    Results,
}

/// One result.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPaletteItem {
    key: String,
    title: String,
    title_kind: TitleKind,
    author: String,
    loaders: Vec<String>,
    subtitle: String,
    subtitle_kind: SubtitleKind,
    icon: String,
    icon_is_brand: bool,
    icon_image: Option<image::Handle>,
    has_icon_image: bool,
    has_children: bool,
    row_height: f32,
    label_height: f32,
    section_kind: SectionKind,
}

impl CommandPaletteItem {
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

    /// `title`, the source string or data the row carries.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn title_kind(mut self, title_kind: TitleKind) -> Self {
        self.title_kind = title_kind;
        self
    }

    /// `author`, or `""`.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = author.into();
        self
    }

    pub fn loaders(mut self, loaders: Vec<String>) -> Self {
        self.loaders = loaders;
        self
    }

    /// `subtitle`, the text on the right of the title line.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn subtitle_kind(mut self, subtitle_kind: SubtitleKind) -> Self {
        self.subtitle_kind = subtitle_kind;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn icon_is_brand(mut self, icon_is_brand: bool) -> Self {
        self.icon_is_brand = icon_is_brand;
        self
    }

    pub fn icon_image(mut self, icon_image: image::Handle) -> Self {
        self.icon_image = Some(icon_image);
        self
    }

    pub fn has_icon_image(mut self, has_icon_image: bool) -> Self {
        self.has_icon_image = has_icon_image;
        self
    }

    pub fn has_children(mut self, has_children: bool) -> Self {
        self.has_children = has_children;
        self
    }

    pub fn row_height(mut self, row_height: f32) -> Self {
        self.row_height = row_height;
        self
    }

    pub fn label_height(mut self, label_height: f32) -> Self {
        self.label_height = label_height;
        self
    }

    pub fn section_kind(mut self, section_kind: SectionKind) -> Self {
        self.section_kind = section_kind;
        self
    }
}

/// A keyboard key cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyCap {
    text: &'static str,
}

impl KeyCap {
    /// A cap for `text`, which is always a literal.
    pub fn new(text: &'static str) -> Self {
        Self { text }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    /// The cap does not measure its glyph, so it pads the text instead, which keeps
    /// a one-glyph cap close to the design width.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        container(
            text(self.text)
                .size(KEYCAP_SIZE)
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.subtext_0),
        )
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

/// One row of the result list.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandPaletteRow {
    item: CommandPaletteItem,
    selected: bool,
    hovered: bool,
    index: usize,
}

impl CommandPaletteRow {
    /// A row that is neither selected nor hovered.
    pub fn new(item: CommandPaletteItem) -> Self {
        Self {
            item,
            selected: false,
            hovered: false,
            index: 0,
        }
    }

    pub fn item(mut self, item: CommandPaletteItem) -> Self {
        self.item = item;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// `index`, reported back by both callbacks.
    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn view(
        self,
        tokens: Tokens,
        on_press: Message,
        on_move: Message,
    ) -> Element<'static, Message> {
        let item = self.item;
        let index = self.index;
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
            .on_exit(Message::HoverOut(index))
            .into()
    }

    fn content(item: &CommandPaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let main_height = if item.loaders.is_empty() {
            MAIN_LINE
        } else {
            MAIN_WITH_TAGS
        };

        let mut main = column![Self::title_line(item, tokens)]
            .width(Length::Fill)
            .height(Length::Fixed(main_height))
            .spacing(TAG_TOP - MAIN_LINE)
            .clip(true);

        if !item.loaders.is_empty() {
            main = main.push(Self::tag_row(item, tokens));
        }

        let mut line = row![Self::icon_box(item, tokens), main]
            .spacing(ROW_SPACING)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fill)
            .width(Length::Fill)
            .clip(true);

        let subtitle = subtitle_text(item.subtitle_kind, &item.subtitle);
        if item.subtitle_kind != SubtitleKind::None || !item.subtitle.is_empty() {
            line = line.push(
                text(subtitle)
                    .size(SUBTITLE_SIZE)
                    .font(tokens.body_font())
                    .line_height(1.0)
                    .color(tokens.subtext_0)
                    .height(Length::Fixed(SUBTITLE_SIZE))
                    .wrapping(Wrapping::None),
            );
        }

        if item.has_children {
            line = line.push(
                AppIcon::new(tokens, "chevron-forward")
                    .size(CHEVRON_ICON)
                    .color(tokens.overlay_1),
            );
        }

        line.into()
    }

    fn icon_box(item: &CommandPaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let box_ = container(iced::widget::space())
            .width(Length::Fixed(ICON_BOX))
            .height(Length::Fixed(ICON_BOX));

        if let Some(handle) = item.icon_image.clone().filter(|_| item.has_icon_image) {
            let picture = image(handle)
                .width(Length::Fixed(ROW_ICON))
                .height(Length::Fixed(ROW_ICON))
                .content_fit(ContentFit::Cover)
                .border_radius(IMAGE_RADIUS);

            return container(picture)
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
    fn title_line(item: &CommandPaletteItem, tokens: Tokens) -> Element<'static, Message> {
        TitleLine::new(
            tokens,
            title_text(item.title_kind, &item.title),
            author_text(&item.author),
        )
        .into()
    }

    fn tag_row(item: &CommandPaletteItem, tokens: Tokens) -> Element<'static, Message> {
        let mut tags = row![]
            .spacing(4.0)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fixed(TAG_HEIGHT))
            .width(Length::Fill);

        for loader in &item.loaders {
            let label = crate::overlays::content::controller::loader_name(loader);
            tags = tags.push(
                container(
                    text(label.to_owned())
                        .size(LOADER_SIZE)
                        .font(tokens.body_font())
                        .line_height(1.0)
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

        tags.into()
    }
}

/// The title line of a row: a shrinkable title, the author and the slack that
/// keeps the author against the title.
struct TitleLine {
    tokens: Tokens,
    title_text: String,
    author_text: String,
    title: Element<'static, Message>,
    author: Element<'static, Message>,
}

impl TitleLine {
    fn new(tokens: Tokens, title: String, author: String) -> Self {
        let title_element = container(
            text(title.clone())
                .size(TITLE_SIZE)
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.default_text_color)
                .height(Length::Fixed(MAIN_LINE))
                .width(Length::Fill)
                .align_y(alignment::Vertical::Center)
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .height(Length::Fixed(MAIN_LINE))
        .clip(true)
        .into();

        let author_element = container(
            text(author.clone())
                .size(AUTHOR_SIZE)
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.subtext_0)
                .align_x(alignment::Horizontal::Right)
                .align_y(alignment::Vertical::Center)
                .height(Length::Fixed(MAIN_LINE))
                .width(Length::Fill)
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .height(Length::Fixed(MAIN_LINE))
        .clip(true)
        .into();

        Self {
            tokens,
            title_text: title,
            author_text: author,
            title: title_element,
            author: author_element,
        }
    }

    fn measure(&self, content: &str, size: f32, align: TextAlignment) -> f32 {
        type ParagraphOf = <iced::Renderer as iced::advanced::text::Renderer>::Paragraph;
        let paragraph = <ParagraphOf as iced::advanced::text::Paragraph>::with_text(TextLayout {
            content,
            bounds: Size::new(f32::INFINITY, MAIN_LINE),
            size: Pixels(size),
            line_height: LineHeight::Relative(1.0),
            font: self.tokens.body_font(),
            align_x: align,
            align_y: alignment::Vertical::Center,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        });
        paragraph.min_width()
    }
}

impl Widget<Message, Theme, iced::Renderer> for TitleLine {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(MAIN_LINE))
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(MAIN_LINE))
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.title.as_widget()),
            Tree::new(self.author.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.title.as_widget(), self.author.as_widget()]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let title_ideal = self.measure(&self.title_text, TITLE_SIZE, TextAlignment::Left);
        let author_ideal = if self.author_text.is_empty() {
            0.0
        } else {
            self.measure(&self.author_text, AUTHOR_SIZE, TextAlignment::Right)
        };
        let gaps = if self.author_text.is_empty() {
            TITLE_GAP
        } else {
            TITLE_GAP * 2.0
        };
        let title_width = title_ideal
            .min((width - author_ideal - gaps).max(0.0))
            .max(0.0);
        let author_width = author_ideal.max(0.0);

        let title_node = self.title.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(
                Size::new(title_width, MAIN_LINE),
                Size::new(title_width, MAIN_LINE),
            ),
        );
        let author_node = self.author.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(
                Size::new(author_width, MAIN_LINE),
                Size::new(author_width, MAIN_LINE),
            ),
        );
        let author_x = if self.author_text.is_empty() {
            0.0
        } else {
            title_width + TITLE_GAP
        };

        layout::Node::with_children(
            Size::new(width, MAIN_LINE),
            vec![
                title_node.move_to(Point::new(0.0, 0.0)),
                author_node.move_to(Point::new(author_x, 0.0)),
            ],
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut children = layout.children();
        if let Some(child) = children.next() {
            self.title.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
        if let Some(child) = children.next() {
            self.author.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
    }
}

impl From<TitleLine> for Element<'static, Message> {
    fn from(line: TitleLine) -> Self {
        Self::new(line)
    }
}

/// The state the command palette draws while its list is empty.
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

/// The panel's phase tracks: the entrance and leave of the panel (opacity and
struct PanelState {
    alpha: Animation<f32>,
    alpha_value: f32,
    scale: Animation<f32>,
    scale_value: f32,
    results: Animation<f32>,
    results_value: f32,
    results_target: f32,
    shown_target: f32,
    started: bool,
}

impl PanelState {
    fn new(results_target: f32) -> Self {
        Self {
            alpha: Animation::new(0.0),
            alpha_value: 0.0,
            scale: Animation::new(0.0),
            scale_value: 0.0,
            results: Animation::new(results_target),
            results_value: results_target,
            results_target,
            shown_target: 0.0,
            started: false,
        }
    }

    fn start(&mut self, target: f32, now: Instant) {
        let (duration, alpha_easing, scale_easing) = if target > self.shown_target {
            (
                PANEL_ENTER,
                Easing::EaseOutQuad,
                Easing::Custom(panel_scale_enter_curve),
            )
        } else {
            (PANEL_LEAVE, Easing::EaseOutQuad, Easing::EaseOutQuad)
        };

        self.alpha = Animation::new(self.alpha_value)
            .duration(duration)
            .easing(alpha_easing);
        self.alpha.go_mut(target, now);

        self.scale = Animation::new(self.scale_value)
            .duration(duration)
            .easing(scale_easing);
        self.scale.go_mut(target, now);
    }
}

/// The panel itself: its border, shadow, the three bands inside it and the
/// phase machine that drives their entrance, leave and height changes.
struct CommandPaletteBody {
    tokens: Tokens,
    panel_width: f32,
    results_target: f32,
    visible: bool,
    input: Element<'static, Message>,
    results: Element<'static, Message>,
    footer: Element<'static, Message>,
}

impl Widget<Message, Theme, iced::Renderer> for CommandPaletteBody {
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.panel_width),
            Length::Fixed(PANEL_HEIGHT_BASE + self.results_target),
        )
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.panel_width),
            Length::Fixed(PANEL_HEIGHT_BASE + self.results_target),
        )
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.input.as_widget()),
            Tree::new(self.results.as_widget()),
            Tree::new(self.footer.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[
            self.input.as_widget(),
            self.results.as_widget(),
            self.footer.as_widget(),
        ]);
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PanelState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(PanelState::new(self.results_target))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_ref::<PanelState>();
        let results_value = state.results_value.max(0.0);
        let panel_height = PANEL_HEIGHT_BASE + results_value;
        let content_width = (self.panel_width - 2.0).max(0.0);
        let content_height = (panel_height - 2.0).max(0.0);

        let input_height = INPUT_ROW_HEIGHT;
        let footer_y = 1.0 + (content_height - FOOTER_HEIGHT).max(0.0);

        let input_node = self.input.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(
                Size::new(content_width, input_height),
                Size::new(content_width, input_height),
            ),
        );
        let results_node = self.results.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(
                Size::new(content_width, results_value),
                Size::new(content_width, results_value),
            ),
        );
        let footer_node = self.footer.as_widget_mut().layout(
            &mut tree.children[2],
            renderer,
            &layout::Limits::new(
                Size::new(content_width, FOOTER_HEIGHT),
                Size::new(content_width, FOOTER_HEIGHT),
            ),
        );

        layout::Node::with_children(
            Size::new(self.panel_width, panel_height),
            vec![
                input_node.move_to(Point::new(1.0, 1.0)),
                results_node.move_to(Point::new(1.0, 1.0 + input_height)),
                footer_node.move_to(Point::new(1.0, footer_y)),
            ],
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let mut children = layout.children();
            if let Some(child) = children.next() {
                self.input.as_widget_mut().operate(
                    &mut tree.children[0],
                    child,
                    renderer,
                    operation,
                );
            }
            if let Some(child) = children.next() {
                self.results.as_widget_mut().operate(
                    &mut tree.children[1],
                    child,
                    renderer,
                    operation,
                );
            }
            if let Some(child) = children.next() {
                self.footer.as_widget_mut().operate(
                    &mut tree.children[2],
                    child,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let redraw_now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };

        {
            let state = tree.state.downcast_mut::<PanelState>();
            let target = if self.visible { 1.0 } else { 0.0 };

            if !state.started {
                state.started = true;
                if (target - state.shown_target).abs() > f32::EPSILON {
                    let now = redraw_now.unwrap_or_else(Instant::now);
                    state.start(target, now);
                    shell.request_redraw();
                }
                state.shown_target = target;
            } else if state.shown_target != target {
                let now = redraw_now.unwrap_or_else(Instant::now);
                state.start(target, now);
                state.shown_target = target;
                shell.request_redraw();
            }

            if state.results_target != self.results_target {
                let now = redraw_now.unwrap_or_else(Instant::now);
                state.results = Animation::new(state.results_value)
                    .duration(RESULTS_EASE)
                    .easing(Easing::Custom(results_curve));
                state.results.go_mut(self.results_target, now);
                state.results_target = self.results_target;
                shell.request_redraw();
            }

            let mut results_changed = false;

            if let Some(now) = redraw_now {
                state.alpha_value = state.alpha.interpolate_with(|value| value, now);
                state.scale_value = state.scale.interpolate_with(|value| value, now);

                let results_value = state.results.interpolate_with(|value| value, now);
                if (results_value - state.results_value).abs() > 0.001 {
                    state.results_value = results_value;
                    results_changed = true;
                }

                if state.alpha.is_animating(now)
                    || state.scale.is_animating(now)
                    || state.results.is_animating(now)
                {
                    shell.request_redraw();
                } else {
                    state.alpha_value = state.shown_target;
                    state.scale_value = state.shown_target;
                    if (state.results_value - self.results_target).abs() > 0.001 {
                        state.results_value = self.results_target;
                        results_changed = true;
                    }
                }
            }

            if results_changed {
                shell.invalidate_layout();
            }
        }

        let mut children = layout.children();
        if let Some(child) = children.next() {
            self.input.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if let Some(child) = children.next() {
            self.results.as_widget_mut().update(
                &mut tree.children[1],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if let Some(child) = children.next() {
            self.footer.as_widget_mut().update(
                &mut tree.children[2],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<PanelState>();
        let opacity = state.alpha_value.clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return;
        }

        let scale = 0.96 + 0.04 * state.scale_value;
        let bounds = layout.bounds();
        let origin = Point::new(bounds.x + bounds.width / 2.0, bounds.y);
        let transformation = Transformation::translate(origin.x, origin.y)
            * Transformation::scale(scale)
            * Transformation::translate(-origin.x, -origin.y);

        let tokens = self.tokens;
        let draw_panel = |renderer: &mut iced::Renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: transparentize(tokens.surface_1, 1.0 - PANEL_BORDER_ALPHA),
                        width: 1.0,
                        radius: PANEL_RADIUS.into(),
                    },
                    shadow: Shadow {
                        color: PANEL_SHADOW,
                        offset: Vector::ZERO,
                        blur_radius: PANEL_SHADOW_BLUR,
                    },
                    snap: true,
                },
                Background::Color(tokens.base),
            );

            let mut children = layout.children();
            if let Some(child) = children.next() {
                self.input.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child,
                    cursor,
                    viewport,
                );
            }
            if let Some(child) = children.next() {
                self.results.as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    child,
                    cursor,
                    viewport,
                );
            }
            if let Some(child) = children.next() {
                self.footer.as_widget().draw(
                    &tree.children[2],
                    renderer,
                    theme,
                    style,
                    child,
                    cursor,
                    viewport,
                );
            }
        };

        if opacity >= 0.999 && (scale - 1.0).abs() < 0.001 {
            draw_panel(renderer);
        } else if opacity >= 0.999 {
            renderer.with_transformation(transformation, draw_panel);
        } else {
            let margin = 70.0 + bounds.width.max(bounds.height) * (scale - 1.0).abs() + 2.0;
            let group_bounds = Rectangle {
                x: bounds.x - margin,
                y: bounds.y - margin,
                width: bounds.width + margin * 2.0,
                height: bounds.height + margin * 2.0,
            };
            renderer.with_group(
                group_bounds,
                renderer::Group::opacity(opacity),
                |renderer| {
                    renderer.with_transformation(transformation, draw_panel);
                },
            );
        }
    }
}

impl From<CommandPaletteBody> for Element<'static, Message> {
    fn from(panel: CommandPaletteBody) -> Self {
        Self::new(panel)
    }
}

pub fn results_height(content_height: f32, empty_kind: EmptyKind) -> f32 {
    let empty_height = if empty_kind == EmptyKind::Searching {
        EMPTY_SEARCHING_HEIGHT
    } else {
        EMPTY_HEIGHT
    };
    RESULTS_MAX_HEIGHT.min(content_height.max(empty_height) + RESULTS_PADDING)
}

pub fn results_viewport_height(content_height: f32, empty_kind: EmptyKind) -> f32 {
    (results_height(content_height, empty_kind) - RESULTS_PADDING).max(0.0)
}

/// The command palette.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandPaletteOverlay {
    visible: bool,
    mode: Mode,
    source: Source,
    target_name: String,
    query: String,
    items: Vec<CommandPaletteItem>,
    items_content_height: f32,
    selected_key: String,
    hovered_key: String,
    selected_action_kind: ActionKind,
    online_searching: bool,
    online_error: bool,
    query_empty: bool,
    panel_width: Option<f32>,
}

impl CommandPaletteOverlay {
    /// The default: closed, at the root mode.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn mode(mut self, mode: Mode) -> Self {
        self.mode = mode;
        self
    }

    pub fn source(mut self, source: Source) -> Self {
        self.source = source;
        self
    }

    /// The instance an instance sub-menu acts on, which the breadcrumb names.
    pub fn target_name(mut self, target_name: impl Into<String>) -> Self {
        self.target_name = target_name.into();
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn items(mut self, items: Vec<CommandPaletteItem>) -> Self {
        self.items = items;
        self
    }

    pub fn items_content_height(mut self, items_content_height: f32) -> Self {
        self.items_content_height = items_content_height;
        self
    }

    pub fn selected_key(mut self, selected_key: impl Into<String>) -> Self {
        self.selected_key = selected_key.into();
        self
    }

    pub fn hovered_key(mut self, hovered_key: impl Into<String>) -> Self {
        self.hovered_key = hovered_key.into();
        self
    }

    pub fn selected_action_kind(mut self, selected_action_kind: ActionKind) -> Self {
        self.selected_action_kind = selected_action_kind;
        self
    }

    pub fn online_searching(mut self, online_searching: bool) -> Self {
        self.online_searching = online_searching;
        self
    }

    pub fn online_error(mut self, online_error: bool) -> Self {
        self.online_error = online_error;
        self
    }

    pub fn query_empty(mut self, query_empty: bool) -> Self {
        self.query_empty = query_empty;
        self
    }

    pub fn window_width(mut self, window_width: f32) -> Self {
        self.panel_width = Some(PANEL_MIN_WIDTH.max(window_width - PANEL_SIDE_INSET));
        self
    }

    /// The empty state, in the order it is tested.
    pub fn empty_kind(&self) -> EmptyKind {
        if self.mode == Mode::InstanceActions && self.items.is_empty() {
            return EmptyKind::NoMatches;
        }

        if self.mode != Mode::SearchOnline {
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

    /// The results area's height: `min(320px, max(content, empty) + 12px)`.
    pub fn results_height(&self) -> f32 {
        results_height(self.items_content_height, self.empty_kind())
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let results_height = self.results_height();
        let panel_width = self.panel_width.unwrap_or(PANEL_MIN_WIDTH);

        let panel: Element<'static, Message> = CommandPaletteBody {
            tokens,
            panel_width,
            results_target: results_height,
            visible: self.visible,
            input: self.input_row(tokens),
            results: self.results(tokens),
            footer: self.footer(tokens),
        }
        .into();

        // Swallows presses and the wheel over the panel so only the scrim closes
        // it and the screens beneath do not scroll.
        let panel: Element<'static, Message> = mouse_area(panel)
            .on_press(Message::Consumed)
            .on_scroll(|_| Message::Consumed)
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

        // The scrim is beneath: a press on it closes the command palette and the wheel is
        // taken so the screens behind do not scroll.
        let scrim = mouse_area(
            iced::widget::space()
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::Close)
        .on_scroll(|_| Message::Consumed);

        opaque(
            stack![scrim, placement]
                .width(Length::Fill)
                .height(Length::Fill),
        )
    }

    fn input_row(&self, tokens: Tokens) -> Element<'static, Message> {
        let placeholder = placeholder_text(self.mode, self.source);
        let placeholder = if placeholder.is_empty() {
            SEARCH.to_owned()
        } else {
            placeholder
        };
        let query = self.query.clone();

        let field = text_input(&placeholder, &query)
            .id(iced::widget::Id::new(INPUT_ID))
            .on_input(Message::QueryChanged)
            .on_submit(Message::Submit)
            .size(Pixels(15.0))
            .font(tokens.body_font())
            .line_height(LineHeight::Relative(1.0))
            .padding(Padding::ZERO)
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

        let icon = container(AppIcon::new(tokens, "search").size(SEARCH_ICON).color(
            transparentize(tokens.default_text_color, 1.0 - SEARCH_ALPHA),
        ))
        .width(Length::Fixed(SEARCH_ICON))
        .height(Length::Fixed(SEARCH_ICON))
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center);

        let line = row![
            icon,
            container(field)
                .width(Length::Fill)
                .height(Length::Fixed(INPUT_FIELD_HEIGHT))
                .align_y(alignment::Vertical::Center),
        ]
        .spacing(INPUT_SPACING)
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill)
        .height(Length::Fixed(INPUT_FIELD_HEIGHT));

        let top = container(line)
            .width(Length::Fill)
            .height(Length::Fixed(INPUT_ROW_HEIGHT - 1.0))
            .padding(Padding {
                top: INPUT_TOP,
                right: INPUT_RIGHT,
                bottom: INPUT_ROW_HEIGHT - 1.0 - INPUT_TOP - INPUT_FIELD_HEIGHT,
                left: INPUT_LEFT,
            });

        let divider = container(iced::widget::space())
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(move |_| container::Style {
                background: Some(Background::Color(transparentize(
                    tokens.surface_1,
                    1.0 - DIVIDER_ALPHA,
                ))),
                ..container::Style::default()
            });

        column![top, divider]
            .width(Length::Fill)
            .height(Length::Fixed(INPUT_ROW_HEIGHT))
            .spacing(0.0)
            .into()
    }

    fn results(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut list = column![].width(Length::Fill).spacing(0.0);

        for (index, item) in self.items.iter().enumerate() {
            list = list.push(self.row_slot(tokens, item, index));
        }

        if self.items.is_empty() && self.empty_kind() != EmptyKind::None {
            list = list.push(self.empty_state(tokens));
        }

        let body = ScrollView::new(tokens, list)
            .id(iced::widget::Id::new(LIST_ID))
            .height(Length::Fill)
            .on_scroll(|viewport| Message::Scrolled(viewport.absolute_offset().y))
            .view();

        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: RESULTS_INSET,
                right: RESULTS_INSET,
                bottom: RESULTS_INSET,
                left: RESULTS_INSET,
            })
            .into()
    }

    fn row_slot(
        &self,
        tokens: Tokens,
        item: &CommandPaletteItem,
        index: usize,
    ) -> Element<'static, Message> {
        let row = CommandPaletteRow::new(item.clone())
            .selected(item.key == self.selected_key)
            .hovered(item.key == self.hovered_key)
            .index(index)
            .view(tokens, Message::Press(index), Message::Hover(index));

        let mut slot = column![].width(Length::Fill).spacing(0.0);

        if item.label_height > 0.0 {
            let label = container(
                text(section_text(item.section_kind))
                    .size(SECTION_SIZE)
                    .font(tokens.body_font())
                    .line_height(1.0)
                    .color(tokens.subtext_0)
                    .width(Length::Fill)
                    .height(Length::Fixed(SECTION_LINE))
                    .wrapping(Wrapping::None),
            )
            .width(Length::Fill)
            .height(Length::Fixed(item.label_height))
            .padding(Padding {
                top: SECTION_TOP,
                right: SECTION_INSET,
                bottom: 0.0,
                left: SECTION_INSET,
            })
            .align_y(alignment::Vertical::Top);

            slot = slot.push(label);
        }

        slot = slot.push(row);

        container(slot)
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
            text(empty_text(self.empty_kind(), self.source))
                .size(TITLE_SIZE)
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.subtext_0)
                .width(Length::Fill)
                .height(Length::Fixed(TITLE_SIZE))
                .align_x(alignment::Horizontal::Center)
                .wrapping(Wrapping::None)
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

    fn footer(&self, tokens: Tokens) -> Element<'static, Message> {
        let breadcrumb = container(
            text(breadcrumb_text(self.mode, self.source, &self.target_name))
                .size(FOOTER_SIZE)
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.subtext_0)
                .width(Length::Fill)
                .height(Length::Fixed(FOOTER_LINE))
                .align_y(alignment::Vertical::Center)
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .height(Length::Fixed(FOOTER_LINE))
        .clip(true);

        let mut hints = row![].spacing(12.0).align_y(alignment::Vertical::Center);

        hints = hints.push(
            row![KeyCap::new("↑").view(tokens), KeyCap::new("↓").view(tokens),]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
        );

        let hint_text = |label: String, color: iced::Color| {
            text(label)
                .size(FOOTER_SIZE)
                .font(tokens.body_font())
                .line_height(1.0)
                .color(color)
                .height(Length::Fixed(FOOTER_LINE))
                .align_y(alignment::Vertical::Center)
                .wrapping(Wrapping::None)
        };

        if self.mode != Mode::Root {
            hints = hints.push(
                row![
                    KeyCap::new("⌫").view(tokens),
                    hint_text(
                        crate::localization::command_palette::command_text::back().to_owned(),
                        tokens.subtext_0,
                    ),
                ]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
            );
        } else {
            hints = hints.push(
                row![
                    KeyCap::new("esc").view(tokens),
                    hint_text(
                        crate::localization::command_palette::command_text::close().to_owned(),
                        tokens.subtext_0,
                    ),
                ]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
            );
        }

        if self.selected_action_kind != ActionKind::None {
            hints = hints.push(
                row![
                    hint_text(
                        action_text(self.selected_action_kind),
                        tokens.default_text_color,
                    ),
                    AppIcon::new(tokens, "corner-down-left")
                        .size(ACTION_ICON)
                        .color(tokens.default_text_color),
                ]
                .spacing(4.0)
                .align_y(alignment::Vertical::Center),
            );
        }

        let line = row![breadcrumb, hints]
            .spacing(12.0)
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_LINE));

        container(line)
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_HEIGHT))
            .padding(Padding {
                top: FOOTER_TOP,
                right: FOOTER_INSET,
                bottom: 0.0,
                left: FOOTER_INSET,
            })
            .style(move |_| container::Style {
                border: Border {
                    width: 1.0,
                    color: transparentize(tokens.surface_1, 1.0 - DIVIDER_ALPHA),
                    // The footer's bottom corners are clipped by the content box's
                    // 11px radius; its top corners are square.
                    radius: Radius {
                        top_left: 0.0,
                        top_right: 0.0,
                        bottom_right: CONTENT_RADIUS,
                        bottom_left: CONTENT_RADIUS,
                    },
                },
                ..container::Style::default()
            })
            .into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Close,
    MoveSelection(i32),
    BackToRoot,
    ClearQuery,
    Escape,
    QueryChanged(String),
    Submit,
    Hover(usize),
    /// The pointer left `index`'s row, or moved onto the panel between rows.
    HoverOut(usize),
    Press(usize),
    /// The result list was scrolled to the offset it reports.
    Scrolled(f32),
    /// A press or wheel on the panel itself, swallowed so the scrim and screens
    /// beneath do not see it.
    Consumed,
}

/// The command palette controller message for one overlay press, if it has one.
pub fn binding_message(message: Message) -> Option<controller::Message> {
    use controller::Message as Binding;

    match message {
        Message::Close => Some(Binding::Close),
        Message::MoveSelection(delta) => Some(Binding::MoveSelection(delta)),
        Message::BackToRoot => Some(Binding::BackToRoot),
        Message::ClearQuery => Some(Binding::ClearQuery),
        Message::Escape => Some(Binding::Escape),
        Message::QueryChanged(query) => Some(Binding::QueryChanged(query)),
        Message::Submit
        | Message::Hover(_)
        | Message::HoverOut(_)
        | Message::Press(_)
        | Message::Scrolled(_)
        | Message::Consumed => None,
    }
}

pub(crate) fn title_text(kind: TitleKind, text: &str) -> String {
    use crate::localization::command_palette::command_text as strings;
    use TitleKind::*;

    let resolved = match kind {
        LaunchInstance => strings::launch_instance(),
        CreateInstance => strings::create_instance(),
        AddAccount => strings::add_game_profile(),
        SearchModrinth => strings::search_on_modrinth(),
        SearchCurseForge => strings::search_on_curseforge(),
        InstanceLaunch => strings::launch(),
        InstanceSettings => strings::open_settings(),
        InstanceSaves => strings::open_saves_list(),
        InstanceMods => strings::open_mods_list(),
        InstanceResourcepacks => strings::open_resource_packs_list(),
        None => return text.to_owned(),
    };

    resolved.to_owned()
}

pub(crate) fn author_text(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }

    crate::localization::fill(
        crate::localization::command_palette::command_text::by(),
        &[&name],
    )
}

pub(crate) fn section_text(kind: SectionKind) -> String {
    use crate::localization::command_palette::command_text as text;

    match kind {
        SectionKind::Instances => text::instances(),
        SectionKind::Results => text::search_results(),
        SectionKind::Commands => text::commands(),
        SectionKind::None => return String::new(),
    }
    .to_owned()
}

pub(crate) fn action_text(kind: ActionKind) -> String {
    use crate::localization::command_palette::command_text as text;

    match kind {
        ActionKind::Launch => text::launch(),
        ActionKind::Open => text::open(),
        ActionKind::None => return String::new(),
    }
    .to_owned()
}

pub(crate) fn subtitle_text(kind: SubtitleKind, subtitle: &str) -> String {
    use crate::localization::command_palette::command_text as text;

    match kind {
        SubtitleKind::Modpack => text::modpack(),
        SubtitleKind::Resourcepack => text::resource_pack(),
        SubtitleKind::Shader => text::shader(),
        SubtitleKind::Mod => text::mod_item(),
        SubtitleKind::None => return subtitle.to_owned(),
    }
    .to_owned()
}

pub(crate) fn placeholder_text(mode: Mode, source: Source) -> String {
    use crate::localization::command_palette::command_text as text;

    match mode {
        Mode::LaunchInstance => text::select_an_instance_to_launch(),
        Mode::InstanceActions => text::search_actions(),
        Mode::SearchOnline => match source {
            Source::CurseForge => text::search_on_curseforge_prompt(),
            Source::Modrinth => text::search_on_modrinth_prompt(),
        },
        Mode::Root => text::search_commands_or_instances(),
    }
    .to_owned()
}

pub(crate) fn breadcrumb_text(mode: Mode, source: Source, target: &str) -> String {
    use crate::localization::command_palette::command_text as text;

    match mode {
        Mode::InstanceActions => target.to_owned(),
        Mode::LaunchInstance => text::launch_instance().to_owned(),
        Mode::SearchOnline => match source {
            Source::CurseForge => text::search_on_curseforge().to_owned(),
            Source::Modrinth => text::search_on_modrinth().to_owned(),
        },
        Mode::Root => text::commands().to_owned(),
    }
}

pub(crate) fn empty_text(kind: EmptyKind, source: Source) -> String {
    use crate::localization::command_palette::command_text as text;

    match kind {
        EmptyKind::TypeToSearch => match source {
            Source::CurseForge => text::type_keywords_to_search_on_curseforge(),
            Source::Modrinth => text::type_keywords_to_search_on_modrinth(),
        },
        EmptyKind::Failed => text::search_failed_please_try_again(),
        EmptyKind::NoMatches | EmptyKind::None => text::no_matching_results(),
        EmptyKind::Searching => return String::new(),
    }
    .to_owned()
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
        let command_palette = CommandPaletteOverlay::new();

        assert!(!command_palette.visible);
        let _: Element<'_, Message> = command_palette.view(tokens());
    }

    #[test]
    fn the_root_mode_has_no_empty_state() {
        let command_palette = CommandPaletteOverlay::new().mode(Mode::Root).visible(true);

        assert_eq!(command_palette.empty_kind(), EmptyKind::None);
        let _: Element<'_, Message> = command_palette.view(tokens());
    }

    #[test]
    fn an_instance_sub_menu_reports_its_own_empty_kind() {
        let command_palette = CommandPaletteOverlay::new().mode(Mode::InstanceActions);

        assert_eq!(command_palette.empty_kind(), EmptyKind::NoMatches);
    }

    #[test]
    fn the_online_modes_tests_run_in_the_sources_order() {
        let searching = CommandPaletteOverlay::new()
            .mode(Mode::SearchOnline)
            .online_searching(true)
            .query_empty(true)
            .online_error(true);
        let empty = CommandPaletteOverlay::new()
            .mode(Mode::SearchOnline)
            .query_empty(true)
            .online_error(true);
        let failed = CommandPaletteOverlay::new()
            .mode(Mode::SearchOnline)
            .online_error(true);

        assert_eq!(searching.empty_kind(), EmptyKind::Searching);
        assert_eq!(empty.empty_kind(), EmptyKind::TypeToSearch);
        assert_eq!(failed.empty_kind(), EmptyKind::Failed);
    }

    #[test]
    fn every_row_is_drawn_with_its_selection() {
        let command_palette = CommandPaletteOverlay::new()
            .visible(true)
            .mode(Mode::Root)
            .selected_key("launch-instance")
            .items(vec![
                CommandPaletteItem::new("launch-instance")
                    .title("Launch")
                    .row_height(45.0)
                    .label_height(17.0)
                    .section_kind(SectionKind::Commands),
                CommandPaletteItem::new("add-account")
                    .title("Add account")
                    .row_height(45.0),
            ]);

        let _: Element<'_, Message> = command_palette.view(tokens());
    }

    #[test]
    fn the_panel_width_is_at_least_six_hundred() {
        let narrow = CommandPaletteOverlay::new().window_width(900.0);
        let wide = CommandPaletteOverlay::new().window_width(1600.0);

        assert_eq!(narrow.panel_width, Some(PANEL_MIN_WIDTH));
        assert_eq!(wide.panel_width, Some(1100.0));
    }
}
