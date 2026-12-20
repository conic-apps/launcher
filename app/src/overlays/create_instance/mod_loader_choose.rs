// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The mod loader version chooser: a search field over the loader's version
//! list. Only the visible rows are built; the window is `super::version_list`'s.

use iced::font::{Font, Weight};
use iced::widget::{column, container, row, space, text};
use iced::{Element, Length, Pixels, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase, ZoomTransition};

use super::search_box;
use super::version_list::{self, LOADER_LIST_ID};
use super::version_row::{Icon, ROW_HEIGHT, VersionRow};

const PADDING: f32 = 8.0;
const TOP_GAP: f32 = 4.0;
const SPACING: f32 = 8.0;
const TYPE_SIZE: f32 = 15.0;
const TYPE_ALPHA: f32 = 0.55;
const VERSION_SIZE: f32 = 15.0;
const VERSION_ALPHA: f32 = 0.95;
const LEFT_SPACING: f32 = 8.0;

/// The logo each loader's rows are drawn with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoaderIcons {
    pub fabric: Option<Icon>,
    pub quilt: Option<Icon>,
    pub forge: Option<Icon>,
    pub neoforge: Option<Icon>,
}

/// `ModLoaderChoose`'s callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum ModLoaderChooseMessage {
    /// The search query changed.
    SearchChanged(String),
    /// The loader version was picked.
    SelectVersion(String),
    /// The list scrolled; see [`super::MinecraftChooseMessage::Scrolled`].
    Scrolled {
        content_y: f32,
        viewport_height: f32,
    },
}

/// The mod loader version chooser.
#[derive(Debug, Clone)]
pub struct ModLoaderChoose<'a> {
    phase: Phase,
    direction: Direction,
    screen_height: f32,
    loader_type: &'a str,
    versions: &'a [String],
    search_query: &'a str,
    content_y: f32,
    viewport_height: f32,
    icons: LoaderIcons,
}

impl<'a> ModLoaderChoose<'a> {
    /// The chooser at rest: no versions, no loader type and no search.
    pub fn new() -> Self {
        Self {
            phase: Phase::default(),
            direction: Direction::default(),
            screen_height: 0.0,
            loader_type: "",
            versions: &[],
            search_query: "",
            content_y: 0.0,
            viewport_height: 0.0,
            icons: LoaderIcons::default(),
        }
    }

    /// `phase`: which half of the zoom this screen is playing.
    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`: which way the swap zooms.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// The dialog's inner area minus its title.
    pub fn screen_height(mut self, screen_height: f32) -> Self {
        self.screen_height = screen_height;
        self
    }

    /// Which logo the rows carry.
    pub fn loader_type(mut self, loader_type: &'a str) -> Self {
        self.loader_type = loader_type;
        self
    }

    /// The selected loader's versions.
    pub fn versions(mut self, versions: &'a [String]) -> Self {
        self.versions = versions;
        self
    }

    /// The current search query.
    pub fn search_query(mut self, search_query: &'a str) -> Self {
        self.search_query = search_query;
        self
    }

    /// The scroll offset, in the `Flickable` sign.
    pub fn content_y(mut self, content_y: f32) -> Self {
        self.content_y = content_y;
        self
    }

    /// The scroll viewport's height.
    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
        self
    }

    /// The logos the rows are drawn with.
    pub fn icons(mut self, icons: LoaderIcons) -> Self {
        self.icons = icons;
        self
    }

    fn loader_icon(&self) -> Option<Icon> {
        match self.loader_type {
            "Fabric" => self.icons.fabric.clone(),
            "Quilt" => self.icons.quilt.clone(),
            "Forge" => self.icons.forge.clone(),
            _ => self.icons.neoforge.clone(),
        }
    }

    fn matching_indices(&self) -> Vec<usize> {
        let query = self.search_query.trim().to_lowercase();

        self.versions
            .iter()
            .enumerate()
            .filter(|(_, version)| query.is_empty() || version.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, ModLoaderChooseMessage> {
        let matching = self.matching_indices();
        let (first, last) = version_list::visible_rows(
            matching.len(),
            self.content_y,
            self.viewport_height,
            ROW_HEIGHT,
        );

        let list: Element<'a, ModLoaderChooseMessage> = version_list::list(
            tokens,
            iced::widget::Id::new(LOADER_LIST_ID),
            matching.len(),
            (first, last),
            ROW_HEIGHT,
            |index| self.row(tokens, &self.versions[matching[index]]),
            |content_y, viewport_height| ModLoaderChooseMessage::Scrolled {
                content_y,
                viewport_height,
            },
        );

        let search = search_box::view(
            tokens,
            self.search_query,
            crate::i18n::create_instance::create_instance::search_versions(),
            ModLoaderChooseMessage::SearchChanged,
        );

        let content = container(
            column![
                space().height(Length::Fixed(TOP_GAP)),
                search,
                space().height(Length::Fixed(SPACING)),
                list,
            ]
            .width(Length::Fill),
        )
        .padding([0.0, PADDING])
        .width(Length::Fill)
        .height(Length::Fixed(self.screen_height));

        ZoomTransition::new(content)
            .phase(self.phase)
            .direction(self.direction)
            .key(super::MOD_LOADER_SCREEN_KEY)
            .into()
    }

    fn row(&self, tokens: Tokens, version: &str) -> Element<'a, ModLoaderChooseMessage> {
        let identity = row![
            text(self.loader_type.to_owned())
                .size(Pixels(TYPE_SIZE))
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, TYPE_ALPHA)),
            text(version.to_owned())
                .size(Pixels(VERSION_SIZE))
                .font(Font {
                    weight: Weight::Medium,
                    ..tokens.body_font()
                })
                .color(with_alpha(tokens.default_text_color, VERSION_ALPHA)),
        ]
        .spacing(LEFT_SPACING)
        .align_y(alignment::Vertical::Center);

        let mut row = VersionRow::new(tokens, identity)
            .on_press(ModLoaderChooseMessage::SelectVersion(version.to_owned()));

        if let Some(icon) = self.loader_icon() {
            row = row.icon(icon);
        }

        row.into()
    }
}

impl Default for ModLoaderChoose<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn with_alpha(mut color: iced::Color, alpha: f32) -> iced::Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{ModLoaderChoose, ModLoaderChooseMessage};
    use crate::graphics::Tokens;

    #[test]
    fn a_screen_without_a_height_still_builds() {
        let versions = ["0.15.11".to_owned(), "0.15.10".to_owned()];
        let choose = ModLoaderChoose::new()
            .loader_type("Fabric")
            .versions(&versions)
            .screen_height(400.0);

        let element: Element<'_, ModLoaderChooseMessage, Theme> = choose.view(Tokens::default());

        let _ = element;
    }

    #[test]
    fn the_search_keeps_the_matching_versions() {
        let versions = ["0.15.11".to_owned(), "0.15.10".to_owned()];
        let choose = ModLoaderChoose::new()
            .versions(&versions)
            .search_query("15.11");

        assert_eq!(choose.matching_indices(), vec![0]);
    }
}
