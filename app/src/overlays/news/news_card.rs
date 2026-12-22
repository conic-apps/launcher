// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `news/news-card.slint`: one entry of the news flow.
//!
//! The two feeds draw different shapes — a Mojang article is a wide banner with
//! its picture above the copy, a Java changelog is a square row with the picture
//! beside it — so [`NewsCardView`] picks between [`NewsBannerCard`] and
//! [`NewsRowCard`] on `card.kind`.
//!
//! The `.slint` stayed a `Rectangle` because the flow positioned every card
//! absolutely: Rust computed `y` and `height` so the scroller could cull. iced
//! lays the flow out itself, so the geometry survives only as
//! [`NewsCard::height`], which the two cards take as their own height.
//!
//! What has no iced counterpart, and where it went:
//!
//! * `overflow: elide` on every run of copy: iced clips text instead of shaping
//!   an ellipsis; each run keeps the `.slint`'s fixed height so the card's box is
//!   unchanged.
//! * `TooltipArea`'s hover, which the card owned through its own `TouchArea`: a
//!   `button` reports no hover to a sibling, so the
//!   `crate::i18n::news::news_banner_card::view_in_browser()` hint is
//!   [`crate::graphics::widgets::TooltipArea`]'s to place. The 160ms backdrop
//!   ease lives in `NewsCardShell`, and `CardMedia` fades a picture in over 200ms
//!   as it lands.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::text::Wrapping;
use iced::widget::{Animate, Space, column, container, image, row, stack, text};
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Padding, Pixels, Shadow, Size,
    Theme, alignment, font, mouse, window,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{Loading, TooltipArea};

use super::NewsCard;

/// `border-radius: 8px` on the card and on its artwork.
const RADIUS: f32 = 8.0;

/// `media-height: 200px`, which matches `layout::NEWS_MEDIA_HEIGHT` in Rust.
const MEDIA_HEIGHT: f32 = 200.0;

/// `border-radius: 999px` on the date chip and the tag pill.
const PILL_RADIUS: f32 = 999.0;

/// The banner's copy: `padding: 16px 12px`, `spacing: 4px`.
const BANNER_PADDING_X: f32 = 16.0;
const BANNER_PADDING_Y: f32 = 12.0;
const BANNER_SPACING: f32 = 4.0;

/// The banner's three runs: 22px title, 16px subtitle, 40px description.
const BANNER_TITLE_SIZE: f32 = 16.0;
const BANNER_SUBTITLE_SIZE: f32 = 12.0;
const BANNER_DESCRIPTION_SIZE: f32 = 13.0;
const BANNER_TITLE_HEIGHT: f32 = 22.0;
const BANNER_SUBTITLE_HEIGHT: f32 = 16.0;
const BANNER_DESCRIPTION_HEIGHT: f32 = 40.0;

/// The date chip: `height: 22px` and 10px of padding each side.
const CHIP_HEIGHT: f32 = 22.0;
const CHIP_PADDING_X: f32 = 10.0;
const CHIP_INSET: f32 = 12.0;
const CHIP_SIZE: f32 = 12.0;

/// `Theme.crust.with-alpha(0.65)`.
const CHIP_ALPHA: f32 = 0.65;

/// The two card fills: `surface-0` at `transparentize(0.6)` at rest, `surface-1`
/// at `transparentize(0.4)` under the pointer.
const REST_ALPHA: f32 = 0.4;
const HOVER_ALPHA: f32 = 0.6;

/// The row's artwork is as wide as the card is tall times `image-ratio`; the copy
/// starts 14px after it and leaves 14px at the right.
const ROW_GAP: f32 = 14.0;

/// The row's top line: `y: 8px`, `height: 18px`, `spacing: 8px`.
const ROW_LINE_TOP: f32 = 8.0;
const ROW_LINE_HEIGHT: f32 = 18.0;
const ROW_LINE_SPACING: f32 = 8.0;

