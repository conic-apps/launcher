// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A content card: icon, info block, tag pills and action column, with hover animation and pointer routing.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Renderer as _, Shaping, Text as TextLayout, Wrapping,
    paragraph,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::{Space, container, image, row, text};
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding, Pixels, Point,
    Rectangle, Shadow, Size, Theme, Transformation, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::layout::elide_one_line;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Loading;
use crate::localization::content::content_text;
use crate::overlays::content::model::{
    ActionKind, CardTagKind, GameMode, LoaderKind, RelativeTimeKind,
};

pub(crate) const DEFAULT_ICON_SIZE: f32 = 72.0;

pub(crate) const RADIUS: f32 = 8.0;

pub(crate) const ICON_BORDER: f32 = 2.0;
pub(crate) const INFO_OVERLAP: f32 = 8.0;

pub(crate) const INFO_PADDING: f32 = 12.0;
pub(crate) const INFO_TOP: f32 = 8.0;
pub(crate) const INFO_INSET: f32 = 16.0;
pub(crate) const NAME_LINE: f32 = 14.0;
pub(crate) const SUBTITLE_LINE_AUTHORS: f32 = 15.0;
pub(crate) const SUBTITLE_LINE_FOLDER: f32 = 18.0;
pub(crate) const DESCRIPTION_LINE: f32 = 14.0;
pub(crate) const TAG_LINE: f32 = 16.0;

pub(crate) const CARD_ALPHA: f32 = 0.4;

pub(crate) const NAME_SIZE: f32 = 14.0;
pub(crate) const SUBTITLE_SIZE: f32 = 11.0;

pub(crate) const SUBTITLE_FOLDER_SIZE: f32 = 10.0;
pub(crate) const DESCRIPTION_SIZE: f32 = 10.0;
pub(crate) const NAME_ALPHA: f32 = 0.9;
pub(crate) const SUBTITLE_ALPHA: f32 = 0.9;
pub(crate) const SUBTITLE_FOLDER_ALPHA: f32 = 0.6;
pub(crate) const DESCRIPTION_ALPHA: f32 = 0.6;

pub(crate) const FOLDER_HOVER_ALPHA: f32 = 0.4;

pub(crate) const ACTION_GLYPH: f32 = 14.0;
pub(crate) const ACTION_INSET: f32 = 12.0;
pub(crate) const ACTION_OFFSET: f32 = 18.0;

pub(crate) const SPINNER: f32 = 24.0;
pub(crate) const SPINNER_STROKE: f32 = 4.0;
pub(crate) const SPINNER_GAP: f32 = 8.0;

/// The subtitle style, one of two variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubtitleStyle {
    #[default]
    Authors,
    Folder,
}

/// One pill of a card's tag row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardTag {
    pub text: String,
    pub label: String,
    pub(crate) kind: CardTagKind,
    pub(crate) time_kind: RelativeTimeKind,
    pub time_hours: i32,
    pub time_month: i32,
    pub time_day: i32,
    pub time_year: i32,
}

impl CardTag {
    pub(crate) fn new(kind: CardTagKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            ..Self::default()
        }
    }

    pub(crate) fn resolved(&self) -> String {
        format!("{}{}", self.label, self.text)
    }

    pub(crate) fn is_pill(&self) -> bool {
        !matches!(self.kind, CardTagKind::LastPlayed | CardTagKind::Plain)
    }

    pub(crate) fn margin_before(&self) -> f32 {
        match self.kind {
            CardTagKind::CommandEnabled | CardTagKind::LastPlayed => 4.0,
            _ => 0.0,
        }
    }

    pub(crate) fn margin_after(&self) -> f32 {
        match self.kind {
            CardTagKind::Version | CardTagKind::Loader(_) => 4.0,
            _ => 0.0,
        }
    }

    pub(crate) fn pill_color(&self, tokens: Tokens) -> Color {
        match self.kind {
            CardTagKind::Loader(LoaderKind::Fabric | LoaderKind::LiteLoader)
            | CardTagKind::CommandEnabled => tokens.yellow,
            CardTagKind::Loader(LoaderKind::Forge) => tokens.blue,
            CardTagKind::Loader(LoaderKind::Neoforge) => tokens.peach,
            CardTagKind::Loader(LoaderKind::Quilt) => tokens.mauve,
            CardTagKind::GameMode(GameMode::Survival) => tokens.green,
            CardTagKind::GameMode(GameMode::Creative) => tokens.mauve,
            CardTagKind::GameMode(GameMode::Adventure) => tokens.peach,
            CardTagKind::GameMode(GameMode::Spectator) => tokens.blue,
            _ => Color::TRANSPARENT,
        }
    }
}

