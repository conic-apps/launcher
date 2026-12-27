// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Tile cache and render queue behind the save world map.
//!
//! The view transform (scale, offset, gestures, smooth zoom, tile fades) lives
//! in [`crate::overlays::content::world_map::WorldMap`]; this module owns the
//! tile cache, LRU eviction, debounce timer, and background render queue.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use iced::Task;
use iced::widget::image::Handle;
use tilemap::{RenderOptions, TileKey, TileRequest, TileSource, WorldId};

use crate::overlays::content::world_map::{
    CursorPosition, Message as ComponentMessage, Tile, TileRange, WorldMap,
};

/// The save source, shared process-wide so its world cache survives a switch
/// between saves.
static SAVES: OnceLock<Arc<dyn TileSource>> = OnceLock::new();

fn save_source() -> Arc<dyn TileSource> {
    Arc::clone(SAVES.get_or_init(|| Arc::new(content::worldmap::LocalSaveSource::default())))
}

/// Cap concurrent background tile workers so UI and compositor threads retain
/// CPU headroom when zoomed out over thousands of tiles.
fn max_concurrent() -> usize {
    static CONCURRENCY: OnceLock<usize> = OnceLock::new();
    *CONCURRENCY.get_or_init(|| {
        std::thread::available_parallelism().map_or(8, |n| n.get().saturating_sub(2).clamp(4, 12))
    })
}

/// A drag or zoom glide changes the visible range many times a second; wait
/// briefly before spending render slots on ranges the user is panning past.
const LOAD_DEBOUNCE: Duration = Duration::from_millis(50);

/// Maximum cached non-empty 64×64 RGBA tiles before oldest-touched off-screen
/// tiles are evicted.
const MAX_CACHED_TILES: usize = 2048;

/// Slack above `visible_set.len()` required before running a prune pass, so
/// zooming out past `MAX_CACHED_TILES` visible tiles never spin-sorts on every
/// tile arrival.
const PRUNE_SLACK: usize = 64;

/// Maximum remembered empty (unexplored) tile coordinates before clearing
/// off-screen entries.
const MAX_EMPTY_TILES: usize = 32_768;

/// How far outside the visible range a queued render is kept.
const QUEUE_MARGIN: i32 = 8;

/// Maximum tiles rendered inside one worker task when a large queue is backed
/// up, cutting full-app `view()` rebuilds during low-zoom sweeps.
const MAX_BATCH_SIZE: usize = 16;

const TILE_SIZE: u32 = 64;

/// Result of rendering one tile on the blocking pool.
#[derive(Clone)]
pub enum TileOutcome {
    /// Non-empty RGBA bitmap.
    Pixels {
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    },
    /// Unexplored tile (all transparent): cached as empty with zero GPU upload.
    Empty,
    /// Render failure message.
    Error(String),
}

/// Messages handled by [`WorldMapBinding`].
#[derive(Clone)]
pub enum Message {
    /// Debounce elapsed for `debounce_gen`; spend free slots on the queue.
    Pump(u64),
    /// A batch of one or more tiles returned from a background worker.
    RenderedBatch {
        seq: u64,
        results: Vec<((i32, i32), TileOutcome)>,
    },
}

/// A queued render: which tile, and where in the world its centre is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Job {
    key: (i32, i32),
    center_x: i32,
    center_z: i32,
}

/// An inclusive tile range: `x0..=x1` by `z0..=z1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    x0: i32,
    x1: i32,
    z0: i32,
    z1: i32,
}

impl Range {
    fn from_tile_range(range: TileRange) -> Self {
        Self {
            x0: range.x0.min(range.x1),
            x1: range.x0.max(range.x1),
            z0: range.z0.min(range.z1),
            z1: range.z0.max(range.z1),
        }
    }

    fn holds(&self, key: (i32, i32)) -> bool {
        key.0 >= self.x0 && key.0 <= self.x1 && key.1 >= self.z0 && key.1 <= self.z1
    }

