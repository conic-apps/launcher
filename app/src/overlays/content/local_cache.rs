// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! On-disk parsing, TTL cache, instance runtime lookup, and file-manager reveal
//! helpers for local saves, mods, and resource packs.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use content::mods::ResolvedMod;
use content::resourcepack::Resourcepack;
use content::saves::LevelSummary;
use iced::Task;

use super::controller::{Message, Parsed};
use super::projection::Grid;

const CACHE_TTL: Duration = Duration::from_secs(60);

/// One list, parsed and timestamped.
struct Cached<T> {
    data: Arc<Vec<T>>,
    at: Instant,
}

/// One instance's three lists. A kind is `None` until it has been parsed once,
/// which is what tells "nothing loaded yet" from "parsed, and there is none".
#[derive(Default)]
struct InstanceContent {
    saves: Option<Cached<(String, LevelSummary)>>,
    mods: Option<Cached<ResolvedMod>>,
    resourcepacks: Option<Cached<Resourcepack>>,
}

impl InstanceContent {
    fn parsed_at(&self, grid: Grid) -> Option<Instant> {
        match grid {
            Grid::Saves => self.saves.as_ref().map(|cached| cached.at),
            Grid::LocalMods => self.mods.as_ref().map(|cached| cached.at),
            Grid::LocalResourcePacks => self.resourcepacks.as_ref().map(|cached| cached.at),
            Grid::Remote => None,
        }
    }
}

/// The parsed lists, by instance, with the bookkeeping that keeps a parse from
/// landing out of order.
#[derive(Default)]
pub(crate) struct LocalCache {
    instances: HashMap<String, InstanceContent>,
    /// How many parses of each kind are running; a panel's spinner is true while
    /// its own kind is out.
    inflight: HashMap<(String, Grid), usize>,
    /// The parse number handed to each started parse. A result whose number has
    /// been overtaken is dropped rather than filed, which is what stops a re-parse
    /// started after an install from losing to the parse already running.
    seq: HashMap<(String, Grid), u64>,
}

impl LocalCache {
    pub(crate) fn saves(&self, instance: &str) -> Option<Arc<Vec<(String, LevelSummary)>>> {
        self.instances
            .get(instance)
            .and_then(|entry| entry.saves.as_ref())
            .map(|cached| Arc::clone(&cached.data))
    }

    pub(crate) fn save_entry(&self, instance: &str, folder: &str) -> Option<(&str, &LevelSummary)> {
        let cached = self.instances.get(instance)?.saves.as_ref()?;
        cached
            .data
            .iter()
            .find(|(name, _)| name == folder)
            .map(|(name, summary)| (name.as_str(), summary))
    }

    /// The instance's mods, jar-in-jar ones already filtered out — the store
    /// decides what a mod is, so no panel has to repeat the rule.
    pub(crate) fn mods(&self, instance: &str) -> Option<Arc<Vec<ResolvedMod>>> {
        self.instances
            .get(instance)
            .and_then(|entry| entry.mods.as_ref())
            .map(|cached| Arc::clone(&cached.data))
    }

    pub(crate) fn resourcepacks(&self, instance: &str) -> Option<Arc<Vec<Resourcepack>>> {
        self.instances
            .get(instance)
            .and_then(|entry| entry.resourcepacks.as_ref())
            .map(|cached| Arc::clone(&cached.data))
    }

    /// Whether the cache still answers for this kind without going to the disk.
    /// This is the only place [`CACHE_TTL`] is read, which is what lets the
    /// accessors hand out a stale list rather than nothing.
    pub(crate) fn fresh(&self, instance: &str, grid: Grid) -> bool {
        self.instances
            .get(instance)
            .and_then(|entry| entry.parsed_at(grid))
            .is_some_and(|at| at.elapsed() < CACHE_TTL)
    }

    pub(crate) fn parsing(&self, instance: &str, grid: Grid) -> bool {
        self.inflight
            .get(&(instance.to_string(), grid))
            .is_some_and(|count| *count > 0)
    }

    pub(crate) fn begin_parse(&mut self, instance: &str, grid: Grid) -> u64 {
        let key = (instance.to_string(), grid);
        let next = self.seq.entry(key.clone()).or_default();
        *next += 1;
        let seq = *next;
        *self.inflight.entry(key).or_default() += 1;
        seq
    }

    pub(crate) fn forget(&mut self, instance: &str, grid: Grid) {
        let Some(entry) = self.instances.get_mut(instance) else {
            return;
        };
        match grid {
            Grid::Saves => entry.saves = None,
            Grid::LocalMods => entry.mods = None,
            Grid::LocalResourcePacks => entry.resourcepacks = None,
            Grid::Remote => {}
        }
    }

    pub(crate) fn clear(&mut self) {
        self.instances.clear();
    }

    pub(crate) fn file_parsed(&mut self, instance: &str, parsed: Parsed) {
        let entry = self.instances.entry(instance.to_string()).or_default();
        let at = Instant::now();
        match parsed {
            Parsed::Saves(mut data) => {
                // By folder, so the panel's list is in a stable order.
                data.sort_by(|(left, _), (right, _)| left.cmp(right));
                entry.saves = Some(Cached {
                    data: Arc::new(data),
                    at,
                });
            }
            Parsed::Mods(data) => {
                entry.mods = Some(Cached {
                    data: Arc::new(data),
                    at,
                });
            }
            Parsed::ResourcePacks(data) => {
                entry.resourcepacks = Some(Cached {
                    data: Arc::new(data),
                    at,
                });
            }
        }
    }