/// The copy under it starts at `y: 32px` and leaves 8px below.
const ROW_DESCRIPTION_TOP: f32 = 32.0;
const ROW_DESCRIPTION_BOTTOM: f32 = 8.0;
const ROW_DESCRIPTION_SIZE: f32 = 12.0;

/// The tag pill: `height: 18px`, 7px of padding each side, a 10px label.
const TAG_HEIGHT: f32 = 18.0;
const TAG_PADDING_X: f32 = 7.0;
const TAG_SIZE: f32 = 10.0;

/// The row's title and date, and the `subtext-0` the date is set in.
const ROW_TITLE_SIZE: f32 = 15.0;
const ROW_DATE_SIZE: f32 = 12.0;

/// `transparentize(0.1)`, `transparentize(0.3)`.
const TITLE_ALPHA: f32 = 0.9;
const DESCRIPTION_ALPHA: f32 = 0.7;

/// The artwork and the spinner over it while it loads.
const LOADING_SIZE: f32 = 24.0;
const LOADING_STROKE: f32 = 4.0;
const LOADING_GAP: f32 = 8.0;

/// `CardMedia`: an 8px rounded picture that crops rather than letterboxing, with
/// the spinner over it while it is still being fetched.
pub struct CardMedia {
    source: Option<image::Handle>,
    loading: bool,
    width: Length,
    height: Length,
}

impl CardMedia {
    /// No `source`, not loading, and as small as its content.
    pub fn new() -> Self {
        Self {
            source: None,
            loading: false,
            width: Length::Fill,
            height: Length::Fill,
        }
    }

    /// `source`.
    pub fn source(mut self, source: image::Handle) -> Self {
        self.source = Some(source);
        self
    }

    /// `loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The box the callers give it: the banner's is full width and 200px tall,
    /// the row's is the card's height times the image's ratio.
    pub fn bounds(mut self, width: Length, height: Length) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn view<Message>(self, tokens: Tokens) -> Element<'static, Message>
    where
        Message: 'static,
    {
        let surface: Element<'static, Message> = container(Space::new())
            .width(self.width)
            .height(self.height)
            .clip(true)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            })
            .into();

        let opaque = self.source.is_some() && !self.loading;
        let picture: Element<'static, Message> = match self.source.clone() {
            Some(source) => container(
                image(source)
                    .content_fit(ContentFit::Cover)
                    .border_radius(RADIUS)
                    .width(self.width)
                    .height(self.height),
            )
            .width(self.width)
            .height(self.height)
            .into(),
            None => Space::new().width(self.width).height(self.height).into(),
        };
        let picture: Element<'static, Message> = Animate::new(picture, f32::from(opaque))
            .opacity(0.0, 1.0)
            .duration(Duration::from_millis(200))
            .easing(Easing::EaseOut)
            .into();

        let mut media: Element<'static, Message> = stack![surface, picture].into();

        if self.loading {
            let loading = Loading::new(tokens)
                .size(LOADING_SIZE)
                .stroke_width(LOADING_STROKE)
                .gap(LOADING_GAP)
                .icon_color(tokens.overlay_1);
            media = stack![
                media,
                container(loading)
                    .width(self.width)
                    .height(self.height)
                    .align_x(alignment::Horizontal::Center)
                    .align_y(alignment::Vertical::Center),
            ]
            .into();
        }

        media
    }
}

impl Default for CardMedia {
    fn default() -> Self {
        Self::new()
    }
}

/// A news article: the wide banner across the top, then the copy.
pub struct NewsBannerCard<Message> {
    card: NewsCard,
    view_in_browser: Option<String>,
    on_clicked: Option<Message>,
}

impl<Message> NewsBannerCard<Message> {
    /// An empty card, as `card` defaults would draw it.
    pub fn new(card: NewsCard) -> Self {
        Self {
            card,
            view_in_browser: None,
            on_clicked: None,
        }
    }

    /// `@tr(crate::i18n::news::news_banner_card::view_in_browser())`: the hint the card carries while the pointer is
    /// over it. A `button` does not report its hover to a sibling, so a caller
    /// that wants the hint mounts it.
    pub fn view_in_browser(mut self, view_in_browser: impl Into<String>) -> Self {
        self.view_in_browser = Some(view_in_browser.into());
        self
    }