/// One card's data, placed by the caller's grid.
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
    pub(crate) action_kind: ActionKind,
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

    pub(crate) fn action_shown(&self) -> bool {
        self.action_kind != ActionKind::None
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
    /// The defaults: a 72px icon, interactive, the authors' subtitle.
    pub fn new(card: ContentCard) -> Self {
        Self {
            card,
            icon_size: DEFAULT_ICON_SIZE,
            interactive: true,
            subtitle_style: SubtitleStyle::Authors,
            hovered: false,
        }
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn subtitle_style(mut self, subtitle_style: SubtitleStyle) -> Self {
        self.subtitle_style = subtitle_style;
        self
    }

    /// Whether the pointer is over the card.
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let tags = build_tags(tokens, &self.card);

        let icon_radius = iced::border::Radius {
            top_left: (RADIUS - ICON_BORDER).max(0.0),
            bottom_left: (RADIUS - ICON_BORDER).max(0.0),
            ..iced::border::Radius::default()
        };
        let icon_image: Element<'static, Message> = match &self.card.icon {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .border_radius(icon_radius)
                .into(),
            None => Space::new().into(),
        };
        let spinner: Element<'static, Message> = Loading::new(tokens)
            .size(SPINNER)
            .stroke_width(SPINNER_STROKE)
            .gap(SPINNER_GAP)
            .into();

        let card = CardWidget {
            card: self.card.clone(),
            tokens,
            icon_size: self.icon_size,
            subtitle_style: self.subtitle_style,
            interactive: self.interactive,
            icon_image,
            spinner,
            tags,
        };

        if self.card.mod_disabled {
            iced::widget::Faded::new(Element::new(card), 0.7).into()
        } else {
            Element::new(card)
        }
    }
}

struct CardWidget {
    card: ContentCard,
    tokens: Tokens,
    icon_size: f32,
    subtitle_style: SubtitleStyle,
    interactive: bool,
    icon_image: Element<'static, Message>,
    spinner: Element<'static, Message>,
    tags: Element<'static, Message>,
}

pub(crate) struct LineState {
    source: String,
    full_width: f32,
    /// `f32::INFINITY` when `paragraph` holds the un-elided full text.
    fitted_width_bits: u32,
    size_bits: u32,
    weight: iced::font::Weight,
    pub(crate) paragraph:
        paragraph::Plain<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>,
}

impl Default for LineState {
    fn default() -> Self {
        Self {
            source: String::new(),
            full_width: 0.0,
            fitted_width_bits: f32::NAN.to_bits(),
            size_bits: 0,
            weight: iced::font::Weight::Normal,
            paragraph: paragraph::Plain::default(),
        }
    }
}

impl std::fmt::Debug for LineState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LineState")
            .field("source", &self.source)
            .field("full_width", &self.full_width)
            .finish()
    }
}

