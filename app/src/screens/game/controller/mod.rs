// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The current instance's summary and the instance list, as
//! the game screen reads them.
//!
//! The screen draws two things — the summary card on the left and the grouped
//! list on the right — and [`Game::data`] is the one write that fills both, in
//! the shape [`GameData`] already has. [`Game::update`] is the other direction:
//! the presses the binding owns are applied here and the rest come back out as
//! the message the app routes.
//!
//! [`Listing`] owns the list half; this module owns the summary and the two
//! projections the screen cannot make itself, because they are translated
//! lookups: the last-played sentence and the playtime pair.
//!
//! What is not here, and where each goes:
//!
//! * **Install and launch.** `GameState.running`, `task-active` and
//!   `button-label` were written by `install::project` and the launch flow, which
//!   is the next module's. What stands in is what those two already sit on:
//!   `running` reads [`Sessions`](crate::services::accounts::Sessions),
//!   so a launched game is reported, and the label is `Stop` for it and `Launch`
//!   otherwise. An install or a download in flight is not reflected in the label,
//!   and `task_active` stays false.
//! * **Favourites.** `toggle-starred` writes an instance's star and rebuilds the
//!   groups; it is a domain write (a marker file) that the list would have to be
//!   re-read for, so the press is reported and nothing here writes it.
//! * **The instance context menu.** A right-click reports [`Message::InstanceMenu`]
//!   and the overlay that opens is the app's — the row is not selected by it, so
//!   the take-away is that no list state changes.
//! * **Quick join and the content panels.** Their data is the next module's; the
//!   [`GameData`] fields for them keep their defaults here, so the panels draw
//!   empty rather than wrong.
//! * **The music bar's levels**, `music_live` and the footer's visualiser: the
//!   music binding projects them, and a caller that has them overwrites the two
//!   fields after [`Game::data`] returns.
//! * **`GameIntro.played` and `listing_ready`.** The screen's blocks animate off
//!   `GameData::listing_ready`; the list captures `current_row` and its serials
//!   from [`GameData`] to centre and scroll on its own.

// The screen that reads this is ported but the shell does not route to it yet;
// the allow goes away with the last of the controllers.
#![allow(dead_code)]

pub mod instances;
pub mod view_state;

use chrono::{Datelike, Local, TimeZone};

pub use instances::Listing;

use crate::i18n::Lang;
use crate::screens::game::install::{InstallPhase, task_view};
use crate::screens::game::{GameData, InstallData, Message};
use crate::shared::Shared;
use iced::Task;
use shared::task::TaskSnapshot;

/// The game screen's shell-side state, including the quick-join read.
pub struct GameShell {
    pub quick_join: crate::screens::game::quick_join_data::QuickJoin,
    pub quick_join_for: Option<String>,
}

impl GameShell {
    pub fn new() -> Self {
        Self {
            quick_join: crate::screens::game::quick_join_data::QuickJoin::idle(),
            quick_join_for: None,
        }
    }
}

/// The game screen's binding: the listing, the selection and the summary.
#[derive(Clone, Default)]
pub struct Game {
    /// The instance list and what it was left in.
    pub list: Listing,
    /// Whether the first listing's entrance has already been handed to the view.
    introduced: bool,
}

impl Game {
    /// The list the saved view state names.
    pub fn new() -> Self {
        Self {
            list: Listing::new(),
            introduced: false,
        }
    }

    /// Replays the full entrance the next time the screen draws its rows.
    pub fn restart_intro(&mut self) {
        self.introduced = false;
    }

