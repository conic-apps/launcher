// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game-screen.slint`: the current instance's summary on the left, the
//! grouped instance list on the right, and the footer bar beneath.
//!
//! The `.slint` places its children by absolute `x`/`y`, which a `view` cannot:
//! the screen is a row of two columns with the footer under them. The left column
//! is the summary and, under it, the quick-join panel; the right one is the
//! instance list, which is 680px wide and sits so that its rightmost 320px hangs
//! past the window — that overhang is what its toolbar, empty state and scrollbar
//! are inset from, so it is kept rather than trimmed.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `opacity` on the whole screen (`ScreenMotion.phase("game") == "leave"`), and
//!   the intro: `GameIntro.played` drives a staggered entrance whose offsets are
//!   exact but whose delay ladder (165ms, then 30ms per card row) is not. The
//!   screen is drawn at rest, and `GameIntro.played` is the caller's to set.
//! * The `intro-timer` that centres the current instance before the entrance:
//!   it repeats every 50ms until the listing is ready and the list has height,
//!   which is a `Subscription` a `view` cannot own. `GameData::listing_ready` is
//!   what the screen needs; centring is `InstancesList::scroll_to_current`.
//! * `FocusManager.clear()` on a press on empty space: iced moves focus with an
//!   operation on a widget id, and the field that owns it is the overlay's.
//! * The z-order the `.slint` gets from declaration order — the dim, then the
//!   instance settings, then the content panels. `stack!` draws in that order, and
//!   the two overlay roots are not ported yet, so the screen draws the dim alone.

#[allow(dead_code)] // the app that drives it is not wired yet
pub mod audio_visualizer;
pub mod controller;
pub mod install;

#[allow(dead_code)] // the app that drives it is not wired yet
pub mod footer;
#[allow(dead_code)] // the app that drives it is not wired yet
pub mod instance_list_dropdown;
#[allow(dead_code)] // the app that drives it is not wired yet
pub mod instance_list_tool_bar;
#[allow(dead_code)] // the app that drives it is not wired yet
pub mod instance_summary;
#[allow(dead_code)] // the app that drives it is not wired yet
pub mod instances_list;
#[allow(dead_code)] // the app that drives it is not wired yet
pub mod quick_join;
pub mod quick_join_data;

use crate::graphics::Tokens;
use crate::graphics::components::Scrim;
use iced::widget::{column, container, stack};
use iced::{Color, Element, Length, Padding, Task};

use super::game::footer::GameFooterBar;
use super::game::instance_summary::{InstanceSummary, Loader};
use super::game::instances_list::{
    InstanceGroupRow, InstanceListCard, InstanceListRow, InstancesList,
};
use super::game::quick_join::{QuickJoinItem, QuickJoinPanel};
use crate::app::Message as AppMessage;
use crate::shared::Shared;

/// The footer block's height: the 56px tiles on the window's bottom edge, the
/// bar's own 42px at the bottom of them. The `.slint` drew the tiles 14px above
/// its 42px bar; a `view` cannot paint outside its box, so the block carries
/// both.
const FOOTER_HEIGHT: f32 = 56.0;
/// The title bar's height, which the app root reserves above every screen.
pub const TITLE_BAR_HEIGHT: f32 = 44.0;
/// The summary's `y: 8px`, shared with the list's toolbar so the two cards keep
/// one top edge.
const COLUMN_TOP: f32 = 8.0;
/// The 4px between the summary and the quick-join panel under it.
const SUMMARY_GAP: f32 = 4.0;
/// `InstancesList { width: 680px }` and the `320px` it hangs past the window's
/// right edge: the visible slice is the window's rightmost 360px.
const LIST_WIDTH: f32 = 680.0;
const LIST_OVERHANG: f32 = 320.0;
/// `x: parent.width - self.width + 320px`: where the list starts in a window of
/// this width.
pub fn list_left(window_width: f32) -> f32 {
    (window_width - (LIST_WIDTH - LIST_OVERHANG)).max(0.0)
}

