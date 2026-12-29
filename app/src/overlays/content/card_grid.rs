// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The card grid shared by the content lists: a live-reflowing, viewport-culled
//! widget over a borrowed slice of [`ContentCard`]s.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use iced::advanced::image::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Renderer as _, Shaping, Text as TextLayout, Wrapping,
    paragraph,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Font, Length, Pixels, Point, Radians,
    Rectangle, Shadow, Size, Theme, Transformation, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Loading;
use crate::localization::content::content_text;
use crate::overlays::content::card::{
    ACTION_GLYPH, ACTION_INSET, ACTION_OFFSET, CARD_ALPHA, CardTag, ContentCard, DEFAULT_ICON_SIZE,
    DESCRIPTION_ALPHA, DESCRIPTION_LINE, DESCRIPTION_SIZE, FOLDER_HOVER_ALPHA, ICON_BORDER,
    INFO_INSET, INFO_OVERLAP, INFO_PADDING, INFO_TOP, LineState, NAME_ALPHA, NAME_LINE, NAME_SIZE,
    RADIUS, SPINNER, SPINNER_GAP, SPINNER_STROKE, SUBTITLE_ALPHA, SubtitleStyle, TAG_LINE,
    draw_line, fade, mix_color, subtitle_metrics,
};
use crate::overlays::content::model::{ActionKind, CardTagKind};

const GRID_INSET: f32 = 32.0;
const GRID_TOP: f32 = 16.0;
const GRID_BOTTOM: f32 = 32.0;
const GRID_GAP: f32 = 12.0;
const GRID_MIN_CARD: f32 = 290.0;
const CARD_SHIFT: f32 = 4.0;
const DEFAULT_CARD_HEIGHT: f32 = 75.0;

const TAG_PILL_HEIGHT: f32 = 13.0;
const TAG_PILL_PADDING_X: f32 = 6.0;
const TAG_PILL_TEXT_SIZE: f32 = 9.0;
const TAG_PLAIN_TEXT_SIZE: f32 = 10.0;
const SPINNER_ALPHA: f32 = 0.9;

/// Soft cap on per-card shaped text caches so long scrolls stay bounded while
/// recent offscreen rows remain warm for reverse scrolling.
const MAX_CACHED_CARDS: usize = 160;

/// The card grid of one content panel.
#[derive(Debug, Clone, PartialEq)]
pub struct CardGrid<'a> {
    cards: Cow<'a, [ContentCard]>,
    icon_size: f32,
    card_height: Option<f32>,
    subtitle_style: SubtitleStyle,
    grid_height: f32,
    hovered: Option<usize>,
}

impl<'a> CardGrid<'a> {
    /// An empty grid: 72px icons, the authors' subtitle, no height yet.
    pub fn new() -> Self {
        Self {
            cards: Cow::Borrowed(&[]),
            icon_size: DEFAULT_ICON_SIZE,
            card_height: None,
            subtitle_style: SubtitleStyle::Authors,
            grid_height: 0.0,
            hovered: None,
        }
    }

    pub fn cards(mut self, cards: impl Into<Cow<'a, [ContentCard]>>) -> Self {
        self.cards = cards.into();
        self
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn card_height(mut self, card_height: f32) -> Self {
        self.card_height = Some(card_height);
        self
    }

    pub fn subtitle_style(mut self, subtitle_style: SubtitleStyle) -> Self {
        self.subtitle_style = subtitle_style;
        self
    }

    pub fn grid_height(mut self, grid_height: f32) -> Self {
        self.grid_height = grid_height;
        self
    }

    /// The card under the pointer, by its index in [`CardGrid::cards`].
    pub fn hovered(mut self, hovered: Option<usize>) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let card_height = self
            .card_height
            .or_else(|| {
                self.cards
                    .first()
                    .map(|card| card.height)
                    .filter(|&height| height > 0.0)
            })
            .unwrap_or(DEFAULT_CARD_HEIGHT);

        Element::new(CardGridWidget {
            cards: self.cards,
            tokens,
            icon_size: self.icon_size,
            card_height,
            subtitle_style: self.subtitle_style,
            empty_height: self.grid_height,
        })
    }
}

impl Default for CardGrid<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `CardGrid`'s five callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Select(String),
    OpenPath(String),
    Delete(String, String),
    ToggleFavorite(String),
    OpenLink(String),
}