    fn tiles(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (self.z0..=self.z1).flat_map(move |tz| (self.x0..=self.x1).map(move |tx| (tx, tz)))
    }

    /// The middle of the range in world blocks, which the queue orders by.
    fn centre(&self, tile_size: i32) -> (f64, f64) {
        let size = f64::from(tile_size);
        (
            (f64::from(self.x0) + f64::from(self.x1)) / 2.0 * size + size / 2.0,
            (f64::from(self.z0) + f64::from(self.z1)) / 2.0 * size + size / 2.0,
        )
    }
}

/// Tile cache and render queue for the currently open save map.
#[derive(Default)]
pub struct WorldMapBinding {
    /// Active world, if a save map is open.
    world: Option<WorldId>,
    /// Monotonically bumped on every open/close so late renders are dropped.
    seq: u64,
    source: Option<Arc<dyn TileSource>>,
    options: RenderOptions,
    /// Opening centre reported to [`WorldMap`].
    center: (i32, i32),
    /// Last requested range, so repeated identical ranges are ignored.
    range: Option<Range>,
    /// Cached non-empty tiles for the open world.
    cache: HashMap<(i32, i32), Handle>,
    /// Tiles confirmed empty (all transparent), never uploaded or drawn.
    empty: HashSet<(i32, i32)>,
    /// Last visit tick per cached tile, for LRU eviction.
    touched: HashMap<(i32, i32), u32>,
    tick: u32,
    /// Pending jobs, sorted descending by distance to `range.centre()` so
    /// `pump()` pops the nearest job from the back in O(1).
    queue: Vec<Job>,
    /// O(1) membership index mirroring `queue`.
    queued_set: HashSet<(i32, i32)>,
    in_flight: HashSet<(i32, i32)>,
    /// Active worker tasks currently running on the blocking pool.
    in_flight_tasks: usize,
    /// Tiles that failed to render so unreadable regions are not retried.
    failed: HashSet<(i32, i32)>,
    /// Cached non-empty tiles currently inside `range`, in stable insertion order.
    visible: Vec<(i32, i32)>,
    /// O(1) membership index mirroring `visible`.
    visible_set: HashSet<(i32, i32)>,
    /// Shared snapshot of `visible` passed to [`WorldMap`] in O(1) without
    /// cloning tile handles on every `App::view()`.
    visible_tiles: Arc<Vec<Tile>>,
    /// Incremented whenever `visible_tiles` is rebuilt.
    visible_version: u64,
    /// Generation token for the pending render debounce.
    debounce_gen: u64,
    debounce_active: bool,
    error: String,
}

impl WorldMapBinding {
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops the open world and all cached tiles.
    pub fn close(&mut self) {
        self.seq = self.seq.wrapping_add(1);
        self.debounce_gen = self.debounce_gen.wrapping_add(1);
        self.debounce_active = false;
        self.world = None;
        self.source = None;
        self.range = None;
        self.cache.clear();
        self.empty.clear();
        self.touched.clear();
        self.visible.clear();
        self.visible_set.clear();
        self.rebuild_visible_snapshot();
        self.queue.clear();
        self.queued_set.clear();
        self.in_flight.clear();
        self.in_flight_tasks = 0;
        self.failed.clear();
        self.error.clear();
    }

    /// Builds the [`WorldMap`] widget for the currently open save, or `None`
    /// when no map is open.
    pub fn view(&self) -> Option<WorldMap> {
        self.world.as_ref()?;

        // Only show the spinner while nothing is on screen yet, no error is
        // active, and work is still pending (so an unexplored void stops
        // spinning once all tiles finish as empty).
        let work_pending = self.range.is_none()
            || !self.queue.is_empty()
            || !self.in_flight.is_empty()
            || self.debounce_active;
        let loading = self.visible.is_empty() && self.error.is_empty() && work_pending;

        Some(
            WorldMap::new(self.seq)
                .center(self.center.0, self.center.1)
                .tile_size(TILE_SIZE as i32)
                .cursor_coordinates(CursorPosition::BottomCenter)
                .tiles(Arc::clone(&self.visible_tiles), self.visible_version)
                .status(loading, self.error.clone()),
        )
    }

