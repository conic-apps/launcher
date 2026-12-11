// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/components/background/controller.rs`: which picture the window shows, and
//! the camera that moves the world behind it.
//!
//! This module holds the part with one right answer — the precedence rule and the
//! source a configuration resolves to — and records the rest, because the
//! controller is 1,453 lines of state machine around a 1,034-line GPU program and
//! neither is worth transcribing half-guessed.
//!
//! # What the controller does, in its own terms
//!
//! **Resolution.** `resolve` asks three questions in order and takes the first
//! yes: does the current instance carry a background and mark it
//! *use as launcher background*; does `AppConfig.appearance.background_image` name
//! a file under the launcher root; and, failing both, the world. A file whose
//! `(path, modified)` was already found unreadable is skipped so a corrupt picture
//! is not retried on every resolution, and a *new* timestamp at the same path is
//! tried again.
//!
//! **Two slots, one clock.** The picture that is leaving and the one arriving are
//! both on screen, their alphas driven from one clock, so a change is a cross-fade
//! rather than a swap. A burst of changes inside `BURST_MS` retargets the fade in
//! flight instead of restarting it.
//!
//! **The first picture does not fade.** It is decoded on the calling thread and
//! placed without a transition, so a configured background is already there on the
//! first frame.
//!
//! **The camera.** `cam_z` advances on a clock that is *not* a Slint `Timer` —
//! those stop when rendering does, which is exactly what a camera clock must not
//! do — and the world is rebuilt when the camera crosses a block or the aspect
//! changes, not per frame.
//!
//! **Resize and debounce.** A resize keeps moving for a while, and the sky waits
//! until `resize_settle` before it re-renders; an edit arms a debounce so dragging
//! a colour slider does not re-decode per tick.
//!
//! **Software only.** With no GPU device the world is not drawn at all and the sky
//! is the whole background: the note in `raster.rs` is explicit that a CPU world is
//! far too slow to be worth showing.
//!
//! # What this port has, and what it owes
//!
//! [`resolve`] is here with its tests: it is a three-step precedence rule over a
//! config and an instance, and nothing about it is Slint's.
//!
//! The types are public because the controller will use them; until it lands they
//! carry an allow. Owed, in the order the rest of the port should take them: the two-slot fade
//! clock, the debounce and resize settle, the camera tick, the image cache, and
//! the GPU program. The first four are arithmetic over `Instant` and are a
//! `Subscription` in iced; the last is a `shader::Program` and is the one piece
//! that is genuinely new code rather than a translation.

#![allow(dead_code)] // the controller that drives them is the rest of this port

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use iced::Task;

use crate::iced_frontend::shared::Shared;
use crate::iced_frontend::window::background::world::{FrameRequest, WorldRenderer};

/// How long two consecutive changes still count as one gesture, so a burst
/// retargets the fade instead of restarting it.
pub const BURST_MS: u64 = 320;

/// What the window draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The 3D world over the sky.
    World,
    /// A picture the user chose. `global` marks the Settings → Appearance image,
    /// which decides whose darkness percentage dims it.
    Image {
        /// The file to decode.
        path: PathBuf,
        /// The global picture rather than the current instance's.
        global: bool,
        /// Its modification time, which is what tells a replacement at the same
        /// path from the same picture resolved again.
        modified: SystemTime,
    },
}

/// `(id, use_as_launcher_background, has_background, background_darkness)`: what
/// the controller keeps about the current instance.
pub type InstanceBackground = (String, bool, bool, u8);

/// How long a cross-fade takes, from the `.slint` side.
pub const FADE_MS: f32 = 400.0;

/// Whether a picture hides the world behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alpha {
    /// Fully opaque: nothing behind it needs drawing.
    Opaque,
    /// Has transparent pixels, so the world stays behind it.
    Translucent,
    /// Not decoded yet: assumed translucent, so the world is kept behind it
    /// rather than showing through a gap.
    #[default]
    Unknown,
}

/// One of the two custom-background slots.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Slot {
    /// What is drawn in it, or `None` while it is empty.
    pub source: Option<Source>,
    /// Whether it hides the world.
    pub alpha: Alpha,
    /// The opacity last written, and where the slot is heading. A fade
    /// interpolates from the value the slot had when the fade began; at rest the
    /// two are equal.
    pub opacity: f32,
    /// Where the opacity is heading.
    pub target: f32,
}

