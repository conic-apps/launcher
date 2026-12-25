// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The changelog detail panel — header and hero, then
//! the whole body.
//!
//! The title, the tag, the date, the hero image and the parsed body are all
//! builders, so the panel draws what it is given.
//!
//! Two measurements are the caller's in iced:
//!
//! * `panel-width` and `panel-height`, which `OverlayPanel` reads from the window.
//!   They are kept as builders so the panel can size itself the same way.
//! * The scroller's offset, which the body's culling window was derived from.
//!   iced's `scrollable` owns the offset, so [`NewsDetailPanel::on_scroll`] hands
//!   the viewport back and the caller keeps it.
//!
//! The 112px loading block is drawn unchanged; the spinner's `y: 40px` is its own
//! padding, since iced offsets a child inside its parent rather than from it.

use std::sync::Arc;

use iced::widget::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, container, image, row, text};
use iced::{Background, Border, Color, ContentFit, Element, Length, Padding, Pixels, Shadow, font};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::controls::loading::Loading;
use crate::graphics::widgets::display::header_bar::HeaderBar;
use iced::widget::scrollable::Viewport;

use super::news_body::{self, NewsBody};

/// `border-radius: 12px` on the hero, `8px` on nothing else here.
const HERO_RADIUS: f32 = 12.0;

/// `width: 96px; height: 96px`.
const HERO_SIZE: f32 = 96.0;

/// The details column's `padding: 8px 24px`, `spacing: 16px`.
const DETAILS_PADDING_X: f32 = 24.0;
const DETAILS_PADDING_Y: f32 = 8.0;
const DETAILS_SPACING: f32 = 16.0;

/// The hero row's `spacing: 16px`.
const HERO_SPACING: f32 = 16.0;

/// The title at 24px, the tag line 8px below it, and the 10px between the pill
/// and the date.
const TITLE_SIZE: f32 = 24.0;
const TAG_LINE_SPACING: f32 = 8.0;
const TAG_LINE_GAP: f32 = 10.0;

/// `transparentize(0.1)` on the title.
const TITLE_ALPHA: f32 = 0.9;

/// The tag pill: `height: 20px`, 8px of padding each side, an 11px label.
const TAG_HEIGHT: f32 = 20.0;
const TAG_PADDING_X: f32 = 8.0;
const TAG_SIZE: f32 = 11.0;
const TAG_RADIUS: f32 = 999.0;

/// The date beside it.
const DATE_SIZE: f32 = 13.0;

/// The loading block: `height: 112px`, with the 32px spinner 40px down.
const LOADING_BLOCK: f32 = 112.0;
const LOADING_TOP: f32 = 40.0;
const LOADING_SIZE: f32 = 32.0;
const LOADING_STROKE: f32 = 4.0;
const LOADING_GAP: f32 = 8.0;

/// The changelog detail: a header, a hero, then the body.
pub struct NewsDetailPanel<'a> {
    panel_width: f32,
    panel_height: f32,
    title: String,
    loading: bool,
    hero: Option<image::Handle>,
    /// `detail-subtitle`, the changelog's `"release"` or `"snapshot"`.
    tag: String,
    date: Option<(u16, u8, u8)>,
    body: NewsBody<'a>,
    on_scroll: Option<Arc<dyn Fn(Viewport) -> Message + 'a>>,
}

impl<'a> NewsDetailPanel<'a> {
    /// The defaults: an empty panel with an empty body.
    pub fn new() -> Self {
        Self {
            panel_width: 0.0,
            panel_height: 0.0,
            title: String::new(),
            loading: false,
            hero: None,
            tag: String::new(),
            date: None,
            body: NewsBody::new(),
            on_scroll: None,
        }
    }

    /// `panel-width`.
    pub fn panel_width(mut self, panel_width: f32) -> Self {
        self.panel_width = panel_width;
        self
    }

    /// `panel-height`.
    pub fn panel_height(mut self, panel_height: f32) -> Self {
        self.panel_height = panel_height;
        self
    }

    /// `detail-title`, which the header bar carries too.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `detail-loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `detail-image`.
    pub fn hero(mut self, hero: image::Handle) -> Self {
        self.hero = Some(hero);
        self
    }

