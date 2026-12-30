// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The current instance's quick-join targets as the two row lists the panel
//! draws; the version's support decides which tab is on show.
//!
//! [`load`] reads the instance, its worlds and servers, and decodes their icons
//! off the UI thread. [`QuickJoinCache`] keeps per-instance reads for
//! [`CACHE_TTL`] and tracks in-flight generations so stale reads are dropped.
//! [`QuickJoin::project`] is pure.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, Local, TimeZone};
use content::saves::{LevelSummary, get_all_levels, get_save_icon, summarize_level};
use content::servers::{ServerEntry, read_server_list};
use iced::widget::image::Handle;
use instance::Instance;
use storage::LOCATIONS;
use version::{QuickJoinSupport, Version, resolve_version};

use crate::screens::game::quick_join::{Kind, Support};
use crate::screens::game::{QuickJoinData, RelativeTime};

/// The panel is a shortcut, not a second content browser: a long list belongs in
/// the saves overlay. The cap also bounds the icon reads.
const MAX_WORLDS: usize = 8;
const MAX_SERVERS: usize = 12;

/// A floor on how often the panel re-reads an instance's files. Instance
/// reloads, save deletions, and game exits invalidate the cache explicitly so
/// writes on disk do not wait this out.
pub(crate) const CACHE_TTL: Duration = Duration::from_secs(60);

/// A world the panel can start into.
pub(crate) struct WorldItem {
    pub folder: String,
    pub name: String,
    pub version: Option<String>,
    /// `level.dat`'s `LastPlayed`, in milliseconds.
    pub last_played: Option<u64>,
    pub icon: Option<Handle>,
}

/// A server the panel can start into.
pub(crate) struct ServerItem {
    pub name: String,
    /// The address exactly as stored, which is also what the quick-play argument
    /// takes.
    pub raw_address: String,
    pub icon: Option<Handle>,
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
        let icon = get_save_icon(&instance.id, &folder)
            .await
            .ok()
            .and_then(|url| icon_handle(Some(&url)));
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
        icon: icon_handle(server.icon.as_deref()),
    }
}