struct CardGridWidget<'a> {
    cards: Cow<'a, [ContentCard]>,
    tokens: Tokens,
    icon_size: f32,
    card_height: f32,
    subtitle_style: SubtitleStyle,
    empty_height: f32,
}

#[derive(Debug, Clone, Copy)]
struct GridGeometry {
    columns: usize,
    card_width: f32,
    card_height: f32,
    grid_height: f32,
}

impl GridGeometry {
    fn compute(grid_width: f32, card_count: usize, card_height: f32, empty_height: f32) -> Self {
        let content = (grid_width - 2.0 * GRID_INSET).max(0.0);
        let columns = (((content + GRID_GAP) / (GRID_MIN_CARD + GRID_GAP)).max(1.0)) as usize;
        let card_width = ((content - (columns as f32 - 1.0) * GRID_GAP) / columns as f32).max(0.0);
        let grid_height = if card_count == 0 {
            empty_height
        } else {
            let rows = card_count.div_ceil(columns).max(1) as f32;
            GRID_TOP + rows * card_height + (rows - 1.0) * GRID_GAP + GRID_BOTTOM
        };

        Self {
            columns,
            card_width,
            card_height,
            grid_height,
        }
    }

    fn card_rect(&self, origin: Point, index: usize) -> Rectangle {
        let col = (index % self.columns) as f32;
        let row = (index / self.columns) as f32;
        Rectangle::new(
            Point::new(
                origin.x + GRID_INSET + CARD_SHIFT + col * (self.card_width + GRID_GAP),
                origin.y + GRID_TOP + row * (self.card_height + GRID_GAP),
            ),
            Size::new(self.card_width, self.card_height),
        )
    }

    fn visible_range(
        &self,
        origin: Point,
        viewport: &Rectangle,
        card_count: usize,
    ) -> std::ops::Range<usize> {
        if card_count == 0 || viewport.height <= 0.0 || viewport.width <= 0.0 {
            return 0..0;
        }
        let stride = self.card_height + GRID_GAP;
        if stride <= 0.0 {
            return 0..card_count;
        }
        let top = viewport.y - origin.y - GRID_TOP;
        let bottom = viewport.y + viewport.height - origin.y - GRID_TOP;
        if bottom < 0.0 {
            return 0..0;
        }
        let first_row = (top.max(0.0) / stride).floor() as usize;
        let last_row = (bottom / stride).floor() as usize;
        let start = (first_row * self.columns).min(card_count);
        let end = ((last_row + 1) * self.columns).min(card_count);
        start..end
    }

    fn hit_test(
        &self,
        origin: Point,
        point: Point,
        card_count: usize,
    ) -> Option<(usize, (f32, f32))> {
        let col_x = point.x - origin.x - (GRID_INSET + CARD_SHIFT);
        let row_y = point.y - origin.y - GRID_TOP;
        if col_x < 0.0 || row_y < 0.0 {
            return None;
        }
        let col_stride = self.card_width + GRID_GAP;
        let row_stride = self.card_height + GRID_GAP;
        if col_stride <= 0.0 || row_stride <= 0.0 {
            return None;
        }
        let col = (col_x / col_stride).floor() as usize;
        let row = (row_y / row_stride).floor() as usize;
        if col >= self.columns {
            return None;
        }
        let local_x = col_x - col as f32 * col_stride;
        let local_y = row_y - row as f32 * row_stride;
        if local_x > self.card_width || local_y > self.card_height {
            return None;
        }
        let index = row * self.columns + col;
        (index < card_count).then_some((index, (local_x, local_y)))
    }
}

struct HoverSlot {
    animation: Animation<f32>,
    value: f32,
    last_hovered: bool,
}

impl HoverSlot {
    fn new() -> Self {
        Self {
            animation: Animation::new(0.0)
                .duration(Duration::from_millis(200))
                .easing(Easing::EaseOutQuad),
            value: 0.0,
            last_hovered: false,
        }
    }
}

struct LoadingSlot {
    animation: Animation<f32>,
    value: f32,
    last_loading: bool,
}

impl LoadingSlot {
    fn new(loading: bool) -> Self {
        let level = f32::from(loading);
        Self {
            animation: Animation::new(level)
                .duration(Duration::from_millis(200))
                .easing(Easing::EaseOut),
            value: level,
            last_loading: loading,
        }
    }
}

