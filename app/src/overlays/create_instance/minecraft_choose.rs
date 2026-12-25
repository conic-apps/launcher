// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Minecraft version chooser: a search field and category filter over a
//! virtualized version list.
//!
//! Every row is a [`VersionRow`] card, so `ROW_HEIGHT` is that widget's height:
//! the visible slice plus two rows of slack is built, and the rows above and
//! below it become spacers that keep the full list height.

use iced::font::{Font, Weight};
use iced::widget::{Stack, container, mouse_area, row, text};
use iced::{Background, Color, Element, Length, Pixels, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase, ZoomTransition};
use crate::graphics::widgets::{Link, Loading};

use super::search_box;
use super::version_list::{self, MINECRAFT_LIST_ID};
use super::version_row::{Icon, ROW_HEIGHT, VersionRow};

const PADDING: f32 = 8.0;
const SPACING: f32 = 8.0;
const FILTER_SPACING: f32 = 16.0;
const CATEGORY_SIZE: f32 = 13.0;
const CATEGORY_ALPHA: f32 = 0.5;
const TYPE_SIZE: f32 = 15.0;
const TYPE_ALPHA: f32 = 0.55;
const VERSION_SIZE: f32 = 15.0;
const VERSION_ALPHA: f32 = 0.95;
const LEFT_SPACING: f32 = 8.0;
const META_SIZE: f32 = 12.0;
const META_ALPHA: f32 = 0.5;
const META_SPACING: f32 = 4.0;
const ARROW_SIZE: f32 = 12.0;
const RELEASE_OPACITY: f32 = 0.8;
const LOADING_SCRIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 75.0 / 255.0);
const LOADING_SIZE: f32 = 32.0;

/// The category names, in [`VersionCategory::ALL`] order.
fn category_names() -> [&'static str; 3] {
    [
        crate::i18n::create_instance::minecraft_choose::releases(),
        crate::i18n::create_instance::minecraft_choose::snapshots(),
        crate::i18n::create_instance::minecraft_choose::old_versions(),
    ]
}

/// The category filter of the version chooser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VersionCategory {
    #[default]
    Releases,
    Snapshots,
    Old,
}

impl VersionCategory {
    pub const ALL: [VersionCategory; 3] = [
        VersionCategory::Releases,
        VersionCategory::Snapshots,
        VersionCategory::Old,
    ];
}

/// The release type of a Minecraft version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VersionKind {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
}

impl VersionKind {
    pub fn from_slug(slug: &str) -> Self {
        match slug {
            "release" => Self::Release,
            "snapshot" => Self::Snapshot,
            "old_beta" => Self::OldBeta,
            _ => Self::OldAlpha,
        }
    }

    pub const fn is_old(self) -> bool {
        matches!(self, Self::OldBeta | Self::OldAlpha)
    }
}

/// A row of the version chooser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinecraftVersionItem {
    /// The version id, e.g. `1.20.1`.
    pub id: String,
    pub kind: VersionKind,
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

/// The images each kind of row is drawn with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersionIcons {
    pub release: Option<Icon>,
    pub snapshot: Option<Icon>,
    pub old: Option<Icon>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MinecraftChooseMessage {
    SearchChanged(String),
    /// The category changed; the caller re-filters the list.
    VersionCategory(VersionCategory),
    SelectVersion(String),
    OpenVersionWiki(String),
    /// The caller stores the offset and viewport height and passes them back.
    Scrolled {
        content_y: f32,
        viewport_height: f32,
    },
}

/// The Minecraft version chooser.
#[derive(Debug, Clone)]
pub struct MinecraftChoose<'a> {
    phase: Phase,
    direction: Direction,
    screen_height: f32,
    versions: &'a [MinecraftVersionItem],
    version_category: VersionCategory,
    search_query: &'a str,
    minecraft_loading: bool,
    content_y: f32,
    viewport_height: f32,
    icons: VersionIcons,
}

impl<'a> MinecraftChoose<'a> {
    /// The chooser at rest: no versions, the first category, no loading and no
    /// search.
    pub fn new() -> Self {
        Self {
            phase: Phase::default(),
            direction: Direction::default(),
            screen_height: 0.0,
            versions: &[],
            version_category: VersionCategory::Releases,
            search_query: "",
            minecraft_loading: false,
            content_y: 0.0,
            viewport_height: 0.0,
            icons: VersionIcons::default(),
        }
    }

    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// The dialog's inner area minus its title.
    pub fn screen_height(mut self, screen_height: f32) -> Self {
        self.screen_height = screen_height;
        self
    }