/// The whole panel's data: what the support allows, which tab is on show, and the
/// rows of both lists.
#[derive(Debug, Clone)]
pub(crate) struct QuickJoin {
    pub support: Support,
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
    /// formatted against it; `previous_mode` and `instance_changed` pick the tab.
    pub(crate) fn project(
        view: &QuickJoinView,
        now: DateTime<Local>,
        previous_mode: Kind,
        instance_changed: bool,
    ) -> Self {
        let support = support(view.support);
        Self {
            support,
            mode: mode_after(support, previous_mode, instance_changed),
            loading: false,
            worlds: view
                .worlds
                .iter()
                .map(|world| world_row(world, now))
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

struct CachedView {
    view: Arc<QuickJoinView>,
    at: Instant,
}

/// Whether [`QuickJoinCache::ensure`] satisfied the panel from memory or needs
/// an async disk read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ensure {
    /// Already projected, satisfied from cache, or waiting on an in-flight read.
    Ready,
    /// Caller should spawn [`load`] and report the result with this generation.
    Load(u64),
}

/// Per-instance cache and in-flight coordinator for the quick-join panel.
pub(crate) struct QuickJoinCache {
    panel: QuickJoin,
    /// The instance the panel is currently showing or loading for.
    current_for: Option<String>,
    /// The instance whose view was last projected into `panel`, so refreshes of
    /// the same instance preserve the player's chosen tab.
    applied: Option<String>,
    cache: HashMap<String, CachedView>,
    /// Active reads keyed by instance id; an invalidated or superseded read's
    /// generation no longer matches and is dropped on arrival.
    inflight: HashMap<String, u64>,
    next_generation: u64,
}

impl QuickJoinCache {
    pub(crate) fn new() -> Self {
        Self {
            panel: QuickJoin::idle(),
            current_for: None,
            applied: None,
            cache: HashMap::new(),
            inflight: HashMap::new(),
            next_generation: 0,
        }
    }

    pub(crate) fn panel(&self) -> &QuickJoin {
        &self.panel
    }

    /// Ensures the panel matches `instance_id`, serving from cache when fresh or
    /// switching into the loading state and returning [`Ensure::Load`].
    pub(crate) fn ensure(&mut self, instance_id: Option<&str>) -> Ensure {
        self.ensure_at(instance_id, Instant::now(), Local::now())
    }

    fn ensure_at(
        &mut self,
        instance_id: Option<&str>,
        monotonic_now: Instant,
        wall_now: DateTime<Local>,
    ) -> Ensure {
        let Some(id) = instance_id else {
            self.current_for = None;
            self.applied = None;
            self.panel = QuickJoin::idle();
            return Ensure::Ready;
        };

        let cached = self
            .cache
            .get(id)
            .filter(|entry| monotonic_now.saturating_duration_since(entry.at) < CACHE_TTL)
            .map(|entry| Arc::clone(&entry.view));

        if let Some(view) = cached {
            if self.current_for.as_deref() == Some(id) && !self.panel.loading {
                return Ensure::Ready;
            }
            let instance_changed = self.applied.as_deref() != Some(id);
            self.panel = QuickJoin::project(&view, wall_now, self.panel.mode, instance_changed);
            self.applied = Some(id.to_owned());
            self.current_for = Some(id.to_owned());
            return Ensure::Ready;
        }

        self.current_for = Some(id.to_owned());
        self.panel.loading = true;
        self.panel.worlds.clear();
        self.panel.servers.clear();

        if self.inflight.contains_key(id) {
            return Ensure::Ready;
        }

        self.next_generation = self.next_generation.wrapping_add(1);
        let generation = self.next_generation;
        self.inflight.insert(id.to_owned(), generation);
        Ensure::Load(generation)
    }

    /// Files a completed async read, ignoring stale generations and projecting
    /// immediately when `id` is still the current instance.
    pub(crate) fn land(
        &mut self,
        id: &str,
        generation: u64,
        view: Arc<QuickJoinView>,
        current_id: Option<&str>,
    ) {
        self.land_at(
            id,
            generation,
            view,
            current_id,
            Instant::now(),
            Local::now(),
        );
    }

    fn land_at(
        &mut self,
        id: &str,
        generation: u64,
        view: Arc<QuickJoinView>,
        current_id: Option<&str>,
        monotonic_now: Instant,
        wall_now: DateTime<Local>,
    ) {
        if self.inflight.get(id).copied() != Some(generation) {
            return;
        }
        self.inflight.remove(id);
        self.cache.insert(
            id.to_owned(),
            CachedView {
                view: Arc::clone(&view),
                at: monotonic_now,
            },
        );

        if current_id != Some(id) {
            return;
        }

        let instance_changed = self.applied.as_deref() != Some(id);
        self.panel = QuickJoin::project(&view, wall_now, self.panel.mode, instance_changed);
        self.applied = Some(id.to_owned());
        self.current_for = Some(id.to_owned());
    }

    /// Switches the active tab when the current version's support allows it.
    pub(crate) fn select_tab(&mut self, kind: Kind) {
        self.panel.mode = mode_after(self.panel.support, kind, false);
    }

    /// Re-projects the active cached view without disk I/O (e.g. after a
    /// language change updates the localized relative-time wording).
    pub(crate) fn reproject(&mut self, current_id: Option<&str>) {
        self.reproject_at(current_id, Local::now());
    }

    fn reproject_at(&mut self, current_id: Option<&str>, wall_now: DateTime<Local>) {
        let Some(id) = current_id else {
            return;
        };
        if self.panel.loading || self.applied.as_deref() != Some(id) {
            return;
        }
        let Some(cached) = self.cache.get(id) else {
            return;
        };
        self.panel = QuickJoin::project(&cached.view, wall_now, self.panel.mode, false);
    }

    /// Drops one instance's cached and in-flight entries so the next `ensure`
    /// re-reads it from disk.
    pub(crate) fn invalidate(&mut self, instance_id: &str) {
        self.cache.remove(instance_id);
        self.inflight.remove(instance_id);
        if self.current_for.as_deref() == Some(instance_id) {
            self.current_for = None;
        }
    }

    /// Drops every cached and in-flight entry after an instance list reload.
    pub(crate) fn forget_all(&mut self) {
        self.cache.clear();
        self.inflight.clear();
        self.current_for = None;
    }
}

/// The version's quick-join capability as the panel's support.
fn support(support: QuickJoinSupport) -> Support {
    match support {
        QuickJoinSupport::WorldsAndServers => Support::Both,
        QuickJoinSupport::ServersOnly => Support::Servers,
        QuickJoinSupport::Unsupported => Support::Unsupported,
    }
}

/// The tab to show after an apply.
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

fn world_row(world: &WorldItem, now: DateTime<Local>) -> QuickJoinData {
    QuickJoinData {
        id: world.folder.clone(),
        name: world.name.clone(),
        description: world.version.clone().unwrap_or_default(),
        icon: world.icon.clone(),
        last_played: last_played(world.last_played, now),
    }
}

fn server_row(server: &ServerItem) -> QuickJoinData {
    QuickJoinData {
        id: server.raw_address.clone(),
        name: server.name.clone(),
        description: server.raw_address.clone(),
        icon: server.icon.clone(),
        // A server keeps no timestamp of its own; the row omits it.
        last_played: String::new(),
    }
}

/// Decodes a `data:image/...;base64,` icon into an RGBA image handle, returning
/// `None` when the payload is absent, not base64, or not a valid image so the
/// row falls back to its glyph instead of drawing blank.
fn icon_handle(url: Option<&str>) -> Option<Handle> {
    let data = url?.strip_prefix("data:")?;
    let (meta, payload) = data.split_once(',')?;
    if !meta.contains("base64") {
        return None;
    }
    let cleaned: String = payload
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&cleaned)
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(&cleaned))
        .ok()?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = decoded.dimensions();
    Some(Handle::from_rgba(width, height, decoded.into_raw()))
}

