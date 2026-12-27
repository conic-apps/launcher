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

/// How many tiles may render concurrently.
const MAX_CONCURRENT: usize = 24;

/// A drag or zoom glide changes the visible range many times a second; wait
/// briefly before spending render slots on ranges the user is panning past.
const LOAD_DEBOUNCE: Duration = Duration::from_millis(50);

/// Maximum cached 64×64 RGBA tiles before oldest-touched off-screen tiles are
/// evicted.
const MAX_CACHED_TILES: usize = 2048;

/// How far outside the visible range a queued render is kept.
const QUEUE_MARGIN: i32 = 8;

const TILE_SIZE: u32 = 64;

/// Messages handled by [`WorldMapBinding`].
#[derive(Clone)]
pub enum Message {
    /// Debounce elapsed for `debounce_gen`; spend free slots on the queue.
    Pump(u64),
    /// One tile came back from its background render.
    Rendered {
        key: (i32, i32),
        seq: u64,
        image: Result<(u32, u32, Vec<u8>), String>,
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
    /// Cached tiles for the open world.
    cache: HashMap<(i32, i32), Handle>,
    /// Last visit tick per cached tile, for LRU eviction.
    touched: HashMap<(i32, i32), u32>,
    tick: u32,
    queue: Vec<Job>,
    in_flight: HashSet<(i32, i32)>,
    /// Tiles that failed to render so unreadable regions are not retried.
    failed: HashSet<(i32, i32)>,
    /// Cached tiles currently inside `range`, in stable insertion order.
    visible: Vec<(i32, i32)>,
    /// Generation token for the pending render debounce.
    debounce_gen: u64,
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
        self.world = None;
        self.source = None;
        self.range = None;
        self.cache.clear();
        self.touched.clear();
        self.visible.clear();
        self.queue.clear();
        self.in_flight.clear();
        self.failed.clear();
        self.error.clear();
    }

    /// Builds the [`WorldMap`] widget for the currently open save, or `None`
    /// when no map is open.
    pub fn view(&self) -> Option<WorldMap> {
        self.world.as_ref()?;

        let tiles = self.tiles();
        // Matches Slint: only show the loading spinner while zero tiles have
        // appeared on screen and no error is active.
        let loading = tiles.is_empty() && self.error.is_empty();

        Some(
            WorldMap::new(self.seq)
                .center(self.center.0, self.center.1)
                .tile_size(TILE_SIZE as i32)
                .cursor_coordinates(CursorPosition::BottomCenter)
                .tiles(tiles)
                .status(loading, self.error.clone()),
        )
    }

    fn tiles(&self) -> Vec<Tile> {
        self.visible
            .iter()
            .filter_map(|key| {
                let image = self.cache.get(key)?.clone();
                Some(Tile {
                    tx: key.0,
                    tz: key.1,
                    image,
                })
            })
            .collect()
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
        self.world = Some(world);
        self.source = Some(save_source());
        self.center = spawn.unwrap_or((0, 0));
        self.range = None;
        self.cache.clear();
        self.touched.clear();
        self.visible.clear();
        self.queue.clear();
        self.in_flight.clear();
        self.failed.clear();
        self.error.clear();
    }

    /// Handles a message emitted by [`WorldMap`].
    pub fn gesture(&mut self, message: ComponentMessage) -> Task<Message> {
        match message {
            ComponentMessage::RequestTiles(range) => self.request_tiles(range),
        }
    }

    /// Refills `visible` from the cache immediately and queues uncached tiles.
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
        for key in range.tiles() {
            if self.cache.contains_key(&key) {
                self.touched.insert(key, tick);
            }
        }

        let on_screen: HashSet<(i32, i32)> = self.visible.iter().copied().collect();
        self.visible.retain(|key| range.holds(*key));

        let mut fresh: Vec<(i32, i32)> = range
            .tiles()
            .filter(|key| {
                self.cache.contains_key(key)
                    && !self.visible.contains(key)
                    && !on_screen.contains(key)
            })
            .collect();
        fresh.sort_unstable();
        self.visible.extend(fresh);

        let wanted = Range {
            x0: range.x0 - QUEUE_MARGIN,
            x1: range.x1 + QUEUE_MARGIN,
            z0: range.z0 - QUEUE_MARGIN,
            z1: range.z1 + QUEUE_MARGIN,
        };
        self.queue.retain(|job| wanted.holds(job.key));

        let busy: HashSet<(i32, i32)> = self
            .queue
            .iter()
            .map(|job| job.key)
            .chain(self.in_flight.iter().copied())
            .collect();

        let tile_size = TILE_SIZE as i32;
        for key in range.tiles() {
            if self.cache.contains_key(&key) || busy.contains(&key) || self.failed.contains(&key) {
                continue;
            }
            self.queue.push(Job {
                key,
                center_x: key.0 * tile_size + tile_size / 2,
                center_z: key.1 * tile_size + tile_size / 2,
            });
        }