    /// `clicked`.
    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    /// The hint this card was given, if any.
    pub fn view_in_browser_text(&self) -> Option<&str> {
        self.view_in_browser.as_deref()
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message>
    where
        Message: Clone + 'static,
    {
        let media = CardMedia::new().bounds(Length::Fill, Length::Fixed(MEDIA_HEIGHT));
        let media = match &self.card.image {
            Some(source) => media.source(source.clone()),
            None => media,
        };
        let media = media.loading(self.card.image_loading);

        let copy = column![
            text(self.card.title.clone())
                .size(Pixels(BANNER_TITLE_SIZE))
                .font(font::Font {
                    weight: font::Weight::Bold,
                    ..tokens.body_font()
                })
                .line_height(1.0)
                .color(fade(tokens.default_text_color, TITLE_ALPHA))
                .wrapping(Wrapping::None)
                .height(Length::Fixed(BANNER_TITLE_HEIGHT))
                .width(Length::Fill)
                .align_y(alignment::Vertical::Center),
            text(self.card.subtitle.clone())
                .size(Pixels(BANNER_SUBTITLE_SIZE))
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.mauve)
                .wrapping(Wrapping::None)
                .height(Length::Fixed(BANNER_SUBTITLE_HEIGHT))
                .width(Length::Fill)
                .align_y(alignment::Vertical::Center),
            text(self.card.description.clone())
                .size(Pixels(BANNER_DESCRIPTION_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, DESCRIPTION_ALPHA))
                .wrapping(Wrapping::Word)
                .height(Length::Fixed(BANNER_DESCRIPTION_HEIGHT))
                .width(Length::Fill),
        ]
        .spacing(BANNER_SPACING)
        .padding(Padding {
            top: BANNER_PADDING_Y,
            right: BANNER_PADDING_X,
            bottom: BANNER_PADDING_Y,
            left: BANNER_PADDING_X,
        })
        .width(Length::Fill);

        // The date chip sits over the banner's corner, which is where the
        // `.slint` put it: declared after the media so it paints on top.
        let chip = container(
            container(
                text(self.card.date.clone())
                    .size(Pixels(CHIP_SIZE))
                    .font(tokens.body_font())
                    .line_height(1.0)
                    .color(fade(tokens.default_text_color, TITLE_ALPHA)),
            )
            .padding(Padding::from([0.0, CHIP_PADDING_X]))
            .height(Length::Fixed(CHIP_HEIGHT))
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(fade(tokens.crust, CHIP_ALPHA))),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: PILL_RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            }),
        )
        .width(Length::Fill)
        .height(Length::Fixed(MEDIA_HEIGHT))
        .padding(Padding {
            top: CHIP_INSET,
            right: CHIP_INSET,
            bottom: 0.0,
            left: 0.0,
        })
        .align_x(alignment::Horizontal::Right)
        .align_y(alignment::Vertical::Top);

        let body = stack![column![media.view(tokens), copy].width(Length::Fill), chip,];

        let card = card_button(tokens, body.into(), self.card.height, self.on_clicked);
        if let Some(hint) = self
            .view_in_browser
            .as_deref()
            .filter(|hint| !hint.is_empty())
        {
            TooltipArea::new(tokens, hint.to_owned())
                .show_on_press(false)
                .view(card)
        } else {
            card
        }
    }
}

/// A changelog: the square artwork beside the copy.
pub struct NewsRowCard<Message> {
    card: NewsCard,
    kind_label: Option<String>,
    on_clicked: Option<Message>,
}

impl<Message> NewsRowCard<Message> {
    /// An empty row, as `card` defaults would draw it.
    pub fn new(card: NewsCard) -> Self {
        Self {
            card,
            kind_label: None,
            on_clicked: None,
        }
    }

