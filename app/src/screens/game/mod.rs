// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The current instance's summary on the left, the grouped instance list on the
//! right, and the footer bar beneath.
//!
//! The left column holds the summary and quick-join panel; the list hangs past
//! the window's right edge and is anchored by the layout pass, so it follows a
//! resize in the same frame. The screen fades out while leaving; its blocks
//! animate in once the listing lands.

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
use crate::graphics::widgets::ModLoaderKind;
use iced::animation::Easing;
use iced::widget::Animate;
use iced::widget::{MouseArea, column, container, stack};
use iced::{Color, Element, Length, Padding, Task};

use super::game::controller::view_state::{GroupMode, SortMode};
use super::game::footer::GameFooterBar;
use super::game::instance_list_dropdown::{DropdownEvent, InstanceListDropdown, Kind};
use super::game::instance_list_tool_bar::InstancesListToolBar;
use super::game::instance_summary::{InstallStrip, InstanceSummary, Loader};
use super::game::instances_list::{
    InstanceGroupRow, InstanceListCard, InstanceListRow, InstancesList,
};
use super::game::quick_join::{QuickJoinItem, QuickJoinPanel};
use crate::screens::Message as AppMessage;
use crate::screens::TransitionStage;
use crate::shared::Shared;

/// The title bar's height, which the app root reserves above every screen.
pub const TITLE_BAR_HEIGHT: f32 = 44.0;
const COLUMN_TOP: f32 = 8.0;
const SUMMARY_GAP: f32 = 4.0;
const QUICK_JOIN_BOTTOM: f32 = 60.0;
const LIST_WIDTH: f32 = 680.0;
const LIST_OVERHANG: f32 = 320.0;
/// Fills the app-root dropdown from a toolbar selector's open/close report.
fn apply_dropdown(
    dropdown: &mut crate::overlays::dropdown_overlay::Dropdown,
    event: DropdownEvent,
) {
    match event {
        DropdownEvent::Open {
            anchor,
            options,
            current,
            owner,
        } => {
            dropdown.open(options, current, owner, (anchor.x, anchor.y, anchor.width));
        }
        DropdownEvent::Close => {
            dropdown.close();
        }
    }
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
    /// A card was right-clicked: its menu opens at the pointer without
    /// selecting it.
    InstanceMenu {
        key: String,
        x: f32,
        y: f32,
    },
    /// The summary's pill, which means launch, stop or cancel depending on the
    /// state the caller set.
    SummaryPress,
    OpenFolder,
    ToggleStarred,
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
    /// The toolbar's search field was edited.
    SearchChanged(String),
    /// The toolbar's sort selector picked a mode.
    SetSort(SortMode),
    /// The toolbar's group selector picked a mode.
    SetGroup(GroupMode),
    /// The sort dropdown opened or closed, with the data its list needs.
    SortDropdown(DropdownEvent),
    /// The group dropdown opened or closed, with the data its list needs.
    GroupDropdown(DropdownEvent),
    MoveSelection(i32),
    /// A press on empty space clears focus.
    FocusCleared,
    /// A press that has no action of its own, such as the search button.
    Ignored,
}

/// One row of the list, as the caller computed it: the geometry is Rust's, the
/// rows are the model's.
#[allow(dead_code)] // the model that builds them is the app's
#[derive(Debug, Clone)]
pub enum RowData {
    /// A group heading over the instances in it.
    Group {
        /// Stable identity of this row across reorders, for keyed animation state.
        uid: String,
        /// The group's key.
        key: String,
        title: String,
        count: i32,
        accent: Color,
        collapsed: bool,
        flip: bool,
        /// The collapse fade target: a collapsed group's cards stay at 0.
        opacity: f32,
        row_y: f32,
        /// The height the layout gave it.
        height: f32,
    },
    /// One instance.
    Card {
        /// Stable identity of this row across reorders, for keyed animation state.
        uid: String,
        /// The instance's id.
        key: String,
        name: String,
        /// The instance's mod loader.
        loader: ModLoaderKind,
        accent: Color,
        last_played: String,
        current: bool,
        /// The background image behind the row, when it has one.
        background: Option<iced::widget::image::Handle>,
        flip: bool,
        /// The collapse fade target.
        opacity: f32,
        row_y: f32,
        /// The height the layout gave it.
        height: f32,
    },
}