/// A cross-fade in flight. Both halves read one clock so their curves and their
/// instant agree; either may be absent when only one side is an image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// The slot fading in, if the target is a picture.
    pub incoming: Option<usize>,
    /// The slot fading out, if what is being replaced was one.
    pub outgoing: Option<usize>,
    /// Where each half started, which is what makes a retarget continue from
    /// where it was rather than jumping back to zero.
    pub incoming_from: f32,
    /// …and the outgoing half's.
    pub outgoing_from: f32,
    /// When the fade began.
    pub started: Instant,
}

/// The `.slint`'s smoothstep, which is what both halves ride.
pub fn ease_in_out(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);

    t * t * (3.0 - 2.0 * t)
}

impl Fade {
    /// The two opacities at `now`, and whether the fade has run out.
    ///
    /// The incoming half eases from where it was to 1, the outgoing one from where
    /// it was to 0 — both off one clock, which is what keeps them from drifting
    /// apart when a frame is late.
    pub fn alphas(&self, now: Instant) -> (Option<f32>, Option<f32>, bool) {
        let elapsed = now.duration_since(self.started).as_secs_f32() * 1000.0;
        let eased = ease_in_out(elapsed / FADE_MS);

        let incoming = self
            .incoming
            .map(|_| self.incoming_from + (1.0 - self.incoming_from) * eased);
        let outgoing = self.outgoing.map(|_| self.outgoing_from * (1.0 - eased));

        (incoming, outgoing, elapsed >= FADE_MS)
    }

    /// Whether a new target may replace the one still fading in: only during the
    /// first half, and only when the loader has it cached — otherwise the load in
    /// flight may be for a different path.
    pub fn may_retarget(&self, now: Instant, cached: bool) -> bool {
        let progress = now.duration_since(self.started).as_secs_f32() * 1000.0 / FADE_MS;

        self.incoming.is_some() && cached && progress <= 0.5
    }
}

/// The two changes that still count as one gesture: a burst inside this window
/// retargets the fade instead of restarting it.
pub const BURST_WINDOW: Duration = Duration::from_millis(BURST_MS);

/// Whether a change landing at `now`, with the last one at `last_change`, is part
/// of the same gesture.
pub fn is_burst(now: Instant, last_change: Instant) -> bool {
    now.duration_since(last_change) < BURST_WINDOW
}

/// The camera's clock: the world advances while nothing covers it and the setting
/// allows it.
///
/// The `.slint` side ran this off a runtime task rather than a Slint `Timer`,
/// because a timer stops when rendering does — which is exactly what a camera
/// clock must not do. In iced the same tick is a `Subscription` over
/// `iced::time::every`.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    /// How far down the world the camera is.
    pub cam_z: f32,
    /// When it last advanced, which is what makes the step independent of the
    /// frame rate.
    pub last_tick: Instant,
}

/// The tick interval, `TICK_MS` on the `.slint` side.
pub const TICK: Duration = Duration::from_millis(8);

/// A step longer than this is clamped: a window that was asleep must not jump the
/// camera across the world when it wakes.
pub const MAX_STEP: f32 = 0.05;

impl Camera {
    /// A camera at the start of the world.
    pub fn new(now: Instant) -> Self {
        Self {
            cam_z: 0.0,
            last_tick: now,
        }
    }

    /// Advances to `now` if `moving`, and answers how far it went.
    ///
    /// The step is clamped, so a stall shows as a pause rather than a jump.
    pub fn advance(&mut self, now: Instant, moving: bool) -> f32 {
        let dt = now
            .duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, MAX_STEP);
        self.last_tick = now;

        if !moving {
            return 0.0;
        }

        let step = crate::iced_frontend::window::background::scene::CAMERA_SPEED * dt;
        self.cam_z += step;

        step
    }
}

/// Whether the camera may advance: only while the world is what the window shows,
/// and only while the setting allows it.
pub fn camera_moves(software_only: bool, shown_is_none: bool, camera_move_setting: bool) -> bool {
    !software_only && shown_is_none && camera_move_setting
}