/// The localized last-played line.
fn last_played(timestamp: Option<u64>, now: DateTime<Local>) -> String {
    match relative_time(timestamp, now) {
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

/// Classifies a world's `LastPlayed` timestamp, stored in milliseconds.
fn relative_time(timestamp: Option<u64>, now: DateTime<Local>) -> RelativeTime {
    let Some(date) =
        timestamp.and_then(|timestamp| Local.timestamp_millis_opt(timestamp as i64).single())
    else {
        return RelativeTime::Never;
    };

    if date.date_naive() == now.date_naive() {
        let hours = (now - date).num_hours().max(0);
        if hours < 1 {
            return RelativeTime::JustNow;
        }
        return RelativeTime::HoursAgo(hours as i32);
    }
    if date.date_naive() == now.date_naive() - chrono::Duration::days(1) {
        return RelativeTime::Yesterday;
    }
    if date.year() == now.year() {
        return RelativeTime::MonthDay {
            month: date.month() as i32,
            day: date.day() as i32,
        };
    }
    RelativeTime::YearMonthDay {
        month: date.month() as i32,
        day: date.day() as i32,
        year: date.year(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use super::{
        CACHE_TTL, Ensure, QuickJoin, QuickJoinCache, QuickJoinView, ServerItem, WorldItem,
        icon_handle, last_played, mode_after, relative_time,
    };
    use crate::screens::game::RelativeTime;
    use crate::screens::game::quick_join::{Kind, Support};
    use chrono::{Local, TimeZone};
    use version::QuickJoinSupport;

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
    fn a_world_row_keeps_its_folder_as_id_and_shows_version_and_last_played() {
        let yesterday = (now() - chrono::Duration::hours(30)).timestamp_millis() as u64;
        let panel = QuickJoin::project(
            &view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("alpha_dir", Some("1.20.1"), Some(yesterday))],
                Vec::new(),
            ),
            now(),
            Kind::World,
            true,
        );

        let row = &panel.worlds[0];
        assert_eq!(row.id, "alpha_dir");
        assert_eq!(row.name, "ALPHA_DIR");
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
            now(),
            Kind::World,
            true,
        );

        assert_eq!(panel.worlds[0].id, "beta");
        assert_eq!(panel.worlds[0].description, "");
        assert_eq!(panel.worlds[0].last_played, "Never played");
    }

    #[test]
    fn a_server_row_keeps_the_raw_address_as_id_and_description() {
        let panel = QuickJoin::project(
            &view(
                QuickJoinSupport::ServersOnly,
                Vec::new(),
                vec![server("Friends", "play.example.net:25565")],
            ),
            now(),
            Kind::World,
            true,
        );

        let row = &panel.servers[0];
        assert_eq!(row.id, "play.example.net:25565");
        assert_eq!(row.name, "Friends");
        assert_eq!(row.description, "play.example.net:25565");
        assert_eq!(row.last_played, "");
    }

    #[test]
    fn the_support_picks_the_tab_a_new_instance_opens_on() {
        let both = QuickJoin::project(
            &view(QuickJoinSupport::WorldsAndServers, Vec::new(), Vec::new()),
            now(),
            Kind::World,
            true,
        );
        let servers = QuickJoin::project(
            &view(QuickJoinSupport::ServersOnly, Vec::new(), Vec::new()),
            now(),
            Kind::World,
            true,
        );
        let unsupported = QuickJoin::project(
            &view(QuickJoinSupport::Unsupported, Vec::new(), Vec::new()),
            now(),
            Kind::World,
            true,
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
            now(),
            Kind::World,
            true,
        );
        panel.loading = true;
        panel.mode = Kind::Server;

        let mut data = crate::screens::game::GameData::default();
        panel.apply(&mut data);

        assert_eq!(data.worlds.len(), 1);
        assert_eq!(data.servers.len(), 1);
        assert!(data.quick_join_loading);
        assert_eq!(data.quick_join_kind, Kind::Server);
        assert_eq!(data.quick_join_support, Support::Both);
    }

    #[test]
    fn a_valid_png_data_url_decodes_and_invalid_inputs_return_none() {
        // 1x1 transparent PNG.
        const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
        let multiline = format!(
            "data:image/png;base64,{}\n{}",
            &PNG_1X1[..20],
            &PNG_1X1[20..]
        );

        assert!(icon_handle(None).is_none());
        assert!(icon_handle(Some("https://example.net/icon.png")).is_none());
        assert!(icon_handle(Some("data:image/png;base64,AAAA")).is_none());
        assert!(icon_handle(Some(&format!("data:image/png;base64,{PNG_1X1}"))).is_some());
        assert!(icon_handle(Some(&multiline)).is_some());
    }

    #[test]
    fn cache_sets_loading_dedups_inflight_and_serves_fresh_hits() {
        let mut cache = QuickJoinCache::new();
        let t0 = Instant::now();

        let Ensure::Load(gen1) = cache.ensure_at(Some("a"), t0, now()) else {
            panic!("expected cold load");
        };
        assert!(cache.panel().loading);
        assert_eq!(cache.ensure_at(Some("a"), t0, now()), Ensure::Ready);

        cache.land_at(
            "a",
            gen1,
            Arc::new(view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("w1", Some("1.21"), None)],
                vec![server("S1", "play.example.net")],
            )),
            Some("a"),
            t0,
            now(),
        );
        assert!(!cache.panel().loading);
        assert_eq!(cache.panel().worlds.len(), 1);
        assert_eq!(cache.panel().mode, Kind::World);

        cache.select_tab(Kind::Server);
        assert_eq!(cache.panel().mode, Kind::Server);

        // Switching to a cold instance B clears stale rows and enters loading.
        let Ensure::Load(gen2) = cache.ensure_at(Some("b"), t0, now()) else {
            panic!("expected load for b");
        };
        assert!(cache.panel().loading);
        assert!(cache.panel().worlds.is_empty());
        assert!(cache.panel().servers.is_empty());

        cache.land_at(
            "b",
            gen2,
            Arc::new(view(QuickJoinSupport::ServersOnly, Vec::new(), Vec::new())),
            Some("b"),
            t0,
            now(),
        );
        assert_eq!(cache.panel().support, Support::Servers);
        assert_eq!(cache.panel().mode, Kind::Server);

        // Switching back to A within TTL is a cache hit and resets tab to Worlds.
        assert_eq!(
            cache.ensure_at(Some("a"), t0 + Duration::from_secs(10), now()),
            Ensure::Ready
        );
        assert!(!cache.panel().loading);
        assert_eq!(cache.panel().worlds.len(), 1);
        assert_eq!(cache.panel().mode, Kind::World);

        // After TTL expires, A reloads.
        assert!(matches!(
            cache.ensure_at(Some("a"), t0 + CACHE_TTL + Duration::from_secs(1), now()),
            Ensure::Load(_)
        ));
    }

    #[test]
    fn invalidate_preserves_tab_on_same_instance_and_drops_stale_reads() {
        let mut cache = QuickJoinCache::new();
        let t0 = Instant::now();

        let Ensure::Load(gen1) = cache.ensure_at(Some("a"), t0, now()) else {
            panic!("expected load");
        };
        cache.land_at(
            "a",
            gen1,
            Arc::new(view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("w1", None, None)],
                Vec::new(),
            )),
            Some("a"),
            t0,
            now(),
        );
        cache.select_tab(Kind::Server);

        // Invalidate starts a fresh load while keeping `applied` on "a".
        cache.invalidate("a");
        let Ensure::Load(gen2) = cache.ensure_at(Some("a"), t0, now()) else {
            panic!("expected reload after invalidate");
        };
        // A late arrival from an older generation is dropped.
        cache.land_at(
            "a",
            gen1,
            Arc::new(view(QuickJoinSupport::Unsupported, Vec::new(), Vec::new())),
            Some("a"),
            t0,
            now(),
        );
        assert!(cache.panel().loading);

        // The current generation lands and preserves the Servers tab.
        cache.land_at(
            "a",
            gen2,
            Arc::new(view(
                QuickJoinSupport::WorldsAndServers,
                Vec::new(),
                Vec::new(),
            )),
            Some("a"),
            t0,
            now(),
        );
        assert!(!cache.panel().loading);
        assert_eq!(cache.panel().mode, Kind::Server);
    }

    #[test]
    fn forget_all_forces_reload_and_rejects_prior_inflight() {
        let mut cache = QuickJoinCache::new();
        let t0 = Instant::now();

        let Ensure::Load(gen1) = cache.ensure_at(Some("a"), t0, now()) else {
            panic!("expected load");
        };
        cache.forget_all();
        let Ensure::Load(gen2) = cache.ensure_at(Some("a"), t0, now()) else {
            panic!("expected fresh load after forget_all");
        };
        assert_ne!(gen1, gen2);

        cache.land_at(
            "a",
            gen1,
            Arc::new(view(QuickJoinSupport::Unsupported, Vec::new(), Vec::new())),
            Some("a"),
            t0,
            now(),
        );
        assert!(cache.panel().loading);

        cache.land_at(
            "a",
            gen2,
            Arc::new(view(
                QuickJoinSupport::WorldsAndServers,
                vec![world("fresh", None, None)],
                Vec::new(),
            )),
            Some("a"),
            t0,
            now(),
        );
        assert!(!cache.panel().loading);
        assert_eq!(cache.panel().worlds[0].id, "fresh");
    }

    #[test]
    fn the_last_played_wording_follows_the_timestamp() {
        let now = now();
        let hours = |count: i64| (now - chrono::Duration::hours(count)).timestamp_millis() as u64;

        assert_eq!(last_played(None, now), "Never played");
        assert_eq!(last_played(Some(hours(0)), now), "Just now");
        assert_eq!(last_played(Some(hours(1)), now), "1 hour ago");
        assert_eq!(last_played(Some(hours(3)), now), "3 hours ago");
        assert_eq!(last_played(Some(hours(30)), now), "Yesterday");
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
            relative_time(Some(earlier.timestamp_millis() as u64), late),
            RelativeTime::Yesterday
        );
    }
}