/// This screen's messages.
///
/// The keys inside them are the app's to read; this screen only republishes what
/// its children report.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    /// A card was clicked: the instance with that key becomes the current one.
    SelectInstance(String),
    /// A group heading was clicked: it collapses or expands.
    ToggleGroup(String),
    /// A card was right-clicked: its menu opens without selecting it.
    InstanceMenu(String),
    /// The summary's pill, which means launch, stop or cancel depending on the
    /// state the caller set.
    SummaryPress,
    /// `open-instance-folder`.
    OpenFolder,
    /// `toggle-starred`.
    ToggleStarred,
    /// `open-instance-settings`.
    OpenSettings,
    /// The footer opened one of the content panels.
    OpenContent(footer::ContentKind),
    /// The footer's "new instance".
    NewInstance,
    /// The footer's "open packs".
    OpenPacks,
    /// The footer's visualiser reported the width it needs bars for.
    VisualizerResized(usize),
    /// A quick-join row was pressed.
    QuickJoin {
        kind: quick_join::Kind,
        index: usize,
    },
    /// The quick-join panel asked for the other list.
    QuickJoinTab(quick_join::Kind),
}

/// One row of the list, as the caller computed it: the geometry is Rust's, the
/// rows are the model's.
#[allow(dead_code)] // the model that builds them is the app's
#[derive(Debug, Clone)]
pub enum RowData {
    /// A group heading over the instances in it.
    Group {
        /// The key `group-clicked` reports.
        key: String,
        /// `title`.
        title: String,
        /// `count`.
        count: i32,
        /// `accent`.
        accent: Color,
        /// `collapsed`.
        collapsed: bool,
        /// `row-y`, which the list places the row at.
        row_y: f32,
        /// The height the layout gave it.
        height: f32,
    },
    /// One instance.
    Card {
        /// The key `card-clicked` reports.
        key: String,
        /// `name`.
        name: String,
        /// The loader's display name, or empty when the instance has none.
        loader: String,
        /// `accent`.
        accent: Color,
        /// `last-played`.
        last_played: String,
        /// `current`.
        current: bool,
        /// The background image behind the row, when it has one.
        background: Option<iced::widget::image::Handle>,
        /// `row-y`.
        row_y: f32,
        /// The height the layout gave it.
        height: f32,
    },
}

/// One quick-join row, as the caller built it.
#[derive(Debug, Clone, Default)]
pub struct QuickJoinData {
    /// `name`: the world's folder name or the server's label.
    pub name: String,
    /// `description`: the world's last-saved version or the server's address.
    pub description: String,
    /// `icon`, when the world or server has a picture.
    pub icon: Option<iced::widget::image::Handle>,
    /// `GameTime.last-played(...)`, drawn for a world only.
    pub last_played: String,
}

/// `GameState`: what the screen prints. Every field is one of the global's
/// properties, so a caller can copy them across without deciding anything.
#[derive(Debug, Clone)]
pub struct GameData {
    /// `has-current`.
    pub has_current: bool,
    /// `current-name`.
    pub current_name: String,
    /// `minecraft-version`.
    pub minecraft: String,
    /// The loader's key, display name and version; `None` when there is none.
    pub loader: Option<(String, String, String)>,
    /// `last-played`.
    pub last_played: String,
    /// `playtime`; `None` hides the item.
    pub playtime: Option<String>,
    /// `starred`.
    pub starred: bool,
    /// `running`.
    pub running: bool,
    /// `installed`.
    pub installed: bool,
    /// `task-active`.
    pub task_active: bool,
    /// `button-label`.
    pub button_label: String,
    /// The rows, already ordered and measured.
    pub rows: Vec<RowData>,
    /// `listing-ready`: the listing landed, so the intro may run. A `view` has no
    /// timer to watch it with, so it is the caller's to act on.
    #[allow(dead_code)]
    pub listing_ready: bool,
    /// `has-loader`.
    pub has_loader: bool,
    /// `music-live`.
    pub music_live: bool,
    /// The visualizer's `levels`.
    pub levels: Vec<f32>,
    /// The worlds the current instance can start into.
    pub worlds: Vec<QuickJoinData>,
    /// …and the servers.
    pub servers: Vec<QuickJoinData>,
    /// Whether the quick-join panel is still fetching.
    pub quick_join_loading: bool,
    /// `quick-join-mode`.
    pub quick_join_kind: quick_join::Kind,
}

impl Default for GameData {
    fn default() -> Self {
        Self {
            has_current: false,
            current_name: String::new(),
            minecraft: String::new(),
            loader: None,
            last_played: String::new(),
            playtime: None,
            starred: false,
            running: false,
            installed: false,
            task_active: false,
            button_label: String::new(),
            rows: Vec::new(),
            listing_ready: false,
            has_loader: false,
            music_live: false,
            levels: Vec::new(),
            worlds: Vec::new(),
            servers: Vec::new(),
            quick_join_loading: false,
            quick_join_kind: quick_join::Kind::World,
        }
    }
}