    /// The screen's data for this frame: the summary of the current instance and
    /// the rows the list draws.
    ///
    /// `&mut self`, not `&self`, because the summary's playtime is counted once
    /// per listing and memoised here.
    pub fn data(&mut self, shared: &Shared, install: Option<&TaskSnapshot>) -> GameData {
        self.list.normalize_expanded();
        let rows = self.list.rows(shared.tokens, shared.i18n);
        self.list.finish_layout();
        self.list.apply_pending_group_scroll(&rows);
        let landed = self.list.landed();
        let list_intro = landed && !self.introduced;
        if landed {
            self.introduced = true;
        }
        let mut data = GameData {
            rows: rows.rows,
            content_height: rows.height,
            current_row: rows.current,
            selection_serial: self.list.selection_serial(),
            group_scroll_y: self.list.group_scroll_y(),
            group_scroll_serial: self.list.group_scroll_serial(),
            settle_until: self.list.settle_until(),
            toggle_lock_until: self.list.toggle_lock_until(),
            listing_ready: landed,
            list_intro,
            search_query: self.list.search().to_string(),
            sort_mode: self.list.sort_key().to_string(),
            group_mode: self.list.group_key().to_string(),
            show_placeholder: landed && self.list.show_placeholder(),
            ..GameData::default()
        };

        let Some(id) = self.list.current_id().map(str::to_string) else {
            return data;
        };
        let playtime = self.list.playtime(&id);
        let Some(instance) = self.list.current() else {
            return data;
        };

        data.has_current = true;
        data.current_name.clone_from(&instance.config.name);
        data.minecraft
            .clone_from(&instance.config.runtime.minecraft);
        data.has_loader = instance.config.runtime.mod_loader_type.is_some();
        data.loader = instance
            .config
            .runtime
            .mod_loader_type
            .as_ref()
            .map(|loader| {
                (
                    loader.to_string().to_lowercase(),
                    loader.to_string(),
                    instance
                        .config
                        .runtime
                        .mod_loader_version
                        .clone()
                        .unwrap_or_default(),
                )
            });
        data.last_played = last_played(shared.i18n, instance.last_played);
        data.playtime = (playtime > 0).then(|| play_time(shared.i18n, playtime));
        data.starred = instance.is_starred();
        data.installed = instance.installed;
        data.running = shared
            .sessions
            .running
            .iter()
            .any(|session| session.id == instance.id);
        let phase = InstallPhase::of_state(install.map(|task| task.state));
        data.task_active = phase.task_active();
        data.button_label = phase
            .button_label(shared.i18n, data.installed, data.running)
            .to_owned();
        if let Some(task) = install {
            let loader = instance
                .config
                .runtime
                .mod_loader_type
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default();
            let view = task_view(task, &loader);
            data.install = Some(InstallData {
                text: view.description(shared.i18n),
                queued: phase.queued(),
                loading: view.loading,
                value: view.value,
                max: view.max,
            });
        }

        data
    }

    /// Projects one of the screen's presses. `None` when the binding applied it,
    /// `Some(message)` when it is the app's to route.
    pub fn update(&mut self, message: Message, _shared: &mut Shared) -> Option<Message> {
        match message {
            // A card press selects it and centres its row, even when it was
            // already current.
            Message::SelectInstance(key) => {
                self.list.select(&key);
                self.list.center();
                None
            }
            // A header press flips the group while the animation lock allows it.
            Message::ToggleGroup(key) => {
                if !self.list.toggle_locked() {
                    self.list.toggle(&key);
                }
                None
            }
            // The summary's own controls, the context menu, the footer and
            // quick join are the app's.
            message => Some(message),
        }
    }
}

