// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The current instance's summary and the instance list, as the game screen
//! reads them.
//!
//! [`Game::data`] fills both from the binding; [`Game::update`] applies the
//! presses the binding owns and returns the rest for the shell to route.
//! [`Listing`] owns the list half; this module owns the summary and its
//! translated last-played and playtime projections.

pub mod instances;
pub mod view_state;

pub use instances::Listing;

use crate::graphics::widgets::ModLoaderKind;
use crate::screens::game::install::{InstallPhase, task_view};
use crate::screens::game::{GameData, InstallData, Message, RelativeTime};
use crate::shared::Shared;
use instance::ModLoaderType;
use shared::task::TaskSnapshot;

/// The game screen's shell-side state, including the quick-join read.
fn loader_kind(loader: &ModLoaderType) -> ModLoaderKind {
    match loader {
        ModLoaderType::Fabric => ModLoaderKind::Fabric,
        ModLoaderType::Quilt => ModLoaderKind::Quilt,
        ModLoaderType::Forge => ModLoaderKind::Forge,
        ModLoaderType::Neoforge => ModLoaderKind::Neoforge,
    }
}

pub struct GameShell {
    pub quick_join: crate::screens::game::quick_join_data::QuickJoinCache,
}

impl GameShell {
    pub fn new() -> Self {
        Self {
            quick_join: crate::screens::game::quick_join_data::QuickJoinCache::new(),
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
        let rows = self.list.rows(shared.tokens);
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
            sort_mode: self.list.sort_mode(),
            group_mode: self.list.group(),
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
            .map(|loader| crate::screens::game::LoaderData {
                kind: loader_kind(loader),
                version: instance
                    .config
                    .runtime
                    .mod_loader_version
                    .clone()
                    .unwrap_or_default(),
            });
        data.last_played = last_played(instance.last_played);
        data.playtime = (playtime > 0).then(|| play_time(playtime));
        data.starred = instance.is_starred();
        data.installed = instance.installed;
        data.running = shared
            .sessions
            .running
            .iter()
            .any(|session| session.id == instance.id);
        let phase = InstallPhase::of_state(install.map(|task| task.state));
        data.task_active = phase.task_active();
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
                text: view.description(),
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
    data: &GameData,
    instance: Option<&instance::Instance>,
    anchor: (f32, f32),
) -> crate::overlays::instance_menu::InstanceMenuOverlay {
    use crate::overlays::instance_menu::InstanceMenuOverlay;

    let task = if data.task_active {
        crate::overlays::instance_menu::InstanceTaskState::Running
    } else {
        crate::overlays::instance_menu::InstanceTaskState::Idle
    };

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
}

pub fn last_played(timestamp: Option<u64>) -> String {
    match relative_time(timestamp) {
        RelativeTime::JustNow => crate::localization::game::game_time::just_now().to_string(),
        RelativeTime::HoursAgo(1) => {
            crate::localization::game::game_time::n_1_hour_ago().to_string()
        }
        RelativeTime::HoursAgo(hours) => {
            crate::localization::fill(crate::localization::game::game_time::hours_ago(), &[&hours])
        }
        RelativeTime::Yesterday => crate::localization::game::game_time::yesterday().to_string(),
        RelativeTime::MonthDay { month, day } => crate::localization::fill(
            crate::localization::game::game_time::month_day(),
            &[&month, &day],
        ),
        RelativeTime::YearMonthDay { month, day, year } => crate::localization::fill(
            crate::localization::game::game_time::month_day_year(),
            &[&month, &day, &year],
        ),
        RelativeTime::Never => crate::localization::game::game_time::never_played().to_string(),
    }
}

fn play_time(seconds: u64) -> String {
    if seconds < 60 {
        return crate::localization::fill(
            crate::localization::game::game_time::seconds_short(),
            &[&seconds],
        );
    }

    let minutes = seconds as f64 / 60.0;
    if minutes < 60.0 {
        return crate::localization::fill(
            crate::localization::game::game_time::minutes(),
            &[&decimal(minutes)],
        );
    }

    crate::localization::fill(
        crate::localization::game::game_time::hours(),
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

pub(crate) fn relative_time(timestamp: Option<u64>) -> RelativeTime {
    match crate::support::formatting::relative_time(timestamp) {
        crate::support::formatting::RelativeTime::JustNow => RelativeTime::JustNow,
        crate::support::formatting::RelativeTime::HoursAgo(hours) => RelativeTime::HoursAgo(hours),
        crate::support::formatting::RelativeTime::Yesterday => RelativeTime::Yesterday,
        crate::support::formatting::RelativeTime::MonthDay { month, day } => {
            RelativeTime::MonthDay { month, day }
        }
        crate::support::formatting::RelativeTime::YearMonthDay { month, day, year } => {
            RelativeTime::YearMonthDay { month, day, year }
        }
        crate::support::formatting::RelativeTime::Never => RelativeTime::Never,
    }
}

#[cfg(test)]
mod tests {
    use super::{Game, decimal, last_played, play_time};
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
        assert_eq!(play_time(0), "0 s");
        assert_eq!(play_time(59), "59 s");
        assert_eq!(play_time(60), "1 min");
        assert_eq!(play_time(90), "1.5 min");
        assert_eq!(play_time(7200), "2 hr");
    }

    #[test]
    fn a_decimal_drops_a_trailing_zero_but_keeps_a_tenth() {
        assert_eq!(decimal(2.0), "2");
        assert_eq!(decimal(2.04), "2");
        assert_eq!(decimal(2.05), "2.1");
    }

    #[test]
    fn an_unplayed_instance_reads_as_never_played() {
        assert_eq!(last_played(None), "Never played");
    }
}
