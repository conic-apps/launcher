// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! As a projection: the current instance's
//! targets become the two row lists the panel draws, and the support decides
//! which tab is on show.
//!
//! [`load`] is the read, and who calls it and when is the game screen's to
//! decide. The mapping — [`QuickJoin::project`] — is pure, and the
//! tests come with it.
//!
//! What the controller still owes, recorded so the port does not rediscover it:
//!
//! * **The read is spawned.** `load` awaits `instance.toml` and the two
//!   directories, so the panel shows `loading` until the `Task` that runs it
//!   reports back with the instance id it was asked about — a late view of an
//!   instance that is no longer current is dropped, not applied.
//! * **The icon decode is in the projection.** A world's and a server's icon are
//!   `data:image/png;base64,` payloads already in memory, so [`icon_handle`]
//!   decodes without a thread hop; an `image::Handle` carries its bytes.
//! * **The tab is the screen's.** The tab survives an apply of the same instance
//!   and resets on a new one; [`mode_after`] keeps that rule as a value the caller
//!   feeds the previous `GameData.quick_join_kind` into.
//! * The cache invalidation points (`invalidate` after a launch returns,
//!   `forget_all` after the listing is re-read) are the screen's reload hook.

// The game screen does not ask for this projection yet: its builder is the next
// step. The allow goes with it.
#![allow(dead_code)]

use std::str::FromStr;

use chrono::{DateTime, Datelike, Local, TimeZone};
use content::saves::{LevelSummary, get_all_levels, get_save_icon, summarize_level};
use content::servers::{ServerEntry, read_server_list};
use instance::Instance;
use storage::LOCATIONS;
use version::{QuickJoinSupport, Version, resolve_version};

use crate::i18n::Lang;
use crate::screens::game::QuickJoinData;
use crate::screens::game::quick_join::{Kind, Support};

/// The panel is a shortcut, not a second content browser: a long list belongs in
/// the saves overlay. The cap also bounds the icon reads.
const MAX_WORLDS: usize = 8;
const MAX_SERVERS: usize = 12;

/// A world the panel can start into.
pub(crate) struct WorldItem {
    pub folder: String,
    pub name: String,
    pub version: Option<String>,
    /// `level.dat`'s `LastPlayed`, in milliseconds.
    pub last_played: Option<u64>,
    /// A `data:image/png;base64,` URL, when the world has an icon.
    pub icon: Option<String>,
}

/// A server the panel can start into.
pub(crate) struct ServerItem {
    pub name: String,
    /// The address exactly as stored, which is also what the quick-play argument
    /// takes.
    pub raw_address: String,
    pub icon: Option<String>,
}

pub(crate) struct QuickJoinView {
    pub support: QuickJoinSupport,
    pub worlds: Vec<WorldItem>,
    pub servers: Vec<ServerItem>,
}

/// Reads the panel's data for one instance.
///
/// A version whose JSON cannot be read is reported as unsupported rather than
/// guessed at: the panel then shows its placeholder and the launch refuses a
/// target it cannot turn into arguments.
pub(crate) async fn load(instance: &Instance) -> QuickJoinView {
    let support = instance_support(instance);
    let worlds = match support {
        QuickJoinSupport::WorldsAndServers => load_worlds(instance).await,
        QuickJoinSupport::Unsupported | QuickJoinSupport::ServersOnly => Vec::new(),
    };
    let servers = match support {
        QuickJoinSupport::Unsupported => Vec::new(),
        QuickJoinSupport::ServersOnly | QuickJoinSupport::WorldsAndServers => {
            load_servers(instance)
        }
    };
    log::debug!(
        "quick join for '{}': {:?}, {} world(s), {} server(s)",
        instance.id,
        support,
        worlds.len(),
        servers.len()
    );
    QuickJoinView {
        support,
        worlds,
        servers,
    }
}

fn instance_support(instance: &Instance) -> QuickJoinSupport {
    let version_id = &instance.config.runtime.minecraft;
    let path = LOCATIONS.minecraft.get_version_json(version_id);
    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(error) => {
            log::debug!(
                "could not read {} to decide quick join support: {error}",
                path.display()
            );
            return QuickJoinSupport::Unsupported;
        }
    };
    let version = match Version::from_str(&raw) {
        Ok(version) => version,
        Err(error) => {
            log::warn!("{} is not a version json: {error}", path.display());
            return QuickJoinSupport::Unsupported;
        }
    };
    match resolve_version(&version, &LOCATIONS.minecraft, &[]) {
        Ok(resolved) => resolved.quick_join,
        Err(error) => {
            log::warn!("could not resolve {version_id} to decide quick join support: {error}");
            QuickJoinSupport::Unsupported
        }
    }
}

