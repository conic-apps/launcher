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
//! The pointer lives in [`CardWidget`], which owns the 200ms ease-out-quad
//! hover: the info block widens 16px, its fill moves to `surface-1`, the action
//! column fades and scales in, and a folder icon dims. A click routes by
//! position to the two action glyphs or to `select`, and a disabled mod is
//! dimmed through a renderer group rather than its colours.
//!
//! The `@tr()` lookups the `TagChip` did (`ContentText.save-tag`, the
//! "last played:" label and `GameTime.last-played`) are the caller's: it hands
//! the finished words in [`CardTag::label`] and [`CardTag::text`].

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::{Space, column, container, image, rich_text, row, span, text};
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Padding, Pixels, Shadow, Size,
    Theme, Transformation, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Loading;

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
    crate::i18n::content::content_text::disabled()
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
        let inner = build_info(tokens, &self.card, self.subtitle_style);

        let icon_image: Element<'static, Message> = match &self.card.icon {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Fill)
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
            info: inner,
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
    info: Element<'static, Message>,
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
        let info_height = height;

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

        let info_limits = layout::Limits::new(
            Size::new(info_width, info_height),
            Size::new(info_width, info_height),
        );
        let info_node = self
            .info
            .as_widget_mut()
            .layout(&mut tree.children[2], renderer, &info_limits)
            .move_to(iced::Point::new(info_x, 0.0));

        let state = tree.state.downcast_mut::<CardState>();
        state.layout_width = width;
        state.layout_height = height;
        state.info_width = info_width;

        let _ = limits;
        layout::Node::with_children(size, vec![image_node, spinner_node, info_node])
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.icon_image.as_widget()),
            Tree::new(self.spinner.as_widget()),
            Tree::new(self.info.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[
            self.icon_image.as_widget(),
            self.spinner.as_widget(),
            self.info.as_widget(),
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
                self.info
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
                    shell.invalidate_layout();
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
                self.info.as_widget_mut().update(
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
            let favorite = self.card.action_kind == "favorite";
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
        let info_layout = children.next();

        if let Some(image_layout) = image_layout {
            let folder_dim = if self.subtitle_style == SubtitleStyle::Folder {
                1.0 - (1.0 - FOLDER_HOVER_ALPHA) * hover
            } else {
                1.0
            };
            let alpha = (1.0 - loading) * folder_dim;
            if alpha > 0.001 {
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

        let info_x = bounds.x + self.icon_size - INFO_OVERLAP;
        let info_width = state.info_width.max(0.0);
        let info_ink = mix_color(tokens.surface_0, tokens.surface_1, hover);
        renderer.fill_quad(
            renderer::Quad {
                bounds: iced::Rectangle::new(
                    iced::Point::new(info_x, bounds.y),
                    Size::new(info_width, height),
                ),
                border: Border {
                    radius: RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(info_ink),
        );

        if let Some(info_layout) = info_layout {
            self.info.as_widget().draw(
                &tree.children[2],
                renderer,
                theme,
                style,
                info_layout,
                cursor,
                viewport,
            );
        }
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<CardState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(CardState::new(self.card.icon_loading))
    }
}

impl CardWidget {
    fn click_message(&self, pointed: Option<usize>, local: Option<(f32, f32)>) -> Option<Message> {
        let favorite = self.card.action_kind == "favorite";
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

fn mix_color(from: Color, to: Color, value: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * value,
        g: from.g + (to.g - from.g) * value,
        b: from.b + (to.b - from.b) * value,
        a: from.a + (to.a - from.a) * value,
    }
}

/// The `.slint`'s `TagChip`: a 13px pill centred in a 16px line, or bare text.
fn tag_chip(tag: &CardTag, tokens: Tokens) -> Element<'static, Message> {
    let pill = tag.is_pill();
    let words = tag.resolved();
    let kind = tag.kind.clone();
    let pill_color = tag.pill_color(tokens);
    let border_width = if kind == "version" { 1.0 } else { 0.0 };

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

/// The info block's text column.
fn build_info(
    tokens: Tokens,
    card: &ContentCard,
    subtitle_style: SubtitleStyle,
) -> Element<'static, Message> {
    let mut lines: Vec<Element<'static, Message>> = Vec::new();

    let name = if card.mod_disabled {
        format!("{}{}", disabled_prefix(), card.title)
    } else {
        card.title.clone()
    };
    let ink = fade(tokens.default_text_color, NAME_ALPHA);
    let font = iced::Font {
        weight: tokens.font_weight_bold,
        ..tokens.body_font()
    };

    let title: Element<'static, Message> = if card.mod_disabled {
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
        .align_y(iced::alignment::Vertical::Center)
        .wrapping(iced::widget::text::Wrapping::None)
        .into()
    } else {
        text(name)
            .size(Pixels(NAME_SIZE))
            .font(font)
            .line_height(1.0)
            .color(ink)
            .width(Length::Fill)
            .height(Length::Fixed(NAME_LINE))
            .align_y(iced::alignment::Vertical::Center)
            .wrapping(iced::widget::text::Wrapping::None)
            .into()
    };
    lines.push(title);

    if card.has_subtitle {
        let (size, line, alpha) = match subtitle_style {
            SubtitleStyle::Authors => (SUBTITLE_SIZE, SUBTITLE_LINE_AUTHORS, SUBTITLE_ALPHA),
            SubtitleStyle::Folder => (
                SUBTITLE_FOLDER_SIZE,
                SUBTITLE_LINE_FOLDER,
                SUBTITLE_FOLDER_ALPHA,
            ),
        };
        lines.push(
            text(card.subtitle.clone())
                .size(Pixels(size))
                .font(tokens.body_font())
                .line_height(1.0)
                .color(fade(tokens.default_text_color, alpha))
                .width(Length::Fill)
                .height(Length::Fixed(line))
                .align_y(iced::alignment::Vertical::Center)
                .wrapping(iced::widget::text::Wrapping::None)
                .into(),
        );
    }

    if !card.description.is_empty() {
        lines.push(
            text(card.description.clone())
                .size(Pixels(DESCRIPTION_SIZE))
                .font(tokens.body_font())
                .line_height(1.0)
                .color(fade(tokens.default_text_color, DESCRIPTION_ALPHA))
                .width(Length::Fill)
                .height(Length::Fixed(DESCRIPTION_LINE))
                .align_y(iced::alignment::Vertical::Center)
                .wrapping(iced::widget::text::Wrapping::None)
                .into(),
        );
    }

    if !card.tags.is_empty() {
        let mut tags = row![]
            .height(Length::Fixed(TAG_LINE))
            .align_y(iced::alignment::Vertical::Center);
        for tag in &card.tags {
            tags = tags.push(tag_chip(tag, tokens));
        }
        lines.push(tags.into());
    }

    let block = column(lines)
        .spacing(0.0)
        .width(Length::Fill)
        .height(Length::Fill);

    container(block)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 8.0,
            right: INFO_PADDING,
            bottom: 8.0,
            left: INFO_PADDING,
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
    use crate::graphics::Tokens;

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