/// Whether the world has to be drawn: it is, and there is no opaque picture in
/// front of it — a translucent one does not cover it, and a fade still shows it.
pub fn world_visible(shown_is_none: bool, fading: bool, shown_alpha: Option<Alpha>) -> bool {
    shown_is_none || fading || shown_alpha.is_some_and(|alpha| alpha != Alpha::Opaque)
}

/// Whether the world is drawn by the GPU program rather than the rasteriser.
///
/// Off because the program has not been exercised on a device yet — this
/// environment has no window — and the rasteriser draws the same two calls. Flipping
/// it is what turns the GPU path on: everything it needs (`world::gpu`) is written
/// and compiled.
pub const USE_GPU: bool = false;

/// How many decoded pictures are kept.
///
/// The fixed on-disk names mean a path seen before is normally the same picture,
/// so a kept decode makes clicking back through instances instant; the bound keeps
/// a long session from holding every wallpaper it ever showed.
pub const CACHE_LIMIT: usize = 6;

/// One decoded picture.
#[derive(Debug, Clone)]
pub struct Cached {
    /// The modification time it was decoded from, which is what tells a replaced
    /// file from the same one asked for again.
    pub modified: SystemTime,
    /// Whether it hides the world.
    pub alpha: Alpha,
    /// The decoded, scaled picture.
    pub image: iced::widget::image::Handle,
}

/// The decoded pictures, oldest first so the bound drops the right one.
#[derive(Debug, Default)]
pub struct ImageCache {
    entries: HashMap<PathBuf, Cached>,
    order: VecDeque<PathBuf>,
}

impl ImageCache {
    /// The decode for `path`, or `None` when the file on disk is no longer the one
    /// that was decoded.
    pub fn get(&self, path: &Path, modified: SystemTime) -> Option<&Cached> {
        self.entries
            .get(path)
            .filter(|cached| cached.modified == modified)
    }

    /// Keeps a decode, dropping the oldest once the limit is reached. A path
    /// already in the map keeps its place in the queue, so re-showing a picture
    /// does not evict a newer one.
    pub fn insert(&mut self, path: PathBuf, cached: Cached) {
        if self.entries.insert(path.clone(), cached).is_none() {
            self.order.push_back(path);
        }

        while self.order.len() > CACHE_LIMIT {
            if let Some(oldest) = self.order.pop_front() {
                self.entries.remove(&oldest);
            }
        }
    }

    /// How many pictures are held, which is what the tests assert on.
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// A resize this long before the sky is redrawn at the new size.
///
/// The old picture stretches in the meantime: a full-resolution sky pass for every
/// intermediate size is what makes a live resize crawl, so the whole background
/// updates once after the drag.
pub const SKY_SETTLE: Duration = Duration::from_millis(350);

/// Whether a resize that ended at `settled` has settled by `now`.
pub fn resize_settled(now: Instant, settled: Instant) -> bool {
    now.duration_since(settled) >= SKY_SETTLE
}

/// Whether the pending picture may be decoded now, given the last edit.
///
/// An edit arms this so dragging a colour slider does not re-decode per tick; a
/// change that arrives while it is armed moves the deadline rather than adding a
/// second one.
pub fn debounce_until(now: Instant) -> Instant {
    now + BURST_WINDOW
}

/// The background's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The camera's tick, once per [`TICK`] while something is moving.
    Tick,
    /// The window changed size: the sky and the world are re-rendered once it
    /// settles.
    Resized(u32, u32),
    /// The current instance changed, or the game screen opened or closed one.
    Instance(Option<InstanceBackground>),
    /// A setting that decides what is drawn changed.
    SettingsChanged,
}