/// The game screen.
pub struct GameScreen {
    /// `GameState`. The shell fills it from the game binding once per update; the
    /// screen draws it and never writes it, which is what keeps a view free of
    /// `&mut`.
    data: GameData,
    /// `GameIntro.played`, which the caller sets once the entrance has run. The
    /// entrance's offsets are exact but its delay ladder is not, so the screen
    /// draws the rest state.
    #[allow(dead_code)]
    intro_played: bool,
    /// `OverlayShadow.screen-open`: whether the dim behind the overlay is up.
    screen_open: bool,
}

impl GameScreen {
    /// The screen at its defaults: no instance, no rows, the dim down.
    pub fn new(_shared: &Shared) -> Self {
        Self {
            data: GameData::default(),
            intro_played: false,
            screen_open: false,
        }
    }

    /// `GameState`.
    #[allow(dead_code)] // the app that seeds it is not wired yet
    pub fn data(mut self, data: GameData) -> Self {
        self.data = data;
        self
    }

    /// `GameIntro.played`.
    #[allow(dead_code)] // the app that seeds it is not wired yet
    pub fn intro_played(mut self, played: bool) -> Self {
        self.intro_played = played;
        self
    }

    /// `OverlayShadow.screen-open`.
    #[allow(dead_code)] // the app that seeds it is not wired yet
    pub fn screen_open(mut self, open: bool) -> Self {
        self.screen_open = open;
        self
    }

    pub fn update(&mut self, _message: Message, _shared: &mut Shared) -> Task<AppMessage> {
        // The shell routes every press: the two the list owns are applied in
        // `crate::screens::game::controller`, the rest in the shell's own route. Republishing the
        // message here would hand it back to the shell forever.
        Task::none()
    }

