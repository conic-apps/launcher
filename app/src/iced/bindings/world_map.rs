// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/content/world_map/`: the tile cache, the render queue and the
//! debounce behind [`crate::iced_frontend::overlays::content::world_map`].
//!
//! The `.slint` side was three modules — `mod` held the state, `tiles` the queue
//! and `wiring` the callbacks — and this is all three, because iced has no global
//! to write and no `ModelRc` to refill: the cache is a map of finished images and
//! the model is whatever the visible range says is on screen.
//!
//! What it does and does not own:
//!
//! * The range, the queue, the eviction order and the debounce are here, which is
//!   the whole of what a pan costs.
//! * The drag and the zoom glide are **not**: the ported component has no
//!   gesture callbacks — its `Message` is empty — so the transform arrives whole
//!   through [`WorldMapBinding::moved`] and a caller that wants to pan has to
//!   give the component its own pointer reporting first. `MIGRATION.md` records
//!   that, and the map still fills the range it is given.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use iced::Task;
use iced::widget::image::Handle;
use tilemap::{RenderOptions, TileKey, TileRequest, TileSource, WorldId};

use crate::iced_frontend::overlays::content::world_map::{
    Message as ComponentMessage, Tile, WorldMap,
};

/// How many tiles may be rendering at once: a render walks every block column in
/// a tile, so a few dozen in flight saturate the disk and everything past that is
/// only queueing.
const MAX_CONCURRENT: usize = 24;

/// How many finished tiles the cache holds before it lets go: a 64×64 RGBA tile
/// is 16 KiB, so a few thousand is a few tens of MiB. What is dropped is
/// re-rendered on demand.
const MAX_CACHED_TILES: usize = 2048;

/// How far outside the visible range a queued render is kept: a drag moves the
/// range many times a second, and without this the queue holds every tile of
/// every range it passed through.
const QUEUE_MARGIN: i32 = 8;

/// The blocks along one edge of a tile.
const TILE_SIZE: u32 = 64;

/// What the map reports.
#[derive(Clone)]
pub enum Message {
    /// A save's map was opened, with the world it names.
    Opened {
        seq: u64,
        source: Arc<dyn TileSource>,
        world: WorldId,
    },
    /// One tile came back from its render.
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

/// The visible tile range, inclusive on all four sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    x0: i32,
    x1: i32,
    z0: i32,
    z1: i32,
}

impl Range {
    fn holds(&self, key: (i32, i32)) -> bool {
        key.0 >= self.x0 && key.0 <= self.x1 && key.1 >= self.z0 && key.1 <= self.z1
    }

    fn tiles(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (self.x0..=self.x1).flat_map(move |x| (self.z0..=self.z1).map(move |z| (x, z)))
    }

    fn centre(&self, tile_size: i32) -> (i32, i32) {
        (
            (self.x0 + self.x1) / 2 * tile_size,
            (self.z0 + self.z1) / 2 * tile_size,
        )
    }
}

/// One save's map: the world it draws, what it has drawn and what it still wants.
pub struct WorldMapBinding {
    /// The world on screen, with the counter that drops a render belonging to a
    /// world the reader has since switched away from.
    world: Option<(WorldId, u64)>,
    source: Option<Arc<dyn TileSource>>,
    options: RenderOptions,
    /// The save's own centre, which a tile request is measured from.
    center: (i32, i32),
    /// The range last asked for, so a move that changes nothing costs nothing.
    range: Option<Range>,
    /// Every tile rendered for this world, by position.
    cache: HashMap<(i32, i32), Handle>,
    /// When each cached tile was last inside the range, as a counter off `tick`.
    touched: HashMap<(i32, i32), u32>,
    tick: u32,
    queue: Vec<Job>,
    in_flight: HashSet<(i32, i32)>,
    /// The tiles on screen, in the order they joined: a row holds its tile.
    visible: Vec<(i32, i32)>,
    /// The transform the caller last reported.
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    size: (f32, f32),
    loading: bool,
    error: String,
    /// Where the pointer last was, in the map's own coordinates, and whether a
    /// press is holding a drag: a map reports the pointer and the press, and the
    /// delta between two moves is the drag.
    hover: Option<(f32, f32)>,
    dragging: bool,
}

impl Default for WorldMapBinding {
    fn default() -> Self {
        Self {
            world: None,
            source: None,
            options: RenderOptions::default(),
            center: (0, 0),
            range: None,
            cache: HashMap::new(),
            touched: HashMap::new(),
            tick: 0,
            queue: Vec::new(),
            in_flight: HashSet::new(),
            visible: Vec::new(),
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            size: (0.0, 0.0),
            loading: false,
            error: String::new(),
            hover: None,
            dragging: false,
        }
    }
}

