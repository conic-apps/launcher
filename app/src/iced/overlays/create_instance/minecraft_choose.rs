// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `create-instance/minecraft-choose.slint`: the Minecraft version chooser, a
//! category filter over a virtualized version list.
//!
//! Every row is a [`ListItem`], so `ROW_HEIGHT` is that widget's height: the
//! visible slice plus two rows of slack is what gets built, and the rows above
//! and below it become the spacers that keep the scroll content
//! `row-height * versions.length` tall.
//!
//! Four things the `.slint` binds and iced cannot, so the caller carries them:
//!
//! * `versions-scroll.content-y` and `versions-scroll.height` — the row window is
//!   measured from both. iced reports them only through a scroll message, so
//!   [`MinecraftChooseMessage::Scrolled`] hands them out and
//!   [`MinecraftChoose::content_y`] / [`MinecraftChoose::viewport_height`] take
//!   them back.
//! * `version-icon(kind)` — the three images are `@image-url` assets, resolved
//!   when Slint builds. `iced-ui` has no pipeline for the photographs, so the
//!   caller loads them into [`VersionIcons`].
//! * `@tr()` — the strings below are the catalogue's English source, since the
//!   iced frontend has no message catalogue yet.
//! * `clip: true` on the rounded list box — iced's container clips to its
//!   rectangle, not to the 8px radius, so a row's fill squares the corners the
//!   border rounds.

use crate::iced_frontend::i18n::tr;

use iced::widget::{Stack, container, mouse_area, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::components::list_item::{Icon, ListItem};
use crate::iced_frontend::graphics::components::select::Select;
use crate::iced_frontend::graphics::components::zoom_transition::{
    Direction, Phase, ZoomTransition,
};
use crate::iced_frontend::graphics::components::{AppIcon, Loading};
use crate::iced_frontend::graphics::theme::Tokens;

use super::version_list;

/// The root's `padding: 8px`.
const PADDING: f32 = 8.0;

/// The root's `spacing: 8px`, between the filter and the list.
const SPACING: f32 = 8.0;

/// `filter.height`.
const FILTER_HEIGHT: f32 = 40.0;

/// `filter.border-radius`.
const FILTER_RADIUS: f32 = 8.0;

/// The filter layout's `padding-left` and `padding-right`.
const FILTER_PADDING: f32 = 16.0;

/// The label's `font-size: 13px`.
const LABEL_SIZE: f32 = 13.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;

/// `row-height`: `ListItem`'s 54px, which is why the window needs no measuring.
const ROW_HEIGHT: f32 = 54.0;

/// The loading scrim's `background: #0000004b`, a literal in the `.slint`.
const LOADING_SCRIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 75.0 / 255.0);

/// The `Loading`'s `size: 32px`.
const LOADING_SIZE: f32 = 32.0;

/// `buttons: ["about"]`: the 16px glyph in a 16px + 12px column.
const ABOUT_NAME: &str = "about";
const ABOUT_ICON: f32 = 16.0;
const ABOUT_WIDTH: f32 = 28.0;

/// `opacity: button-touch.has-hover ? 1.0 : 0.8`.
const ABOUT_OPACITY: f32 = 0.8;

/// `icon-opacity: version.kind == "release" ? 0.8 : 1.0`.
const RELEASE_OPACITY: f32 = 0.8;

/// `@tr("Version category")`.
fn category_label() -> &'static str {
    tr("MinecraftChoose", tr("MinecraftChoose", "Version category"))
}

/// `@tr("Releases")`, `@tr("Snapshots")`, `@tr("Old versions")`.
fn category_names() -> [&'static str; 3] {
    [
        tr("MinecraftChoose", "Releases"),
        tr("MinecraftChoose", "Snapshots"),
        tr("MinecraftChoose", "Old versions"),
    ]
}