    pub fn view<'v>(&'v self, shared: &'v Shared) -> Element<'v, AppMessage> {
        let tokens = shared.tokens;
        let data = &shared.game;

        // The `.slint` root places the two as siblings: the column at the left edge
        // and the list `parent.width - 360px` in, running past the window. Laid out
        // side by side the list would start after the column and the window would
        // show the wrong slice of it.
        let list: Element<'_, AppMessage> =
            container(self.instance_list(tokens, data, shared.window_size.height))
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: list_left(shared.window_size.width),
                })
                .into();

        // `InstanceSummary` is as wide as its widest block and the quick-join panel
        // takes that width: the column shrinks to the summary instead of claiming
        // the list's left edge.
        let column: Element<'_, AppMessage> = container(self.left_column(tokens, data))
            .width(Length::Shrink)
            .height(Length::Fill)
            .into();

        let body: Element<'_, AppMessage> = stack![list, column]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        let footer: Element<'_, AppMessage> = container(self.footer(tokens, data))
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_HEIGHT))
            .into();

        let screen: Element<'_, AppMessage> = column![body, footer]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        // `Scrim` is the layer the overlays mount above. The instance-settings and
        // content roots are not ported yet, so the dim stands alone.
        if self.screen_open {
            let dim: Element<'_, AppMessage> = Element::from(Scrim::new().wanted(true));

            return stack![screen, dim]
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        }

        screen
    }

    /// The summary and, under it, the quick-join panel.
    fn left_column<'d>(&'d self, tokens: Tokens, data: &'d GameData) -> Element<'d, AppMessage> {
        let summary = self.summary(tokens, data);

        let mut content = column![container(summary).padding(Padding {
            top: COLUMN_TOP,
            ..Padding::ZERO
        })]
        .width(Length::Shrink)
        .height(Length::Fill);

        if data.has_current {
            content = content.push(
                container(self.quick_join(tokens, data))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Padding {
                        top: SUMMARY_GAP,
                        ..Padding::ZERO
                    }),
            );
        }

        content.into()
    }

    fn summary<'d>(&'d self, tokens: Tokens, data: &'d GameData) -> Element<'d, AppMessage> {
        let mut summary = InstanceSummary::new()
            .name(&data.current_name)
            .has_current(data.has_current)
            .minecraft(&data.minecraft)
            .last_played(&data.last_played)
            .starred(data.starred)
            .running(data.running)
            .installed(data.installed)
            .task_active(data.task_active)
            .button_label(&data.button_label);

        if let Some((key, name, version)) = &data.loader {
            summary = summary.loader(Loader { key, name, version });
        }

        if let Some(playtime) = &data.playtime {
            summary = summary.playtime(playtime);
        }

        summary
            .view(tokens)
            .map(|message| match message {
                instance_summary::Message::Press => Message::SummaryPress,
                instance_summary::Message::OpenFolder => Message::OpenFolder,
                instance_summary::Message::ToggleStarred => Message::ToggleStarred,
                instance_summary::Message::OpenSettings => Message::OpenSettings,
            })
            .map(AppMessage::Game)
    }

    /// The worlds and servers under the summary.
    fn quick_join<'d>(&'d self, tokens: Tokens, data: &'d GameData) -> Element<'d, AppMessage> {
        let worlds: Vec<QuickJoinItem<'_>> = self
            .data
            .worlds
            .iter()
            .map(|data| QuickJoinItem {
                kind: quick_join::Kind::World,
                name: &data.name,
                description: &data.description,
                icon: data.icon.clone(),
                last_played: &data.last_played,
            })
            .collect();

        let servers: Vec<QuickJoinItem<'_>> = self
            .data
            .servers
            .iter()
            .map(|data| QuickJoinItem {
                kind: quick_join::Kind::Server,
                name: &data.name,
                description: &data.description,
                icon: data.icon.clone(),
                last_played: &data.last_played,
            })
            .collect();

        QuickJoinPanel::new()
            .mode(data.quick_join_kind)
            .worlds(worlds)
            .servers(servers)
            .loading(data.quick_join_loading)
            .installed(data.installed)
            .running(data.running)
            .task_active(data.task_active)
            .view(tokens)
            .map(|message| match message {
                quick_join::Message::SelectTab(kind) => Message::QuickJoinTab(kind),
                quick_join::Message::Join { kind, index } => Message::QuickJoin { kind, index },
            })
            .map(AppMessage::Game)
    }

    /// The grouped list, at its fixed 680px so the 320px overhang stays.
    fn instance_list<'d>(
        &'d self,
        tokens: Tokens,
        data: &'d GameData,
        window_height: f32,
    ) -> Element<'d, AppMessage> {
        let rows: Vec<InstanceListRow<'_>> = data
            .rows
            .iter()
            .map(|row| match row {
                RowData::Group {
                    key,
                    title,
                    count,
                    accent,
                    collapsed,
                    row_y,
                    height,
                } => InstanceListRow::group(
                    *row_y,
                    *height,
                    InstanceGroupRow::new(title)
                        .count(*count)
                        .accent(*accent)
                        .collapsed(*collapsed)
                        .on_clicked(instances_list::Message::GroupClicked(key.clone())),
                ),
                RowData::Card {
                    key,
                    name,
                    loader,
                    accent,
                    last_played,
                    current,
                    background,
                    row_y,
                    height,
                } => {
                    let mut card = InstanceListCard::new(name)
                        .loader(loader)
                        .accent(*accent)
                        .last_played(last_played)
                        .current(*current)
                        .on_clicked(instances_list::Message::CardClicked(key.clone()))
                        .on_right_clicked(instances_list::Message::CardRightClicked(key.clone()));

                    if let Some(background) = background {
                        card = card.background(background.clone());
                    }

                    InstanceListRow::card(*row_y, *height, card)
                }
            })
            .collect();

        InstancesList::new()
            // The list fills what the footer leaves: the `.slint` root read its
            // own `height`, and iced cannot.
            .height((window_height - TITLE_BAR_HEIGHT - FOOTER_HEIGHT).max(0.0))
            // `rail-x` measures a row against the list's own height, which the
            // `.slint` root read from itself.
            .viewport_height((window_height - TITLE_BAR_HEIGHT - FOOTER_HEIGHT).max(0.0))
            .rows(rows)
            .view(tokens)
            .map(|message| match message {
                instances_list::Message::CardClicked(key) => Message::SelectInstance(key),
                instances_list::Message::GroupClicked(key) => Message::ToggleGroup(key),
                instances_list::Message::CardRightClicked(key) => Message::InstanceMenu(key),
                _ => Message::SelectInstance(String::new()),
            })
            .map(AppMessage::Game)
    }

    fn footer<'d>(&'d self, tokens: Tokens, data: &'d GameData) -> Element<'d, AppMessage> {
        GameFooterBar::new()
            .has_current(data.has_current)
            .has_loader(data.has_loader)
            .show_visualizer(data.music_live)
            .levels(&data.levels)
            .music_live(data.music_live)
            .view(tokens)
            .map(|message| match message {
                footer::Message::OpenContent(kind) => Message::OpenContent(kind),
                footer::Message::NewInstance => Message::NewInstance,
                footer::Message::OpenPacks => Message::OpenPacks,
                footer::Message::VisualizerResized(bars) => Message::VisualizerResized(bars),
            })
            .map(AppMessage::Game)
    }
}