/// How long ago a timestamp was, as the locale's last-played wording expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RelativeTime {
    Never,
    JustNow,
    HoursAgo(i32),
    Yesterday,
    MonthDay { month: i32, day: i32 },
    YearMonthDay { month: i32, day: i32, year: i32 },
}

/// One quick-join row, as the caller built it.
#[derive(Debug, Clone, Default)]
pub struct QuickJoinData {
    pub name: String,
    pub description: String,
    /// `icon`, when the world or server has a picture.
    pub icon: Option<iced::widget::image::Handle>,
    pub last_played: String,
}

/// The install strip beside the summary's button: what the active
/// `GameInstall` task is doing.
#[derive(Debug, Clone, Default)]
pub struct InstallData {
    /// The stage's translated sentence.
    pub text: String,
    /// The task is waiting for the exclusive lane.
    pub queued: bool,
    /// The bar sweeps rather than filling.
    pub loading: bool,
    /// The bytes completed, or zero when there is no measure.
    pub value: f32,
    /// The bytes total, or zero when there is no measure.
    pub max: f32,
}

/// The current instance's loader: its kind and version.
#[derive(Debug, Clone)]
pub struct LoaderData {
    pub kind: ModLoaderKind,
    pub version: String,
}

/// What the game screen prints.
#[derive(Debug, Clone)]
pub struct GameData {
    pub has_current: bool,
    pub current_name: String,
    pub minecraft: String,
    /// The loader's kind and version; `None` when there is none.
    pub loader: Option<LoaderData>,
    pub last_played: String,
    /// `playtime`; `None` hides the item.
    pub playtime: Option<String>,
    pub starred: bool,
    pub running: bool,
    pub installed: bool,
    pub task_active: bool,
    /// The install strip, when a `GameInstall` task is active for the current
    /// instance.
    pub install: Option<InstallData>,
    /// The rows, already ordered and measured.
    pub rows: Vec<RowData>,
    #[allow(dead_code)]
    pub listing_ready: bool,
    pub search_query: String,
    pub sort_mode: SortMode,
    pub group_mode: GroupMode,
    pub show_placeholder: bool,
    /// The total scrollable height of the list content.
    pub content_height: f32,
    /// The current instance's `(row_y, height)`, which the list centres on.
    pub current_row: Option<(f32, f32)>,
    /// Bumped when the list should glide its current row to the centre.
    pub selection_serial: u64,
    /// The scroll target and serial for a newly opened group's header.
    pub group_scroll_y: f32,
    pub group_scroll_serial: u64,
    /// Deadlines for the collapse settle and group-toggle lock.
    pub settle_until: Option<iced::time::Instant>,
    pub toggle_lock_until: Option<iced::time::Instant>,
    /// True for the first batch of rows, which plays the staggered entrance;
    /// later rows use the shorter appear animation.
    pub list_intro: bool,
    pub has_loader: bool,
    pub music_live: bool,
    /// The visualizer's `levels`.
    pub levels: Vec<f32>,
    /// The worlds the current instance can start into.
    pub worlds: Vec<QuickJoinData>,
    /// …and the servers.
    pub servers: Vec<QuickJoinData>,
    /// Whether the quick-join panel is still fetching.
    pub quick_join_loading: bool,
    pub quick_join_kind: quick_join::Kind,
    pub quick_join_support: quick_join::Support,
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
            install: None,
            rows: Vec::new(),
            listing_ready: false,
            search_query: String::new(),
            sort_mode: SortMode::Playtime,
            group_mode: GroupMode::None,
            show_placeholder: false,
            content_height: 0.0,
            current_row: None,
            selection_serial: 0,
            group_scroll_y: 0.0,
            group_scroll_serial: 0,
            settle_until: None,
            toggle_lock_until: None,
            list_intro: false,
            has_loader: false,
            music_live: false,
            levels: Vec::new(),
            worlds: Vec::new(),
            servers: Vec::new(),
            quick_join_loading: false,
            quick_join_kind: quick_join::Kind::World,
            quick_join_support: quick_join::Support::Unsupported,
        }
    }
}

