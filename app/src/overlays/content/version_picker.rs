// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The modal version chooser opened from a project's detail page when
//! downloading or switching versions.
//!
//! Styled after the create-instance version chooser and osu!lazer list rows:
//! borderless layered cards, a left release-channel accent strip beside the
//! project icon, hover-revealed action glyph, and direct click-to-install
//! (dismissed by clicking the scrim or pressing Escape).

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::text::Wrapping;
use iced::widget::text_input::{self, TextInput};
use iced::widget::{Column, Space, column, container, image, mouse_area, row, space, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Point, Rectangle, Shadow, Size, Theme, alignment, font, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::layout::elide_one_line;
use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::{ScrollView, content_y};
use crate::graphics::widgets::{AppIcon, Button, Loading, Switch};
use crate::localization::content::version_picker as strings;
use crate::overlays::content::model::{LoaderKind, RemoteKind};
use crate::overlays::content::versions::{
    ReleaseChannel, RemoteVersion, RuntimeConstraint, compact_downloads,
};
use crate::overlays::dialogs::shell::Dialog;

/// How long the dialog shell takes to leave before the state can be cleared.
pub const EXIT_DURATION: Duration = Duration::from_millis(320);

/// Scrollable identifier so filter changes can snap back to the top.
pub const VERSION_LIST_ID: &str = "content-version-picker-list";

const DIALOG_WIDTH: f32 = 540.0;
const DIALOG_HEIGHT: f32 = 500.0;

const SEARCH_HEIGHT: f32 = 40.0;
const SEARCH_RADIUS: f32 = 10.0;

const CARD_HEIGHT: f32 = 62.0;
const CARD_GAP: f32 = 8.0;
const ROW_HEIGHT: f32 = CARD_HEIGHT + CARD_GAP;
const CARD_RADIUS: f32 = 8.0;
const ACCENT_BAR_WIDTH: f32 = 4.0;
const ROW_ICON_SIZE: f32 = 38.0;
const ROW_ICON_RADIUS: f32 = 8.0;
const SLACK_ROWS: f32 = 2.0;

/// Whether the modal was opened to download a new item or switch an installed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PickerMode {
    #[default]
    Download,
    Switch,
}

/// Release channel filter inside the version picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChannelFilter {
    #[default]
    All,
    Release,
    Beta,
    Alpha,
}

impl ChannelFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Release, Self::Beta, Self::Alpha];

    pub fn matches(self, channel: ReleaseChannel) -> bool {
        match self {
            Self::All => true,
            Self::Release => channel == ReleaseChannel::Release,
            Self::Beta => channel == ReleaseChannel::Beta,
            Self::Alpha => channel == ReleaseChannel::Alpha,
        }
    }
}

/// Events emitted by the version picker modal.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Close,
    SearchChanged(String),
    ChannelChanged(ChannelFilter),
    CompatibleOnlyToggled(bool),
    ClearFilters,
    Retry,
    /// Clicking a version row immediately triggers download or switch.
    PickVersion(String),
    Scrolled {
        content_y: f32,
        viewport_height: f32,
    },
}

/// Stateless view builder for the version selection modal.
pub struct VersionPicker<'a> {
    tokens: Tokens,
    visible: bool,
    window_size: Size,
    mode: PickerMode,
    kind: RemoteKind,
    project_icon: Option<image::Handle>,
    runtime: &'a RuntimeConstraint,
    versions: &'a [RemoteVersion],
    loading: bool,
    error: Option<&'a str>,
    search_query: &'a str,
    channel_filter: ChannelFilter,
    compatible_only: bool,
    installed_version_id: Option<&'a str>,
    recommended_id: Option<&'a str>,
    content_y: f32,
    viewport_height: f32,
}