        self.debounce_gen = self.debounce_gen.wrapping_add(1);
        if first_range {
            self.pump()
        } else {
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
                self.pump()
            }
            Message::Rendered { key, seq, image } => {
                if self.seq != seq {
                    // A different world is open; drop the stale render.
                    return Task::none();
                }
                self.in_flight.remove(&key);

                match image {
                    Ok((width, height, pixels)) => {
                        self.cache
                            .insert(key, Handle::from_rgba(width, height, pixels));
                        self.touched.insert(key, self.tick);
                        if self.range.is_some_and(|range| range.holds(key))
                            && !self.visible.contains(&key)
                        {
                            self.visible.push(key);
                        }
                        self.prune();
                        self.error.clear();
                    }
                    Err(error) => {
                        self.failed.insert(key);
                        let failed = self.failed.len();
                        log::debug!(
                            target: "content",
                            "world map: tile {},{} failed to render ({error}); {failed} tile(s) have failed in this map",
                            key.0,
                            key.1
                        );
                        // Only surface an error when nothing has loaded at all.
                        if self.cache.is_empty() {
                            self.error = error;
                        }
                    }
                }

                self.pump()
            }
        }
    }

    /// Spends free concurrency slots on queued tiles nearest the viewport centre.
    fn pump(&mut self) -> Task<Message> {
        let (Some(world), Some(source)) = (self.world.clone(), self.source.clone()) else {
            return Task::none();
        };
        let Some(range) = self.range else {
            return Task::none();
        };
        let seq = self.seq;
        let centre = range.centre(TILE_SIZE as i32);
        let options = self.options;
        let mut tasks = Vec::new();

        while self.in_flight.len() < MAX_CONCURRENT {
            let Some(nearest) = nearest_job(&self.queue, centre, TILE_SIZE as i32) else {
                break;
            };
            let job = self.queue.remove(nearest);
            self.in_flight.insert(job.key);

            let world = world.clone();
            let source = Arc::clone(&source);
            tasks.push(Task::perform(
                async move {
                    let request = TileRequest {
                        world,
                        tile: TileKey {
                            x: job.key.0,
                            z: job.key.1,
                        },
                        center: (job.center_x, job.center_z),
                        size: TILE_SIZE,
                        options,
                    };
                    let rendered =
                        tokio::task::spawn_blocking(move || source.render(&request)).await;

                    let image = match rendered {
                        Ok(Ok(image)) => Ok((image.width, image.height, image.pixels)),
                        Ok(Err(error)) => Err(error.to_string()),
                        Err(error) => Err(error.to_string()),
                    };

                    Message::Rendered {
                        key: job.key,
                        seq,
                        image,
                    }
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

    /// Evicts oldest-touched off-screen tiles once the cache exceeds its cap.
    fn prune(&mut self) {
        if self.cache.len() <= MAX_CACHED_TILES {
            return;
        }

        let visible: HashSet<(i32, i32)> = self.visible.iter().copied().collect();
        let excess = self.cache.len() - MAX_CACHED_TILES;
        let mut doomed: Vec<(u32, (i32, i32))> = self
            .cache
            .keys()
            .copied()
            .filter(|key| !visible.contains(key))
            .map(|key| (self.touched.get(&key).copied().unwrap_or(0), key))
            .collect();
        doomed.sort_unstable();

        for (_, key) in doomed.into_iter().take(excess) {
            self.cache.remove(&key);
            self.touched.remove(&key);
        }
    }
}

/// The queued tile closest to `centre` (squared Euclidean distance).
fn nearest_job(queue: &[Job], centre: (f64, f64), tile_size: i32) -> Option<usize> {
    let (cx, cz) = centre;
    (0..queue.len()).min_by_key(|&i| {
        let (tx, tz) = queue[i].key;
        let dx = f64::from(tx * tile_size + tile_size / 2) - cx;
        let dz = f64::from(tz * tile_size + tile_size / 2) - cz;
        (dx * dx + dz * dz) as i64
    })
}

#[cfg(test)]
mod tests {
    use iced::widget::image::Handle;

    use super::{Job, MAX_CACHED_TILES, Message, Range, TileRange, WorldMapBinding, nearest_job};

    fn job(key: (i32, i32)) -> Job {
        Job {
            key,
            center_x: key.0 * 64 + 32,
            center_z: key.1 * 64 + 32,
        }
    }

    fn dummy_handle() -> Handle {
        Handle::from_rgba(1, 1, vec![0; 4])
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
    fn the_nearest_job_to_the_middle_is_started_first() {
        let centre = Range {
            x0: 0,
            x1: 2,
            z0: 0,
            z1: 2,
        }
        .centre(64);
        assert_eq!(centre, (96.0, 96.0));

        let queue = vec![job((0, 0)), job((2, 2)), job((1, 1)), job((0, 2))];
        assert_eq!(nearest_job(&queue, centre, 64), Some(2));
        assert_eq!(nearest_job(&[], centre, 64), None);
    }

    #[test]
    fn eviction_never_drops_visible_tiles() {
        let mut map = WorldMapBinding::new();
        for index in 0..MAX_CACHED_TILES {
            map.cache.insert((index as i32, 0), dummy_handle());
            map.touched.insert((index as i32, 0), index as u32 + 1);
        }
        map.tick = MAX_CACHED_TILES as u32;
        map.visible.push((0, 0));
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

        let _ = map.update(Message::Rendered {
            key: (0, 0),
            seq,
            image: Ok((1, 1, vec![255; 4])),
        });
        assert!(map.error.is_empty());

        let _ = map.update(Message::Rendered {
            key: (1, 0),
            seq,
            image: Err("corrupt chunk".to_owned()),
        });
        assert!(map.error.is_empty());
        assert!(map.failed.contains(&(1, 0)));

        // Re-requesting the range does not queue the failed tile again.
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

        assert!(map.visible.contains(&(0, 0)));
        assert!(map.queue.is_empty());
    }
}