impl WorldMapBinding {
    pub fn new() -> Self {
        Self::default()
    }

    /// The map closed: the tiles go with it, because a reopened save re-reads.
    pub fn close(&mut self) {
        self.world = None;
        self.source = None;
        self.range = None;
        self.cache.clear();
        self.touched.clear();
        self.visible.clear();
        self.queue.clear();
        self.in_flight.clear();
        self.loading = false;
        self.error.clear();
    }

    /// The map a caller mounts, or `None` when no save's map is open.
    pub fn view(&self, folder: &str, instance_id: &str) -> Option<WorldMap> {
        self.world.as_ref()?;

        Some(
            WorldMap::new(folder.to_owned(), instance_id.to_owned())
                .center(self.center.0, self.center.1)
                .render_options(
                    TILE_SIZE as i32,
                    self.options.water,
                    self.options.shading,
                    self.options.altitude_shading,
                )
                .size(self.size.0, self.size.1)
                .transform(self.scale, self.offset_x, self.offset_y)
                .tiles(self.tiles())
                .status(self.loading, self.error.clone()),
        )
    }

    /// The tiles on screen, in the order they joined the range.
    fn tiles(&self) -> Vec<Tile> {
        self.visible
            .iter()
            .map(|key| Tile {
                tx: key.0,
                tz: key.1,
                image: self.cache.get(key).cloned(),
                // `iced` carries no per-tile opacity, so the fade is not drawn; the
                // timestamp is kept for a caller that wants one.
                appear_ms: 0.0,
            })
            .collect()
    }

    /// Opens `folder` of `instance_id`: a new world drops everything the last one
    /// had cached, because a tile is keyed by position and a different world at
    /// the same position is a different picture.
    pub fn open(
        &mut self,
        instance_id: &str,
        folder: &str,
        spawn: Option<(i32, i32)>,
        size: (f32, f32),
    ) -> Task<Message> {
        self.cache.clear();
        self.touched.clear();
        self.visible.clear();
        self.queue.clear();
        self.in_flight.clear();
        self.range = None;
        self.size = size;
        self.scale = 1.0;
        self.offset_x = 0.0;
        self.offset_y = 0.0;
        self.center = spawn.unwrap_or((0, 0));
        self.error.clear();
        self.loading = true;

        let world = WorldId::Save {
            instance_id: instance_id.to_owned(),
            folder: folder.to_owned(),
            dimension: String::new(),
        };
        let seq = self.world.as_ref().map_or(0, |(_, seq)| *seq) + 1;
        self.world = Some((world.clone(), seq));

        // The transform starts at one pixel per block with the origin in the
        // corner, so the first range is the world's own spawn area.
        self.moved(self.scale, self.offset_x, self.offset_y, size);

        let source = crate::usecases::worldmap::source_for(&world);

        Task::done(Message::Opened { seq, source, world })
    }

    /// The transform moved: the visible range follows it, and the queue with it.
    ///
    /// A caller that moves this every frame of a drag should debounce first: the
    /// range that matters is the one the drag ends on, and every intermediate one
    /// would otherwise queue renders for ground nobody is looking at. The debounce
    /// is the caller's clock because the gesture, when it exists, will be too.
    pub fn moved(&mut self, scale: f32, offset_x: f32, offset_y: f32, size: (f32, f32)) {
        self.scale = scale;
        self.offset_x = offset_x;
        self.offset_y = offset_y;
        self.size = size;

        let Some(range) = self.visible_range() else {
            return;
        };
        if self.range == Some(range) {
            return;
        }
        self.range = Some(range);

        // Everything in the range is the newest thing in the cache, which is what
        // the eviction order reads.
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        for key in range.tiles() {
            if self.cache.contains_key(&key) {
                self.touched.insert(key, tick);
            }
        }

        // A tile that left the range leaves the model, which frees its row.
        self.visible.retain(|key| range.holds(*key));

        // A cached tile on screen joins the model at once, so a pan back over
        // ground it has already drawn does not wait for a render.
        let mut fresh: Vec<(i32, i32)> = range
            .tiles()
            .filter(|key| self.cache.contains_key(key) && !self.visible.contains(key))
            .collect();
        fresh.sort_unstable();
        self.visible.extend(fresh);

        // A job more than `QUEUE_MARGIN` outside the range is not going to be
        // drawn: leaving it there spends the slots on ground already panned past.
        let wanted = Range {
            x0: range.x0 - QUEUE_MARGIN,
            x1: range.x1 + QUEUE_MARGIN,
            z0: range.z0 - QUEUE_MARGIN,
            z1: range.z1 + QUEUE_MARGIN,
        };
        self.queue.retain(|job| wanted.holds(job.key));

        // Built after the trim, so a just-dropped job stops blocking its tile.
        let busy: HashSet<(i32, i32)> = self
            .queue
            .iter()
            .map(|job| job.key)
            .chain(self.in_flight.iter().copied())
            .collect();

        let tile_size = TILE_SIZE as i32;
        for key in range.tiles() {
            if self.cache.contains_key(&key) || busy.contains(&key) {
                continue;
            }
            self.queue.push(Job {
                key,
                center_x: key.0 * tile_size + self.center.0,
                center_z: key.1 * tile_size + self.center.1,
            });
        }
    }