/// A row of the version chooser: `MinecraftVersionItem` from `globals/dialogs.slint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinecraftVersionItem {
    /// The version id, e.g. `1.20.1`.
    pub id: String,
    /// `"release"`, `"snapshot"`, `"old_beta"` or `"old_alpha"`.
    pub kind: String,
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

/// `version-icon(kind)`: the image each kind of row is drawn with.
///
/// The `.slint` resolves the three with `@image-url`; `iced-ui` has no asset
/// pipeline for the bitmaps, so the caller loads them and
/// `MinecraftChoose::version_icon` picks one.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersionIcons {
    pub release: Option<Icon>,
    pub snapshot: Option<Icon>,
    pub old: Option<Icon>,
}

/// `MinecraftChoose`'s callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum MinecraftChooseMessage {
    /// `selected(value)`: the category changed; the caller re-filters the list.
    VersionCategory(String),
    /// `clicked`: a version row was picked.
    SelectVersion(String),
    /// `button-clicked("about")`: the row's wiki button.
    OpenVersionWiki(String),
    /// The list scrolled. The `.slint` reads `content-y` and the viewport's
    /// height off its own children; iced only reports them here, so the caller
    /// stores both and passes them back to [`MinecraftChoose::content_y`] and
    /// [`MinecraftChoose::viewport_height`].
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
    version_category: &'a str,
    minecraft_loading: bool,
    content_y: f32,
    viewport_height: f32,
    icons: VersionIcons,
    options: &'a [String],
    display_name: &'a [String],
}

/// The three version categories the filter offers, built once so the select can
/// borrow them.
fn categories() -> &'static [String] {
    static OPTIONS: std::sync::OnceLock<[String; 3]> = std::sync::OnceLock::new();

    OPTIONS.get_or_init(|| {
        [
            "releases".to_owned(),
            "snapshot".to_owned(),
            "old".to_owned(),
        ]
    })
}

/// The three categories' display names.
fn category_display_name() -> &'static [String] {
    static NAMES: std::sync::OnceLock<[String; 3]> = std::sync::OnceLock::new();

    NAMES.get_or_init(|| category_names().map(str::to_owned))
}