    /// The versions already filtered by the category and the search query.
    pub fn versions(mut self, versions: &'a [MinecraftVersionItem]) -> Self {
        self.versions = versions;
        self
    }

    /// The picked category.
    pub fn version_category(mut self, version_category: VersionCategory) -> Self {
        self.version_category = version_category;
        self
    }

    /// The current search query.
    pub fn search_query(mut self, search_query: &'a str) -> Self {
        self.search_query = search_query;
        self
    }

    /// Covers the list while the manifest is fetched.
    pub fn minecraft_loading(mut self, minecraft_loading: bool) -> Self {
        self.minecraft_loading = minecraft_loading;
        self
    }

    /// The scroll offset.
    pub fn content_y(mut self, content_y: f32) -> Self {
        self.content_y = content_y;
        self
    }

    /// The scroll viewport's height.
    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
        self
    }

    /// The images the rows are drawn with.
    pub fn icons(mut self, icons: VersionIcons) -> Self {
        self.icons = icons;
        self
    }

    fn version_icon(&self, kind: VersionKind) -> Option<Icon> {
        match kind {
            VersionKind::Release => self.icons.release.clone(),
            VersionKind::Snapshot => self.icons.snapshot.clone(),
            VersionKind::OldBeta | VersionKind::OldAlpha => self.icons.old.clone(),
        }
    }

    fn visible_rows(&self) -> (usize, usize) {
        version_list::visible_rows(
            self.versions.len(),
            self.content_y,
            self.viewport_height,
            ROW_HEIGHT,
        )
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, MinecraftChooseMessage> {
        let content = container(
            iced::widget::column![self.header(tokens), self.list(tokens)]
                .spacing(SPACING)
                .width(Length::Fill),
        )
        .padding(PADDING)
        .width(Length::Fill)
        .height(Length::Fixed(self.screen_height));

        ZoomTransition::new(content)
            .phase(self.phase)
            .direction(self.direction)
            .key(super::MINECRAFT_SCREEN_KEY)
            .into()
    }

    fn header(&self, tokens: Tokens) -> Element<'a, MinecraftChooseMessage> {
        let search = search_box::view(
            tokens,
            self.search_query,
            crate::i18n::create_instance::create_instance::search_versions(),
            MinecraftChooseMessage::SearchChanged,
        );
        let filter = self.category_filter(tokens);

        row![search, filter]
            .spacing(SPACING)
            .align_y(alignment::Vertical::Center)
            .into()
    }

    fn category_filter(&self, tokens: Tokens) -> Element<'a, MinecraftChooseMessage> {
        let mut filter = row![]
            .spacing(FILTER_SPACING)
            .align_y(alignment::Vertical::Center);

        for (category, name) in VersionCategory::ALL.into_iter().zip(category_names()) {
            let selected = self.version_category == category;
            let color = if selected {
                tokens.lavender
            } else {
                with_alpha(tokens.default_text_color, CATEGORY_ALPHA)
            };
            let weight = if selected {
                Weight::Medium
            } else {
                Weight::Normal
            };
            let label = text(name)
                .size(Pixels(CATEGORY_SIZE))
                .font(Font {
                    weight,
                    ..tokens.body_font()
                })
                .color(color);

            filter = filter.push(
                mouse_area(label).on_press(MinecraftChooseMessage::VersionCategory(category)),
            );
        }

        filter.into()
    }

    fn list(&self, tokens: Tokens) -> Element<'a, MinecraftChooseMessage> {
        let mut list: Element<'a, MinecraftChooseMessage> = version_list::list(
            tokens,
            iced::widget::Id::new(MINECRAFT_LIST_ID),
            self.versions.len(),
            self.visible_rows(),
            ROW_HEIGHT,
            |index| self.row(tokens, &self.versions[index]),
            |content_y, viewport_height| MinecraftChooseMessage::Scrolled {
                content_y,
                viewport_height,
            },
        );

        if self.minecraft_loading {
            let scrim = container(Loading::new(tokens).size(LOADING_SIZE))
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(|_| container::Style {
                    background: Some(Background::Color(LOADING_SCRIM)),
                    ..container::Style::default()
                });

            list = Stack::new()
                .width(Length::Fill)
                .height(Length::Fill)
                .push(list)
                .push(scrim)
                .into();
        }

        list
    }

    fn row(
        &self,
        tokens: Tokens,
        version: &MinecraftVersionItem,
    ) -> Element<'a, MinecraftChooseMessage> {
        let component = crate::i18n::notifications::notification_text::minecraft();
        let identity = row![
            text(component)
                .size(Pixels(TYPE_SIZE))
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, TYPE_ALPHA)),
            text(version.id.clone())
                .size(Pixels(VERSION_SIZE))
                .font(Font {
                    weight: Weight::Medium,
                    ..tokens.body_font()
                })
                .color(with_alpha(tokens.default_text_color, VERSION_ALPHA)),
        ]
        .spacing(LEFT_SPACING)
        .align_y(alignment::Vertical::Center);

        let date = text(crate::i18n::fill(
            crate::i18n::create_instance::minecraft_choose::published_on(),
            &[&year_month_day(version.month, version.day, version.year)],
        ))
        .size(Pixels(META_SIZE))
        .font(tokens.body_font())
        .color(with_alpha(tokens.default_text_color, META_ALPHA));

        let wiki = wiki_link(tokens, version.id.clone());

        let mut row = VersionRow::new(tokens, identity)
            .date(date)
            .wiki(wiki)
            .on_press(MinecraftChooseMessage::SelectVersion(version.id.clone()));

        if let Some(icon) = self.version_icon(version.kind) {
            let opacity = if version.kind == VersionKind::Release {
                RELEASE_OPACITY
            } else {
                1.0
            };

            row = row.icon(icon).icon_opacity(opacity);
        }

        row.into()
    }
}