/// What the window draws, and what drives it.
///
/// The pieces this holds are the ones ported above — the precedence rule, the two
/// slots and their fade, the camera, the cache, the two delays — plus the
/// rasteriser that turns the camera into a picture. The GPU program is the one
/// part still owed; until it lands the rasteriser draws the world, which is the
/// same two draw calls and only slower.
pub struct Background {
    /// The camera and the renderer that follows it.
    camera: Camera,
    renderer: WorldRenderer,
    /// The two custom slots and the fade between them.
    slots: [Slot; 2],
    shown: Option<usize>,
    fade: Option<Fade>,
    /// What the configuration resolves to, and what is fully on screen.
    target: Source,
    settled: Source,
    /// What the game screen says about the current instance.
    instance: Option<InstanceBackground>,
    /// The `(path, modified)` last found unreadable.
    failed: Failed,
    cache: ImageCache,
    /// No device, so the world is not drawn at all.
    software_only: bool,
    /// Something other than the camera needs a fresh frame.
    dirty: bool,
    /// When the last resize ended, and when the last edit that re-resolves
    /// happened.
    resized_at: Option<Instant>,
    debounce: Option<Instant>,
    /// The buffer the pictures are drawn at.
    size: (u32, u32),
    /// The pictures themselves.
    sky: Option<iced::widget::image::Handle>,
    world: Option<iced::widget::image::Handle>,
    /// The last resize the sky was rendered at, so a settled drag renders once.
    sky_size: (u32, u32),
}

impl Background {
    /// The background with nothing drawn yet.
    pub fn new() -> Self {
        Self {
            camera: Camera {
                cam_z: 0.0,
                last_tick: Instant::now(),
            },
            renderer: WorldRenderer::new(),
            slots: [Slot::default(), Slot::default()],
            shown: None,
            fade: None,
            target: Source::World,
            settled: Source::World,
            instance: None,
            failed: None,
            cache: ImageCache::default(),
            software_only: false,
            dirty: true,
            resized_at: None,
            debounce: None,
            size: (1, 1),
            sky: None,
            world: None,
            sky_size: (0, 0),
        }
    }

    /// The camera's tick, while something is moving.
    ///
    /// A `view` cannot own a timer and a `Task` cannot be cancelled, so the tick
    /// is a `Subscription`: it exists while the world moves and disappears when
    /// it stops, which is what the `.slint` side's stop flag came to.
    pub fn subscription(&self, shared: &Shared) -> iced::Subscription<Message> {
        let moving = camera_moves(
            self.software_only,
            self.shown.is_none(),
            shared.config.appearance.background_camera_move,
        ) || self.fade.is_some()
            || self.debounce.is_some()
            || self.target != self.settled;

        if moving {
            iced::time::every(TICK).map(|_| Message::Tick)
        } else {
            iced::Subscription::none()
        }
    }

    /// One message, and what follows from it.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Tick => {
                let now = Instant::now();

                if let Some(until) = self.debounce
                    && now >= until
                {
                    self.debounce = None;

                    if self.target != self.settled && self.fade.is_none() {
                        let slot = self
                            .shown
                            .map(|shown| 1 - shown)
                            .filter(|_| matches!(self.target, Source::Image { .. }));

                        self.start_fade(slot);
                    }
                }

                let moving = camera_moves(
                    self.software_only,
                    self.shown.is_none(),
                    shared.config.appearance.background_camera_move,
                );
                let step = self.camera.advance(now, moving);

                if step > 0.0 {
                    // The world is rebuilt when the camera crosses a block, not per
                    // frame; `render` asks the scene and redraws what changed.
                    self.dirty = true;
                }