impl<'a> VersionPicker<'a> {
    pub fn new(tokens: Tokens, runtime: &'a RuntimeConstraint) -> Self {
        Self {
            tokens,
            visible: false,
            window_size: Size::new(840.0, 532.0),
            mode: PickerMode::Download,
            kind: RemoteKind::Mods,
            project_icon: None,
            runtime,
            versions: &[],
            loading: false,
            error: None,
            search_query: "",
            channel_filter: ChannelFilter::All,
            compatible_only: true,
            installed_version_id: None,
            recommended_id: None,
            content_y: 0.0,
            viewport_height: 360.0,
        }
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    pub fn mode(mut self, mode: PickerMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn kind(mut self, kind: RemoteKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn project_icon(mut self, icon: Option<image::Handle>) -> Self {
        self.project_icon = icon;
        self
    }

    pub fn versions(mut self, versions: &'a [RemoteVersion]) -> Self {
        self.versions = versions;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    pub fn search_query(mut self, query: &'a str) -> Self {
        self.search_query = query;
        self
    }

    pub fn channel_filter(mut self, filter: ChannelFilter) -> Self {
        self.channel_filter = filter;
        self
    }

    pub fn compatible_only(mut self, compatible_only: bool) -> Self {
        self.compatible_only = compatible_only;
        self
    }

    pub fn installed_version_id(mut self, id: Option<&'a str>) -> Self {
        self.installed_version_id = id;
        self
    }

    pub fn recommended_id(mut self, id: Option<&'a str>) -> Self {
        self.recommended_id = id;
        self
    }

    pub fn content_y(mut self, content_y: f32) -> Self {
        self.content_y = content_y;
        self
    }

    pub fn viewport_height(mut self, viewport_height: f32) -> Self {
        self.viewport_height = viewport_height;
        self
    }

    /// Indices into `versions` matching the current search, channel and
    /// compatibility filters.
    pub fn filtered_indices(&self) -> Vec<usize> {
        filter_versions(
            self.versions,
            self.search_query,
            self.channel_filter,
            self.compatible_only && self.runtime.has_filter(self.kind),
        )
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let dialog_width = (self.window_size.width - 40.0).clamp(420.0, DIALOG_WIDTH);
        let dialog_height = (self.window_size.height - 64.0).clamp(380.0, DIALOG_HEIGHT);
        // Dialog shell uses 15px padding + 1px border per side, plus 8px inner padding.
        let inner_width = (dialog_width - 32.0 - 16.0).max(240.0);

        let filtered = self.filtered_indices();

        let body = column![
            self.toolbar(tokens),
            self.list_section(tokens, &filtered, inner_width),
        ]
        .spacing(10.0)
        .padding(Padding {
            top: 4.0,
            right: 8.0,
            bottom: 4.0,
            left: 8.0,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        Dialog::new(tokens, body)
            .dialog_visible(self.visible)
            .dialog_width(dialog_width)
            .dialog_height(dialog_height)
            .dismissible(true)
            .on_dismiss(Message::Close)
            .view()
    }

    /// Full-width search box above a filter row with left-aligned channel tabs
    /// and a right-aligned compatibility switch.
    fn toolbar(&self, tokens: Tokens) -> Element<'a, Message> {
        let search_input = TextInput::new(strings::search_versions(), self.search_query)
            .padding(Padding::ZERO)
            .size(Pixels(14.0))
            .font(tokens.body_font())
            .width(Length::Fill)
            .on_input(Message::SearchChanged)
            .style(move |_, _| text_input::Style {
                background: Background::Color(Color::TRANSPARENT),
                border: Border::default(),
                icon: tokens.default_text_color,
                placeholder: with_alpha(tokens.default_text_color, 0.55),
                value: with_alpha(tokens.default_text_color, 0.90),
                selection: with_alpha(tokens.default_text_color, 0.30),
            });

        let search_box = container(
            row![
                search_input,
                AppIcon::new(tokens, "search")
                    .size(18.0)
                    .color(with_alpha(tokens.default_text_color, 0.55))
                    .view(),
            ]
            .spacing(8.0)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([0.0, 14.0])
        .width(Length::Fill)
        .height(Length::Fixed(SEARCH_HEIGHT))
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(with_alpha(tokens.surface_0, 0.55))),
            border: Border {
                color: with_alpha(tokens.surface_1, 0.50),
                width: 1.0,
                radius: SEARCH_RADIUS.into(),
            },
            ..container::Style::default()
        });

        let mut tabs = row![].spacing(14.0).align_y(Alignment::Center);
        for filter in ChannelFilter::ALL {
            let selected = self.channel_filter == filter;
            let (label, active_color) = match filter {
                ChannelFilter::All => (strings::channel_all(), tokens.lavender),
                ChannelFilter::Release => (strings::channel_release(), tokens.green),
                ChannelFilter::Beta => (strings::channel_beta(), tokens.peach),
                ChannelFilter::Alpha => (strings::channel_alpha(), tokens.red),
            };
            let color = if selected {
                active_color
            } else {
                with_alpha(tokens.default_text_color, 0.50)
            };
            let weight = if selected {
                font::Weight::Medium
            } else {
                font::Weight::Normal
            };
            let tab = text(label)
                .size(Pixels(13.0))
                .font(Font {
                    weight,
                    ..tokens.body_font()
                })
                .color(color)
                .wrapping(Wrapping::None);
            tabs = tabs.push(mouse_area(tab).on_press(Message::ChannelChanged(filter)));
        }

        let mut filter_row = row![tabs]
            .spacing(12.0)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        if self.runtime.has_filter(self.kind) {
            let toggle_next = !self.compatible_only;
            filter_row = filter_row.push(Space::new().width(Length::Fill)).push(
                row![
                    mouse_area(
                        text(strings::compatible_only())
                            .size(Pixels(12.0))
                            .font(tokens.body_font())
                            .color(with_alpha(tokens.default_text_color, 0.65))
                            .wrapping(Wrapping::None),
                    )
                    .on_press(Message::CompatibleOnlyToggled(toggle_next)),
                    Switch::new(tokens)
                        .checked(self.compatible_only)
                        .on_toggle(Message::CompatibleOnlyToggled(toggle_next)),
                ]
                .spacing(2.0)
                .align_y(Alignment::Center),
            );
        }

        column![search_box, filter_row]
            .spacing(10.0)
            .width(Length::Fill)
            .into()
    }

    fn list_section(
        &self,
        tokens: Tokens,
        filtered: &[usize],
        inner_width: f32,
    ) -> Element<'a, Message> {
        if self.loading {
            return container(
                column![
                    Loading::new(tokens).size(28.0).stroke_width(3.5).gap(7.0),
                    text(strings::loading_versions())
                        .size(Pixels(13.0))
                        .font(tokens.body_font())
                        .color(tokens.subtext_1),
                ]
                .spacing(12.0)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into();
        }

        if let Some(error) = self.error {
            return container(
                column![
                    AppIcon::new(tokens, "warning")
                        .size(28.0)
                        .color(tokens.peach)
                        .view(),
                    text(strings::failed_to_load())
                        .size(Pixels(14.0))
                        .font(Font {
                            weight: font::Weight::Medium,
                            ..tokens.body_font()
                        })
                        .color(with_alpha(tokens.default_text_color, 0.90)),
                    text(error.to_owned())
                        .size(Pixels(12.0))
                        .font(tokens.body_font())
                        .color(tokens.subtext_0)
                        .wrapping(Wrapping::Word),
                    Button::new(tokens, strings::retry()).on_press(Message::Retry),
                ]
                .spacing(8.0)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(16.0)
            .into();
        }

        if filtered.is_empty() {
            let has_any = !self.versions.is_empty();
            let hidden_by_compat =
                has_any && self.compatible_only && self.runtime.has_filter(self.kind);

            let (headline, action_label, action_msg) = if hidden_by_compat {
                (
                    strings::no_compatible_versions(),
                    strings::show_all_versions(),
                    Message::CompatibleOnlyToggled(false),
                )
            } else {
                (
                    strings::no_matching_versions(),
                    strings::clear_search(),
                    Message::ClearFilters,
                )
            };

            let mut empty = column![
                AppIcon::new(tokens, "search")
                    .size(26.0)
                    .color(tokens.subtext_0)
                    .view(),
                text(headline)
                    .size(Pixels(13.0))
                    .font(tokens.body_font())
                    .color(tokens.subtext_1),
            ]
            .spacing(10.0)
            .align_x(Alignment::Center);

            if has_any {
                empty = empty.push(Button::new(tokens, action_label).on_press(action_msg));
            }

            return container(empty)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into();
        }

        let count = filtered.len();
        let (first, last) = visible_rows(count, self.content_y, self.viewport_height);
        let mut rows = Column::new().width(Length::Fill);

        if first > 0 {
            rows = rows.push(space().height(Length::Fixed(ROW_HEIGHT * first as f32)));
        }

        for &version_index in &filtered[first..last] {
            let version = &self.versions[version_index];
            let is_current = self.installed_version_id == Some(version.id.as_str());
            let is_recommended = !is_current && self.recommended_id == Some(version.id.as_str());
            rows = rows.push(self.version_row(
                tokens,
                version,
                is_current,
                is_recommended,
                inner_width,
            ));
        }

        if last < count {
            rows = rows.push(space().height(Length::Fixed(ROW_HEIGHT * (count - last) as f32)));
        }

        let scroll = ScrollView::new(tokens, rows)
            .id(iced::widget::Id::new(VERSION_LIST_ID))
            .on_scroll(|viewport| Message::Scrolled {
                content_y: content_y(&viewport),
                viewport_height: viewport.bounds().height,
            })
            .view();

        container(scroll)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn version_row(
        &self,
        tokens: Tokens,
        version: &RemoteVersion,
        is_current: bool,
        is_recommended: bool,
        inner_width: f32,
    ) -> Element<'a, Message> {
        let accent = match version.channel {
            ReleaseChannel::Release => tokens.green,
            ReleaseChannel::Beta => tokens.peach,
            ReleaseChannel::Alpha => tokens.red,
        };

        let icon: Element<'a, Message> = match self.project_icon.clone() {
            Some(handle) => image(handle)
                .width(Length::Fixed(ROW_ICON_SIZE))
                .height(Length::Fixed(ROW_ICON_SIZE))
                .content_fit(ContentFit::Cover)
                .border_radius(ROW_ICON_RADIUS)
                .opacity(if is_current { 0.65_f32 } else { 1.0_f32 })
                .into(),
            None => container(
                AppIcon::new(
                    tokens,
                    if self.kind == RemoteKind::Packs {
                        "package"
                    } else {
                        "extension-puzzle-outline"
                    },
                )
                .size(20.0)
                .color(tokens.subtext_0)
                .view(),
            )
            .width(Length::Fixed(ROW_ICON_SIZE))
            .height(Length::Fixed(ROW_ICON_SIZE))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_1)),
                border: Border {
                    radius: ROW_ICON_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into(),
        };

        let mut badge_reserve = 0.0;
        if version.channel != ReleaseChannel::Release {
            badge_reserve += 52.0;
        }
        if is_current || is_recommended {
            badge_reserve += 64.0;
        }
        if !version.compatible && self.runtime.has_filter(self.kind) {
            badge_reserve += 68.0;
        }
        let right_reserve = 92.0;
        let title_max =
            (inner_width - ACCENT_BAR_WIDTH - ROW_ICON_SIZE - badge_reserve - right_reserve - 44.0)
                .max(80.0);

        let title_shown = elide_one_line::<iced::Renderer>(
            version.display_title(),
            Font {
                weight: font::Weight::Medium,
                ..tokens.body_font()
            },
            14.0,
            1.0,
            title_max,
        );

        let mut top_row = row![
            text(title_shown)
                .size(Pixels(14.0))
                .font(Font {
                    weight: font::Weight::Medium,
                    ..tokens.body_font()
                })
                .color(with_alpha(
                    tokens.default_text_color,
                    if is_current { 0.65 } else { 0.95 },
                ))
                .wrapping(Wrapping::None),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center);

        if version.channel != ReleaseChannel::Release {
            let label = match version.channel {
                ReleaseChannel::Beta => strings::channel_beta(),
                ReleaseChannel::Alpha => strings::channel_alpha(),
                ReleaseChannel::Release => strings::channel_release(),
            };
            top_row = top_row.push(solid_pill(tokens, label, accent));
        }

        if is_current {
            top_row = top_row.push(solid_pill(tokens, strings::current_badge(), tokens.blue));
        } else if is_recommended {
            top_row = top_row.push(solid_pill(
                tokens,
                strings::recommended_badge(),
                tokens.teal,
            ));
        }

        if !version.compatible && self.runtime.has_filter(self.kind) {
            top_row = top_row.push(solid_pill(
                tokens,
                strings::incompatible_badge(),
                tokens.yellow,
            ));
        }

        let mut bottom_row = row![].spacing(5.0).align_y(Alignment::Center);

        if self.kind.has_loaders() {
            for loader in version.loaders.iter().take(2) {
                bottom_row = bottom_row.push(loader_pill(tokens, loader));
            }
        }

        let game_versions =
            ordered_game_versions(&version.game_versions, self.runtime.minecraft.as_deref());
        for mc in game_versions.iter().take(3) {
            let matched = self.runtime.minecraft.as_deref() == Some(mc.as_str());
            let (bg, fg) = if matched {
                (tokens.lavender, tokens.text_inverse)
            } else {
                (
                    tokens.surface_1,
                    with_alpha(tokens.default_text_color, 0.72),
                )
            };
            bottom_row = bottom_row.push(tag_pill(tokens, mc, bg, fg));
        }
        if game_versions.len() > 3 {
            let extra = format!("+{}", game_versions.len() - 3);
            bottom_row = bottom_row.push(tag_pill(
                tokens,
                &extra,
                tokens.surface_1,
                with_alpha(tokens.default_text_color, 0.60),
            ));
        }

        let mut stats: Vec<String> = Vec::with_capacity(2);
        if let Some(size) = version.file_size {
            stats.push(crate::support::formatting::bytes(size));
        }
        if let Some(dl) = version.downloads {
            stats.push(compact_downloads(dl));
        }
        if !stats.is_empty() {
            bottom_row = bottom_row.push(
                text(stats.join(" · "))
                    .size(Pixels(11.0))
                    .font(tokens.body_font())
                    .color(with_alpha(tokens.default_text_color, 0.50))
                    .wrapping(Wrapping::None),
            );
        }

        let info = column![top_row, bottom_row]
            .spacing(5.0)
            .width(Length::Fill);

        let date_label: Element<'a, Message> = text(version.published_date.clone())
            .size(Pixels(11.0))
            .font(tokens.body_font())
            .color(with_alpha(tokens.default_text_color, 0.48))
            .wrapping(Wrapping::None)
            .into();

        let action_glyph = if is_current {
            "checkmark-outline"
        } else {
            match self.mode {
                PickerMode::Download => "download",
                PickerMode::Switch => "swap-horizontal-outline",
            }
        };

        Element::new(VersionRowCard {
            tokens,
            accent,
            icon,
            info: info.into(),
            date: date_label,
            action_glyph,
            is_current,
            on_press: (!is_current).then(|| Message::PickVersion(version.id.clone())),
        })
    }
}

/// Filters versions by query, channel and compatibility.
pub fn filter_versions(
    versions: &[RemoteVersion],
    query: &str,
    channel: ChannelFilter,
    compatible_only: bool,
) -> Vec<usize> {
    let query = query.trim().to_ascii_lowercase();
    versions
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            if compatible_only && !v.compatible {
                return false;
            }
            if !channel.matches(v.channel) {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            v.name.to_ascii_lowercase().contains(&query)
                || v.version_number.to_ascii_lowercase().contains(&query)
                || v.file_name.to_ascii_lowercase().contains(&query)
                || v.game_versions
                    .iter()
                    .any(|mc| mc.to_ascii_lowercase().contains(&query))
                || v.loaders
                    .iter()
                    .any(|loader| loader.to_ascii_lowercase().contains(&query))
        })
        .map(|(index, _)| index)
        .collect()
}

fn visible_rows(count: usize, content_y: f32, viewport_height: f32) -> (usize, usize) {
    let effective_vp = if viewport_height > 1.0 {
        viewport_height
    } else {
        360.0
    };
    let top = (-content_y - SLACK_ROWS * ROW_HEIGHT).max(0.0);
    let bottom = -content_y + effective_vp + SLACK_ROWS * ROW_HEIGHT;
    let first = ((top / ROW_HEIGHT).floor() as usize).min(count);
    let last = (bottom / ROW_HEIGHT).ceil() as usize;
    (first, last.clamp(first, count))
}

fn ordered_game_versions<'a>(versions: &'a [String], target_mc: Option<&str>) -> Vec<&'a String> {
    let mut out: Vec<&'a String> = Vec::with_capacity(versions.len());
    if let Some(mc) = target_mc
        && let Some(matched) = versions.iter().find(|v| v.as_str() == mc)
    {
        out.push(matched);
    }
    for v in versions {
        if target_mc != Some(v.as_str()) {
            out.push(v);
        }
    }
    out
}