    fn rebuild_visible_snapshot(&mut self) {
        let tiles: Vec<Tile> = self
            .visible
            .iter()
            .filter_map(|key| {
                let image = self.cache.get(key)?.clone();
                Some(Tile {
                    tx: key.0,
                    tz: key.1,
                    image,
                })
            })
            .collect();
        self.visible_tiles = Arc::new(tiles);
        self.visible_version = self.visible_version.wrapping_add(1);
    }

    /// Opens `folder` of `instance_id`, clearing caches from any previous world.
    pub fn open(&mut self, instance_id: &str, folder: &str, spawn: Option<(i32, i32)>) {
        let world = WorldId::Save {
            instance_id: instance_id.to_owned(),
            folder: folder.to_owned(),
            dimension: "minecraft:overworld".to_owned(),
        };

        self.seq = self.seq.wrapping_add(1);
        self.debounce_gen = self.debounce_gen.wrapping_add(1);
        self.debounce_active = false;
        self.world = Some(world);
        self.source = Some(save_source());
        self.center = spawn.unwrap_or((0, 0));
        self.range = None;
        self.cache.clear();
        self.empty.clear();
        self.touched.clear();
        self.visible.clear();
        self.visible_set.clear();
        self.rebuild_visible_snapshot();
        self.queue.clear();
        self.queued_set.clear();
        self.in_flight.clear();
        self.in_flight_tasks = 0;
        self.failed.clear();
        self.error.clear();
    }

    /// Handles a message emitted by [`WorldMap`].
    pub fn gesture(&mut self, message: ComponentMessage) -> Task<Message> {
        match message {
            ComponentMessage::RequestTiles(range) => self.request_tiles(range),
        }
    }