async fn load_worlds(instance: &Instance) -> Vec<WorldItem> {
    let levels = match get_all_levels(&instance.id) {
        Ok(levels) => levels,
        Err(error) => {
            log::warn!(
                "could not read the saves of '{}' for quick join: {error}",
                instance.id
            );
            return Vec::new();
        }
    };
    let mut worlds: Vec<(String, LevelSummary)> = levels
        .into_iter()
        .map(|(folder, root)| (folder, summarize_level(&root)))
        .collect();
    worlds.sort_by(|(left_folder, left), (right_folder, right)| {
        right
            .last_played
            .unwrap_or(0)
            .cmp(&left.last_played.unwrap_or(0))
            .then_with(|| left_folder.cmp(right_folder))
    });
    worlds.truncate(MAX_WORLDS);

    let mut items = Vec::with_capacity(worlds.len());
    for (folder, level) in worlds {
        let icon = get_save_icon(&instance.id, &folder).await.ok();
        items.push(WorldItem {
            name: level.name.unwrap_or_else(|| folder.clone()),
            folder,
            version: level.version,
            last_played: level.last_played,
            icon,
        });
    }
    items
}

fn load_servers(instance: &Instance) -> Vec<ServerItem> {
    let servers = match read_server_list(&instance.id) {
        Ok(servers) => servers,
        Err(error) => {
            log::warn!(
                "could not read the server list of '{}' for quick join: {error}",
                instance.id
            );
            return Vec::new();
        }
    };
    servers
        .into_iter()
        .take(MAX_SERVERS)
        .map(server_item)
        .collect()
}

fn server_item(server: ServerEntry) -> ServerItem {
    ServerItem {
        name: server.name,
        raw_address: server.raw_address,
        icon: server.icon,
    }
}

/// The whole panel's data: what the support allows, which tab is on show, and the
/// rows of both lists.
#[derive(Debug, Clone)]
pub(crate) struct QuickJoin {
    /// `quick-join-support`: which tabs exist at all.
    pub support: Support,
    /// `quick-join-mode`: the tab on show.
    pub mode: Kind,
    /// Whether the read is still in flight.
    pub loading: bool,
    /// The worlds, newest `LastPlayed` first.
    pub worlds: Vec<QuickJoinData>,
    /// The servers, in `servers.dat` order.
    pub servers: Vec<QuickJoinData>,
}

impl QuickJoin {
    /// The panel with nothing to join and nothing to read, which is what "no
    /// current instance" shows.
    pub(crate) fn idle() -> Self {
        Self {
            support: Support::Unsupported,
            mode: Kind::World,
            loading: false,
            worlds: Vec::new(),
            servers: Vec::new(),
        }
    }

    /// The panel the read produced. `now` dates the worlds' `LastPlayed`, which is
    /// formatted against it.
    pub(crate) fn project(view: &QuickJoinView, catalog: Lang, now: DateTime<Local>) -> Self {
        Self {
            support: support(view.support),
            mode: mode_after(support(view.support), Kind::World, true),
            loading: false,
            worlds: view
                .worlds
                .iter()
                .map(|world| world_row(world, catalog, now))
                .collect(),
            servers: view.servers.iter().map(server_row).collect(),
        }
    }

    /// The rows of one tab, for a click that reports `(kind, index)`.
    pub(crate) fn list(&self, kind: Kind) -> &[QuickJoinData] {
        match kind {
            Kind::World => &self.worlds,
            Kind::Server => &self.servers,
        }
    }

    /// Writes the panel into the screen's data, including the support the tabs
    /// read.
    pub(crate) fn apply(&self, data: &mut crate::screens::game::GameData) {
        data.worlds.clone_from(&self.worlds);
        data.servers.clone_from(&self.servers);
        data.quick_join_loading = self.loading;
        data.quick_join_kind = self.mode;
        data.quick_join_support = self.support;
    }
}

/// `quick-join-support` as the version's capability allows it.
fn support(support: QuickJoinSupport) -> Support {
    match support {
        QuickJoinSupport::WorldsAndServers => Support::Both,
        QuickJoinSupport::ServersOnly => Support::Servers,
        QuickJoinSupport::Unsupported => Support::Unsupported,
    }
}

/// `quick-join-mode` after an apply.
///
/// A server-only version has nothing to toggle to and an unsupported one shows no
/// toggle at all, so both are fixed. A version with both keeps the tab the player
/// picked, but only for the instance they picked it on: `instance_changed` resets
/// to worlds.
pub(crate) fn mode_after(support: Support, previous: Kind, instance_changed: bool) -> Kind {
    match support {
        Support::Servers => Kind::Server,
        Support::Unsupported => Kind::World,
        Support::Both => {
            if instance_changed {
                Kind::World
            } else {
                previous
            }
        }
    }
}