/// The game screen.
pub struct GameScreen {
    data: GameData,
}

impl GameScreen {
    /// The screen at its defaults: no instance, no rows.
    pub fn new(_shared: &Shared) -> Self {
        Self {
            data: GameData::default(),
        }
    }

    #[allow(dead_code)] // the app that seeds it is not wired yet
    pub fn data(mut self, data: GameData) -> Self {
        self.data = data;
        self
    }

    pub fn update(
        &mut self,
        message: Message,
        _shared: &mut Shared,
        dropdown: &mut crate::overlays::dropdown_overlay::Dropdown,
    ) -> Task<AppMessage> {
        match message {
            Message::SortDropdown(event) | Message::GroupDropdown(event) => {
                apply_dropdown(dropdown, event);
            }
            Message::FocusCleared => {
                return iced::advanced::widget::operate(
                    iced::advanced::widget::operation::focusable::unfocus(),
                );
            }
            _ => {}
        }

        Task::none()
    }

    pub fn view<'v>(
        &'v self,
        shared: &'v Shared,
        dropdown: &crate::overlays::dropdown_overlay::Dropdown,
    ) -> Element<'v, AppMessage> {
        let tokens = shared.tokens;
        let data = &shared.game;

        let sort_open = dropdown.is_open_for("instance-sort");
        let group_open = dropdown.is_open_for("instance-group");
        let list: Element<'_, AppMessage> = iced::widget::Position::new(
            self.instance_list(tokens, data, sort_open, group_open),
            0.0,
            0.0,
        )
        .width(LIST_WIDTH)
        .right_anchored(LIST_OVERHANG)
        .clip(true)
        .into();

        // `InstanceSummary` is as wide as its widest block and the quick-join panel
        // takes that width: the column shrinks to the summary instead of claiming
        // the list's left edge.
        let column: Element<'_, AppMessage> = container(self.left_column(tokens, data))
            .width(Length::Shrink)
            .height(Length::Fill)
            .into();

        // Declaration order is the z-order: the summary and quick-join sit below
        // the list when a long title widens the column into its slice.
        let body: Element<'_, AppMessage> = stack![column, list]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        // The footer overlays the bottom of the screen; its shield captures presses
        // and the wheel on empty bar space so they do not
        // reach the list underneath.
        let footer: Element<'_, AppMessage> = MouseArea::new(self.footer(tokens, data))
            .on_press(AppMessage::Game(Message::Ignored))
            .on_scroll(|_| AppMessage::Game(Message::Ignored))
            .into();
        let footer: Element<'_, AppMessage> = container(footer)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(iced::alignment::Vertical::Bottom)
            .into();

        let screen: Element<'_, AppMessage> = stack![body, footer]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        let leaving = shared.navigation.leaving == Some(crate::screens::Screen::Game)
            && shared.navigation.stage == TransitionStage::Running;
        let screen: Element<'_, AppMessage> = Animate::new(screen, if leaving { 0.0 } else { 1.0 })
            .duration(std::time::Duration::from_millis(200))
            .easing(Easing::EaseOutQuad)
            .into();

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
            let quick_join = Animate::enter(self.quick_join(tokens, data), data.listing_ready)
                .offset(-30.0, 0.0)
                .duration(std::time::Duration::from_millis(330))
                .delay(std::time::Duration::from_millis(90))
                .easing(Easing::EaseOutQuart);

            content = content.push(
                container(quick_join)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Padding {
                        top: SUMMARY_GAP,
                        bottom: QUICK_JOIN_BOTTOM,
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
            .intro_played(data.listing_ready);

        if let Some(loader) = &data.loader {
            summary = summary.loader(Loader {
                kind: loader.kind,
                version: &loader.version,
            });
        }

        if let Some(playtime) = &data.playtime {
            summary = summary.playtime(playtime);
        }

        if let Some(install) = &data.install {
            summary = summary.install(
                InstallStrip::new()
                    .queued(install.queued)
                    .text(&install.text)
                    .loading(install.loading)
                    .value(install.value)
                    .max(install.max),
            );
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
            .support(data.quick_join_support)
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

    fn instance_list<'d>(
        &'d self,
        tokens: Tokens,
        data: &'d GameData,
        sort_open: bool,
        group_open: bool,
    ) -> Element<'d, AppMessage> {
        let rows: Vec<InstanceListRow<'_>> = data
            .rows
            .iter()
            .map(|row| match row {
                RowData::Group {
                    uid,
                    key,
                    title,
                    count,
                    accent,
                    collapsed,
                    flip,
                    opacity,
                    row_y,
                    height,
                } => InstanceListRow::group(
                    *row_y,
                    *height,
                    InstanceGroupRow::new(title)
                        .count(*count)
                        .accent(*accent)
                        .collapsed(*collapsed)
                        .locked_until(data.toggle_lock_until)
                        .on_clicked(instances_list::Message::GroupClicked(key.clone())),
                )
                .key(uid.clone())
                .flip(*flip)
                .opacity(*opacity),
                RowData::Card {
                    uid,
                    key,
                    name,
                    loader,
                    accent,
                    last_played,
                    current,
                    background,
                    flip,
                    opacity,
                    row_y,
                    height,
                } => {
                    let mut card = InstanceListCard::new(name)
                        .loader(*loader)
                        .accent(*accent)
                        .last_played(last_played);
                    card = card
                        .current(*current)
                        .on_clicked(instances_list::Message::CardClicked(key.clone()))
                        .on_right_clicked(key.clone());

                    if let Some(background) = background {
                        card = card.background(background.clone());
                    }

                    InstanceListRow::card(*row_y, *height, card)
                        .key(uid.clone())
                        .flip(*flip)
                        .opacity(*opacity)
                }
            })
            .collect();

        let tool_bar = InstancesListToolBar::new()
            .search_query(data.search_query.clone())
            .sort_dropdown(
                InstanceListDropdown::new(Kind::Sort)
                    .selected_sort(data.sort_mode)
                    .dropdown_id("instance-sort")
                    .opened(sort_open),
            )
            .group_dropdown(
                InstanceListDropdown::new(Kind::Group)
                    .selected_group(data.group_mode)
                    .dropdown_id("instance-group")
                    .opened(group_open),
            )
            .intro_played(data.listing_ready);

        InstancesList::new()
            .intro_played(data.listing_ready)
            .list_intro(data.list_intro)
            .content_height(data.content_height)
            .current_row(data.current_row)
            .selection_serial(data.selection_serial)
            .group_scroll_y(data.group_scroll_y)
            .group_scroll_serial(data.group_scroll_serial)
            .settle_until(data.settle_until)
            .toggle_lock_until(data.toggle_lock_until)
            .dropdown_open(sort_open || group_open)
            .show_placeholder(data.show_placeholder)
            .rows(rows)
            .tool_bar(tool_bar)
            .view(tokens)
            .map(|message| match message {
                instances_list::Message::CardClicked(key) => Message::SelectInstance(key),
                instances_list::Message::GroupClicked(key) => Message::ToggleGroup(key),
                instances_list::Message::CardRightClicked { key, x, y } => {
                    Message::InstanceMenu { key, x, y }
                }
                instances_list::Message::MoveSelection(delta) => Message::MoveSelection(delta),
                instances_list::Message::FocusCleared => Message::FocusCleared,
                instances_list::Message::ToolBar(toolbar) => match toolbar {
                    instance_list_tool_bar::Message::SearchChanged(query) => {
                        Message::SearchChanged(query)
                    }
                    instance_list_tool_bar::Message::Sort(
                        instance_list_dropdown::Message::Dropdown(event),
                    ) => Message::SortDropdown(event),
                    instance_list_tool_bar::Message::Group(
                        instance_list_dropdown::Message::Dropdown(event),
                    ) => Message::GroupDropdown(event),
                    instance_list_tool_bar::Message::BackgroundPressed => Message::FocusCleared,
                    instance_list_tool_bar::Message::SearchPressed
                    | instance_list_tool_bar::Message::WheelSwallowed => Message::Ignored,
                },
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
            .intro_played(data.listing_ready)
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