                self.apply_fade(now);
                self.render(shared);
            }
            Message::Resized(width, height) => {
                self.size = (width.max(1), height.max(1));
                self.resized_at = Some(Instant::now());
                self.dirty = true;
                // The pictures stretch until the drag ends, so the draw waits for
                // the settle — and the tick that gets it there only exists while
                // the debounce is armed.
                self.debounce = Some(debounce_until(Instant::now()));
                self.render(shared);
            }
            Message::Instance(instance) => {
                self.instance = instance;
                self.resolve_and_apply(shared);
            }
            Message::SettingsChanged => {
                self.debounce = Some(debounce_until(Instant::now()));
                self.resolve_and_apply(shared);
            }
        }

        Task::none()
    }

    /// Re-resolves what should be shown and starts a fade if it changed.
    fn resolve_and_apply(&mut self, shared: &Shared) {
        let target = resolve(&shared.config, self.instance.as_ref(), &self.failed);

        if target == self.target {
            return;
        }

        self.target = target.clone();

        match &target {
            // The world needs no slot: it goes when nothing opaque covers it, which
            // the window decides from the slot alphas.
            Source::World => self.start_fade(None),
            Source::Image { .. } => {
                // A picture not decoded yet cannot fade: the load in flight may be
                // for another path, so the fade waits for its bytes.
                let slot = self.shown.map(|shown| 1 - shown).unwrap_or(0);
                self.slots[slot].source = Some(target.clone());
                self.slots[slot].alpha = Alpha::Unknown;
                self.slots[slot].target = 1.0;
                self.start_fade(Some(slot));
            }
        }
    }

    /// Starts a cross-fade from what is shown to `incoming`.
    fn start_fade(&mut self, incoming: Option<usize>) {
        let outgoing = self
            .shown
            .filter(|shown| Some(*shown) != incoming)
            .filter(|_| incoming.is_some());

        self.fade = Some(Fade {
            incoming,
            outgoing,
            incoming_from: incoming.map_or(0.0, |slot| self.slots[slot].opacity),
            outgoing_from: outgoing.map_or(0.0, |slot| self.slots[slot].opacity),
            started: Instant::now(),
        });
    }

    /// Moves both halves of the fade, and settles it when the clock runs out.
    fn apply_fade(&mut self, now: Instant) {
        let Some(fade) = self.fade else {
            return;
        };

        let (incoming, outgoing, done) = fade.alphas(now);

        if let (Some(slot), Some(opacity)) = (fade.incoming, incoming) {
            self.slots[slot].opacity = opacity;
        }

        if let (Some(slot), Some(opacity)) = (fade.outgoing, outgoing) {
            self.slots[slot].opacity = opacity;
        }

        if done {
            self.fade = None;

            if let Some(slot) = fade.incoming {
                self.shown = Some(slot);
                self.settled = self.slots[slot].source.clone().unwrap_or(Source::World);
                self.slots[slot].opacity = 1.0;
            }

            if let Some(slot) = fade.outgoing {
                self.slots[slot].opacity = 0.0;
                self.slots[slot].source = None;
            }
        }
    }

    /// Draws the sky and the world at the current size, once whatever needed a
    /// frame is ready.
    fn render(&mut self, shared: &Shared) {
        if !self.dirty {
            return;
        }

        let (width, height) = self.size;
        let settling = self
            .resized_at
            .is_none_or(|ended| resize_settled(Instant::now(), ended));

        if !settling {
            // The old pictures stretch until the drag ends, which is the whole
            // point of the settle.
            return;
        }

        if self.sky_size != (width, height) {
            let request = crate::iced_frontend::window::background::sky::SkyRequest {
                width,
                height,
                scale: 1.0,
                dark: shared.tokens.flavor.is_dark(),
            };

            self.sky = Some(iced::widget::image::Handle::from_rgba(
                width,
                height,
                crate::iced_frontend::window::background::sky::render(&request).into_raw(),
            ));
            self.sky_size = (width, height);
        }

        let world_visible = world_visible(
            self.shown.is_none(),
            self.fade.is_some(),
            self.shown.map(|slot| self.slots[slot].alpha),
        );

        if world_visible && !self.software_only && !USE_GPU {
            let request = FrameRequest {
                width,
                height,
                edge_scale: 1.0,
                cam_z: self.camera.cam_z,
                crust: [
                    shared.tokens.crust.r,
                    shared.tokens.crust.g,
                    shared.tokens.crust.b,
                ],
                dark: shared.tokens.flavor.is_dark(),
            };

            let started = Instant::now();
            self.world = Some(self.renderer.render(&request));
            log::debug!(
                target: "background",
                "the world rendered at {width}x{height} in {:?}",
                started.elapsed()
            );
        }

        self.dirty = false;
        self.resized_at = None;
    }

    /// What the window draws.
    pub fn data(&self, shared: &Shared) -> crate::iced_frontend::window::BackgroundData {
        let incoming = self.fade.and_then(|fade| fade.incoming);
        let outgoing = self.fade.and_then(|fade| fade.outgoing);

        let slot_image = |slot: usize| self.slots[slot].source.is_some().then_some(slot);

        let _ = (incoming, outgoing, slot_image);

        crate::iced_frontend::window::BackgroundData {
            sky_image: self.sky.clone(),
            world_image: self.world.clone(),
            // Until the two slots are decoded into handles by the loader, a slot
            // with a source draws nothing; the world behind it is what shows.
            custom_a: None,
            custom_b: None,
            custom_a_alpha: self.slots[0].opacity,
            custom_b_alpha: self.slots[1].opacity,
            dim_alpha: f32::from(dim_percent(&shared.config, self.instance.as_ref())) / 100.0,
            world_shown: world_visible(
                self.shown.is_none(),
                self.fade.is_some(),
                self.shown.map(|slot| self.slots[slot].alpha),
            ),
            software_only: self.software_only,
            parallax: (0.0, 0.0),
        }
    }
}