struct CachedTag {
    is_pill: bool,
    margin_before: f32,
    margin_after: f32,
    pill_color: Color,
    border_width: f32,
    text_color: Color,
    text_width: f32,
    paragraph: paragraph::Plain<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>,
}

#[derive(Default)]
struct CachedCardRender {
    title: LineState,
    subtitle: LineState,
    description: LineState,
    tags_source: Vec<CardTag>,
    tags_tokens: Option<Tokens>,
    tags: Vec<CachedTag>,
}

impl CachedCardRender {
    fn ensure_tags(&mut self, tags: &[CardTag], tokens: Tokens) {
        if self.tags_tokens == Some(tokens) && self.tags_source == tags {
            return;
        }

        self.tags_source.clear();
        self.tags_source.extend_from_slice(tags);
        self.tags_tokens = Some(tokens);
        self.tags.clear();
        self.tags.reserve(tags.len());

        for tag in tags {
            let is_pill = tag.is_pill();
            let words = tag.resolved();
            let kind = tag.kind;
            let pill_color = tag.pill_color(tokens);
            let border_width = if kind == CardTagKind::Version {
                1.0
            } else {
                0.0
            };
            let text_color = if !is_pill || kind == CardTagKind::Version {
                let alpha = if is_pill { SUBTITLE_ALPHA } else { 0.7 };
                fade(tokens.default_text_color, alpha)
            } else {
                tokens.text_inverse
            };
            let font = Font {
                weight: if is_pill {
                    iced::font::Weight::Bold
                } else {
                    tokens.font_weight_normal
                },
                ..tokens.body_font()
            };
            let size = if is_pill {
                TAG_PILL_TEXT_SIZE
            } else {
                TAG_PLAIN_TEXT_SIZE
            };
            let line_height = if is_pill { TAG_PILL_HEIGHT } else { TAG_LINE };

            let mut paragraph = paragraph::Plain::default();
            let _ = paragraph.update(TextLayout {
                content: words.as_str(),
                bounds: Size::new(1_000_000.0, line_height),
                size: Pixels(size),
                line_height: LineHeight::Relative(1.0),
                font,
                align_x: Alignment::Left,
                align_y: iced::alignment::Vertical::Center,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::None,
            });
            let text_width = paragraph.min_width();

            self.tags.push(CachedTag {
                is_pill,
                margin_before: tag.margin_before(),
                margin_after: tag.margin_after(),
                pill_color,
                border_width,
                text_color,
                text_width,
                paragraph,
            });
        }
    }
}

struct GridState {
    geometry: GridGeometry,
    hovered_card: Option<usize>,
    pointed: Option<usize>,
    pressed_card: Option<usize>,
    hover_slots: HashMap<usize, HoverSlot>,
    loading_slots: HashMap<usize, LoadingSlot>,
    spinner_phase: f32,
    spinner_tick: Option<Instant>,
    render_cache: RefCell<HashMap<usize, CachedCardRender>>,
}