/// The instance list's context menu, as the layer mounts it.
///
/// Every label is translated; the anchor is where the card was right-clicked,
/// which the screen reports and the shell keeps.
pub fn instance_menu(
    shared: &Shared,
    instance: Option<&instance::Instance>,
    anchor: (f32, f32),
) -> crate::overlays::instance_menu::InstanceMenuOverlay {
    use crate::overlays::instance_menu::InstanceMenuOverlay;

    let catalog = shared.i18n;
    let data = &shared.game;
    let task = if data.task_active { "running" } else { "idle" };

    // The menu names the card it was raised over, which a right-click does not
    // select; with no instance it falls back to the current one.
    let name = instance
        .map(|instance| instance.config.name.clone())
        .unwrap_or_else(|| data.current_name.clone());
    let installed = instance.map_or(data.installed, |instance| instance.installed);
    let starred = instance.map_or(data.starred, |instance| instance.is_starred());
    let running = instance.map_or(data.running, |instance| {
        shared
            .sessions
            .running
            .iter()
            .any(|session| session.id == instance.id)
    });

    InstanceMenuOverlay::new()
        .visible(true)
        .target(name)
        .task(task)
        .running(running)
        .installed(installed)
        .starred(starred)
        .anchor(anchor.0, anchor.1)
        .window(shared.window_size.width, shared.window_size.height)
        .launch_label(crate::i18n::game::instance_summary::launch_in(catalog).to_owned())
        .stop_label(crate::i18n::game::instance_summary::stop_in(catalog).to_owned())
        .download_label(crate::i18n::game::instance_summary::download_in(catalog).to_owned())
        .cancel_label(crate::i18n::game::instance_summary::cancel_in(catalog).to_owned())
        .settings_label(
            crate::i18n::instance_settings::instance_settings::instance_settings_in(catalog)
                .to_owned(),
        )
        .add_favorite_label(
            crate::i18n::game::instance_summary::add_to_favorites_in(catalog).to_owned(),
        )
        .remove_favorite_label(
            crate::i18n::game::instance_summary::remove_from_favorites_in(catalog).to_owned(),
        )
        .open_folder_label(
            crate::i18n::game::instance_summary::open_instance_folder_in(catalog).to_owned(),
        )
        .repair_label(
            crate::i18n::instance_settings::instance_settings::repair_install_in(catalog)
                .to_owned(),
        )
        .delete_label(
            crate::i18n::instance_settings::instance_settings::delete_instance_in(catalog)
                .to_owned(),
        )
}

/// `GameTime.last-played`, over the parts [`relative_time`] produced.
pub fn last_played(catalog: Lang, timestamp: Option<u64>) -> String {
    let (kind, hours, month, day, year) = relative_time(timestamp);

    match kind {
        "just-now" => crate::i18n::game::game_time::just_now_in(catalog).to_string(),
        "hours-ago" if hours == 1 => {
            crate::i18n::game::game_time::n_1_hour_ago_in(catalog).to_string()
        }
        "hours-ago" => crate::i18n::fill(
            crate::i18n::game::game_time::hours_ago_in(catalog),
            &[&hours],
        ),
        "yesterday" => crate::i18n::game::game_time::yesterday_in(catalog).to_string(),
        "month-day" => crate::i18n::fill(
            crate::i18n::game::game_time::month_day_in(catalog),
            &[&month, &day],
        ),
        "year-month-day" => crate::i18n::fill(
            crate::i18n::game::game_time::month_day_in(catalog),
            &[&month, &day, &year],
        ),
        _ => crate::i18n::game::game_time::never_played_in(catalog).to_string(),
    }
}

/// `GameTime.play-time`, which the summary draws as one value under its label:
/// seconds under a minute, then minutes, then hours, to one decimal.
fn play_time(catalog: Lang, seconds: u64) -> String {
    if seconds < 60 {
        return crate::i18n::fill(
            crate::i18n::game::game_time::seconds_short_in(catalog),
            &[&seconds],
        );
    }

    let minutes = seconds as f64 / 60.0;
    if minutes < 60.0 {
        return crate::i18n::fill(
            crate::i18n::game::game_time::minutes_in(catalog),
            &[&decimal(minutes)],
        );
    }

    crate::i18n::fill(
        crate::i18n::game::game_time::hours_in(catalog),
        &[&decimal(minutes / 60.0)],
    )
}

/// A value to one decimal, without a trailing `.0`.
fn decimal(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if rounded.fract().abs() < f64::EPSILON {
        return format!("{}", rounded as i64);
    }

    format!("{rounded}")
}