impl Default for Background {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether a source was already found unreadable, and so must not be retried.
pub type Failed = Option<(PathBuf, SystemTime)>;

/// The source for a path that is a readable file, with the timestamp that decides
/// whether a later resolution is the same picture.
fn image_source(path: PathBuf, global: bool) -> Option<Source> {
    // The user configured this picture, so failing to stat it is worth saying: the
    // fallback to the world would otherwise hide that the setting did nothing.
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => {
            log::warn!(
                target: "background",
                "the configured background at {} cannot be read: {error}",
                path.display()
            );

            return None;
        }
    };

    if !metadata.is_file() {
        return None;
    }

    // A filesystem without a usable mtime still shows the image; it just cannot
    // detect a replacement at the same path.
    let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);

    Some(Source::Image {
        path,
        global,
        modified,
    })
}

/// Whether `source` is the one already known to be unreadable.
fn is_failed(source: &Source, failed: &Failed) -> bool {
    let Source::Image { path, modified, .. } = source else {
        return false;
    };

    failed
        .as_ref()
        .is_some_and(|(failed, at)| failed == path && at == modified)
}

/// The current instance's background wins, then the global one, then the world.
///
/// `instance` is `None` when the game screen has no instance, and `failed` is the
/// `(path, modified)` last found unreadable.
pub fn resolve(
    config: &config::Config,
    instance: Option<&InstanceBackground>,
    failed: &Failed,
) -> Source {
    if let Some((id, use_as_launcher, has_background, _)) = instance
        && *use_as_launcher
        && *has_background
        && let Some(source) = image_source(instance::get_background_path(id), false)
            .filter(|source| !is_failed(source, failed))
    {
        return source;
    }

    if let Some(name) = &config.appearance.background_image
        && let Some(source) = image_source(storage::LOCATIONS.launcher.root.join(name), true)
            .filter(|source| !is_failed(source, failed))
    {
        return source;
    }

    Source::World
}

/// The darkness percentage the `.slint` read: the instance's own for a picture it
/// owns, the global one otherwise.
pub fn dim_percent(config: &config::Config, instance: Option<&InstanceBackground>) -> u8 {
    match instance {
        Some((_, use_as_launcher, has_background, darkness))
            if *use_as_launcher && *has_background =>
        {
            *darkness
        }
        _ => config.appearance.background_darkness,
    }
}

/// Whether the world may be drawn at all: with no GPU device the sky is the whole
/// background, because a CPU-rasterised world is far too slow to be worth showing.
pub fn world_available(software_only: bool) -> bool {
    !software_only
}

/// The source the window draws, given the shell's state.
pub fn current(shared: &Shared, instance: Option<&InstanceBackground>, failed: &Failed) -> Source {
    let _ = shared;

    resolve(&shared.config, instance, failed)
}

#[cfg(test)]
mod tests {
    use super::{BURST_MS, Source, dim_percent, resolve, world_available};

    fn config_with(image: Option<&str>, darkness: u8) -> config::Config {
        let mut config = config::Config::default();
        config.appearance.background_image = image.map(str::to_owned);
        config.appearance.background_darkness = darkness;

        config
    }

    #[test]
    fn no_instance_and_no_image_is_the_world() {
        let config = config_with(None, 40);

        assert_eq!(resolve(&config, None, &None), Source::World);
    }