fn loader_pill<'a>(tokens: Tokens, loader_key: &str) -> Element<'a, Message> {
    let (label, color) = match LoaderKind::from_key(&loader_key.to_ascii_lowercase()) {
        Some(LoaderKind::Fabric) => ("Fabric", tokens.yellow),
        Some(LoaderKind::Forge) => ("Forge", tokens.blue),
        Some(LoaderKind::Neoforge) => ("NeoForge", tokens.peach),
        Some(LoaderKind::Quilt) => ("Quilt", tokens.mauve),
        Some(LoaderKind::LiteLoader) => ("LiteLoader", tokens.yellow),
        None => (loader_key, tokens.surface_2),
    };
    solid_pill(tokens, label, color)
}

fn solid_pill<'a>(tokens: Tokens, label: &str, bg: Color) -> Element<'a, Message> {
    tag_pill(tokens, label, bg, tokens.text_inverse)
}

fn tag_pill<'a>(tokens: Tokens, label: &str, bg: Color, fg: Color) -> Element<'a, Message> {
    container(
        text(label.to_owned())
            .size(Pixels(10.0))
            .font(Font {
                weight: font::Weight::Bold,
                ..tokens.body_font()
            })
            .line_height(1.0)
            .color(fg)
            .wrapping(Wrapping::None),
    )
    .height(Length::Fixed(16.0))
    .padding(Padding {
        top: 0.0,
        right: 6.0,
        bottom: 0.0,
        left: 6.0,
    })
    .align_y(alignment::Vertical::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            radius: 999.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// Borderless version row inspired by `create_instance::VersionRow` and
/// osu!lazer list panels: left channel accent bar, mod icon, two-line info,
/// right-aligned date and hover-revealed action glyph.
struct VersionRowCard<'a> {
    tokens: Tokens,
    accent: Color,
    icon: Element<'a, Message>,
    info: Element<'a, Message>,
    date: Element<'a, Message>,
    action_glyph: &'static str,
    is_current: bool,
    on_press: Option<Message>,
}

#[derive(Debug)]
struct RowAnimState {
    hover: Animation<f32>,
    press: Animation<f32>,
    progress: (f32, f32),
    pressed: bool,
    last: Option<(bool, bool)>,
}

impl RowAnimState {
    fn new() -> Self {
        let duration = Duration::from_millis(100);
        let easing = Easing::Custom(row_ease);
        Self {
            hover: Animation::new(0.0).duration(duration).easing(easing),
            press: Animation::new(0.0).duration(duration).easing(easing),
            progress: (0.0, 0.0),
            pressed: false,
            last: None,
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for VersionRowCard<'_> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(ROW_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowAnimState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowAnimState::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(&self.icon),
            Tree::new(&self.info),
            Tree::new(&self.date),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[
            self.icon.as_widget(),
            self.info.as_widget(),
            self.date.as_widget(),
        ]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let left_pad = ACCENT_BAR_WIDTH + 10.0;
        let right_pad = 14.0;
        let icon_gap = 12.0;
        let right_gap = 10.0;
        let glyph_reserve = 22.0;

        let icon = self.icon.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(ROW_ICON_SIZE, ROW_ICON_SIZE)),
        );

        let date = self.date.as_widget_mut().layout(
            &mut tree.children[2],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(100.0, CARD_HEIGHT)),
        );
        let date_size = date.size();
        let right_width = date_size.width.max(glyph_reserve);

        let info_x = left_pad + ROW_ICON_SIZE + icon_gap;
        let info_width = (width - info_x - right_width - right_gap - right_pad).max(0.0);
        let info = self.info.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(
                Size::new(info_width, 0.0),
                Size::new(info_width, CARD_HEIGHT - 12.0),
            ),
        );

        let icon_node = icon.move_to(Point::new(
            left_pad,
            (CARD_HEIGHT - ROW_ICON_SIZE).max(0.0) / 2.0,
        ));
        let info_height = info.size().height;
        let info_node = info.move_to(Point::new(
            info_x,
            (CARD_HEIGHT - info_height).max(0.0) / 2.0,
        ));
        let date_node = date.move_to(Point::new(
            width - right_pad - date_size.width,
            (CARD_HEIGHT - date_size.height).max(0.0) / 2.0 - 9.0,
        ));

        layout::Node::with_children(
            Size::new(width, ROW_HEIGHT),
            vec![icon_node, info_node, date_node],
        )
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
            if let Some(child_layout) = layouts.next() {
                self.icon.as_widget_mut().operate(
                    &mut tree.children[0],
                    child_layout,
                    renderer,
                    operation,
                );
            }
            if let Some(child_layout) = layouts.next() {
                self.info.as_widget_mut().operate(
                    &mut tree.children[1],
                    child_layout,
                    renderer,
                    operation,
                );
            }
            if let Some(child_layout) = layouts.next() {
                self.date.as_widget_mut().operate(
                    &mut tree.children[2],
                    child_layout,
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
        viewport: &Rectangle,
    ) {
        let card_bounds = Rectangle {
            height: CARD_HEIGHT.min(layout.bounds().height),
            ..layout.bounds()
        };
        let hovered = self.on_press.is_some() && cursor.is_over(card_bounds);

        let mut layouts = layout.children();
        if let Some(child_layout) = layouts.next() {
            self.icon.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if let Some(child_layout) = layouts.next() {
            self.info.as_widget_mut().update(
                &mut tree.children[1],
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if let Some(child_layout) = layouts.next() {
            self.date.as_widget_mut().update(
                &mut tree.children[2],
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        let state = tree.state.downcast_mut::<RowAnimState>();
        if !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                    state.pressed = true;
                    shell.capture_event();
                    shell.request_redraw();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    if state.pressed =>
                {
                    state.pressed = false;
                    if hovered && let Some(message) = self.on_press.clone() {
                        shell.publish(message);
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
                _ => {}
            }
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let target = (hovered as u8 as f32, state.pressed as u8 as f32);
            if state.last != Some((hovered, state.pressed)) {
                state.hover.go_mut(target.0, *now);
                state.press.go_mut(target.1, *now);
                state.last = Some((hovered, state.pressed));
            }
            if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                shell.request_redraw();
            }
            state.progress = (
                state.hover.interpolate_with(|v| v, *now),
                state.press.interpolate_with(|v| v, *now),
            );
        } else if state.last != Some((hovered, state.pressed)) {
            shell.request_redraw();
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
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<RowAnimState>();
        let (hover, press) = state.progress;
        let tokens = self.tokens;

        let card_bounds = Rectangle {
            height: CARD_HEIGHT.min(layout.bounds().height),
            ..layout.bounds()
        };

        let base = if self.is_current {
            with_alpha(tokens.surface_0, 0.60)
        } else {
            tokens.surface_0
        };
        let fill = mix(tokens.surface_1, tokens.surface_2, press);
        let fill = mix(base, fill, hover);

        // Borderless flat card matching `create_instance::VersionRow`.
        renderer.fill_quad(
            renderer::Quad {
                bounds: card_bounds,
                border: Border {
                    radius: CARD_RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fill),
        );

        // Left channel accent bar (osu!lazer style): expands slightly on hover.
        let bar_alpha = if self.is_current {
            0.45
        } else {
            0.75 + 0.25 * hover
        };
        let bar_height = CARD_HEIGHT - 16.0 + 4.0 * hover;
        let bar_bounds = Rectangle::new(
            Point::new(
                card_bounds.x + 3.0,
                card_bounds.y + (CARD_HEIGHT - bar_height) / 2.0,
            ),
            Size::new(ACCENT_BAR_WIDTH, bar_height),
        );
        renderer.fill_quad(
            renderer::Quad {
                bounds: bar_bounds,
                border: Border {
                    radius: (ACCENT_BAR_WIDTH / 2.0).into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(with_alpha(self.accent, bar_alpha)),
        );

        let mut layouts = layout.children();
        if let Some(child_layout) = layouts.next() {
            self.icon.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
        }
        if let Some(child_layout) = layouts.next() {
            self.info.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
        }
        if let Some(child_layout) = layouts.next() {
            self.date.as_widget().draw(
                &tree.children[2],
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
        }

        // Right-side action glyph: stays visible as a subtle checkmark for the
        // currently installed version, or fades in smoothly on hover for
        // downloadable/switchable versions.
        let glyph_alpha = if self.is_current {
            0.75
        } else {
            0.25 + 0.70 * hover
        };
        let glyph_color = if self.is_current {
            with_alpha(tokens.blue, glyph_alpha)
        } else {
            with_alpha(mix(tokens.subtext_0, tokens.lavender, hover), glyph_alpha)
        };
        let glyph_size = 16.0;
        let glyph_bounds = Rectangle::new(
            Point::new(
                card_bounds.x + card_bounds.width - 14.0 - glyph_size,
                card_bounds.y + CARD_HEIGHT / 2.0 + 3.0,
            ),
            Size::new(glyph_size, glyph_size),
        );
        icons::draw_glyph(
            renderer,
            glyph_bounds,
            self.action_glyph,
            glyph_size,
            glyph_color,
            false,
        );
    }
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

fn row_ease(x: f32) -> f32 {
    cubic_bezier(0.0, 0.43, 0.25, 1.0, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_versions() -> Vec<RemoteVersion> {
        vec![
            RemoteVersion {
                id: "v2".into(),
                name: "Sodium 0.6.5".into(),
                version_number: "0.6.5".into(),
                channel: ReleaseChannel::Release,
                game_versions: vec!["1.21.1".into()],
                loaders: vec!["fabric".into()],
                download_url: Some("https://example.invalid/a.jar".into()),
                file_name: "sodium-0.6.5.jar".into(),
                file_size: Some(1_048_576),
                checksum: None,
                published_at: "2025-02-14T00:00:00Z".into(),
                published_date: "2025-02-14".into(),
                downloads: Some(12_400),
                compatible: true,
            },
            RemoteVersion {
                id: "v1".into(),
                name: "Sodium 0.6.0-beta".into(),
                version_number: "0.6.0-beta".into(),
                channel: ReleaseChannel::Beta,
                game_versions: vec!["1.20.1".into()],
                loaders: vec!["forge".into()],
                download_url: Some("https://example.invalid/b.jar".into()),
                file_name: "sodium-0.6.0-beta.jar".into(),
                file_size: Some(900_000),
                checksum: None,
                published_at: "2024-12-01T00:00:00Z".into(),
                published_date: "2024-12-01".into(),
                downloads: Some(800),
                compatible: false,
            },
        ]
    }

    #[test]
    fn filters_by_compatibility_channel_and_query() {
        let versions = sample_versions();
        assert_eq!(
            filter_versions(&versions, "", ChannelFilter::All, true),
            vec![0]
        );
        assert_eq!(
            filter_versions(&versions, "", ChannelFilter::All, false),
            vec![0, 1]
        );
        assert_eq!(
            filter_versions(&versions, "", ChannelFilter::Beta, false),
            vec![1]
        );
        assert_eq!(
            filter_versions(&versions, "1.20.1", ChannelFilter::All, false),
            vec![1]
        );
    }

    #[test]
    fn picker_view_builds_for_loading_and_loaded_states() {
        let runtime = RuntimeConstraint {
            instance_name: "Survival".into(),
            minecraft: Some("1.21.1".into()),
            loader: Some("fabric".into()),
        };
        let versions = sample_versions();

        let loaded = VersionPicker::new(Tokens::default(), &runtime)
            .visible(true)
            .versions(&versions)
            .recommended_id(Some("v2"))
            .view();
        assert_eq!(loaded.as_widget().size_hint().width, Length::Fill);

        let loading = VersionPicker::new(Tokens::default(), &runtime)
            .visible(true)
            .loading(true)
            .view();
        assert_eq!(loading.as_widget().size_hint().height, Length::Fill);
    }
}