impl Default for MinecraftChoose<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn wiki_link<'a>(tokens: Tokens, version: String) -> Element<'a, MinecraftChooseMessage> {
    Link::new(
        tokens,
        crate::i18n::create_instance::minecraft_choose::view_on_wiki(),
    )
    .size(META_SIZE)
    .font(Font {
        weight: Weight::Medium,
        ..tokens.body_font()
    })
    .color(tokens.blue)
    .icon("open-outline")
    .icon_size(ARROW_SIZE)
    .spacing(META_SPACING)
    .on_press(MinecraftChooseMessage::OpenVersionWiki(version))
    .into()
}

fn year_month_day(month: i32, day: i32, year: i32) -> String {
    format!("{month}/{day}/{year}")
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{MinecraftChoose, MinecraftVersionItem, ROW_HEIGHT, VersionKind};
    use crate::graphics::Tokens;

    fn versions(count: usize) -> Vec<MinecraftVersionItem> {
        (0..count)
            .map(|index| MinecraftVersionItem {
                id: "1.20.1".to_owned(),
                kind: VersionKind::Release,
                year: 2023,
                month: 6,
                day: index as i32,
            })
            .collect()
    }

    #[test]
    fn a_screen_without_a_height_still_builds() {
        let choose = MinecraftChoose::new();
        let element: Element<'_, super::MinecraftChooseMessage, Theme> =
            choose.view(Tokens::default());

        let _ = element;
    }

    #[test]
    fn only_the_visible_slice_plus_the_slack_is_built() {
        let list = versions(600);
        let choose = MinecraftChoose::new()
            .versions(&list)
            .viewport_height(10.0 * ROW_HEIGHT);

        let (first, last) = choose.visible_rows();

        assert_eq!(first, 0, "the top of the list is visible at rest");
        assert_eq!(last, 12, "ten visible rows plus two rows of slack below");
    }

    #[test]
    fn scrolling_down_moves_the_window_with_the_offset() {
        let list = versions(600);
        let choose = MinecraftChoose::new()
            .versions(&list)
            .content_y(-100.0 * ROW_HEIGHT)
            .viewport_height(10.0 * ROW_HEIGHT);

        let (first, last) = choose.visible_rows();

        assert_eq!(first, 98, "two rows of slack above the first visible one");
        assert_eq!(last, 112, "ten visible rows and two of slack below");
    }

    #[test]
    fn the_window_stops_at_the_ends_of_the_list() {
        let list = versions(3);
        let choose = MinecraftChoose::new()
            .versions(&list)
            .content_y(0.0)
            .viewport_height(10.0 * ROW_HEIGHT);

        assert_eq!(choose.visible_rows(), (0, 3));

        let scrolled = MinecraftChoose::new()
            .versions(&list)
            .content_y(-100.0 * ROW_HEIGHT)
            .viewport_height(10.0 * ROW_HEIGHT);

        assert_eq!(scrolled.visible_rows(), (3, 3));
    }
}