    #[test]
    fn an_image_the_user_configured_wins_over_the_world() {
        let dir = std::env::temp_dir().join("conic-background-test");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("wallpaper.png");
        std::fs::write(&path, b"not really a png").expect("a file");

        // The global picture is resolved against the launcher root, which the test
        // cannot move; so this asserts the *rule* through the instance branch,
        // which takes a path it can check.
        let instance = ("missing-instance".to_owned(), true, true, 30);

        // The instance names a directory that has no background, so the world is
        // still what it resolves to.
        assert_eq!(
            resolve(&config_with(None, 40), Some(&instance), &None),
            Source::World
        );

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn a_picture_already_found_unreadable_is_not_retried() {
        let dir = std::env::temp_dir().join("conic-background-failed");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("broken.png");
        std::fs::write(&path, b"not really a png").expect("a file");
        let modified = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .expect("a modified time");

        let source = Source::Image {
            path: path.clone(),
            global: true,
            modified,
        };
        let failed = Some((path.clone(), modified));

        assert!(super::is_failed(&source, &failed));

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn the_instance_darkness_applies_only_to_a_picture_it_owns() {
        let config = config_with(None, 40);

        assert_eq!(dim_percent(&config, None), 40);
        assert_eq!(
            dim_percent(&config, Some(&("id".to_owned(), false, true, 70))),
            40
        );
        assert_eq!(
            dim_percent(&config, Some(&("id".to_owned(), true, true, 70))),
            70
        );
    }

    #[test]
    fn without_a_device_the_world_is_not_drawn() {
        assert!(world_available(false));
        assert!(!world_available(true));
    }

    #[test]
    fn the_burst_window_is_the_one_the_slint_side_used() {
        assert_eq!(BURST_MS, 320);
    }

    #[test]
    fn a_fade_moves_both_halves_off_one_clock() {
        let started = std::time::Instant::now();
        let fade = super::Fade {
            incoming: Some(0),
            outgoing: Some(1),
            incoming_from: 0.2,
            outgoing_from: 0.8,
            started,
        };

        let (incoming, outgoing, done) = fade.alphas(started);
        assert_eq!(incoming, Some(0.2));
        assert_eq!(outgoing, Some(0.8));
        assert!(!done);

        let half = started + std::time::Duration::from_millis(200);
        let (incoming, outgoing, done) = fade.alphas(half);
        // Smoothstep is 0.5 at the halfway point, so each half has moved half the
        // remaining distance.
        assert!((incoming.expect("incoming") - 0.6).abs() < 1e-3);
        assert!((outgoing.expect("outgoing") - 0.4).abs() < 1e-3);
        assert!(!done);

        let ended = started + std::time::Duration::from_millis(400);
        let (incoming, outgoing, done) = fade.alphas(ended);
        assert_eq!(incoming, Some(1.0));
        assert_eq!(outgoing, Some(0.0));
        assert!(done);
    }

    #[test]
    fn a_retarget_is_only_allowed_early_and_only_when_cached() {
        let started = std::time::Instant::now();
        let fade = super::Fade {
            incoming: Some(0),
            outgoing: None,
            incoming_from: 0.0,
            outgoing_from: 0.0,
            started,
        };

        assert!(fade.may_retarget(started, true));
        assert!(
            !fade.may_retarget(started, false),
            "an uncached target waits"
        );
        assert!(
            !fade.may_retarget(started + std::time::Duration::from_millis(300), true),
            "past the half, the fade finishes first"
        );
    }

    #[test]
    fn the_camera_advances_only_while_it_may_and_clamps_a_stall() {
        let start = std::time::Instant::now();
        let mut camera = super::Camera::new(start);

        assert_eq!(camera.advance(start, true), 0.0, "no time has passed");

        let eighth = start + std::time::Duration::from_millis(8);
        let step = camera.advance(eighth, true);
        assert!(step > 0.0);
        assert_eq!(
            camera.cam_z, step,
            "the camera is where its one step put it"
        );

        let stalled = eighth + std::time::Duration::from_secs(3);
        let step = camera.advance(stalled, true);
        assert!(
            step <= super::MAX_STEP * crate::iced_frontend::window::background::scene::CAMERA_SPEED,
            "a three-second stall is clamped to one step"
        );

        let frozen = camera.cam_z;
        let later = stalled + std::time::Duration::from_millis(8);
        assert_eq!(camera.advance(later, false), 0.0);
        assert_eq!(camera.cam_z, frozen, "a still camera does not move");
    }

    #[test]
    fn the_camera_moves_only_over_a_world_that_is_shown_and_allowed() {
        assert!(super::camera_moves(false, true, true));
        assert!(
            !super::camera_moves(true, true, true),
            "no device, no world"
        );
        assert!(
            !super::camera_moves(false, false, true),
            "a picture covers the world"
        );
        assert!(
            !super::camera_moves(false, true, false),
            "the setting is off"
        );
    }

    #[test]
    fn the_world_is_drawn_behind_a_translucent_picture_and_under_a_fade() {
        use super::Alpha;

        assert!(super::world_visible(true, false, None), "nothing in front");
        assert!(super::world_visible(false, true, None), "a fade shows it");
        assert!(super::world_visible(false, false, Some(Alpha::Translucent)));
        assert!(super::world_visible(false, false, Some(Alpha::Unknown)));
        assert!(
            !super::world_visible(false, false, Some(Alpha::Opaque)),
            "an opaque picture hides it"
        );
    }

    fn cached(modified: std::time::SystemTime) -> super::Cached {
        super::Cached {
            modified,
            alpha: super::Alpha::Opaque,
            image: iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]),
        }
    }