    /// Files `parsed` and reports back whether it was still the newest one. A parse
    /// that has been overtaken is dropped: the one that replaced it read the folder
    /// later, so it is the one that saw what is actually on disk.
    pub(crate) fn land(&mut self, instance: &str, grid: Grid, seq: u64) -> bool {
        let key = (instance.to_string(), grid);
        let current = self.seq.get(&key).copied();
        if let Some(count) = self.inflight.get_mut(&key) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.inflight.remove(&key);
            }
        }
        current == Some(seq)
    }
}

/// Reads one kind off the disk. Everything that can block does.
pub(crate) async fn parse(instance: &str, grid: Grid) -> Parsed {
    match grid {
        // Gzip and NBT parsing is blocking, so it runs on the blocking pool.
        Grid::Saves => {
            let levels = crate::support::runtime::spawn_blocking({
                let instance = instance.to_string();
                move || {
                    content::saves::get_all_levels(&instance).map(|levels| {
                        levels
                            .into_iter()
                            .map(|(folder, root)| (folder, content::saves::summarize_level(&root)))
                            .collect::<Vec<_>>()
                    })
                }
            })
            .await
            // The aborted-or-panicked task and the failed read carry different
            // error types, so they are logged separately rather than chained.
            .map(|result| {
                result.unwrap_or_else(|error| {
                    log::warn!("The saves of {instance} could not be read: {error}");
                    Vec::new()
                })
            })
            .unwrap_or_else(|error| {
                log::warn!("Reading the saves of {instance} did not run: {error}");
                Vec::new()
            });
            Parsed::Saves(levels)
        }
        // Jar-in-jar mods are hidden here rather than in each projection: they are
        // one entry inside another mod's jar, not a file of their own.
        Grid::LocalMods => Parsed::Mods(
            content::remote::mods::parse_mods(instance)
                .await
                .into_iter()
                .filter(|mod_info| !mod_info.embedded)
                .collect(),
        ),
        Grid::LocalResourcePacks => Parsed::ResourcePacks(
            content::remote::resourcepacks::parse_resourcepacks(instance).await,
        ),
        // Not a local list; nothing ever asks.
        Grid::Remote => Parsed::Mods(Vec::new()),
    }
}

/// Reads `instance.toml` on the runtime, since the remote lists are seeded from
/// it. An instance that cannot be read seeds nothing.
async fn instance_runtime(instance: &str) -> instance::InstanceRuntime {
    instance::get_instance_by_id(instance)
        .await
        .map(|instance| instance.config.runtime)
        .unwrap_or_default()
}

/// The runtime read one source switch is waiting for.
pub(crate) fn read_runtime(generation: u64, instance: &str) -> Task<Message> {
    let instance = instance.to_string();
    Task::perform(
        async move { instance_runtime(&instance).await },
        move |runtime| Message::Runtime {
            generation,
            runtime,
        },
    )
}

/// Opens the file manager with `path` selected. Launching the file is not a
/// substitute, so this is not `open`'s job.
///
/// The three platform arms, until a shared OS-integration module exists. Linux
/// falls back to the parent directory on desktops without
/// `org.freedesktop.FileManager1`.
pub(crate) fn reveal_in_dir(path: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", path])
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{path}"))
            .spawn()
            .map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let uri = format!("file://{}", path.replace(' ', "%20"));
        let shown = std::process::Command::new("dbus-send")
            .args([
                "--session",
                "--dest=org.freedesktop.FileManager1",
                "--type=method_call",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
            ])
            .arg(format!("array:string:{uri}"))
            .arg("string:")
            .spawn()
            .map(|_| ());
        if shown.is_ok() {
            return shown;
        }
        let parent = std::path::Path::new(path)
            .parent()
            .map(|parent| parent.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        open::that_detached(parent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parse_that_has_been_overtaken_never_lands() {
        let mut cache = LocalCache::default();
        *cache.seq.entry(("i".into(), Grid::Saves)).or_default() = 2;
        *cache.inflight.entry(("i".into(), Grid::Saves)).or_default() = 2;

        assert!(!cache.land("i", Grid::Saves, 1));
        assert!(cache.parsing("i", Grid::Saves));
        assert!(cache.land("i", Grid::Saves, 2));
        assert!(!cache.parsing("i", Grid::Saves));
    }

    #[test]
    fn a_parsed_list_is_served_until_it_is_forgotten() {
        let mut cache = LocalCache::default();
        assert!(cache.saves("i").is_none());

        cache.file_parsed(
            "i",
            Parsed::Saves(vec![("world".into(), LevelSummary::default())]),
        );

        assert_eq!(cache.saves("i").map(|levels| levels.len()), Some(1));
        assert!(cache.fresh("i", Grid::Saves));

        cache.forget("i", Grid::Saves);
        assert!(cache.saves("i").is_none());
    }
}
