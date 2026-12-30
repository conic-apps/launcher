// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The changelog detail panel: header and hero, then the whole body.
//!
//! The panel takes its size as builders and hands the scroller's viewport back
//! through [`NewsDetailPanel::on_scroll`] because iced's `scrollable` owns the
//! offset.

use std::sync::Arc;

use iced::widget::text::Wrapping;
use iced::widget::{Space, column, container, image, row, text};
use iced::{Background, Border, Color, ContentFit, Element, Length, Padding, Pixels, Shadow, font};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::controls::loading::Loading;
use crate::graphics::widgets::display::header_bar::HeaderBar;
use iced::widget::scrollable::Viewport;

use news::ChangelogKind;

use super::news_body::{self, NewsBody};

const HERO_RADIUS: f32 = 12.0;

const HERO_SIZE: f32 = 96.0;

const DETAILS_PADDING_X: f32 = 24.0;
const DETAILS_PADDING_Y: f32 = 8.0;
const DETAILS_SPACING: f32 = 16.0;

const HERO_SPACING: f32 = 16.0;

const TITLE_SIZE: f32 = 24.0;
const TAG_LINE_SPACING: f32 = 8.0;
const TAG_LINE_GAP: f32 = 10.0;

const TITLE_ALPHA: f32 = 0.9;

const TAG_HEIGHT: f32 = 20.0;
const TAG_PADDING_X: f32 = 8.0;
const TAG_SIZE: f32 = 11.0;
const TAG_RADIUS: f32 = 999.0;

/// The date beside it.
const DATE_SIZE: f32 = 13.0;

const LOADING_BLOCK: f32 = 112.0;
const LOADING_TOP: f32 = 40.0;
const LOADING_SIZE: f32 = 32.0;
const LOADING_STROKE: f32 = 4.0;
const LOADING_GAP: f32 = 8.0;

/// The changelog detail: a header, a hero, then the body.
pub struct NewsDetailPanel<'a> {
    panel_width: Option<f32>,
    panel_height: Option<f32>,
    title: String,
    loading: bool,
    hero: Option<image::Handle>,
    /// The changelog's release or snapshot.
    tag: Option<ChangelogKind>,
    date: Option<(u16, u8, u8)>,
    body: NewsBody<'a>,
    on_scroll: Option<Arc<dyn Fn(Viewport) -> Message + 'a>>,
}

impl<'a> NewsDetailPanel<'a> {
    /// The defaults: an empty panel with an empty body.
    pub fn new() -> Self {
        Self {
            panel_width: None,
            panel_height: None,
            title: String::new(),
            loading: false,
            hero: None,
            tag: None,
            date: None,
            body: NewsBody::new(),
            on_scroll: None,
        }
    }

    #[cfg(test)]
    pub fn panel_width(mut self, panel_width: f32) -> Self {
        self.panel_width = Some(panel_width);
        self
    }

    #[cfg(test)]
    pub fn panel_height(mut self, panel_height: f32) -> Self {
        self.panel_height = Some(panel_height);
        self
    }

    /// The title shown in the header bar.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn hero(mut self, hero: image::Handle) -> Self {
        self.hero = Some(hero);
        self
    }

    /// The changelog's kind; the pill is green for a release and yellow otherwise.
    pub fn tag(mut self, tag: ChangelogKind) -> Self {
        self.tag = Some(tag);
        self
    }

    pub fn date(mut self, year: u16, month: u8, day: u8) -> Self {
        self.date = Some((year, month, day));
        self
    }

    /// The parsed body drawn under the hero.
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
            .width(self.panel_width.map_or(Length::Fill, Length::Fixed))
            .height(self.panel_height.map_or(Length::Fill, Length::Fixed))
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

        let tag_kind = self.tag.unwrap_or(ChangelogKind::Snapshot);
        let tag = match tag_kind {
            ChangelogKind::Release => crate::localization::news::news_detail::release().to_owned(),
            ChangelogKind::Snapshot => {
                crate::localization::news::news_detail::snapshot().to_owned()
            }
        };
        let release = tag_kind == ChangelogKind::Release;

        let pill = container(
            container(
                text(tag)
                    .size(Pixels(TAG_SIZE))
                    .font(font::Font {
                        weight: font::Weight::Bold,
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
                crate::localization::fill(
                    crate::localization::news::news_detail::month_day_year(),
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

#[derive(Debug, Clone)]
pub enum Message {
    OpenUrl(String),
    /// A `<details>` row in the body was clicked.
    SectionToggled(usize),
    /// The body's offset, which places its culling window. The panel reports it so
    /// a caller can cull; nothing inside the panel needs it.
    ///
    /// `Viewport` is not `Clone`; the caller reads and stores the offset.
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