    /// Refills `visible` from the cache immediately in O(N) and queues uncached
    /// tiles sorted by distance to the viewport centre.
    ///
    /// The initial request after opening starts rendering right away; later pan
    /// or zoom requests are debounced by [`LOAD_DEBOUNCE`].
    pub fn request_tiles(&mut self, range: TileRange) -> Task<Message> {
        if self.world.is_none() {
            return Task::none();
        }
        let range = Range::from_tile_range(range);
        if self.range == Some(range) {
            return Task::none();
        }
        let first_range = self.range.is_none();
        self.range = Some(range);

        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;

        let mut visible_changed = false;
        self.visible.retain(|key| {
            let keep = range.holds(*key);
            if !keep {
                self.visible_set.remove(key);
                visible_changed = true;
            }
            keep
        });

        let wanted = Range {
            x0: range.x0 - QUEUE_MARGIN,
            x1: range.x1 + QUEUE_MARGIN,
            z0: range.z0 - QUEUE_MARGIN,
            z1: range.z1 + QUEUE_MARGIN,
        };
        self.queue.retain(|job| {
            let keep = wanted.holds(job.key);
            if !keep {
                self.queued_set.remove(&job.key);
            }
            keep
        });

        let tile_size = TILE_SIZE as i32;
        let mut fresh = Vec::new();
        for key in range.tiles() {
            if self.cache.contains_key(&key) {
                self.touched.insert(key, tick);
                if self.visible_set.insert(key) {
                    fresh.push(key);
                }
                continue;
            }
            if self.empty.contains(&key)
                || self.queued_set.contains(&key)
                || self.in_flight.contains(&key)
                || self.failed.contains(&key)
            {
                continue;
            }
            self.queued_set.insert(key);
            self.queue.push(Job {
                key,
                center_x: key.0 * tile_size + tile_size / 2,
                center_z: key.1 * tile_size + tile_size / 2,
            });
        }

        if !fresh.is_empty() {
            fresh.sort_unstable();
            self.visible.extend(fresh);
            visible_changed = true;
        }
        if visible_changed {
            self.rebuild_visible_snapshot();
        }

        // Sort descending by squared distance so `pump()` pops the nearest tile
        // from the back in O(1).
        let centre = range.centre(tile_size);
        sort_queue_descending(&mut self.queue, centre, tile_size);

        self.debounce_gen = self.debounce_gen.wrapping_add(1);
        if first_range {
            self.debounce_active = false;
            self.pump()
        } else {
            self.debounce_active = true;
            let generation = self.debounce_gen;
            Task::perform(
                async move {
                    tokio::time::sleep(LOAD_DEBOUNCE).await;
                    generation
                },
                Message::Pump,
            )
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Pump(generation) => {
                if generation != self.debounce_gen {
                    return Task::none();
                }
                self.debounce_active = false;
                self.pump()
            }
            Message::RenderedBatch { seq, results } => {
                if self.seq != seq {
                    // A different world is open; drop the stale batch.
                    return Task::none();
                }
                self.in_flight_tasks = self.in_flight_tasks.saturating_sub(1);

                let mut visible_changed = false;
                let mut added_cached = false;

                for (key, outcome) in results {
                    self.in_flight.remove(&key);
                    match outcome {
                        TileOutcome::Pixels {
                            width,
                            height,
                            pixels,
                        } => {
                            self.cache
                                .insert(key, Handle::from_rgba(width, height, pixels));
                            self.touched.insert(key, self.tick);
                            added_cached = true;
                            if self.range.is_some_and(|range| range.holds(key))
                                && self.visible_set.insert(key)
                            {
                                self.visible.push(key);
                                visible_changed = true;
                            }
                            self.error.clear();
                        }
                        TileOutcome::Empty => {
                            self.empty.insert(key);
                            self.error.clear();
                        }
                        TileOutcome::Error(error) => {
                            self.failed.insert(key);
                            let failed = self.failed.len();
                            log::debug!(
                                target: "content",
                                "world map: tile {},{} failed to render ({error}); {failed} tile(s) have failed in this map",
                                key.0,
                                key.1
                            );
                            // Only surface an error when nothing has loaded at all.
                            if self.cache.is_empty() && self.empty.is_empty() {
                                self.error = error;
                            }
                        }
                    }
                }

                if added_cached {
                    self.prune();
                }
                if self.empty.len() > MAX_EMPTY_TILES
                    && let Some(range) = self.range
                {
                    self.empty.retain(|key| range.holds(*key));
                }
                if visible_changed {
                    self.rebuild_visible_snapshot();
                }

                self.pump()
            }
        }
    }

    /// Spends free worker slots on queued tiles nearest the viewport centre.
    fn pump(&mut self) -> Task<Message> {
        let (Some(world), Some(source)) = (self.world.clone(), self.source.clone()) else {
            return Task::none();
        };
        if self.range.is_none() || self.queue.is_empty() {
            return Task::none();
        }

        let limit = max_concurrent();
        let seq = self.seq;
        let options = self.options;
        let mut tasks = Vec::new();

        while self.in_flight_tasks < limit && !self.queue.is_empty() {
            // Stream single tiles when the queue is small so the opening view
            // paints progressively; batch up to MAX_BATCH_SIZE when zoomed out
            // over hundreds/thousands of tiles to cut full-app view rebuilds.
            let batch_size = if self.queue.len() <= limit * 2 {
                1
            } else {
                (self.queue.len() / (limit * 2)).clamp(2, MAX_BATCH_SIZE)
            };

            let mut batch = Vec::with_capacity(batch_size);
            for _ in 0..batch_size {
                let Some(job) = self.queue.pop() else {
                    break;
                };
                self.queued_set.remove(&job.key);
                self.in_flight.insert(job.key);
                batch.push(job);
            }
            if batch.is_empty() {
                break;
            }
            self.in_flight_tasks += 1;

            let world = world.clone();
            let source = Arc::clone(&source);
            let keys: Vec<(i32, i32)> = batch.iter().map(|job| job.key).collect();
            tasks.push(Task::perform(
                async move {
                    let results = tokio::task::spawn_blocking(move || {
                        batch
                            .into_iter()
                            .map(|job| {
                                let request = TileRequest {
                                    world: world.clone(),
                                    tile: TileKey {
                                        x: job.key.0,
                                        z: job.key.1,
                                    },
                                    center: (job.center_x, job.center_z),
                                    size: TILE_SIZE,
                                    options,
                                };
                                let outcome = match source.render(&request) {
                                    Ok(image) => {
                                        if image.pixels.iter().all(|&byte| byte == 0) {
                                            TileOutcome::Empty
                                        } else {
                                            TileOutcome::Pixels {
                                                width: image.width,
                                                height: image.height,
                                                pixels: image.pixels,
                                            }
                                        }
                                    }
                                    Err(error) => TileOutcome::Error(error.to_string()),
                                };
                                (job.key, outcome)
                            })
                            .collect::<Vec<_>>()
                    })
                    .await
                    .unwrap_or_else(|error| {
                        let message = error.to_string();
                        keys.into_iter()
                            .map(|key| (key, TileOutcome::Error(message.clone())))
                            .collect()
                    });

                    Message::RenderedBatch { seq, results }
                },
                std::convert::identity,
            ));
        }

        if tasks.is_empty() {
            Task::none()
        } else {
            Task::batch(tasks)
        }
    }