impl GridState {
    fn new() -> Self {
        Self {
            geometry: GridGeometry {
                columns: 1,
                card_width: 0.0,
                card_height: DEFAULT_CARD_HEIGHT,
                grid_height: 0.0,
            },
            hovered_card: None,
            pointed: None,
            pressed_card: None,
            hover_slots: HashMap::new(),
            loading_slots: HashMap::new(),
            spinner_phase: 0.0,
            spinner_tick: None,
            render_cache: RefCell::new(HashMap::new()),
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for CardGridWidget<'_> {
    fn size(&self) -> Size<Length> {
        let height = if self.cards.is_empty() {
            Length::Fixed(self.empty_height)
        } else {
            Length::Shrink
        };
        Size::new(Length::Fill, height)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<GridState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(GridState::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let grid_width = if limits.max().width.is_finite() {
            limits.max().width
        } else {
            0.0
        };
        let geometry = GridGeometry::compute(
            grid_width,
            self.cards.len(),
            self.card_height,
            self.empty_height,
        );
        let state = tree.state.downcast_mut::<GridState>();
        state.geometry = geometry;

        let size = Size::new(
            grid_width.clamp(limits.min().width, limits.max().width),
            geometry
                .grid_height
                .clamp(limits.min().height, limits.max().height),
        );
        layout::Node::new(size)
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<GridState>();
        let geometry = GridGeometry::compute(
            bounds.width,
            self.cards.len(),
            self.card_height,
            self.empty_height,
        );
        state.geometry = geometry;

        let hit = cursor
            .position_over(*viewport)
            .filter(|point| bounds.contains(*point))
            .and_then(|point| geometry.hit_test(bounds.position(), point, self.cards.len()));

        let hovered_card = hit.map(|(index, _)| index);
        let local = hit.map(|(_, local)| local);
        let pointed = hit.and_then(|(index, (local_x, local_y))| {
            let card = self.cards.get(index)?;
            let actions_left = geometry.card_width - ACTION_OFFSET;
            if !card.action_shown() || local_x < actions_left {
                return None;
            }
            if (ACTION_INSET..=ACTION_INSET + ACTION_GLYPH).contains(&local_y) {
                Some(0)
            } else if (geometry.card_height - ACTION_INSET - ACTION_GLYPH
                ..=geometry.card_height - ACTION_INSET)
                .contains(&local_y)
            {
                Some(1)
            } else {
                None
            }
        });

        if state.hovered_card != hovered_card {
            state.hovered_card = hovered_card;
            if let Some(index) = hovered_card {
                state
                    .hover_slots
                    .entry(index)
                    .or_insert_with(HoverSlot::new);
            }
            shell.request_redraw();
        }
        if state.pointed != pointed {
            state.pointed = pointed;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if hovered_card.is_some() =>
            {
                state.pressed_card = hovered_card;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some(pressed) = state.pressed_card.take() {
                    if hovered_card == Some(pressed)
                        && let Some(card) = self.cards.get(pressed)
                        && let Some(message) =
                            click_message(card, geometry.card_width, state.pointed, local)
                    {
                        shell.publish(message);
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let mut redraw = false;

                let visible = geometry.visible_range(bounds.position(), viewport, self.cards.len());
                for index in visible.clone() {
                    if self.cards[index].icon_loading {
                        state
                            .loading_slots
                            .entry(index)
                            .or_insert_with(|| LoadingSlot::new(true));
                    }
                }

                let mut visible_spinner = false;
                state.loading_slots.retain(|&index, slot| {
                    let Some(card) = self.cards.get(index) else {
                        return false;
                    };
                    let target = card.icon_loading;
                    if slot.last_loading != target {
                        slot.animation.go_mut(f32::from(target), *now);
                        slot.last_loading = target;
                    }
                    let old = slot.value;
                    slot.value = slot.animation.interpolate_with(|value| value, *now);
                    let animating = slot.animation.is_animating(*now);
                    if visible.contains(&index) {
                        if (old - slot.value).abs() > 0.0001 || animating {
                            redraw = true;
                        }
                        if target || slot.value > 0.001 {
                            visible_spinner = true;
                        }
                    }
                    target || animating || slot.value > 0.001
                });

                if visible_spinner {
                    let tick = *state.spinner_tick.get_or_insert(*now);
                    state.spinner_phase =
                        ((*now - tick).as_secs_f64() / Loading::PERIOD_SECS).fract() as f32;
                    redraw = true;
                } else {
                    state.spinner_tick = None;
                }

                let active_hover = state.hovered_card;
                state.hover_slots.retain(|&index, slot| {
                    if index >= self.cards.len() {
                        return false;
                    }
                    let hovered = active_hover == Some(index);
                    if slot.last_hovered != hovered {
                        slot.animation.go_mut(f32::from(hovered), *now);
                        slot.last_hovered = hovered;
                    }
                    let old = slot.value;
                    slot.value = slot.animation.interpolate_with(|value| value, *now);
                    let animating = slot.animation.is_animating(*now);
                    if (old - slot.value).abs() > 0.0001 || animating {
                        redraw = true;
                    }
                    hovered || animating || slot.value > 0.001
                });

                if redraw {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<GridState>();
        let geometry = GridGeometry::compute(
            bounds.width,
            self.cards.len(),
            self.card_height,
            self.empty_height,
        );
        let visible = geometry.visible_range(bounds.position(), viewport, self.cards.len());
        if visible.is_empty() {
            return;
        }

        let mut cache = state.render_cache.borrow_mut();
        if cache.len() > MAX_CACHED_CARDS {
            cache.retain(|&index, _| visible.contains(&index));
        }

        for index in visible {
            let card = &self.cards[index];
            let card_bounds = geometry.card_rect(bounds.position(), index);
            if !card_bounds.intersects(viewport) {
                continue;
            }

            let hover = state
                .hover_slots
                .get(&index)
                .map_or(0.0, |slot| slot.value.clamp(0.0, 1.0));
            let loading = state
                .loading_slots
                .get(&index)
                .map_or(f32::from(card.icon_loading), |slot| {
                    slot.value.clamp(0.0, 1.0)
                });
            let pointed = if state.hovered_card == Some(index) {
                state.pointed
            } else {
                None
            };
            let pressed = state.pressed_card == Some(index);

            let entry = cache.entry(index).or_default();
            if card.mod_disabled {
                renderer.with_group(card_bounds, renderer::Group::opacity(0.7), |renderer| {
                    self.draw_card(
                        renderer,
                        card,
                        card_bounds,
                        viewport,
                        hover,
                        loading,
                        pointed,
                        pressed,
                        state.spinner_phase,
                        entry,
                    );
                });
            } else {
                self.draw_card(
                    renderer,
                    card,
                    card_bounds,
                    viewport,
                    hover,
                    loading,
                    pointed,
                    pressed,
                    state.spinner_phase,
                    entry,
                );
            }
        }
    }
}

impl CardGridWidget<'_> {
    #[allow(clippy::too_many_arguments)]
    fn draw_card(
        &self,
        renderer: &mut iced::Renderer,
        card: &ContentCard,
        bounds: Rectangle,
        viewport: &Rectangle,
        hover: f32,
        loading: f32,
        pointed: Option<usize>,
        pressed: bool,
        spinner_phase: f32,
        cached: &mut CachedCardRender,
    ) {
        let tokens = self.tokens;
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

        if card.action_shown() && hover > 0.001 {
            let favorite = card.action_kind == ActionKind::Favorite;
            let first = if favorite {
                if card.favorited {
                    "heart"
                } else {
                    "heart-outline"
                }
            } else {
                "folder-outline"
            };
            let second = if favorite { "link" } else { "trash" };
            let base_ink = fade(tokens.default_text_color, 0.9);
            let first_ink = if favorite && card.favorited {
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
                let is_pointed = pointed == Some(index);
                let is_pressed = pressed && is_pointed;
                let base = if is_pressed {
                    0.9
                } else if is_pointed {
                    1.0
                } else {
                    0.8
                };
                let alpha = base * hover;
                if alpha <= 0.001 {
                    continue;
                }
                let top = if index == 0 {
                    bounds.y + ACTION_INSET
                } else {
                    bounds.y + height - ACTION_INSET - ACTION_GLYPH
                };
                let center = Point::new(left + ACTION_GLYPH / 2.0, top + ACTION_GLYPH / 2.0);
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
                        Rectangle::new(
                            Point::new(left, top),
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
                bounds: Rectangle::new(bounds.position(), Size::new(self.icon_size, height)),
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

        let image_bounds = Rectangle::new(
            Point::new(bounds.x + ICON_BORDER, bounds.y + ICON_BORDER),
            Size::new(
                (self.icon_size - 2.0 * ICON_BORDER).max(0.0),
                (height - 2.0 * ICON_BORDER).max(0.0),
            ),
        );

        if let Some(handle) = &card.icon {
            let folder_dim = if self.subtitle_style == SubtitleStyle::Folder {
                1.0 - (1.0 - FOLDER_HOVER_ALPHA) * hover
            } else {
                1.0
            };
            let alpha = (1.0 - loading) * folder_dim;
            if alpha > 0.001 {
                let icon_radius = iced::border::Radius {
                    top_left: (RADIUS - ICON_BORDER).max(0.0),
                    bottom_left: (RADIUS - ICON_BORDER).max(0.0),
                    ..iced::border::Radius::default()
                };
                draw_cover_image(renderer, handle, image_bounds, icon_radius, alpha);
            }
        }

        if loading > 0.001 {
            let spinner_bounds = Rectangle::new(
                Point::new(
                    bounds.x + ICON_BORDER + (image_bounds.width - SPINNER) / 2.0,
                    bounds.y + ICON_BORDER + (image_bounds.height - SPINNER) / 2.0,
                ),
                Size::new(SPINNER, SPINNER),
            );
            let spinner_color = fade(tokens.default_text_color, SPINNER_ALPHA * loading);
            Loading::draw_arc(
                renderer,
                spinner_bounds,
                SPINNER_STROKE,
                SPINNER_GAP,
                spinner_color,
                spinner_phase,
            );
        }

        let inset = INFO_INSET * hover;
        let info_x = bounds.x + self.icon_size - INFO_OVERLAP;
        let info_width = (width - self.icon_size - inset).max(0.0);
        let info_ink = mix_color(tokens.surface_0, tokens.surface_1, hover);
        let info_bounds =
            Rectangle::new(Point::new(info_x, bounds.y), Size::new(info_width, height));

        // The info card must cover the icon and the action column; within one
        // layer images and SVGs paint after quads, so it gets its own layer.
        renderer.with_layer(info_bounds, |renderer| {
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
                let title_font = Font {
                    weight: iced::font::Weight::Semibold,
                    ..tokens.body_font()
                };
                let body_font = tokens.body_font();
                let (subtitle_size, subtitle_line, subtitle_alpha) =
                    subtitle_metrics(self.subtitle_style);

                let title_source = if card.mod_disabled {
                    Cow::Owned(format!("{}{}", content_text::disabled(), card.title))
                } else {
                    Cow::Borrowed(card.title.as_str())
                };
                cached
                    .title
                    .update(&title_source, title_font, NAME_SIZE, text_width, NAME_LINE);

                if card.has_subtitle {
                    cached.subtitle.update(
                        &card.subtitle,
                        body_font,
                        subtitle_size,
                        text_width,
                        subtitle_line,
                    );
                }

                if !card.description.is_empty() {
                    cached.description.update(
                        &card.description,
                        body_font,
                        DESCRIPTION_SIZE,
                        text_width,
                        DESCRIPTION_LINE,
                    );
                }

                if !card.tags.is_empty() {
                    cached.ensure_tags(&card.tags, tokens);
                }

                renderer.with_layer(clip, |renderer| {
                    let mut line_y = bounds.y + INFO_TOP;

                    let title_box = Rectangle::new(
                        Point::new(text_x, line_y),
                        Size::new(text_width, NAME_LINE),
                    );
                    let title_ink = fade(tokens.default_text_color, NAME_ALPHA);
                    draw_line(renderer, title_box, &cached.title, title_ink, clip);
                    if card.mod_disabled {
                        let strike_width = cached.title.paragraph.min_width().min(text_width);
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

                    if card.has_subtitle {
                        let subtitle_box = Rectangle::new(
                            Point::new(text_x, line_y),
                            Size::new(text_width, subtitle_line),
                        );
                        draw_line(
                            renderer,
                            subtitle_box,
                            &cached.subtitle,
                            fade(tokens.default_text_color, subtitle_alpha),
                            clip,
                        );
                        line_y += subtitle_line;
                    }

                    if !card.description.is_empty() {
                        let description_box = Rectangle::new(
                            Point::new(text_x, line_y),
                            Size::new(text_width, DESCRIPTION_LINE),
                        );
                        draw_line(
                            renderer,
                            description_box,
                            &cached.description,
                            fade(tokens.default_text_color, DESCRIPTION_ALPHA),
                            clip,
                        );
                        line_y += DESCRIPTION_LINE;
                    }

                    if !card.tags.is_empty() {
                        draw_tags(renderer, &cached.tags, tokens, text_x, line_y, clip);
                    }
                });
            }
        });
    }
}

fn draw_cover_image(
    renderer: &mut iced::Renderer,
    handle: &iced::widget::image::Handle,
    bounds: Rectangle,
    border_radius: iced::border::Radius,
    opacity: f32,
) {
    let original = renderer.measure_image(handle).unwrap_or_default();
    let image_size = Size::new(original.width as f32, original.height as f32);
    let drawing_bounds = if image_size.width > 0.0 && image_size.height > 0.0 {
        let fitted = ContentFit::Cover.fit(image_size, bounds.size());
        Rectangle::new(
            Point::new(
                bounds.center_x() - fitted.width / 2.0,
                bounds.center_y() - fitted.height / 2.0,
            ),
            fitted,
        )
    } else {
        bounds
    };

    renderer.draw_image(
        iced::advanced::image::Image {
            handle: handle.clone(),
            border_radius,
            filter_method: iced::widget::image::FilterMethod::Linear,
            rotation: Radians(0.0),
            opacity,
            snap: true,
        },
        drawing_bounds,
        bounds,
    );
}

fn draw_tags(
    renderer: &mut iced::Renderer,
    tags: &[CachedTag],
    tokens: Tokens,
    start_x: f32,
    tags_y: f32,
    clip: Rectangle,
) {
    let mut x = start_x;
    let right_limit = clip.x + clip.width;

    for tag in tags {
        x += tag.margin_before;
        if x >= right_limit {
            break;
        }

        let paragraph = tag.paragraph.raw();
        if tag.is_pill {
            let pill_width = tag.text_width + 2.0 * TAG_PILL_PADDING_X;
            let pill_y = tags_y + (TAG_LINE - TAG_PILL_HEIGHT) / 2.0;
            let pill_bounds = Rectangle::new(
                Point::new(x, pill_y),
                Size::new(pill_width, TAG_PILL_HEIGHT),
            );
            renderer.fill_quad(
                renderer::Quad {
                    bounds: pill_bounds,
                    border: Border {
                        color: tokens.sky,
                        width: tag.border_width,
                        radius: 100.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(tag.pill_color),
            );

            let text_box = Rectangle::new(
                Point::new(x + TAG_PILL_PADDING_X, pill_y),
                Size::new(tag.text_width, TAG_PILL_HEIGHT),
            );
            let anchor = text_box.anchor(
                paragraph.min_bounds(),
                paragraph.align_x(),
                paragraph.align_y(),
            );
            renderer.fill_paragraph(paragraph, anchor, tag.text_color, clip);

            x += pill_width + tag.margin_after;
        } else {
            let text_box =
                Rectangle::new(Point::new(x, tags_y), Size::new(tag.text_width, TAG_LINE));
            let anchor = text_box.anchor(
                paragraph.min_bounds(),
                paragraph.align_x(),
                paragraph.align_y(),
            );
            renderer.fill_paragraph(paragraph, anchor, tag.text_color, clip);

            x += tag.text_width + tag.margin_after;
        }
    }
}

fn click_message(
    card: &ContentCard,
    card_width: f32,
    pointed: Option<usize>,
    local: Option<(f32, f32)>,
) -> Option<Message> {
    let favorite = card.action_kind == ActionKind::Favorite;
    if let Some(pointed) = pointed {
        return Some(match (favorite, pointed) {
            (true, 0) => Message::ToggleFavorite(card.id.clone()),
            (true, _) => Message::OpenLink(card.link.clone()),
            (false, 0) => Message::OpenPath(card.id.clone()),
            (false, _) => Message::Delete(card.id.clone(), card.title.clone()),
        });
    }
    let (x, _) = local?;
    let inner_right = card_width - INFO_OVERLAP - INFO_INSET;
    if x <= inner_right.max(0.0) {
        Some(Message::Select(card.id.clone()))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Point, Rectangle, Size, Theme};

    use super::{CardGrid, ContentCard, GridGeometry, Message, SubtitleStyle};
    use crate::graphics::Tokens;

    #[test]
    fn an_empty_grid_still_reports_the_height_its_scroller_needs() {
        let grid = CardGrid::new().grid_height(220.0);
        let view: Element<'_, Message, Theme> = grid.view(Tokens::default());
        let size = view.as_widget().size_hint();
        assert_eq!(size.height, Length::Fixed(220.0));
        assert_eq!(size.width, Length::Fill);
    }

    #[test]
    fn cards_sharing_a_y_are_drawn_in_one_row() {
        let mut first = ContentCard::new("One", 260.0, 72.0);
        first.id = "one".into();
        let mut second = ContentCard::new("Two", 260.0, 72.0);
        second.id = "two".into();
        second.x = 268.0;
        let mut third = ContentCard::new("Three", 260.0, 72.0);
        third.id = "three".into();
        third.y = 80.0;

        let grid = CardGrid::new()
            .cards(vec![first, second, third])
            .icon_size(64.0)
            .subtitle_style(SubtitleStyle::Folder)
            .hovered(Some(1));
        let view: Element<'_, Message, Theme> = grid.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    #[test]
    fn geometry_reflows_columns_and_culls_visible_rows() {
        let narrow = GridGeometry::compute(700.0, 300, 75.0, 0.0);
        assert_eq!(narrow.columns, 2);
        let wide = GridGeometry::compute(1100.0, 300, 75.0, 0.0);
        assert_eq!(wide.columns, 3);

        let visible = wide.visible_range(
            Point::ORIGIN,
            &Rectangle::new(Point::new(0.0, 400.0), Size::new(1100.0, 500.0)),
            300,
        );
        assert!(visible.len() <= 24);
        assert!(visible.start > 0);
        assert!(visible.end < 300);
    }
}