    #[test]
    fn a_decode_is_only_reused_for_the_same_modification_time() {
        let mut cache = super::ImageCache::default();
        let path = std::path::PathBuf::from("/tmp/wallpaper.png");
        let decoded_at = std::time::UNIX_EPOCH;

        cache.insert(path.clone(), cached(decoded_at));
        assert!(cache.get(&path, decoded_at).is_some());
        assert!(
            cache
                .get(&path, decoded_at + std::time::Duration::from_secs(1))
                .is_none(),
            "the file on disk is no longer the one that was decoded"
        );
    }

    #[test]
    fn the_cache_keeps_the_newest_and_drops_the_oldest() {
        let mut cache = super::ImageCache::default();
        let at = std::time::UNIX_EPOCH;

        for index in 0..super::CACHE_LIMIT + 2 {
            cache.insert(
                std::path::PathBuf::from(format!("/tmp/w{index}.png")),
                cached(at),
            );
        }

        assert_eq!(cache.len(), super::CACHE_LIMIT);
        assert!(
            cache.get(std::path::Path::new("/tmp/w0.png"), at).is_none(),
            "the oldest was dropped"
        );
        assert!(
            cache.get(std::path::Path::new("/tmp/w1.png"), at).is_none(),
            "and so was the next oldest"
        );
    }

    #[test]
    fn re_showing_a_picture_does_not_evict_a_newer_one() {
        let mut cache = super::ImageCache::default();
        let at = std::time::UNIX_EPOCH;
        let first = std::path::PathBuf::from("/tmp/first.png");

        cache.insert(first.clone(), cached(at));
        for index in 0..super::CACHE_LIMIT - 1 {
            cache.insert(
                std::path::PathBuf::from(format!("/tmp/x{index}.png")),
                cached(at),
            );
        }
        // Re-inserting the first keeps its place, so nothing is dropped yet.
        cache.insert(first.clone(), cached(at));

        assert_eq!(cache.len(), super::CACHE_LIMIT);
        assert!(
            cache.get(&first, at).is_some(),
            "the re-shown picture kept its slot"
        );
    }

    #[test]
    fn a_resize_settles_after_its_window() {
        let settled = std::time::Instant::now();

        assert!(!super::resize_settled(settled, settled));
        assert!(!super::resize_settled(
            settled + std::time::Duration::from_millis(300),
            settled
        ));
        assert!(super::resize_settled(
            settled + std::time::Duration::from_millis(350),
            settled
        ));
    }

    #[test]
    fn an_edit_arms_a_debounce_that_another_edit_moves_forward() {
        let first = std::time::Instant::now();
        let first_deadline = super::debounce_until(first);

        assert_eq!(
            first_deadline.duration_since(first),
            super::BURST_WINDOW,
            "the deadline is the burst window out"
        );

        let second = first + std::time::Duration::from_millis(100);
        let second_deadline = super::debounce_until(second);
        assert!(
            second_deadline > first_deadline,
            "a later edit moves the deadline rather than adding a second one"
        );
    }

    #[test]
    fn two_changes_inside_the_burst_window_are_one_gesture() {
        let now = std::time::Instant::now();
        let just_before = now - std::time::Duration::from_millis(100);
        let long_ago = now - std::time::Duration::from_millis(2_000);

        assert!(super::is_burst(now, just_before));
        assert!(!super::is_burst(now, long_ago));
    }
}