    /// Evicts oldest-touched off-screen tiles once the cache exceeds its cap
    /// and enough off-screen entries exist to justify a sort pass.
    fn prune(&mut self) {
        if self.cache.len() <= MAX_CACHED_TILES
            || self.cache.len() <= self.visible_set.len() + PRUNE_SLACK
        {
            return;
        }

        let excess = self.cache.len() - MAX_CACHED_TILES;
        let mut doomed: Vec<(u32, (i32, i32))> = self
            .cache
            .keys()
            .copied()
            .filter(|key| !self.visible_set.contains(key))
            .map(|key| (self.touched.get(&key).copied().unwrap_or(0), key))
            .collect();
        doomed.sort_unstable();

        for (_, key) in doomed.into_iter().take(excess) {
            self.cache.remove(&key);
            self.touched.remove(&key);
        }
    }
}

/// Orders `queue` from farthest to nearest `centre` so `Vec::pop` always hands
/// out the tile closest to the viewport middle in O(1).
fn sort_queue_descending(queue: &mut [Job], centre: (f64, f64), tile_size: i32) {
    let (cx, cz) = centre;
    queue.sort_unstable_by(|a, b| {
        let dist = |job: &Job| {
            let dx = f64::from(job.key.0 * tile_size + tile_size / 2) - cx;
            let dz = f64::from(job.key.1 * tile_size + tile_size / 2) - cz;
            (dx * dx + dz * dz) as i64
        };
        dist(b).cmp(&dist(a))
    });
}

#[cfg(test)]
mod tests {
    use iced::widget::image::Handle;

    use super::{
        Job, MAX_CACHED_TILES, Message, PRUNE_SLACK, Range, TileOutcome, TileRange,
        WorldMapBinding, sort_queue_descending,
    };

    fn job(key: (i32, i32)) -> Job {
        Job {
            key,
            center_x: key.0 * 64 + 32,
            center_z: key.1 * 64 + 32,
        }
    }

    fn dummy_handle() -> Handle {
        Handle::from_rgba(1, 1, vec![255; 4])
    }

    #[test]
    fn a_range_holds_only_its_own_tiles_and_walks_row_by_row() {
        let range = Range {
            x0: -1,
            x1: 1,
            z0: 4,
            z1: 5,
        };
        assert_eq!(
            range.tiles().collect::<Vec<_>>(),
            vec![(-1, 4), (0, 4), (1, 4), (-1, 5), (0, 5), (1, 5)]
        );
        assert!(range.holds((0, 4)));
        assert!(!range.holds((2, 4)));
    }

