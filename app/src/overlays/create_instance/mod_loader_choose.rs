// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `create-instance/mod-loader-choose.slint`: the loader version chooser for the
//! loader picked on the settings screen.
//!
//! All four loaders share the list; the icon and the rows come from the loader
//! type. The list scrolls in a bounded area for the reason the `.slint` gives:
//! Slint cannot paint an element over 8192px inside a transform group and a
//! zoom-transition screen is one (Fabric on 1.20.1 is ~13700px), so only the
//! visible rows are built. The port keeps the window, which is
//! `super::version_list`'s.
//!
//! Two things the `.slint` binds and iced cannot, so the caller carries them:
//! `loader-icon(loader-type)` — the four logos are `@image-url` assets, and
//! `iced-ui` has no pipeline for them, so the caller loads them into
//! [`LoaderIcons`] — and `versions`, which the `.slint` picks from the four
//! `CreateInstanceState` arrays by `loader-type`. `@tr()` strings do not appear
//! in this screen; the rows are version strings.

use iced::widget::container;
use iced::{Element, Length};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase, ZoomTransition};
use crate::graphics::widgets::controls::list_item::{Icon, ListItem};
use iced::widget::Faded;

use super::version_list;

/// The root's `padding-left` and `padding-right`.
const PADDING: f32 = 8.0;

/// The gap the settings screen opens with, instead of a stray `SettingGroup`
/// border.
const TOP_GAP: f32 = 4.0;

/// `row-height`: `ListItem`'s 54px, which is why the window needs no measuring.
const ROW_HEIGHT: f32 = 54.0;

/// `loader-icon(loader-type)`: the logo each loader's rows are drawn with.
///
/// The `.slint` resolves the four with `@image-url`; `iced-ui` has no asset
/// pipeline for them, so the caller loads them and
/// `ModLoaderChoose::loader_icon` picks one.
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
    /// `clicked`: the loader version was picked.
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
    content_y: f32,
    viewport_height: f32,
    icons: LoaderIcons,
}

impl<'a> ModLoaderChoose<'a> {
    /// The `.slint` component's defaults: no versions, no loader type, at rest
    /// and not scrolled.
    pub fn new() -> Self {
        Self {
            phase: Phase::default(),
            direction: Direction::default(),
            screen_height: 0.0,
            loader_type: "",
            versions: &[],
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

    /// `screen-height`: the dialog's inner area minus its title — what this
    /// screen has to fill.
    pub fn screen_height(mut self, screen_height: f32) -> Self {
        self.screen_height = screen_height;
        self
    }

    /// `CreateInstanceState.mod-loader-type`: which logo the rows carry.
    pub fn loader_type(mut self, loader_type: &'a str) -> Self {
        self.loader_type = loader_type;
        self
    }

    /// `versions`: the `.slint` picks it from `fabric-versions`,
    /// `quilt-versions`, `forge-versions` or `neoforge-versions` by
    /// `loader-type`, and so does the caller.
    pub fn versions(mut self, versions: &'a [String]) -> Self {
        self.versions = versions;
        self
    }

    /// `versions-scroll.content-y`, in the `Flickable` sign.
    pub fn content_y(mut self, content_y: f32) -> Self {
        self.content_y = content_y;
        self
    }

    /// `versions-scroll.height`.
    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
        self
    }

    /// `loader-icon(loader-type)`: the logos the rows are drawn with.
    pub fn icons(mut self, icons: LoaderIcons) -> Self {
        self.icons = icons;
        self
    }

    /// `loader-icon(loader-type)`: the `.slint`'s last branch is NeoForge, so
    /// an unknown type draws its logo too.
    fn loader_icon(&self) -> Option<Icon> {
        match self.loader_type {
            "Fabric" => self.icons.fabric.clone(),
            "Quilt" => self.icons.quilt.clone(),
            "Forge" => self.icons.forge.clone(),
            _ => self.icons.neoforge.clone(),
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, ModLoaderChooseMessage> {
        let (first, last) = version_list::visible_rows(
            self.versions.len(),
            self.content_y,
            self.viewport_height,
            ROW_HEIGHT,
        );

        let list: Element<'a, ModLoaderChooseMessage> = Faded::new(
            version_list::list(
                tokens,
                self.versions.len(),
                (first, last),
                ROW_HEIGHT,
                |index| self.row(tokens, &self.versions[index]),
                |content_y, viewport_height| ModLoaderChooseMessage::Scrolled {
                    content_y,
                    viewport_height,
                },
            ),
            1.0,
        )
        .radius(version_list::LIST_RADIUS)
        .into();

        let content = container(
            iced::widget::column![iced::widget::space().height(Length::Fixed(TOP_GAP)), list]
                .width(Length::Fill),
        )
        .padding([0.0, PADDING])
        .width(Length::Fill)
        .height(Length::Fixed(self.screen_height));

        ZoomTransition::new(content)
            .phase(self.phase)
            .direction(self.direction)
            .into()
    }

    fn row(&self, tokens: Tokens, version: &str) -> Element<'a, ModLoaderChooseMessage> {
        let mut row = ListItem::new(tokens, version.to_owned())
            .clickable(true)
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
}