    /// The tile range on screen, which is what the renderer is asked to fill.
    fn visible_range(&self) -> Option<Range> {
        let edge = TILE_SIZE as f32 * self.scale;
        if edge <= 0.0 || self.size.0 <= 0.0 || self.size.1 <= 0.0 {
            return None;
        }

        Some(Range {
            x0: (-self.offset_x / edge).floor() as i32,
            x1: ((self.size.0 - self.offset_x) / edge).floor() as i32,
            z0: (-self.offset_y / edge).floor() as i32,
            z1: ((self.size.1 - self.offset_y) / edge).floor() as i32,
        })
    }

    /// One gesture off the map: a pointer move, a press, a release, the wheel.
    ///
    /// The transform is the binding's because the component reports no coordinates
    /// with a press and holds no state between frames: the last
    /// [`ComponentMessage::Hover`] is what a drag is measured from.
    pub fn gesture(&mut self, message: ComponentMessage) -> Task<Message> {
        match message {
            ComponentMessage::Hover(point) => {
                let previous = self.hover.replace((point.x, point.y));

                if let (true, Some((last_x, last_y))) = (self.dragging, previous) {
                    let (dx, dy) = (point.x - last_x, point.y - last_y);
                    self.moved(
                        self.scale,
                        self.offset_x + dx,
                        self.offset_y + dy,
                        self.size,
                    );
                }
            }
            ComponentMessage::Pressed => self.dragging = true,
            ComponentMessage::Released => self.dragging = false,
            ComponentMessage::Scrolled(delta) => {
                // A wheel notch is 10% of the scale, and the block under the
                // pointer stays under it: the zoom is about the pointer, not the
                // corner the transform is measured from.
                let next = (self.scale * (1.0 + 0.1 * delta)).clamp(0.25, 8.0);
                if (next - self.scale).abs() > f32::EPSILON {
                    let (ax, ay) = self.hover.unwrap_or((0.0, 0.0));
                    let ratio = next / self.scale;
                    self.moved(
                        next,
                        ax - (ax - self.offset_x) * ratio,
                        ay - (ay - self.offset_y) * ratio,
                        self.size,
                    );
                }
            }
        }

        self.pump()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened { seq, source, world } => {
                self.world = Some((world, seq));
                self.source = Some(source);

                self.pump()
            }
            Message::Rendered { key, seq, image } => {
                self.in_flight.remove(&key);
                if self.world.as_ref().map(|(_, own)| *own) != Some(seq) {
                    // A different world is open; this render is stale.
                    return Task::none();
                }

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
                        log::warn!(target: "content", "world map: tile {:?}: {error}", key);
                        self.error = error;
                    }
                }

                self.loading = !self.queue.is_empty() || !self.in_flight.is_empty();

                self.pump()
            }
        }
    }

    /// Spends the free slots on the queue, nearest tile to the middle first.
    fn pump(&mut self) -> Task<Message> {
        let (Some((world, seq)), Some(source)) = (self.world.clone(), self.source.clone()) else {
            return Task::none();
        };
        let Some(range) = self.range else {
            return Task::none();
        };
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
                    // The render walks a tile's block columns, so it goes on the
                    // blocking pool rather than the async one.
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

        self.loading = !self.queue.is_empty() || !self.in_flight.is_empty();

        if tasks.is_empty() {
            Task::none()
        } else {
            Task::batch(tasks)
        }
    }

    /// Lets go of the tiles least recently in range, once the cache is over its
    /// bound.
    fn prune(&mut self) {
        if self.cache.len() <= MAX_CACHED_TILES {
            return;
        }

        let mut order: Vec<((i32, i32), u32)> = self
            .touched
            .iter()
            .map(|(key, tick)| (*key, *tick))
            .collect();
        order.sort_unstable_by_key(|(_, tick)| *tick);

        let excess = self.cache.len().saturating_sub(MAX_CACHED_TILES);
        for (key, _) in order.into_iter().take(excess) {
            self.cache.remove(&key);
            self.touched.remove(&key);
        }
    }
}