    #[test]
    fn the_nearest_job_to_the_middle_is_popped_first() {
        let centre = Range {
            x0: 0,
            x1: 2,
            z0: 0,
            z1: 2,
        }
        .centre(64);
        assert_eq!(centre, (96.0, 96.0));

        let mut queue = vec![job((0, 0)), job((2, 2)), job((1, 1)), job((0, 2))];
        sort_queue_descending(&mut queue, centre, 64);
        assert_eq!(queue.pop().map(|j| j.key), Some((1, 1)));
    }

    #[test]
    fn eviction_never_drops_visible_tiles() {
        let mut map = WorldMapBinding::new();
        for index in 0..MAX_CACHED_TILES + PRUNE_SLACK {
            map.cache.insert((index as i32, 0), dummy_handle());
            map.touched.insert((index as i32, 0), index as u32 + 1);
        }
        map.tick = (MAX_CACHED_TILES + PRUNE_SLACK) as u32;
        map.visible.push((0, 0));
        map.visible_set.insert((0, 0));
        let freshest = (100_000, 0);
        map.cache.insert(freshest, dummy_handle());
        map.touched.insert(freshest, map.tick);

        map.prune();

        assert!(map.cache.contains_key(&(0, 0)));
        assert!(map.cache.contains_key(&freshest));
        assert!(!map.cache.contains_key(&(1, 0)));
        assert_eq!(map.cache.len(), MAX_CACHED_TILES);
    }

    #[test]
    fn empty_tiles_are_remembered_without_entering_texture_cache_or_visible_list() {
        let mut map = WorldMapBinding::new();
        map.open("inst", "world", None);
        let seq = map.seq;
        map.range = Some(Range {
            x0: 0,
            x1: 1,
            z0: 0,
            z1: 0,
        });
        map.in_flight.insert((0, 0));
        map.in_flight_tasks = 1;

        let _ = map.update(Message::RenderedBatch {
            seq,
            results: vec![((0, 0), TileOutcome::Empty)],
        });

        assert!(map.empty.contains(&(0, 0)));
        assert!(!map.cache.contains_key(&(0, 0)));
        assert!(map.visible.is_empty());

        // Re-requesting the range skips the known-empty tile.
        map.range = None;
        let _ = map.request_tiles(TileRange {
            x0: 0,
            x1: 0,
            z0: 0,
            z1: 0,
        });
        assert!(map.queue.is_empty());
    }

    #[test]
    fn a_single_failed_tile_does_not_overwrite_loaded_tiles_and_is_not_retried() {
        let mut map = WorldMapBinding::new();
        map.open("inst", "world", None);
        let seq = map.seq;
        map.range = Some(Range {
            x0: 0,
            x1: 1,
            z0: 0,
            z1: 0,
        });

        let _ = map.update(Message::RenderedBatch {
            seq,
            results: vec![(
                (0, 0),
                TileOutcome::Pixels {
                    width: 1,
                    height: 1,
                    pixels: vec![255; 4],
                },
            )],
        });
        assert!(map.error.is_empty());

        let _ = map.update(Message::RenderedBatch {
            seq,
            results: vec![((1, 0), TileOutcome::Error("corrupt chunk".to_owned()))],
        });
        assert!(map.error.is_empty());
        assert!(map.failed.contains(&(1, 0)));

        map.range = None;
        let _ = map.request_tiles(TileRange {
            x0: 0,
            x1: 1,
            z0: 0,
            z1: 0,
        });
        assert!(!map.queue.iter().any(|job| job.key == (1, 0)));
    }

    #[test]
    fn a_pan_back_over_cached_ground_restores_tiles_immediately() {
        let mut map = WorldMapBinding::new();
        map.open("inst", "world", None);
        map.cache.insert((0, 0), dummy_handle());
        map.touched.insert((0, 0), 1);

        let _ = map.request_tiles(TileRange {
            x0: 0,
            x1: 0,
            z0: 0,
            z1: 0,
        });

        assert!(map.visible_set.contains(&(0, 0)));
        assert_eq!(map.visible_tiles.len(), 1);
        assert!(map.queue.is_empty());
    }
}