impl LineState {
    pub(crate) fn update(
        &mut self,
        source: &str,
        font: Font,
        size: f32,
        width: f32,
        line_height: f32,
    ) {
        let width_bits = width.to_bits();
        let size_bits = size.to_bits();
        let unelided_bits = f32::INFINITY.to_bits();
        let same_content =
            self.source == source && self.size_bits == size_bits && self.weight == font.weight;

        if same_content {
            if self.fitted_width_bits == width_bits {
                return;
            }
            // A line whose full shaped width already fits never needs to re-shape
            // as the card widens or narrows while still wider than `full_width`.
            if self.fitted_width_bits == unelided_bits && self.full_width <= width {
                return;
            }
        } else {
            self.source.clear();
            self.source.push_str(source);
            self.size_bits = size_bits;
            self.weight = font.weight;

            // Measure the full text once into `paragraph`; if it fits, we reuse
            // that paragraph directly instead of shaping it twice.
            let _ = self.paragraph.update(TextLayout {
                content: source,
                bounds: Size::new(1_000_000.0, line_height),
                size: Pixels(size),
                line_height: LineHeight::Relative(1.0),
                font,
                align_x: Alignment::Left,
                align_y: iced::alignment::Vertical::Center,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
            self.full_width = self.paragraph.min_width();
            if self.full_width <= width {
                self.fitted_width_bits = unelided_bits;
                return;
            }
        }

        if self.full_width <= width {
            let _ = self.paragraph.update(TextLayout {
                content: source,
                bounds: Size::new(1_000_000.0, line_height),
                size: Pixels(size),
                line_height: LineHeight::Relative(1.0),
                font,
                align_x: Alignment::Left,
                align_y: iced::alignment::Vertical::Center,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
            self.fitted_width_bits = unelided_bits;
            return;
        }

        let shown = elide_one_line::<iced::Renderer>(source, font, size, 1.0, width);
        self.fitted_width_bits = width_bits;

        let _ = self.paragraph.update(TextLayout {
            content: shown.as_str(),
            bounds: Size::new(width.max(0.0), line_height),
            size: Pixels(size),
            line_height: LineHeight::Relative(1.0),
            font,
            align_x: Alignment::Left,
            align_y: iced::alignment::Vertical::Center,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        });
    }
}

#[derive(Debug)]
struct CardState {
    hovered: bool,
    pointed: Option<usize>,
    pressed: bool,
    hover: Animation<f32>,
    hover_value: f32,
    last_hovered: bool,
    loading: Animation<f32>,
    loading_value: f32,
    last_loading: bool,
    layout_width: f32,
    layout_height: f32,
    info_width: f32,
    title: LineState,
    subtitle: LineState,
    description: LineState,
}

impl CardState {
    fn new(loading: bool) -> Self {
        let level = f32::from(loading);
        Self {
            hovered: false,
            pointed: None,
            pressed: false,
            hover: Animation::new(0.0)
                .duration(Duration::from_millis(200))
                .easing(Easing::EaseOutQuad),
            hover_value: 0.0,
            last_hovered: false,
            loading: Animation::new(level)
                .duration(Duration::from_millis(200))
                .easing(Easing::EaseOut),
            loading_value: level,
            last_loading: loading,
            layout_width: 0.0,
            layout_height: 0.0,
            info_width: 0.0,
            title: LineState::default(),
            subtitle: LineState::default(),
            description: LineState::default(),
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for CardWidget {
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.card.width),
            Length::Fixed(self.card.height),
        )
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = self.card.width;
        let height = self.card.height;
        let size = Size::new(width, height);
        let hover = tree
            .state
            .downcast_ref::<CardState>()
            .hover_value
            .clamp(0.0, 1.0);
        let inset = INFO_INSET * hover;
        let info_x = self.icon_size - INFO_OVERLAP;
        let info_width = (width - self.icon_size - inset).max(0.0);
        let text_width = (info_width - 2.0 * INFO_PADDING).max(0.0);

        let image_bounds = Size::new(
            (self.icon_size - 2.0 * ICON_BORDER).max(0.0),
            (height - 2.0 * ICON_BORDER).max(0.0),
        );
        let image_node = self
            .icon_image
            .as_widget_mut()
            .layout(
                &mut tree.children[0],
                renderer,
                &layout::Limits::new(image_bounds, image_bounds),
            )
            .move_to(iced::Point::new(ICON_BORDER, ICON_BORDER));

        let spinner_size = Size::new(SPINNER, SPINNER);
        let spinner_node = self
            .spinner
            .as_widget_mut()
            .layout(
                &mut tree.children[1],
                renderer,
                &layout::Limits::new(spinner_size, spinner_size),
            )
            .move_to(iced::Point::new(
                2.0 + (image_bounds.width - SPINNER) / 2.0,
                2.0 + (image_bounds.height - SPINNER) / 2.0,
            ));

        let title_font = Font {
            weight: iced::font::Weight::Semibold,
            ..self.tokens.body_font()
        };
        let body_font = self.tokens.body_font();
        let (subtitle_size, subtitle_line, _) = subtitle_metrics(self.subtitle_style);

        let mut tags_y = INFO_TOP + NAME_LINE;
        if self.card.has_subtitle {
            tags_y += subtitle_line;
        }
        if !self.card.description.is_empty() {
            tags_y += DESCRIPTION_LINE;
        }

        let tags_limits = layout::Limits::new(Size::ZERO, Size::new(text_width, TAG_LINE));
        let tags_node = self
            .tags
            .as_widget_mut()
            .layout(&mut tree.children[2], renderer, &tags_limits)
            .move_to(Point::new(info_x + INFO_PADDING, tags_y));

        let state = tree.state.downcast_mut::<CardState>();
        state.layout_width = width;
        state.layout_height = height;
        state.info_width = info_width;

        let title_source = if self.card.mod_disabled {
            std::borrow::Cow::Owned(format!("{}{}", content_text::disabled(), self.card.title))
        } else {
            std::borrow::Cow::Borrowed(self.card.title.as_str())
        };
        state
            .title
            .update(&title_source, title_font, NAME_SIZE, text_width, NAME_LINE);

        if self.card.has_subtitle {
            state.subtitle.update(
                &self.card.subtitle,
                body_font,
                subtitle_size,
                text_width,
                subtitle_line,
            );
        }

        if !self.card.description.is_empty() {
            state.description.update(
                &self.card.description,
                body_font,
                DESCRIPTION_SIZE,
                text_width,
                DESCRIPTION_LINE,
            );
        }

        let _ = limits;
        layout::Node::with_children(size, vec![image_node, spinner_node, tags_node])
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.icon_image.as_widget()),
            Tree::new(self.spinner.as_widget()),
            Tree::new(self.tags.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[
            self.icon_image.as_widget(),
            self.spinner.as_widget(),
            self.tags.as_widget(),
        ]);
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
            let mut layouts = layout.children();
            if let (Some(child_layout), Some(child_tree)) =
                (layouts.next(), tree.children.get_mut(0))
            {
                self.icon_image.as_widget_mut().operate(
                    child_tree,
                    child_layout,
                    renderer,
                    operation,
                );
            }
            if let (Some(child_layout), Some(child_tree)) =
                (layouts.next(), tree.children.get_mut(1))
            {
                self.spinner
                    .as_widget_mut()
                    .operate(child_tree, child_layout, renderer, operation);
            }
            if let (Some(child_layout), Some(child_tree)) =
                (layouts.next(), tree.children.get_mut(2))
            {
                self.tags
                    .as_widget_mut()
                    .operate(child_tree, child_layout, renderer, operation);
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
        viewport: &iced::Rectangle,
    ) {
        let bounds = layout.bounds();
        let local = cursor
            .position()
            .map(|point| (point.x - bounds.x, point.y - bounds.y));
        let hovered = self.interactive && cursor.is_over(bounds);
        let actions_left = self.card.width - ACTION_OFFSET;
        let pointed = if hovered {
            local.and_then(|(x, y)| {
                if !self.card.action_shown() || x < actions_left {
                    return None;
                }
                if (ACTION_INSET..=ACTION_INSET + ACTION_GLYPH).contains(&y) {
                    Some(0)
                } else if (self.card.height - ACTION_INSET - ACTION_GLYPH
                    ..=self.card.height - ACTION_INSET)
                    .contains(&y)
                {
                    Some(1)
                } else {
                    None
                }
            })
        } else {
            None
        };

        let state = tree.state.downcast_mut::<CardState>();
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }
        if state.pointed != pointed {
            state.pointed = pointed;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if hovered && self.interactive =>
            {
                state.pressed = true;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    if hovered
                        && self.interactive
                        && let Some(message) = self.click_message(state.pointed, local)
                    {
                        shell.publish(message);
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let hover_target = f32::from(state.hovered);
                if state.last_hovered != state.hovered {
                    state.hover.go_mut(hover_target, *now);
                    state.last_hovered = state.hovered;
                }
                let loading_target = f32::from(self.card.icon_loading);
                if state.last_loading != self.card.icon_loading {
                    state.loading.go_mut(loading_target, *now);
                    state.last_loading = self.card.icon_loading;
                }
                let old_hover = state.hover_value;
                let old_loading = state.loading_value;
                state.hover_value = state.hover.interpolate_with(|value| value, *now);
                state.loading_value = state.loading.interpolate_with(|value| value, *now);
                if (old_hover - state.hover_value).abs() > 0.0001 {
                    // Hovering shifts the info card inset without changing the
                    // card's outer size; update the card's text widths in place
                    // instead of invalidating the entire window layout.
                    let inset = INFO_INSET * state.hover_value.clamp(0.0, 1.0);
                    let info_width = (self.card.width - self.icon_size - inset).max(0.0);
                    let text_width = (info_width - 2.0 * INFO_PADDING).max(0.0);
                    state.info_width = info_width;

                    let title_font = Font {
                        weight: iced::font::Weight::Semibold,
                        ..self.tokens.body_font()
                    };
                    let body_font = self.tokens.body_font();
                    let (subtitle_size, subtitle_line, _) = subtitle_metrics(self.subtitle_style);
                    let title_source = if self.card.mod_disabled {
                        std::borrow::Cow::Owned(format!(
                            "{}{}",
                            content_text::disabled(),
                            self.card.title
                        ))
                    } else {
                        std::borrow::Cow::Borrowed(self.card.title.as_str())
                    };
                    state
                        .title
                        .update(&title_source, title_font, NAME_SIZE, text_width, NAME_LINE);
                    if self.card.has_subtitle {
                        state.subtitle.update(
                            &self.card.subtitle,
                            body_font,
                            subtitle_size,
                            text_width,
                            subtitle_line,
                        );
                    }
                    if !self.card.description.is_empty() {
                        state.description.update(
                            &self.card.description,
                            body_font,
                            DESCRIPTION_SIZE,
                            text_width,
                            DESCRIPTION_LINE,
                        );
                    }
                }
                if (old_hover - state.hover_value).abs() > 0.0001
                    || (old_loading - state.loading_value).abs() > 0.0001
                {
                    shell.request_redraw();
                }
                if state.hover.is_animating(*now) || state.loading.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        let spinner_visible =
            self.card.icon_loading || tree.state.downcast_ref::<CardState>().loading_value > 0.001;
        {
            let mut layouts = layout.children();
            if let (Some(child_layout), Some(child_tree)) =
                (layouts.next(), tree.children.get_mut(0))
            {
                self.icon_image.as_widget_mut().update(
                    child_tree,
                    event,
                    child_layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
            if let (Some(child_layout), Some(child_tree)) =
                (layouts.next(), tree.children.get_mut(1))
                && spinner_visible
            {
                self.spinner.as_widget_mut().update(
                    child_tree,
                    event,
                    child_layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
            if let (Some(child_layout), Some(child_tree)) =
                (layouts.next(), tree.children.get_mut(2))
            {
                self.tags.as_widget_mut().update(
                    child_tree,
                    event,
                    child_layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                );
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &iced::Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        let state = tree.state.downcast_ref::<CardState>();
        let hover = state.hover_value.clamp(0.0, 1.0);
        let loading = state.loading_value.clamp(0.0, 1.0);
        let tokens = self.tokens;
        let bounds = layout.bounds();
        let width = bounds.width;
        let height = bounds.height;

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fade(tokens.surface_0, CARD_ALPHA)),
        );

        if self.card.action_shown() {
            let favorite = self.card.action_kind == ActionKind::Favorite;
            let first = if favorite {
                if self.card.favorited {
                    "heart"
                } else {
                    "heart-outline"
                }
            } else {
                "folder-outline"
            };
            let second = if favorite { "link" } else { "trash" };
            let base_ink = fade(tokens.default_text_color, 0.9);
            let first_ink = if favorite && self.card.favorited {
                tokens.red
            } else {
                base_ink
            };
            let scale = 0.5 + 0.5 * hover;
            let left = bounds.x + width - ACTION_OFFSET;
            for (index, (glyph, ink)) in [(first, first_ink), (second, base_ink)]
                .into_iter()
                .enumerate()
            {
                let pointed = state.pointed == Some(index);
                let pressed = state.pressed && pointed;
                let alpha = if hover <= 0.001 {
                    0.0
                } else {
                    let base = if pressed {
                        0.9
                    } else if pointed {
                        1.0
                    } else {
                        0.8
                    };
                    base * hover
                };
                if alpha <= 0.001 {
                    continue;
                }
                let top = if index == 0 {
                    bounds.y + ACTION_INSET
                } else {
                    bounds.y + height - ACTION_INSET - ACTION_GLYPH
                };
                let center = iced::Point::new(left + ACTION_GLYPH / 2.0, top + ACTION_GLYPH / 2.0);
                let transformation = Transformation::translate(center.x, center.y)
                    * Transformation::scale(scale)
                    * Transformation::translate(-center.x, -center.y);
                let color = Color {
                    a: ink.a * alpha,
                    ..ink
                };
                renderer.with_transformation(transformation, |renderer| {
                    icons::draw_glyph(
                        renderer,
                        iced::Rectangle::new(
                            iced::Point::new(left, top),
                            Size::new(ACTION_GLYPH, ACTION_GLYPH),
                        ),
                        glyph,
                        ACTION_GLYPH,
                        color,
                        false,
                    );
                });
            }
        }

        // The 2px hairline frame around the icon box.
        renderer.fill_quad(
            renderer::Quad {
                bounds: iced::Rectangle::new(bounds.position(), Size::new(self.icon_size, height)),
                border: Border {
                    color: tokens.surface_0,
                    width: ICON_BORDER,
                    radius: iced::border::Radius {
                        top_left: RADIUS,
                        bottom_left: RADIUS,
                        ..iced::border::Radius::default()
                    },
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(Color::TRANSPARENT),
        );

        let mut children = layout.children();
        let image_layout = children.next();
        let spinner_layout = children.next();

        if let Some(image_layout) = image_layout {
            let folder_dim = if self.subtitle_style == SubtitleStyle::Folder {
                1.0 - (1.0 - FOLDER_HOVER_ALPHA) * hover
            } else {
                1.0
            };
            let alpha = (1.0 - loading) * folder_dim;
            if alpha >= 0.999 {
                // `icon_image` already clips to `icon_radius` in the image
                // shader, so a fully opaque icon needs no offscreen group pass.
                self.icon_image.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    image_layout,
                    cursor,
                    viewport,
                );
            } else if alpha > 0.001 {
                let image_bounds = image_layout.bounds();
                let radius = iced::border::Radius {
                    top_left: (RADIUS - ICON_BORDER).max(0.0),
                    bottom_left: (RADIUS - ICON_BORDER).max(0.0),
                    ..iced::border::Radius::default()
                };
                renderer.with_group(
                    image_bounds,
                    renderer::Group::opacity(alpha).radius(radius),
                    |renderer| {
                        self.icon_image.as_widget().draw(
                            &tree.children[0],
                            renderer,
                            theme,
                            style,
                            image_layout,
                            cursor,
                            viewport,
                        );
                    },
                );
            }
        }

        if let Some(spinner_layout) = spinner_layout
            && loading > 0.001
        {
            if loading >= 0.999 {
                self.spinner.as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    spinner_layout,
                    cursor,
                    viewport,
                );
            } else {
                renderer.with_group(
                    spinner_layout.bounds(),
                    renderer::Group::opacity(loading),
                    |renderer| {
                        self.spinner.as_widget().draw(
                            &tree.children[1],
                            renderer,
                            theme,
                            style,
                            spinner_layout,
                            cursor,
                            viewport,
                        );
                    },
                );
            }
        }

        let info_x = bounds.x + self.icon_size - INFO_OVERLAP;
        let info_width = state.info_width.max(0.0);
        let info_ink = mix_color(tokens.surface_0, tokens.surface_1, hover);
        let info_bounds =
            Rectangle::new(Point::new(info_x, bounds.y), Size::new(info_width, height));
        // The info card must cover the icon and the action column. Layers paint in creation order
        // and, within one layer, images and SVGs paint after quads, so drawing this quad in the base
        // layer would leave the icon's group layer and the action glyphs on top of it.
        renderer.with_layer(info_bounds, |renderer| {
            self.draw_info(
                tree,
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
                info_bounds,
                info_ink,
            );
        });
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<CardState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(CardState::new(self.card.icon_loading))
    }
}

impl CardWidget {
    /// Draws the inner info card (background, text lines and tags) over the outer card.
    #[allow(clippy::too_many_arguments)]
    fn draw_info(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &iced::Rectangle,
        info_bounds: Rectangle,
        info_ink: Color,
    ) {
        let state = tree.state.downcast_ref::<CardState>();
        let tokens = self.tokens;
        let bounds = layout.bounds();
        let height = bounds.height;
        let info_x = info_bounds.x;
        let info_width = info_bounds.width;
        let tags_layout = layout.children().nth(2);

        renderer.fill_quad(
            renderer::Quad {
                bounds: info_bounds,
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(info_ink),
        );

        let text_x = info_x + INFO_PADDING;
        let text_width = (info_width - 2.0 * INFO_PADDING).max(0.0);
        let content_clip =
            Rectangle::new(Point::new(text_x, bounds.y), Size::new(text_width, height));

        if text_width > 0.0
            && let Some(clip) = viewport.intersection(&content_clip)
        {
            renderer.with_layer(clip, |renderer| {
                let mut line_y = bounds.y + INFO_TOP;

                let title_box =
                    Rectangle::new(Point::new(text_x, line_y), Size::new(text_width, NAME_LINE));
                let title_ink = fade(tokens.default_text_color, NAME_ALPHA);
                draw_line(renderer, title_box, &state.title, title_ink, clip);
                if self.card.mod_disabled {
                    let strike_width = state.title.paragraph.min_width().min(text_width);
                    if strike_width > 0.0 {
                        let strike_y = (title_box.y + title_box.height / 2.0).round();
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle::new(
                                    Point::new(text_x, strike_y),
                                    Size::new(strike_width, 1.0),
                                ),
                                border: Border::default(),
                                shadow: Shadow::default(),
                                snap: true,
                            },
                            Background::Color(title_ink),
                        );
                    }
                }
                line_y += NAME_LINE;

                if self.card.has_subtitle {
                    let (_, subtitle_line, subtitle_alpha) = subtitle_metrics(self.subtitle_style);
                    let subtitle_box = Rectangle::new(
                        Point::new(text_x, line_y),
                        Size::new(text_width, subtitle_line),
                    );
                    draw_line(
                        renderer,
                        subtitle_box,
                        &state.subtitle,
                        fade(tokens.default_text_color, subtitle_alpha),
                        clip,
                    );
                    line_y += subtitle_line;
                }

                if !self.card.description.is_empty() {
                    let description_box = Rectangle::new(
                        Point::new(text_x, line_y),
                        Size::new(text_width, DESCRIPTION_LINE),
                    );
                    draw_line(
                        renderer,
                        description_box,
                        &state.description,
                        fade(tokens.default_text_color, DESCRIPTION_ALPHA),
                        clip,
                    );
                }

                if !self.card.tags.is_empty()
                    && let Some(tags_layout) = tags_layout
                {
                    self.tags.as_widget().draw(
                        &tree.children[2],
                        renderer,
                        theme,
                        style,
                        tags_layout,
                        cursor,
                        &clip,
                    );
                }
            });
        }
    }

    fn click_message(&self, pointed: Option<usize>, local: Option<(f32, f32)>) -> Option<Message> {
        let favorite = self.card.action_kind == ActionKind::Favorite;
        if let Some(pointed) = pointed {
            return Some(match (favorite, pointed) {
                (true, 0) => Message::ToggleFavorite,
                (true, _) => Message::OpenLink,
                (false, 0) => Message::OpenPath,
                (false, _) => Message::Delete,
            });
        }
        let (x, _) = local?;
        let inner_right = self.card.width - INFO_OVERLAP - INFO_INSET;
        if x <= inner_right.max(0.0) {
            Some(Message::Select)
        } else {
            None
        }
    }
}

pub(crate) fn mix_color(from: Color, to: Color, value: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * value,
        g: from.g + (to.g - from.g) * value,
        b: from.b + (to.b - from.b) * value,
        a: from.a + (to.a - from.a) * value,
    }
}

/// A tag chip: a 13px pill centred in a 16px line, or bare text.
fn tag_chip(tag: &CardTag, tokens: Tokens) -> Element<'static, Message> {
    let pill = tag.is_pill();
    let words = tag.resolved();
    let kind = tag.kind;
    let pill_color = tag.pill_color(tokens);
    let border_width = if kind == CardTagKind::Version {
        1.0
    } else {
        0.0
    };

    let color = if !pill || kind == CardTagKind::Version {
        let alpha = if pill { SUBTITLE_ALPHA } else { 0.7 };
        fade(tokens.default_text_color, alpha)
    } else {
        tokens.text_inverse
    };

    let label = text(words)
        .size(Pixels(if pill { 9.0 } else { 10.0 }))
        .font(iced::Font {
            weight: if pill {
                iced::font::Weight::Bold
            } else {
                tokens.font_weight_normal
            },
            ..tokens.body_font()
        })
        .line_height(1.0)
        .color(color)
        .wrapping(iced::widget::text::Wrapping::None);

    let inner: Element<'static, Message> = if pill {
        container(label)
            .padding(Padding::from([0.0, 6.0]))
            .height(Length::Fixed(13.0))
            .align_y(iced::alignment::Vertical::Center)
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
        container(label)
            .height(Length::Fixed(16.0))
            .align_y(iced::alignment::Vertical::Center)
            .into()
    };

    container(inner)
        .height(Length::Fixed(TAG_LINE))
        .padding(Padding {
            top: 0.0,
            right: tag.margin_after(),
            bottom: 0.0,
            left: tag.margin_before(),
        })
        .align_y(iced::alignment::Vertical::Center)
        .into()
}

pub(crate) fn subtitle_metrics(subtitle_style: SubtitleStyle) -> (f32, f32, f32) {
    match subtitle_style {
        SubtitleStyle::Authors => (SUBTITLE_SIZE, SUBTITLE_LINE_AUTHORS, SUBTITLE_ALPHA),
        SubtitleStyle::Folder => (
            SUBTITLE_FOLDER_SIZE,
            SUBTITLE_LINE_FOLDER,
            SUBTITLE_FOLDER_ALPHA,
        ),
    }
}

pub(crate) fn draw_line(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    line: &LineState,
    color: Color,
    clip: Rectangle,
) {
    let paragraph = line.paragraph.raw();
    let anchor = bounds.anchor(
        paragraph.min_bounds(),
        paragraph.align_x(),
        paragraph.align_y(),
    );
    renderer.fill_paragraph(paragraph, anchor, color, clip);
}

/// The card's tag row, or an empty placeholder when it has no tags.
fn build_tags(tokens: Tokens, card: &ContentCard) -> Element<'static, Message> {
    if card.tags.is_empty() {
        return Space::new().into();
    }

    let mut tags = row![]
        .height(Length::Fixed(TAG_LINE))
        .align_y(iced::alignment::Vertical::Center);
    for tag in &card.tags {
        tags = tags.push(tag_chip(tag, tokens));
    }
    tags.into()
}

/// `Card`'s five callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Select,
    OpenPath,
    Delete,
    ToggleFavorite,
    OpenLink,
}

pub(crate) fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{Card, ContentCard, Message, SubtitleStyle};
    use crate::graphics::Tokens;
    use crate::overlays::content::model::ActionKind;

    #[test]
    fn a_card_draws_at_the_size_the_grid_gave_it() {
        let card = Card::new(ContentCard::new("Create", 260.0, 88.0));
        let view: Element<'_, Message, Theme> = card.view(Tokens::default());
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fixed(260.0));
        assert_eq!(size.height, Length::Fixed(88.0));
    }

    #[test]
    fn a_folder_subtitle_and_a_favorite_column_keep_the_shape() {
        let mut card = ContentCard::new("World", 300.0, 64.0);
        card.has_subtitle = true;
        card.subtitle = "saves/World".into();
        card.action_kind = ActionKind::Favorite;
        let card = Card::new(card)
            .subtitle_style(SubtitleStyle::Folder)
            .icon_size(64.0)
            .hovered(true);
        let view: Element<'_, Message, Theme> = card.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(64.0));
    }
}