    /// `detail-subtitle`: the pill is green for `"release"` and yellow otherwise.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = tag.into();
        self
    }

    /// The date, `GameTime.year-month-day(detail-month, detail-day, detail-year)`.
    pub fn date(mut self, year: u16, month: u8, day: u8) -> Self {
        self.date = Some((year, month, day));
        self
    }

    /// The parsed body the panel draws under the hero. It is [`NewsBody`]'s own
    /// document and section state, forwarded.
    pub fn body(mut self, body: NewsBody<'a>) -> Self {
        self.body = body;
        self
    }

    /// The scroller's viewport, which places the body's culling window.
    pub fn on_scroll(mut self, on_scroll: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Arc::from(on_scroll));
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let header = HeaderBar::new(tokens, self.title.clone())
            .icon("newspaper")
            .view();

        let content = if self.loading {
            column![
                container(header).height(Length::Shrink),
                container(
                    Loading::new(tokens)
                        .size(LOADING_SIZE)
                        .stroke_width(LOADING_STROKE)
                        .gap(LOADING_GAP),
                )
                .width(Length::Fill)
                .height(Length::Fixed(LOADING_BLOCK))
                .padding(Padding {
                    top: LOADING_TOP,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                })
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Top),
            ]
        } else {
            column![
                container(header).height(Length::Shrink),
                container(self.details(tokens)).width(Length::Fill),
            ]
        }
        .width(Length::Fill);

        let mut scroller = ScrollView::new(tokens, content)
            .id("news-detail")
            .scrollbar_disabled(false);

        // Cloned rather than borrowed: a `view` that returned an element borrowing
        // its own field could not be mounted by a caller that builds the panel per
        // frame, which is every caller with a document to borrow.
        if let Some(on_scroll) = &self.on_scroll {
            let on_scroll = Arc::clone(on_scroll);
            scroller = scroller.on_scroll(move |viewport| on_scroll(viewport));
        }

        container(scroller.view())
            .width(Length::Fixed(self.panel_width))
            .height(Length::Fixed(self.panel_height))
            .style(|_| container::Style {
                background: None,
                border: Border::default(),
                shadow: Shadow::default(),
                ..container::Style::default()
            })
            .into()
    }

    /// The hero row and, under it, the body.
    fn details(&self, tokens: Tokens) -> Element<'a, Message> {
        let hero_image: Element<'_, Message> = match &self.hero {
            Some(handle) => image(handle.clone())
                .content_fit(ContentFit::Cover)
                .border_radius(HERO_RADIUS)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            None => Space::new().into(),
        };

        let hero = container(hero_image)
            .width(Length::Fixed(HERO_SIZE))
            .height(Length::Fixed(HERO_SIZE))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: HERO_RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            });

        let tag = match self.tag.as_str() {
            "release" => crate::i18n::news::news_detail::release().to_owned(),
            "snapshot" => crate::i18n::news::news_detail::snapshot().to_owned(),
            other => other.to_owned(),
        };
        let release = self.tag == "release";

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
            .height(Length::Fill)
            .align_y(iced::alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(if release {
                    tokens.green
                } else {
                    tokens.yellow
                })),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: TAG_RADIUS.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            }),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .width(Length::Shrink);

        let date = match self.date {
            Some((year, month, day)) => {
                let (month, day, year) = (i32::from(month), i32::from(day), i32::from(year));
                crate::i18n::fill(
                    crate::i18n::news::news_detail::month_day_year(),
                    &[&month, &day, &year],
                )
            }
            None => String::new(),
        };
        let meta = row![
            pill,
            text(date)
                .size(Pixels(DATE_SIZE))
                .font(tokens.body_font())
                .line_height(1.0)
                .color(tokens.subtext_0),
        ]
        .spacing(TAG_LINE_GAP)
        .align_y(iced::alignment::Vertical::Center)
        .height(Length::Fixed(TAG_HEIGHT));

        let heading = container(
            column![
                text(self.title.clone())
                    .size(Pixels(TITLE_SIZE))
                    .font(font::Font {
                        weight: font::Weight::Semibold,
                        ..tokens.body_font()
                    })
                    .color(fade(tokens.default_text_color, TITLE_ALPHA))
                    .wrapping(Wrapping::Word)
                    .width(Length::Fill),
                meta,
            ]
            .spacing(TAG_LINE_SPACING)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .align_y(iced::alignment::Vertical::Center);

        let hero_row = row![hero, heading]
            .spacing(HERO_SPACING)
            .width(Length::Fill)
            .align_y(iced::alignment::Vertical::Center);

        column![
            hero_row,
            self.body.view(tokens).map(|message| match message {
                news_body::Message::OpenUrl(url) => Message::OpenUrl(url),
                news_body::Message::SectionToggled(index) => Message::SectionToggled(index),
            }),
        ]
        .spacing(DETAILS_SPACING)
        .padding(Padding {
            top: DETAILS_PADDING_Y,
            right: DETAILS_PADDING_X,
            bottom: DETAILS_PADDING_Y,
            left: DETAILS_PADDING_X,
        })
        .width(Length::Fill)
        .into()
    }
}

impl Default for NewsDetailPanel<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

/// `NewsDetailPanel`'s callbacks: its body's.
#[derive(Debug, Clone)]
pub enum Message {
    /// `open-url`: a link in the body.
    OpenUrl(String),
    /// A `<details>` row in the body was clicked.
    SectionToggled(usize),
    /// The body's offset, which places its culling window. The panel reports it so
    /// a caller can cull; nothing inside the panel needs it.
    ///
    /// `Viewport` is not `Clone`, so this variant is why the enum is not either;
    /// a caller that needs to keep the value reads it out and stores the offset.
    Scrolled(Viewport),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{Message, NewsDetailPanel};
    use crate::graphics::theme::Tokens;

    /// The panel is exactly the box it was measured for.
    #[test]
    fn the_panel_takes_the_size_the_overlay_gave_it() {
        let panel = NewsDetailPanel::new()
            .panel_width(980.0)
            .panel_height(720.0)
            .title("1.21")
            .loading(true);

        let view: Element<'_, Message> = panel.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fixed(980.0));
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(720.0));
    }
}