/// The queued tile closest to `centre`, which is the one worth spending a slot on:
/// `None` for an empty queue.
fn nearest_job(queue: &[Job], centre: (i32, i32), tile_size: i32) -> Option<usize> {
    let distance = |job: &Job| {
        let (x, z) = (job.key.0 * tile_size, job.key.1 * tile_size);
        (x - centre.0).abs() + (z - centre.1).abs()
    };

    queue
        .iter()
        .enumerate()
        .min_by_key(|(_, job)| distance(job))
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::{ComponentMessage, Job, Range, WorldMapBinding, nearest_job};

    fn job(key: (i32, i32)) -> Job {
        Job {
            key,
            center_x: key.0 * 64,
            center_z: key.1 * 64,
        }
    }

    #[test]
    fn a_range_holds_the_tiles_inside_it_and_no_others() {
        let range = Range {
            x0: 0,
            x1: 1,
            z0: 0,
            z1: 1,
        };

        assert!(range.holds((0, 0)));
        assert!(range.holds((1, 1)));
        assert!(!range.holds((2, 0)));
        assert_eq!(range.tiles().count(), 4);
    }

    #[test]
    fn the_nearest_job_to_the_middle_is_the_one_started() {
        let queue = vec![job((0, 0)), job((4, 4)), job((2, 2))];

        assert_eq!(nearest_job(&queue, (128, 128), 64), Some(2));
        assert_eq!(nearest_job(&[], (0, 0), 64), None);
    }

    #[test]
    fn a_map_with_no_size_asks_for_nothing() {
        let mut map = WorldMapBinding::new();
        map.moved(1.0, 0.0, 0.0, (0.0, 0.0));

        assert!(map.visible_range().is_none());
    }

    #[test]
    fn a_one_pixel_per_block_map_shows_the_tiles_under_it() {
        let mut map = WorldMapBinding::new();
        // 64 blocks per tile at 1 px/block: 160x96 pixels is three by two tiles.
        map.moved(1.0, 0.0, 0.0, (160.0, 96.0));

        assert_eq!(
            map.visible_range(),
            Some(Range {
                x0: 0,
                x1: 2,
                z0: 0,
                z1: 1,
            })
        );
    }

    /// A drag is the delta between two pointer moves while a press holds, which is
    /// why the press carries no position of its own.
    #[test]
    fn a_drag_moves_the_transform_by_what_the_pointer_travelled() {
        let mut map = WorldMapBinding::new();
        map.moved(1.0, 0.0, 0.0, (128.0, 128.0));

        let _ = map.gesture(ComponentMessage::Hover(iced::Point::new(10.0, 10.0)));
        let _ = map.gesture(ComponentMessage::Pressed);
        let _ = map.gesture(ComponentMessage::Hover(iced::Point::new(40.0, 25.0)));

        assert_eq!((map.offset_x, map.offset_y), (30.0, 15.0));

        // Released, the next move is only a hover.
        let _ = map.gesture(ComponentMessage::Released);
        let _ = map.gesture(ComponentMessage::Hover(iced::Point::new(80.0, 80.0)));
        assert_eq!((map.offset_x, map.offset_y), (30.0, 15.0));
    }

    #[test]
    fn the_wheel_zooms_about_the_pointer() {
        let mut map = WorldMapBinding::new();
        map.moved(1.0, 0.0, 0.0, (128.0, 128.0));
        let _ = map.gesture(ComponentMessage::Hover(iced::Point::new(64.0, 64.0)));
        let _ = map.gesture(ComponentMessage::Scrolled(1.0));

        // The block under the pointer stays under it: the offset scales the other
        // way from the map.
        assert!((map.scale - 1.1).abs() < 1e-6);
        // f32: the ratio is not exact, so the offset is `-6.4` to within a
        // hundredth of a pixel.
        assert!((map.offset_x + 6.4).abs() < 1e-4);
    }

    #[test]
    fn a_pan_back_over_drawn_ground_waits_for_no_render() {
        let mut map = WorldMapBinding::new();
        map.world = Some((
            tilemap::WorldId::Save {
                instance_id: "a".to_owned(),
                folder: "b".to_owned(),
                dimension: String::new(),
            },
            1,
        ));
        map.moved(1.0, 0.0, 0.0, (64.0, 64.0));
        let key = (0, 0);
        map.cache.insert(
            key,
            iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]),
        );
        map.touched.insert(key, 1);
        map.visible.clear();

        // The same range again after the tile arrived: it joins the model without
        // a render, which is the whole point of the cache.
        let before = map.queue.len();
        map.range = None;
        map.moved(1.0, 0.0, 0.0, (64.0, 64.0));

        assert!(map.visible.contains(&key));
        assert!(map.queue.len() <= before);
    }
}
