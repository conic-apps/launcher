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

use chrono::{Datelike, Local, TimeZone};

pub use instances::Listing;

use crate::i18n::Lang;
use crate::screens::game::install::{InstallPhase, task_view};
use crate::screens::game::{GameData, InstallData, Message};
use crate::shared::Shared;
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