    /// `NewsText.kind-label(card.tag)`: "Release" or "Snapshot". Left unset, the
    /// pill keeps the tag's own word.
    pub fn kind_label(mut self, kind_label: impl Into<String>) -> Self {
        self.kind_label = Some(kind_label.into());
        self
    }

    /// `clicked`.
    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message>
    where
        Message: Clone + 'static,
    {
        let media_width = (self.card.height * self.card.image_ratio).max(0.0);

        let media = CardMedia::new().bounds(Length::Fixed(media_width), Length::Fill);
        let media = match &self.card.image {
            Some(source) => media.source(source.clone()),
            None => media,
        };
        let media = media.loading(self.card.image_loading);

        let tag = self.kind_label.clone().unwrap_or(self.card.tag.clone());
        let release = is_release(&self.card.tag);
        let pill = container(
            container(
                text(tag)
                    .size(Pixels(TAG_SIZE))
                    .font(font::Font {
                        weight: font::Weight::Medium,
                        ..tokens.body_font()
                    })
                    .line_height(1.0)
                    .color(tokens.text_inverse),
            )
            .padding(Padding::from([0.0, TAG_PADDING_X]))
            .height(Length::Fixed(TAG_HEIGHT))
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(if release {
                    tokens.green
                } else {
                    tokens.yellow
                })),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: PILL_RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            }),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .width(Length::Shrink);

        let line = row![
            pill,
            text(self.card.title.clone())
                .size(Pixels(ROW_TITLE_SIZE))
                .font(font::Font {
                    weight: font::Weight::Bold,
                    ..tokens.body_font()
                })
                .line_height(1.0)
                .color(fade(tokens.default_text_color, TITLE_ALPHA))
                .wrapping(Wrapping::None)
                .width(Length::Fill),
            text(self.card.date.clone())
                .size(Pixels(ROW_DATE_SIZE))
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.subtext_0)
                .width(Length::Shrink),
        ]
        .spacing(ROW_LINE_SPACING)
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(ROW_LINE_HEIGHT))
        .width(Length::Fill);

        let description_height =
            (self.card.height - ROW_DESCRIPTION_TOP - ROW_DESCRIPTION_BOTTOM).max(0.0);

        let copy = column![
            line,
            text(self.card.description.clone())
                .size(Pixels(ROW_DESCRIPTION_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, DESCRIPTION_ALPHA))
                .wrapping(Wrapping::Word)
                .height(Length::Fixed(description_height))
                .width(Length::Fill),
        ]
        .spacing(ROW_DESCRIPTION_TOP - ROW_LINE_TOP - ROW_LINE_HEIGHT)
        .padding(Padding {
            top: ROW_LINE_TOP,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .height(Length::Fixed(self.card.height))
        .width(Length::Fill);

        let info = container(copy)
            .padding(Padding {
                top: 0.0,
                right: ROW_GAP,
                bottom: 0.0,
                left: ROW_GAP,
            })
            .width(Length::Fill)
            .height(Length::Fill);

        let body = row![media.view(tokens), info]
            .width(Length::Fill)
            .height(Length::Fill);

        card_button(tokens, body.into(), self.card.height, self.on_clicked)
    }
}

/// Either shape, picked by `card.kind`.
pub struct NewsCardView<Message> {
    card: NewsCard,
    kind_label: Option<String>,
    view_in_browser: Option<String>,
    on_clicked: Option<Message>,
}

impl<Message> NewsCardView<Message> {
    /// A card drawn by its `kind`.
    pub fn new(card: NewsCard) -> Self {
        Self {
            card,
            kind_label: None,
            view_in_browser: None,
            on_clicked: None,
        }
    }

    /// `NewsText.kind-label`: the changelog pill's label.
    pub fn kind_label(mut self, kind_label: impl Into<String>) -> Self {
        self.kind_label = Some(kind_label.into());
        self
    }

    /// `@tr(crate::i18n::news::news_banner_card::view_in_browser())`, carried by the banner shape only.
    pub fn view_in_browser(mut self, view_in_browser: impl Into<String>) -> Self {
        self.view_in_browser = Some(view_in_browser.into());
        self
    }

