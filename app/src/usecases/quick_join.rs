// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The quick-join panel's data: which targets the current instance can enter,
//! and the worlds and servers it offers.
//!
//! The capability is a property of the resolved version, not of the UI, so it
//! comes from the same resolver the launch arguments use. Worlds are read from
//! `saves/` and ordered by the game's own `LastPlayed`; servers keep the order of
//! `servers.dat`, which is the only order the game stores.

use std::str::FromStr;

use content::saves::{LevelSummary, get_all_levels, get_save_icon, summarize_level};
use content::servers::{ServerEntry, read_server_list};
use instance::Instance;
use storage::LOCATIONS;
use version::{QuickJoinSupport, Version, resolve_version};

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
    let support = support(instance);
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

fn support(instance: &Instance) -> QuickJoinSupport {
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