impl<'a> MinecraftChoose<'a> {
    /// The `.slint` component's defaults: no versions, the first category, no
    /// loading, at rest and not scrolled.
    pub fn new() -> Self {
        Self {
            phase: Phase::default(),
            direction: Direction::default(),
            screen_height: 0.0,
            versions: &[],
            version_category: "",
            minecraft_loading: false,
            content_y: 0.0,
            viewport_height: 0.0,
            icons: VersionIcons::default(),
            options: categories(),
            display_name: category_display_name(),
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
    /// screen has to fill. The `.slint` takes it as a property too, so a caller
    /// that leaves it at `0px` gets an empty screen.
    pub fn screen_height(mut self, screen_height: f32) -> Self {
        self.screen_height = screen_height;
        self
    }

    /// `CreateInstanceState.minecraft-versions`: already filtered by the
    /// category, which is what Rust does behind the `.slint`'s select.
    pub fn versions(mut self, versions: &'a [MinecraftVersionItem]) -> Self {
        self.versions = versions;
        self
    }

    /// `CreateInstanceState.version-category`: the key of the picked category.
    pub fn version_category(mut self, version_category: &'a str) -> Self {
        self.version_category = version_category;
        self
    }

    /// `CreateInstanceState.minecraft-loading`: covers the list while the
    /// manifest is fetched.
    pub fn minecraft_loading(mut self, minecraft_loading: bool) -> Self {
        self.minecraft_loading = minecraft_loading;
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

    /// `version-icon(kind)`: the images the rows are drawn with.
    pub fn icons(mut self, icons: VersionIcons) -> Self {
        self.icons = icons;
        self
    }

    /// `version-icon(kind)`: `"release"`, `"snapshot"`, and the third image for
    /// the two older kinds.
    fn version_icon(&self, kind: &str) -> Option<Icon> {
        match kind {
            "release" => self.icons.release.clone(),
            "snapshot" => self.icons.snapshot.clone(),
            _ => self.icons.old.clone(),
        }
    }

    /// The indices the `.slint`'s per-row `visible` keeps: the visible slice plus
    /// two rows of slack on either side.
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
            iced::widget::column![self.filter(tokens), self.list(tokens)]
                .spacing(SPACING)
                .width(Length::Fill),
        )
        .padding(PADDING)
        .width(Length::Fill)
        .height(Length::Fixed(self.screen_height));

        ZoomTransition::new(content)
            .phase(self.phase)
            .direction(self.direction)
            .into()
    }

    /// `filter`: the category row over `Theme.surface-0`.
    fn filter(&self, tokens: Tokens) -> Element<'a, MinecraftChooseMessage> {
        // The label takes the free space; a fixed select width left an empty
        // strip to its right.
        let label = text(category_label())
            .size(Pixels(LABEL_SIZE))
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA))
            .width(Length::Fill)
            .align_y(iced::alignment::Vertical::Center);

        let select: Element<'a, MinecraftChooseMessage> = Select::new(tokens, self.options)
            .display_name(self.display_name)
            .value(self.version_category)
            .on_selected(MinecraftChooseMessage::VersionCategory)
            .view();

        container(iced::widget::row![label, select].align_y(iced::alignment::Vertical::Center))
            .padding(Padding {
                top: 0.0,
                right: FILTER_PADDING,
                bottom: 0.0,
                left: FILTER_PADDING,
            })
            .width(Length::Fill)
            .height(Length::Fixed(FILTER_HEIGHT))
            .align_y(iced::alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    radius: FILTER_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }

    /// `list`: the bordered box the version list scrolls in, with the loading
    /// scrim over it.
    fn list(&self, tokens: Tokens) -> Element<'a, MinecraftChooseMessage> {
        let mut list: Element<'a, MinecraftChooseMessage> = version_list::list(
            tokens,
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
        let mut row = ListItem::new(tokens, format!("Minecraft {}", version.id))
            .description(year_month_day(version.month, version.day, version.year))
            .clickable(true)
            .on_press(MinecraftChooseMessage::SelectVersion(version.id.clone()))
            .trailing(about_button(
                tokens,
                MinecraftChooseMessage::OpenVersionWiki(version.id.clone()),
            ));

        if let Some(icon) = self.version_icon(&version.kind) {
            let opacity = if version.kind == "release" {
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

/// `buttons: ["about"]`: the row's trailing button. Its 1.0 hovered opacity and
/// its `transform-scale: 86%` press have no counterpart here — an `AppIcon`
/// cannot be recoloured or scaled once built — so the glyph keeps the resting
/// alpha.
fn about_button<'a>(
    tokens: Tokens,
    message: MinecraftChooseMessage,
) -> Element<'a, MinecraftChooseMessage> {
    let icon = AppIcon::new(tokens, ABOUT_NAME)
        .size(ABOUT_ICON)
        .color(fade(tokens.default_text_color, LABEL_ALPHA * ABOUT_OPACITY));

    mouse_area(
        container(icon)
            .width(Length::Fixed(ABOUT_WIDTH))
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center),
    )
    .on_release(message)
    .into()
}

/// `GameTime.year-month-day(month, day, year)`, i.e.
/// `@tr("GameTime" => "{}/{}/{}")`.
fn year_month_day(month: i32, day: i32, year: i32) -> String {
    format!("{month}/{day}/{year}")
}

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{MinecraftChoose, MinecraftVersionItem, ROW_HEIGHT};
    use crate::iced_frontend::graphics::Tokens;

    fn versions(count: usize) -> Vec<MinecraftVersionItem> {
        (0..count)
            .map(|index| MinecraftVersionItem {
                id: "1.20.1".to_owned(),
                kind: "release".to_owned(),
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