/// The relative-time parts `GameTime.last-played` formats: `(kind, hours, month,
/// day, year)`.
///
/// A launch script stores the timestamp in milliseconds.
pub(crate) fn relative_time(timestamp: Option<u64>) -> (&'static str, i32, i32, i32, i32) {
    let Some(date) =
        timestamp.and_then(|timestamp| Local.timestamp_millis_opt(timestamp as i64).single())
    else {
        return ("never", 0, 0, 0, 0);
    };
    let now = Local::now();

    if date.date_naive() == now.date_naive() {
        let hours = (now - date).num_hours().max(0);
        if hours < 1 {
            return ("just-now", 0, 0, 0, 0);
        }
        return ("hours-ago", hours as i32, 0, 0, 0);
    }
    if date.date_naive() == now.date_naive() - chrono::Duration::days(1) {
        return ("yesterday", 0, 0, 0, 0);
    }
    if date.year() == now.year() {
        return ("month-day", 0, date.month() as i32, date.day() as i32, 0);
    }

    (
        "year-month-day",
        0,
        date.month() as i32,
        date.day() as i32,
        date.year(),
    )
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::screens::Message as ScreenMessage;
use crate::screens::ScreenContext;
use crate::screens::Screens;
use crate::shell::Message as ShellMessage;

impl Screens {
    /// Re-reads the listing, which is what the game screen draws.
    pub(crate) fn reload_instances(&self) -> Task<ShellMessage> {
        crate::screens::game::controller::instances::Listing::reload(self.game_binding.list.sort())
            .map(|instances| {
                ShellMessage::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances)))
            })
    }

    /// Re-reads the listing and makes `id` the current instance as it lands.
    pub(crate) fn reload_selecting(&self, id: String) -> Task<ShellMessage> {
        crate::screens::game::controller::instances::Listing::reload(self.game_binding.list.sort())
            .map(move |instances| {
                ShellMessage::Screens(ScreenMessage::InstancesSelecting(
                    std::sync::Arc::new(instances),
                    id.clone(),
                ))
            })
    }

    /// Reads the quick-join targets for the current instance, once per selection.
    pub(crate) fn refresh_quick_join(&mut self) -> Task<ShellMessage> {
        let id = self.game_binding.list.current_id().map(str::to_owned);

        if self.game_shell.quick_join_for == id {
            return Task::none();
        }

        self.game_shell.quick_join_for = id.clone();

        let Some(id) = id else {
            self.game_shell.quick_join = crate::screens::game::quick_join_data::QuickJoin::idle();
            return Task::none();
        };

        let Some(instance) = self.game_binding.list.current().cloned() else {
            return Task::none();
        };

        Task::perform(
            async move {
                let view = crate::screens::game::quick_join_data::load(&instance).await;
                (id, view)
            },
            |(id, view)| {
                ShellMessage::Screens(ScreenMessage::QuickJoin(std::sync::Arc::new((id, view))))
            },
        )
    }

    /// Tells the background which instance is current, which is what decides
    /// whether the instance's own picture is the one showing.
    pub(crate) fn push_background_instance(&mut self) -> Task<ShellMessage> {
        let id = self.game_binding.list.current_id().map(str::to_owned);

        Task::perform(
            async move {
                let instance = instance::get_instance_by_id(&id?).await?;

                Some((
                    instance.id.clone(),
                    instance.config.use_as_launcher_background,
                    instance.has_background,
                    instance.config.background_darkness,
                ))
            },
            |instance| {
                ShellMessage::Background(crate::services::background::Message::Instance(instance))
            },
        )
    }

    /// The game screen's presses: the list's own two the binding applies, the
    /// rest the shell routes.
    pub(crate) fn route_game(
        &mut self,
        message: crate::screens::game::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::screens::game::Message as GameMessage;

        // The screen keeps its own transient state (open menus, focus) in
        // `GameScreen::update`; these have no shell route.
        match &message {
            GameMessage::SortDropdown(_)
            | GameMessage::GroupDropdown(_)
            | GameMessage::FocusCleared
            | GameMessage::Ignored => return Task::none(),
            GameMessage::MoveSelection(delta) => {
                let delta = *delta;
                if cx.overlays.command_palette.visible() {
                    return Task::none();
                }
                if self.game_binding.list.move_selection(delta) {
                    return Task::batch([
                        self.refresh_quick_join(),
                        self.push_background_instance(),
                    ]);
                }
                return Task::none();
            }
            GameMessage::SearchChanged(query) => {
                let query = query.clone();
                self.game_binding.list.set_search(&query);

                return Task::none();
            }
            GameMessage::SetGroup(key) => {
                let group = if key == "loader" {
                    crate::screens::game::controller::view_state::GroupMode::Loader
                } else {
                    crate::screens::game::controller::view_state::GroupMode::None
                };
                self.game_binding.list.set_group(group);

                return Task::none();
            }
            GameMessage::SetSort(key) => {
                let sort = match key.as_str() {
                    "name" => instance::SortBy::Name,
                    "version" => instance::SortBy::Version,
                    "lastplay" => instance::SortBy::LastPlayed,
                    _ => instance::SortBy::Playtime,
                };
                self.game_binding.list.set_sort(sort);

                return self.reload_instances();
            }
            _ => {}
        }

        let selecting = matches!(&message, GameMessage::SelectInstance(_));
        let before = self.game_binding.list.current_id().map(str::to_owned);

        // The list's own presses are the binding's: a card press selects, a group
        // header flips its group, and both are written to the saved view state
        // there. What comes back is the shell's to route.
        match self.game_binding.update(message, &mut *cx.shared) {
            Some(message) => self.route_game_shell(message, cx),
            None if selecting && before.as_deref() != self.game_binding.list.current_id() => {
                // The selection moved: the background and the quick-join targets
                // are the new instance's; the list itself glides to the new row
                // through the serial its controller bumped.
                Task::batch([self.refresh_quick_join(), self.push_background_instance()])
            }
            None => Task::none(),
        }
    }

    /// The game screen's presses that the binding did not take.
    pub(crate) fn route_game_shell(
        &mut self,
        message: crate::screens::game::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::screens::game::Message as GameMessage;

        match message {
            // The footer's tiles open the content manager on their list.
            GameMessage::OpenContent(kind) => {
                let panel = match kind {
                    crate::screens::game::footer::ContentKind::Saves => {
                        crate::overlays::content::controller::Panel::Saves
                    }
                    crate::screens::game::footer::ContentKind::Mods => {
                        crate::overlays::content::controller::Panel::Mods
                    }
                    crate::screens::game::footer::ContentKind::ResourcePacks => {
                        crate::overlays::content::controller::Panel::ResourcePacks
                    }
                };
                let Some(instance) = self.game_binding.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                cx.overlays.content_open = true;

                let mut content = std::mem::take(&mut cx.overlays.content);
                let task = content.open(&mut *cx.shared, &instance, panel.key());
                cx.overlays.content = content;

                Task::batch([
                    task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll(panel.key()),
                ])
            }
            // The modpack tile: the remote list, seeded from the instance.
            GameMessage::OpenPacks => {
                let Some(instance) = self.game_binding.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                cx.overlays.content_open = true;

                let mut content = std::mem::take(&mut cx.overlays.content);
                let task = content.open_packs(&instance);
                cx.overlays.content = content;

                Task::batch([
                    task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll("packs"),
                ])
            }
            GameMessage::InstanceMenu { key, x, y } => {
                cx.overlays.instance_menu.open_at(key, x, y);

                Task::none()
            }
            GameMessage::OpenSettings => {
                let id = self.game_binding.list.current_id().map(str::to_owned);

                match id {
                    Some(id) => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| {
                                ShellMessage::Overlays(OverlayMessage::InstanceSettings(inner))
                            })
                    }
                    None => Task::none(),
                }
            }
            // The summary's pill acts on what the current instance is: cancel its
            // install, ask before stopping its running game, install it when it is
            // not installed, and launch it only once it is.
            GameMessage::SummaryPress => {
                let Some(id) = self.game_binding.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                if cx
                    .shared
                    .sessions
                    .running
                    .iter()
                    .any(|session| session.id == id)
                {
                    cx.overlays.dialogs.raise_stop_game(&mut *cx.shared, &id);

                    return Task::none();
                }

                if let Some(task) = cx
                    .services
                    .centre
                    .active_on(shared::task::TaskKind::GameInstall, &id)
                {
                    let mut ocx = OverlayContext {
                        shared: &mut *cx.shared,
                        screens: self,
                        services: &mut *cx.services,
                    };
                    return cx.overlays.cancel_task(task.id, &mut ocx);
                }

                let Some(instance) = self.game_binding.list.current().cloned() else {
                    return Task::none();
                };
                if !instance.installed {
                    let mut ocx = OverlayContext {
                        shared: &mut *cx.shared,
                        screens: self,
                        services: &mut *cx.services,
                    };
                    return cx.overlays.start_install(instance, &mut ocx);
                }

                Task::done(ShellMessage::Screens(ScreenMessage::LaunchFlow(
                    crate::screens::launch::controller::Message::Request(id),
                )))
            }
            // `open-instance-folder`: the instance's own root, in the file manager.
            GameMessage::OpenFolder => {
                if let Some(id) = self.game_binding.list.current_id() {
                    open_instance_folder(id);
                }

                Task::none()
            }
            // `toggle-starred`: the "starred" group is the marker.
            GameMessage::ToggleStarred => {
                match self.game_binding.list.current_id().map(str::to_owned) {
                    Some(id) => {
                        let mut ocx = OverlayContext {
                            shared: &mut *cx.shared,
                            screens: self,
                            services: &mut *cx.services,
                        };
                        cx.overlays.toggle_starred(&id, &mut ocx)
                    }
                    None => Task::none(),
                }
            }
            // The footer's "new instance": the create dialog, which the dialog
            // layer mounts.
            GameMessage::NewInstance => {
                cx.shared.dialogs.open = Some(crate::shared::Dialog::CreateInstance);

                Task::none()
            }
            // A quick-join row enters a world or a server once the game is up.
            GameMessage::QuickJoin { kind, index } => {
                let Some(instance_id) = self.game_binding.list.current_id().map(str::to_owned)
                else {
                    return Task::none();
                };

                let row = match kind {
                    crate::screens::game::quick_join::Kind::World => {
                        cx.shared.game.worlds.get(index)
                    }
                    crate::screens::game::quick_join::Kind::Server => {
                        cx.shared.game.servers.get(index)
                    }
                };

                let Some(row) = row else {
                    return Task::none();
                };

                let target = match kind {
                    crate::screens::game::quick_join::Kind::World => {
                        ::launch::LaunchTarget::World {
                            folder: row.name.clone(),
                        }
                    }
                    crate::screens::game::quick_join::Kind::Server => {
                        ::launch::LaunchTarget::Server(::launch::ServerTarget::parse(
                            &row.description,
                        ))
                    }
                };

                Task::perform(
                    async move { (instance_id, target) },
                    |(instance_id, target)| {
                        ShellMessage::Screens(ScreenMessage::LaunchFlow(
                            crate::screens::launch::controller::Message::RequestWithTarget(
                                instance_id,
                                Box::new(target),
                            ),
                        ))
                    },
                )
            }
            // The footer's visualiser: the width it has, which is how many bars
            // the music binding samples.
            GameMessage::VisualizerResized(bars) => Task::done(ShellMessage::Overlays(
                OverlayMessage::Music(crate::services::music::Message::Resized(bars)),
            )),
            GameMessage::QuickJoinTab(kind) => {
                self.game_shell.quick_join.mode = kind;

                Task::none()
            }
            other => {
                log::debug!(target: "app", "the game screen reported {other:?}; nothing routes it yet");

                Task::none()
            }
        }
    }

    pub(crate) fn quick_join_loaded(
        &mut self,
        read: std::sync::Arc<(String, crate::screens::game::quick_join_data::QuickJoinView)>,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        let (id, view) = read.as_ref();
        if self.game_binding.list.current_id() != Some(id.as_str()) {
            return Task::none();
        }

        self.game_shell.quick_join = crate::screens::game::quick_join_data::QuickJoin::project(
            view,
            cx.shared.i18n,
            chrono::Local::now(),
        );
        self.game_shell.quick_join_for = Some(id.clone());

        Task::none()
    }

    pub(crate) fn instances_selecting(
        &mut self,
        instances: std::sync::Arc<Vec<instance::Instance>>,
        id: String,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        self.game_binding
            .list
            .land(std::sync::Arc::unwrap_or_clone(instances));
        self.game_binding.list.select(&id);
        let content = {
            let mut ocx = OverlayContext {
                shared: &mut *cx.shared,
                screens: self,
                services: &mut *cx.services,
            };
            cx.overlays.warm_content_lists(&mut ocx)
        };

        Task::batch([
            self.push_background_instance(),
            self.refresh_quick_join(),
            content,
        ])
    }

    pub(crate) fn instances_landed(
        &mut self,
        instances: std::sync::Arc<Vec<instance::Instance>>,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        self.game_binding
            .list
            .land(std::sync::Arc::unwrap_or_clone(instances));
        let content = {
            let mut ocx = OverlayContext {
                shared: &mut *cx.shared,
                screens: self,
                services: &mut *cx.services,
            };
            cx.overlays.warm_content_lists(&mut ocx)
        };

        Task::batch([
            self.push_background_instance(),
            self.refresh_quick_join(),
            content,
        ])
    }

    pub(crate) fn game_message(
        &mut self,
        inner: crate::screens::game::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        let screen = self
            .game
            .update(inner.clone(), cx.shared, &mut cx.overlays.dropdown)
            .map(ShellMessage::Screens);

        screen.chain(self.route_game(inner, cx))
    }
}