fn world_row(world: &WorldItem, catalog: Lang, now: DateTime<Local>) -> QuickJoinData {
    QuickJoinData {
        name: world.name.clone(),
        description: world.version.clone().unwrap_or_default(),
        icon: icon_handle(world.icon.as_deref()),
        last_played: last_played(catalog, world.last_played, now),
    }
}

fn server_row(server: &ServerItem) -> QuickJoinData {
    QuickJoinData {
        name: server.name.clone(),
        description: server.raw_address.clone(),
        icon: icon_handle(server.icon.as_deref()),
        // A server keeps no timestamp of its own; the panel draws the address on
        // both lines instead.
        last_played: String::new(),
    }
}

/// A `data:image/png;base64,` icon as an image handle, or `None` when there is no
/// icon or the payload is not base64.
fn icon_handle(url: Option<&str>) -> Option<iced::widget::image::Handle> {
    let data = url?.strip_prefix("data:")?;
    let (meta, payload) = data.split_once(',')?;
    if !meta.contains("base64") {
        return None;
    }
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(payload.trim())
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(payload.trim()))
        .ok()?;
    Some(iced::widget::image::Handle::from_bytes(bytes))
}

/// `GameTime.last-played`, over the parts [`relative_time`] produced.
fn last_played(catalog: Lang, timestamp: Option<u64>, now: DateTime<Local>) -> String {
    match relative_time(timestamp, now) {
        ("just-now", ..) => crate::i18n::game::game_time::just_now_in(catalog).to_string(),
        ("hours-ago", 1, ..) => crate::i18n::game::game_time::n_1_hour_ago_in(catalog).to_string(),
        ("hours-ago", hours, ..) => crate::i18n::fill(
            crate::i18n::game::game_time::hours_ago_in(catalog),
            &[&hours],
        ),
        ("yesterday", ..) => crate::i18n::game::game_time::yesterday_in(catalog).to_string(),
        ("month-day", _, month, day, _) => crate::i18n::fill(
            crate::i18n::game::game_time::month_day_in(catalog),
            &[&month, &day],
        ),
        ("year-month-day", _, month, day, year) => crate::i18n::fill(
            crate::i18n::game::game_time::month_day_year_in(catalog),
            &[&month, &day, &year],
        ),
        _ => crate::i18n::game::game_time::never_played_in(catalog).to_string(),
    }
}