    /// `clicked`.
    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message>
    where
        Message: Clone + 'static,
    {
        if self.card.is_changelog() {
            let mut card = NewsRowCard::new(self.card.clone());
            if let Some(kind_label) = self.kind_label.clone() {
                card = card.kind_label(kind_label);
            }
            if let Some(clicked) = self.on_clicked.clone() {
                card = card.on_clicked(clicked);
            }

            return card.view(tokens);
        }

        let mut card = NewsBannerCard::new(self.card.clone());
        if let Some(view_in_browser) = self.view_in_browser.clone() {
            card = card.view_in_browser(view_in_browser);
        }
        if let Some(clicked) = self.on_clicked.clone() {
            card = card.on_clicked(clicked);
        }

        card.view(tokens)
    }
}

/// The card as a button-like widget that owns its 160ms background ease.
fn card_button<Message>(
    tokens: Tokens,
    body: Element<'static, Message>,
    height: f32,
    on_clicked: Option<Message>,
) -> Element<'static, Message>
where
    Message: Clone + 'static,
{
    Element::new(NewsCardShell {
        tokens,
        body,
        height,
        on_clicked,
    })
}

struct NewsCardShell<Message> {
    tokens: Tokens,
    body: Element<'static, Message>,
    height: f32,
    on_clicked: Option<Message>,
}

struct NewsCardState {
    hovered: bool,
    pressed: bool,
    hover: Animation<f32>,
    value: f32,
    last_hovered: bool,
}

impl NewsCardState {
    fn new() -> Self {
        Self {
            hovered: false,
            pressed: false,
            hover: Animation::new(0.0)
                .duration(Duration::from_millis(160))
                .easing(Easing::EaseOut),
            value: 0.0,
            last_hovered: false,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for NewsCardShell<Message>
where
    Message: Clone + 'static,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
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
        let size = limits
            .width(Length::Fill)
            .height(Length::Fixed(self.height))
            .resolve(Length::Fill, Length::Fixed(self.height), Size::ZERO);
        let body_limits = layout::Limits::new(Size::ZERO, size);
        let body = self
            .body
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &body_limits);
        layout::Node::with_children(size, vec![body])
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.body.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.body));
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
            if let Some(child) = layout.children().next() {
                self.body.as_widget_mut().operate(
                    &mut tree.children[0],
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
        viewport: &iced::Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<NewsCardState>();
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    if hovered && let Some(message) = &self.on_clicked {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = f32::from(state.hovered);
                if state.last_hovered != state.hovered {
                    state.hover.go_mut(target, *now);
                    state.last_hovered = state.hovered;
                }
                state.value = state.hover.interpolate_with(|value| value, *now);
                if state.hover.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        if let Some(child) = layout.children().next() {
            self.body.as_widget_mut().update(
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
        let state = tree.state.downcast_ref::<NewsCardState>();
        let hover = state.value.clamp(0.0, 1.0);
        let bounds = layout.bounds();
        let rest = fade(self.tokens.surface_0, REST_ALPHA);
        let hot = fade(self.tokens.surface_1, HOVER_ALPHA);
        let background = Color {
            r: rest.r + (hot.r - rest.r) * hover,
            g: rest.g + (hot.g - rest.g) * hover,
            b: rest.b + (hot.b - rest.b) * hover,
            a: rest.a + (hot.a - rest.a) * hover,
        };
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
            Background::Color(background),
        );

        if let Some(child) = layout.children().next() {
            renderer.with_group(bounds, renderer::Group::NONE.radius(RADIUS), |renderer| {
                self.body.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    child,
                    cursor,
                    viewport,
                );
            });
        }
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<NewsCardState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(NewsCardState::new())
    }
}

/// The tag pill is green for a release and yellow otherwise.
fn is_release(tag: &str) -> bool {
    tag == "release"
}

/// `transparentize(factor)`: the alpha Slint would have subtracted.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a = factor;
    color
}