pub(crate) fn open_instance_folder(id: &str) {
    let path = storage::LOCATIONS.instances.get_instance_root(id);

    if let Err(error) = open::that(&path) {
        log::warn!(
            target: "app",
            "failed to open the instance folder {}: {error}",
            path.display()
        );
    }
}

impl Screens {
    /// Makes a task target's instance current, re-reading the listing when it
    /// has not landed yet.
    pub(crate) fn select_task_instance(&mut self, instance_id: &str) -> Task<ShellMessage> {
        let listed = self
            .game_binding
            .list
            .instances()
            .iter()
            .any(|instance| instance.id == instance_id);

        if listed {
            self.game_binding.list.select(instance_id);
            self.game_binding.list.center();

            Task::batch([self.push_background_instance(), self.refresh_quick_join()])
        } else {
            self.reload_selecting(instance_id.to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Game, decimal, last_played, play_time};
    use crate::i18n::Lang;
    use crate::screens::game::Message;
    use crate::shared::Shared;

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    #[test]
    fn no_instance_leaves_the_summary_empty_and_the_list_without_a_current_row() {
        let mut game = Game::default();

        let data = game.data(&shared(), None);

        assert!(!data.has_current);
        assert!(data.loader.is_none());
        assert!(data.rows.is_empty());
        assert!(!data.listing_ready, "nothing has landed yet");
    }

    #[test]
    fn a_landed_listing_is_ready_even_when_it_holds_nothing() {
        let mut game = Game::default();
        game.list.land(Vec::new());

        assert!(game.data(&shared(), None).listing_ready);
    }

    #[test]
    fn the_list_presses_are_applied_and_the_rest_are_routed() {
        let mut game = Game::default();
        let mut shared = shared();

        assert!(
            game.update(Message::ToggleGroup("forge".to_string()), &mut shared)
                .is_none()
        );
        assert!(!game.list.expanded("forge"));

        assert!(
            game.update(Message::SelectInstance("gone".to_string()), &mut shared)
                .is_none(),
            "a key with no instance is still the binding's press"
        );

        for message in [
            Message::InstanceMenu {
                key: "a".to_string(),
                x: 10.0,
                y: 20.0,
            },
            Message::SummaryPress,
            Message::ToggleStarred,
        ] {
            assert!(
                game.update(message.clone(), &mut shared).is_some(),
                "{message:?} is the app's"
            );
        }
    }

    #[test]
    fn a_playtime_under_a_minute_is_counted_in_seconds() {
        let catalog = Lang::default();

        assert_eq!(play_time(catalog, 0), "0 s");
        assert_eq!(play_time(catalog, 59), "59 s");
        assert_eq!(play_time(catalog, 60), "1 min");
        assert_eq!(play_time(catalog, 90), "1.5 min");
        assert_eq!(play_time(catalog, 7200), "2 hr");
    }

    #[test]
    fn a_decimal_drops_a_trailing_zero_but_keeps_a_tenth() {
        assert_eq!(decimal(2.0), "2");
        assert_eq!(decimal(2.04), "2");
        assert_eq!(decimal(2.05), "2.1");
    }

    #[test]
    fn an_unplayed_instance_reads_as_never_played() {
        assert_eq!(last_played(Lang::default(), None), "Never played");
    }
}