/// A world's `LastPlayed` as the parts `GameTime.last-played` formats. The game
/// stores it in milliseconds.
///
/// `overlays/content/controller.rs` has the same projection for a save card; the
/// two are deliberately separate copies, and one shared helper is a later cleanup,
/// not a prerequisite.
fn relative_time(
    timestamp: Option<u64>,
    now: DateTime<Local>,
) -> (&'static str, i32, i32, i32, i32) {
    let Some(date) =
        timestamp.and_then(|timestamp| Local.timestamp_millis_opt(timestamp as i64).single())
    else {
        return ("never", 0, 0, 0, 0);
    };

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
    use super::{QuickJoin, icon_handle, last_played, mode_after, relative_time};
    use super::{QuickJoinView, ServerItem, WorldItem};
    use crate::i18n::Lang;
    use crate::screens::game::quick_join::{Kind, Support};
    use chrono::{Local, TimeZone};
    use version::QuickJoinSupport;

    fn catalog() -> Lang {
        Lang::EnUs
    }

    fn now() -> chrono::DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 3, 14, 12, 0, 0)
            .single()
            .expect("a valid local time")
    }

    fn world(folder: &str, version: Option<&str>, last_played: Option<u64>) -> WorldItem {
        WorldItem {
            folder: folder.to_string(),
            name: folder.to_uppercase(),
            version: version.map(str::to_string),
            last_played,
            icon: None,
        }
    }

    fn server(name: &str, address: &str) -> ServerItem {
        ServerItem {
            name: name.to_string(),
            raw_address: address.to_string(),
            icon: None,
        }
    }

    fn view(
        support: QuickJoinSupport,
        worlds: Vec<WorldItem>,
        servers: Vec<ServerItem>,
    ) -> QuickJoinView {
        QuickJoinView {
            support,
            worlds,
            servers,
        }
    }

    #[test]
    fn a_world_row_shows_its_version_and_when_it_was_last_played() {
        let yesterday = (now() - chrono::Duration::hours(30)).timestamp_millis() as u64;
        let panel = QuickJoin::project(
            &view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("alpha", Some("1.20.1"), Some(yesterday))],
                Vec::new(),
            ),
            catalog(),
            now(),
        );

        let row = &panel.worlds[0];
        assert_eq!(row.name, "ALPHA");
        assert_eq!(row.description, "1.20.1");
        assert_eq!(row.last_played, "Yesterday");
        assert!(row.icon.is_none());
    }

    #[test]
    fn a_world_with_no_version_keeps_an_empty_description() {
        let panel = QuickJoin::project(
            &view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("beta", None, None)],
                Vec::new(),
            ),
            catalog(),
            now(),
        );

        assert_eq!(panel.worlds[0].description, "");
        assert_eq!(panel.worlds[0].last_played, "Never played");
    }

    #[test]
    fn a_server_row_puts_the_address_on_both_lines() {
        let panel = QuickJoin::project(
            &view(
                QuickJoinSupport::ServersOnly,
                Vec::new(),
                vec![server("Friends", "play.example.net:25565")],
            ),
            catalog(),
            now(),
        );

        let row = &panel.servers[0];
        assert_eq!(row.name, "Friends");
        assert_eq!(row.description, "play.example.net:25565");
        assert_eq!(row.last_played, "");
    }

    #[test]
    fn the_support_picks_the_tab_a_new_instance_opens_on() {
        let both = QuickJoin::project(
            &view(QuickJoinSupport::WorldsAndServers, Vec::new(), Vec::new()),
            catalog(),
            now(),
        );
        let servers = QuickJoin::project(
            &view(QuickJoinSupport::ServersOnly, Vec::new(), Vec::new()),
            catalog(),
            now(),
        );
        let unsupported = QuickJoin::project(
            &view(QuickJoinSupport::Unsupported, Vec::new(), Vec::new()),
            catalog(),
            now(),
        );

        assert_eq!(both.support, Support::Both);
        assert_eq!(both.mode, Kind::World);
        assert_eq!(servers.mode, Kind::Server);
        assert_eq!(unsupported.mode, Kind::World);
        assert_eq!(unsupported.support, Support::Unsupported);
    }

    #[test]
    fn a_tab_the_player_picked_survives_the_same_instance_only() {
        assert_eq!(mode_after(Support::Both, Kind::Server, false), Kind::Server);
        assert_eq!(mode_after(Support::Both, Kind::Server, true), Kind::World);
        // Neither of the other two has a tab to keep.
        assert_eq!(
            mode_after(Support::Servers, Kind::World, false),
            Kind::Server
        );
        assert_eq!(
            mode_after(Support::Unsupported, Kind::Server, false),
            Kind::World
        );
    }

    #[test]
    fn an_idle_panel_lists_nothing_and_is_not_loading() {
        let panel = QuickJoin::idle();

        assert_eq!(panel.support, Support::Unsupported);
        assert!(!panel.loading);
        assert!(panel.list(Kind::World).is_empty());
        assert!(panel.list(Kind::Server).is_empty());
    }

    #[test]
    fn the_apply_writes_both_lists_the_loading_bit_and_the_tab() {
        let mut panel = QuickJoin::project(
            &view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("alpha", None, None)],
                vec![server("Friends", "play.example.net")],
            ),
            catalog(),
            now(),
        );
        panel.loading = true;
        panel.mode = Kind::Server;

        let mut data = crate::screens::game::GameData::default();
        panel.apply(&mut data);

        assert_eq!(data.worlds.len(), 1);
        assert_eq!(data.servers.len(), 1);
        assert!(data.quick_join_loading);
        assert_eq!(data.quick_join_kind, Kind::Server);
    }

    #[test]
    fn a_data_url_icon_decodes_and_anything_else_does_not() {
        assert!(icon_handle(None).is_none());
        assert!(icon_handle(Some("https://example.net/icon.png")).is_none());
        assert!(icon_handle(Some("data:text/plain;base64,AAAA")).is_some());
    }

    #[test]
    fn the_last_played_wording_follows_the_timestamp() {
        let catalog = catalog();
        let now = now();
        let hours = |count: i64| (now - chrono::Duration::hours(count)).timestamp_millis() as u64;

        assert_eq!(last_played(catalog, None, now), "Never played");
        assert_eq!(last_played(catalog, Some(hours(0)), now), "Just now");
        assert_eq!(last_played(catalog, Some(hours(1)), now), "1 hour ago");
        assert_eq!(last_played(catalog, Some(hours(3)), now), "3 hours ago");
        assert_eq!(last_played(catalog, Some(hours(30)), now), "Yesterday");
    }

    #[test]
    fn a_midnight_boundary_is_yesterday_by_date_not_by_elapsed_hours() {
        let late = Local
            .with_ymd_and_hms(2026, 3, 14, 0, 30, 0)
            .single()
            .expect("a valid local time");
        let earlier = Local
            .with_ymd_and_hms(2026, 3, 13, 23, 30, 0)
            .single()
            .expect("a valid local time");

        assert_eq!(
            relative_time(Some(earlier.timestamp_millis() as u64), late).0,
            "yesterday"
        );
    }
}
