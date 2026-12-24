// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/components/background/controller.rs`: which picture the window shows, and
//! the cross-fade between two of them.
//!
//! The `.slint` side is a 1,453-line state machine around a 3D world renderer. The
//! world is gone — the launcher draws a picture or the window colour — so what is
//! left is the part that was never about the world:
//!
//! **Resolution.** [`resolve`] asks three questions in order and takes the first
//! yes: does the current instance carry a background and mark it *use as launcher
//! background*; does `AppConfig.appearance.background_image` name a file under the
//! launcher root; and, failing both, nothing (the window colour). A file whose
//! `(path, modified)` was already found unreadable is skipped, so a corrupt picture
//! is not retried on every resolution, while a *new* timestamp at the same path is
//! tried again.
//!
//! **Two slots, one clock.** The picture that is leaving and the one arriving are
//! both on screen, their alphas driven from one clock, so a change is a cross-fade
//! rather than a swap: 400ms, smoothstep, the incoming half rising from wherever
//! it was to 1 and the outgoing falling from wherever it was to 0.
//!
//! **A burst retargets.** Two changes inside 500ms are one gesture: the second
//! replaces the picture of the slot still fading in, while the fade is in its first
//! half, rather than restarting. A change while a fade is already past its middle
//! waits for it — and a further change inside that wait only *arms* the 200ms
//! debounce rather than queueing twice.
//!
//! **The first picture does not fade.** It is decoded on the calling thread and
//! placed without a transition, so a configured background is on the first frame.
//!
//! **The dim is composited.** Each slot's darkness is its owner's — the instance's
//! own for a picture it owns, the global setting otherwise — weighted by the part of
//! the window the slot covers, so cross-fading between two darknesses does not
//! lighten in the middle.
//!
//! **The parallax.** The picture sits in a wrapper larger than the window, and
//! the pointer moves it by up to 4px, eased over 35ms: entering, leaving and
//! flicking across the edge all ease rather than jump.
//!
//! **The edge overlays.** Opening the settings drawer or the notification centre
//! asks the shell to shift the screen horizontally, as osu's
//! `adjustGlobalScreenOffset` does: the left drawer pushes it right and the right
//! centre pushes it left, each by 5% of its width, damped continuously over 100ms.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use iced::Task;
use iced::widget::image::Handle;

use crate::shared::Shared;

/// How long a cross-fade takes, from the `.slint` side.
pub const FADE_MS: f32 = 400.0;

/// Two changes inside this window are one gesture.
pub const BURST_MS: u64 = 500;

/// How long a queue of bursts waits before the fade it was arming starts.
pub const DEBOUNCE_MS: u64 = 200;

/// How many decoded pictures are kept: the fixed on-disk names mean a path seen
/// before is normally the same picture, and the bound keeps a long session from
/// holding every wallpaper it ever showed.
pub const CACHE_LIMIT: usize = 6;

/// The longest edge a picture is kept at, which bounds what an 8K wallpaper costs.
pub const IMAGE_MAX_EDGE: u32 = 2560;

/// How far the parallax moves the picture, in logical pixels.
pub const MAX_OFFSET: f32 = 4.0;

/// The parallax time constant, in seconds: every change eases, so a pointer
/// flicking in and out moves the picture a little rather than flashing.
pub const PARALLAX_EASE_SECS: f32 = 0.035;

/// osu's `SIDE_OVERLAY_OFFSET_RATIO`: how far an open edge overlay pushes the
/// screen, as a share of the overlay's width.
pub const OVERLAY_OFFSET_RATIO: f32 = 0.05;

/// osu's `DampContinuously` half-time for the edge-overlay offset, in
/// milliseconds: every 100ms covers half the remaining distance.
pub const OVERLAY_OFFSET_HALF_TIME_MS: f32 = 100.0;

/// The clock a fade and the parallax advance on. Faster than any display, so the
/// steps come from real elapsed time rather than the interval.
pub const TICK: Duration = Duration::from_millis(8);

/// What the window draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Nothing of the user's: the window colour shows.
    Nothing,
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

/// Whether a picture hides what is behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alpha {
    /// Fully opaque.
    Opaque,
    /// Has transparent pixels.
    Translucent,
    /// Not decoded yet, which is treated as translucent rather than assumed.
    #[default]
    Unknown,
}

/// One of the two slots.
#[derive(Debug, Clone, Default)]
pub struct Slot {
    pub source: Option<Source>,
    /// The decoded picture, if this slot has one.
    pub image: Option<Handle>,
    pub alpha: Alpha,
    /// The opacity last written to the window, and where the slot is heading. A
    /// fade interpolates from the value the slot had when the fade began; at rest
    /// the two are equal.
    pub opacity: f32,
    pub target: f32,
}

/// A cross-fade in flight. Both halves share one clock so they move together;
/// either may be absent when only one side is a picture.
#[derive(Debug, Clone, Copy)]
pub struct Fade {
    pub incoming: Option<usize>,
    pub outgoing: Option<usize>,
    pub incoming_from: f32,
    pub outgoing_from: f32,
    pub started: Instant,
}

impl Fade {
    /// The two opacities at `now`, and whether the fade has run out.
    ///
    /// The incoming half rises from where it was to 1, the outgoing one falls from
    /// where it was to 0 — both off one clock, which is what keeps them from
    /// drifting apart when a frame is late.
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

/// The `.slint`'s `ease`: smoothstep, `t²(3-2t)`.
pub fn ease_in_out(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Whether a change landing at `now`, with the last one at `last_change`, is part
/// of the same gesture.
pub fn is_burst(now: Instant, last_change: Instant) -> bool {
    now.duration_since(last_change) < Duration::from_millis(BURST_MS)
}

/// Whether a burst queue waits until `until` before starting its fade.
pub fn debounce_until(now: Instant) -> Instant {
    now + Duration::from_millis(DEBOUNCE_MS)
}

/// One decoded picture.
#[derive(Debug, Clone)]
pub struct Cached {
    /// The modification time it was decoded from, which is what tells a replaced
    /// file from the same one asked for again.
    pub modified: SystemTime,
    pub alpha: Alpha,
    pub image: Handle,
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
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// The background's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The fade or the parallax clock, once per [`TICK`] while either is in flight.
    Tick,
    /// The current instance changed, or a setting that decides the picture did.
    SettingsChanged,
    /// What the game screen says about the current instance.
    Instance(Option<InstanceBackground>),
    /// The pointer, in logical window coordinates, or `None` once it leaves.
    Pointer(Option<(f32, f32)>),
    /// The window's size, which the parallax normalises the pointer against.
    Resized(f32, f32),
    /// Which edge overlays are open: settings on the left, notifications on the
    /// right.
    Overlays { settings: bool, notifications: bool },
    /// A decode finished. The generation drops a reply for a picture nobody is
    /// waiting for any more.
    Loaded {
        generation: u64,
        slot: usize,
        path: PathBuf,
        modified: SystemTime,
        result: Box<Result<(Alpha, Handle), String>>,
    },
}

/// What the window draws, and the clock that moves it.
pub struct Background {
    /// The two slots and the fade between them.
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
    /// The in-flight decode's number, so a stale reply is dropped.
    generation: u64,
    /// When the last change resolved, and when a burst queue may start its fade.
    last_change: Instant,
    debounce: Option<Instant>,
    /// The window size, for the parallax's normalisation.
    size: (f32, f32),
    /// The pointer, and the eased offset the wrapper is drawn at.
    pointer: Option<(f32, f32)>,
    parallax: (f32, f32),
    /// Whether the settings drawer and the notification centre are open.
    settings_open: bool,
    notifications_open: bool,
    /// The horizontal offset the open edge overlays ask for, eased continuously.
    overlay_shift: f32,
    /// When the clock last ran, so the parallax step is time-based.
    last_tick: Instant,
    /// Whether the first resolution has happened: it is placed without a fade.
    initialized: bool,
}

impl Background {
    /// The background with nothing drawn yet.
    pub fn new() -> Self {
        let now = Instant::now();

        Self {
            slots: [Slot::default(), Slot::default()],
            shown: None,
            fade: None,
            target: Source::Nothing,
            settled: Source::Nothing,
            instance: None,
            failed: None,
            cache: ImageCache::default(),
            generation: 0,
            last_change: now,
            debounce: None,
            size: (0.0, 0.0),
            pointer: None,
            parallax: (0.0, 0.0),
            settings_open: false,
            notifications_open: false,
            overlay_shift: 0.0,
            last_tick: now,
            initialized: false,
        }
    }

    /// The clock, while anything moves.
    pub fn subscription(&self, shared: &Shared) -> iced::Subscription<Message> {
        if self.busy(shared) {
            iced::time::every(TICK).map(|_| Message::Tick)
        } else {
            iced::Subscription::none()
        }
    }

    /// One message, and what follows from it.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        // A message that wakes an idle clock starts it from now, so the first
        // tick does not carry the whole time the clock was asleep.
        if !matches!(message, Message::Tick) && !self.busy(shared) {
            self.last_tick = Instant::now();
        }

        match message {
            Message::Tick => {
                let now = Instant::now();
                let dt = now.duration_since(self.last_tick).as_secs_f32();
                self.last_tick = now;
                let mut task = Task::none();

                if let Some(until) = self.debounce
                    && now >= until
                {
                    self.debounce = None;

                    if self.target != self.settled && self.fade.is_none() {
                        let target = self.target.clone();
                        task = self.start_fade(target, now);
                    }
                }

                self.apply_fade(now);
                self.push_parallax(shared, dt);
                self.push_overlay_shift(dt);

                task
            }
            Message::SettingsChanged => {
                // A config edit re-resolves, and a burst of edits — dragging a
                // colour slider — only arms the debounce.
                self.refresh(shared)
            }
            Message::Instance(instance) => {
                self.instance = instance;

                self.refresh(shared)
            }
            Message::Pointer(position) => {
                self.pointer = position;

                Task::none()
            }
            Message::Resized(width, height) => {
                self.size = (width, height);

                Task::none()
            }
            Message::Overlays {
                settings,
                notifications,
            } => {
                self.settings_open = settings;
                self.notifications_open = notifications;

                Task::none()
            }
            Message::Loaded {
                generation,
                slot,
                path,
                modified,
                result,
            } => {
                if generation != self.generation {
                    return Task::none();
                }

                match *result {
                    Ok((alpha, image)) => {
                        self.cache.insert(
                            path.clone(),
                            Cached {
                                modified,
                                alpha,
                                image: image.clone(),
                            },
                        );
                        self.slots[slot].alpha = alpha;
                        self.slots[slot].image = Some(image);

                        // The fade that was waiting on these bytes starts now.
                        if self.fade.is_none() && self.slots[slot].target > 0.0 {
                            let outgoing = self.shown.filter(|shown| *shown != slot);
                            self.begin_fade(Some(slot), Instant::now());
                            let _ = outgoing;
                        }
                    }
                    Err(error) => {
                        log::warn!("failed to load '{}': {error}", path.display());
                        // Remembering the file is what stops a corrupt picture from
                        // being retried on every resolution: it falls back to
                        // nothing, not to an endless decode.
                        self.failed = Some((path, modified));
                        return self.refresh(shared);
                    }
                }

                Task::none()
            }
        }
    }

    /// `refresh`: re-resolves, and starts a fade, retargets one, or arms the
    /// debounce, as the original did.
    fn refresh(&mut self, shared: &Shared) -> Task<Message> {
        let target = resolve(&shared.config, self.instance.as_ref(), &self.failed);
        let now = Instant::now();

        if !self.initialized {
            self.initialized = true;
            self.initialize(target, now);

            return Task::none();
        }

        if target == self.target {
            return Task::none();
        }

        let burst = is_burst(now, self.last_change);
        self.target = target.clone();
        self.last_change = now;

        if self.fade.is_some() {
            if !self.retarget(&target, now) {
                // Already past the midpoint: this waits for the fade in flight.
                self.debounce = Some(debounce_until(now));
            }

            return Task::none();
        }

        if burst {
            self.debounce = Some(debounce_until(now));

            return Task::none();
        }

        self.start_fade(target, now)
    }

    /// The first resolution: decoded on the calling thread and placed without a
    /// cross-fade, so a configured background is on the first frame rather than
    /// fading in over the window colour.
    fn initialize(&mut self, target: Source, now: Instant) {
        self.target = target.clone();

        let Source::Image { path, modified, .. } = &target else {
            self.settled = Source::Nothing;

            return;
        };

        match decode(path) {
            Ok((decoded, alpha)) => {
                let image = to_handle(&decoded);
                self.cache.insert(
                    path.clone(),
                    Cached {
                        modified: *modified,
                        alpha,
                        image: image.clone(),
                    },
                );
                self.slots[0].source = Some(target.clone());
                self.slots[0].image = Some(image);
                self.slots[0].alpha = alpha;
                self.slots[0].opacity = 1.0;
                self.slots[0].target = 1.0;
                self.shown = Some(0);
                self.settled = target;
            }
            Err(error) => {
                log::warn!("failed to load '{}': {error}", path.display());
                self.failed = Some((path.clone(), *modified));
                self.target = Source::Nothing;
                self.settled = Source::Nothing;
            }
        }

        self.last_tick = now;
    }

    /// Replaces the picture of the slot still fading in, and reports whether it
    /// took the target.
    fn retarget(&mut self, target: &Source, now: Instant) -> bool {
        let Some(fade) = self.fade else {
            return false;
        };
        let Some(incoming) = fade.incoming else {
            return false;
        };
        let Source::Image { path, modified, .. } = target else {
            return false;
        };
        let Some(cached) = self.cache.get(path, *modified) else {
            return false;
        };
        if !fade.may_retarget(now, true) {
            return false;
        }

        let (alpha, image) = (cached.alpha, cached.image.clone());
        self.slots[incoming].source = Some(target.clone());
        self.slots[incoming].alpha = alpha;
        self.slots[incoming].image = Some(image);

        true
    }

    /// `start-fade`: from what is shown to `target`.
    fn start_fade(&mut self, target: Source, now: Instant) -> Task<Message> {
        match target {
            Source::Nothing => match self.shown {
                Some(slot) => {
                    self.slots[slot].target = 0.0;
                    let from = self.slots[slot].opacity;
                    self.fade = Some(Fade {
                        incoming: None,
                        outgoing: Some(slot),
                        incoming_from: 0.0,
                        outgoing_from: from,
                        started: now,
                    });
                    self.apply_fade(now);
                }
                None => self.settled = Source::Nothing,
            },
            Source::Image {
                ref path, modified, ..
            } => {
                let slot = 1 - self.shown.unwrap_or(1);
                self.slots[slot].source = Some(target.clone());
                // The slot is heading for full opacity even while its decode is
                // still in flight; `Loaded` starts the fade only for a slot that
                // is wanted. Without this a picture decoded after a removal never
                // shows until the next restart.
                self.slots[slot].target = 1.0;

                match self.cache.get(path, modified) {
                    Some(cached) => {
                        self.slots[slot].alpha = cached.alpha;
                        self.slots[slot].image = Some(cached.image.clone());
                        self.begin_fade(Some(slot), now);
                    }
                    None => {
                        // Assume translucent until decoded, so nothing is pulled
                        // from under a picture that turns out to have holes. The
                        // decode is the caller's task, below.
                        self.slots[slot].alpha = Alpha::Unknown;
                    }
                }
            }
        }

        self.last_tick = now;

        // A picture that is not cached yet is decoded here, and the fade it was
        // meant for starts when the bytes land.
        match &self.target {
            Source::Image { path, modified, .. }
                if self.slots[1 - self.shown.unwrap_or(1)].image.is_none() =>
            {
                self.load(path.clone(), *modified, 1 - self.shown.unwrap_or(1))
            }
            _ => Task::none(),
        }
    }

    /// Starts the cross-fade into `incoming` from what is shown.
    fn begin_fade(&mut self, incoming: Option<usize>, now: Instant) {
        let outgoing = self
            .shown
            .filter(|shown| Some(*shown) != incoming)
            .filter(|_| incoming.is_some());

        if let Some(slot) = incoming {
            self.slots[slot].target = 1.0;
        }

        if let Some(slot) = outgoing {
            self.slots[slot].target = 0.0;
        }

        self.fade = Some(Fade {
            incoming,
            outgoing,
            incoming_from: incoming.map_or(0.0, |slot| self.slots[slot].opacity),
            outgoing_from: outgoing.map_or(0.0, |slot| self.slots[slot].opacity),
            started: now,
        });
        self.apply_fade(now);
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
                self.settled = self.slots[slot].source.clone().unwrap_or(Source::Nothing);
                self.slots[slot].opacity = 1.0;
            } else {
                self.shown = None;
                self.settled = Source::Nothing;
            }

            if let Some(slot) = fade.outgoing {
                self.slots[slot].opacity = 0.0;
                self.slots[slot].source = None;
                self.slots[slot].image = None;
            }
        }
    }

    /// `push-parallax`: the pointer's offset, eased over
    /// [`PARALLAX_EASE_SECS`].
    fn push_parallax(&mut self, shared: &Shared, dt: f32) {
        let enabled = shared.config.appearance.background_parallax;
        let target = parallax_target(self.pointer, self.size, enabled);
        // The pointer being outside is a target of zero, not a position, so
        // entering, leaving and flicking across the edge all ease.
        let k = 1.0 - (-dt / PARALLAX_EASE_SECS).exp();
        let offset = (
            self.parallax.0 + (target.0 - self.parallax.0) * k,
            self.parallax.1 + (target.1 - self.parallax.1) * k,
        );

        // Only a real move is written: the wrapper would otherwise redraw for a
        // sub-pixel change the eye cannot see.
        if (offset.0 - self.parallax.0).abs() < 0.01 && (offset.1 - self.parallax.1).abs() < 0.01 {
            return;
        }

        self.parallax = offset;
    }

    /// `adjustGlobalScreenOffset`: the open edge overlays' horizontal offset,
    /// damped continuously the way osu does.
    fn push_overlay_shift(&mut self, dt: f32) {
        let target =
            overlay_offset_target(self.settings_open, self.notifications_open, self.size.0);

        if (target - self.overlay_shift).abs() < 0.01 {
            self.overlay_shift = target;

            return;
        }

        let next = damp_continuously(self.overlay_shift, target, dt * 1000.0);
        self.overlay_shift = if (next - target).abs() < 0.01 {
            target
        } else {
            next
        };
    }

    /// The decode for `path`, off the event loop.
    fn load(&mut self, path: PathBuf, modified: SystemTime, slot: usize) -> Task<Message> {
        self.generation += 1;
        let generation = self.generation;
        let requested = path.clone();

        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || decode(&requested))
                    .await
                    .unwrap_or_else(|error| Err(error.to_string()))
            },
            move |result| Message::Loaded {
                generation,
                slot,
                path,
                modified,
                result: Box::new(result.map(|(decoded, alpha)| (alpha, to_handle(&decoded)))),
            },
        )
    }

    /// What the window draws.
    pub fn data(&self, shared: &Shared) -> crate::window::BackgroundData {
        crate::window::BackgroundData {
            custom_a: self.slots[0].image.clone(),
            custom_b: self.slots[1].image.clone(),
            custom_a_alpha: self.slots[0].opacity,
            custom_b_alpha: self.slots[1].opacity,
            dim_alpha: self.dim(shared),
            parallax: self.parallax,
        }
    }

    /// How far the app root shifts the screen content horizontally for the open
    /// edge overlays.
    pub fn screen_offset(&self) -> f32 {
        self.overlay_shift
    }

    /// `update-dim`: each picture dimmed at its owner's percentage and weighted by
    /// the part of the window it covers, back to front. The window colour is never
    /// dimmed, so a cross-fade between two pictures does not lighten in the middle.
    fn dim(&self, shared: &Shared) -> f32 {
        let global = f32::from(shared.config.appearance.background_darkness) / 100.0;
        let instance = self
            .instance
            .as_ref()
            .map(|(_, _, _, darkness)| f32::from(*darkness) / 100.0)
            .unwrap_or(0.0);

        let mut remaining = 1.0f32;
        let mut dim = 0.0f32;

        for slot in self.slots.iter().rev() {
            let Some(Source::Image {
                global: is_global, ..
            }) = &slot.source
            else {
                continue;
            };

            let darkness = if *is_global { global } else { instance };
            dim += darkness * slot.opacity * remaining;
            remaining *= 1.0 - slot.opacity;
        }

        dim
    }

    /// Whether the clock has anything to do, which the shell asks before waking.
    pub fn busy(&self, shared: &Shared) -> bool {
        let enabled = shared.config.appearance.background_parallax;
        let target = parallax_target(self.pointer, self.size, enabled);
        let overlay_target =
            overlay_offset_target(self.settings_open, self.notifications_open, self.size.0);

        self.fade.is_some()
            || self.debounce.is_some()
            || (target.0 - self.parallax.0).abs() > 0.01
            || (target.1 - self.parallax.1).abs() > 0.01
            || (overlay_target - self.overlay_shift).abs() > 0.01
    }
}

impl Default for Background {
    fn default() -> Self {
        Self::new()
    }
}

/// The horizontal offset the open edge overlays ask for: osu pushes the screen
/// away from the settings drawer on the left and the notification centre on the
/// right, each by a share of its width.
fn overlay_offset_target(settings_open: bool, notifications_open: bool, window_width: f32) -> f32 {
    let mut adjust = 0.0;

    if settings_open {
        adjust += crate::overlays::settings::drawer_width(window_width) * OVERLAY_OFFSET_RATIO;
    }

    if notifications_open {
        adjust -= crate::overlays::notifications::PANEL_WIDTH * OVERLAY_OFFSET_RATIO;
    }

    adjust
}

/// osu framework's `Interpolation.DampContinuously`: `half_time_ms` is the time
/// it takes to cover half the distance to `target`.
fn damp_continuously(current: f32, target: f32, elapsed_ms: f32) -> f32 {
    if elapsed_ms <= 0.0 {
        return current;
    }

    let exponent = elapsed_ms / OVERLAY_OFFSET_HALF_TIME_MS;
    current + (target - current) * (1.0 - 0.5f32.powf(exponent))
}

/// The offset the pointer asks for: the window's own normalised to -1..1, scaled by
/// [`MAX_OFFSET`]. Disabled, outside, or with no size it is the centre.
fn parallax_target(pointer: Option<(f32, f32)>, size: (f32, f32), enabled: bool) -> (f32, f32) {
    if !enabled || size.0 <= 0.0 || size.1 <= 0.0 {
        return (0.0, 0.0);
    }

    let Some((x, y)) = pointer else {
        return (0.0, 0.0);
    };

    let normalized_x = (x / size.0) * 2.0 - 1.0;
    let normalized_y = (y / size.1) * 2.0 - 1.0;

    (
        normalized_x.clamp(-1.0, 1.0) * MAX_OFFSET,
        normalized_y.clamp(-1.0, 1.0) * MAX_OFFSET,
    )
}

/// Whether a source was already found unreadable, and so must not be retried.
pub type Failed = Option<(PathBuf, SystemTime)>;

/// The source for a path that is a readable file, with the timestamp that decides
/// whether a later resolution is the same picture.
fn image_source(path: PathBuf, global: bool) -> Option<Source> {
    // The user configured this picture, so failing to stat it is worth saying: the
    // fallback would otherwise hide that the setting did nothing.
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

    // A filesystem without a usable mtime still shows the picture; it just cannot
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

/// The current instance's picture wins, then the global one, then nothing.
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

    Source::Nothing
}

/// A decoded picture: its edge bounded by [`IMAGE_MAX_EDGE`], and whether any
/// pixel is transparent.
type Decoded = image::RgbaImage;

/// Decodes `path` at no more than [`IMAGE_MAX_EDGE`] on its longest edge.
fn decode(path: &Path) -> Result<(Decoded, Alpha), String> {
    let started = Instant::now();
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let image = image::load_from_memory(&bytes).map_err(|error| error.to_string())?;
    let (width, height) = (image.width(), image.height());

    let scaled = if width.max(height) > IMAGE_MAX_EDGE {
        let ratio = IMAGE_MAX_EDGE as f32 / width.max(height) as f32;
        // The fast integer box down-scale: a triangle filter is smoother and an
        // order of magnitude slower, and invisible under `image-fit: cover`.
        image.thumbnail_exact(
            ((width as f32 * ratio) as u32).max(1),
            ((height as f32 * ratio) as u32).max(1),
        )
    } else {
        image
    };
    let scaled = scaled.into_rgba8();
    let alpha = if scaled.pixels().any(|pixel| pixel.0[3] < 250) {
        Alpha::Translucent
    } else {
        Alpha::Opaque
    };

    log::debug!(
        target: "background",
        "decoded '{}' at {}x{} in {:?}",
        path.display(),
        scaled.width(),
        scaled.height(),
        started.elapsed(),
    );

    Ok((scaled, alpha))
}

/// A decoded picture as a widget handle.
fn to_handle(decoded: &Decoded) -> Handle {
    Handle::from_rgba(decoded.width(), decoded.height(), decoded.as_raw().clone())
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{
        Alpha, BURST_MS, DEBOUNCE_MS, FADE_MS, Fade, OVERLAY_OFFSET_RATIO, Source,
        damp_continuously, ease_in_out, is_burst, overlay_offset_target, parallax_target,
    };

    fn config_with(image: Option<&str>, darkness: u8) -> config::Config {
        let mut config = config::Config::default();
        config.appearance.background_image = image.map(str::to_owned);
        config.appearance.background_darkness = darkness;

        config
    }

    #[test]
    fn no_instance_and_no_image_is_the_window_colour() {
        assert_eq!(
            super::resolve(&config_with(None, 40), None, &None),
            Source::Nothing
        );
    }

    #[test]
    fn a_picture_the_user_configured_wins() {
        let dir = std::env::temp_dir().join("conic-background-image");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("picture.png");
        std::fs::write(&path, b"not a real png").expect("a file");

        let source = super::resolve(&config_with(Some(path.to_str().unwrap()), 0), None, &None);
        assert!(matches!(source, Source::Image { global: true, .. }));

        // The same file found unreadable is skipped rather than retried.
        let failed = match &source {
            Source::Image { path, modified, .. } => Some((path.clone(), *modified)),
            Source::Nothing => None,
        };
        assert_eq!(
            super::resolve(&config_with(None, 0), None, &failed),
            Source::Nothing
        );
    }

    /// The cache is bounded, and the bound drops the picture shown longest ago:
    /// clicking back through instances is fast until the bound is passed.
    #[test]
    fn the_cache_keeps_the_last_six_pictures() {
        use std::time::SystemTime;

        let mut cache = super::ImageCache::default();
        for index in 0..(super::CACHE_LIMIT + 2) {
            let path = std::path::PathBuf::from(format!("/picture-{index}.png"));
            cache.insert(
                path.clone(),
                super::Cached {
                    modified: SystemTime::UNIX_EPOCH,
                    alpha: super::Alpha::Opaque,
                    image: iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]),
                },
            );
            assert!(cache.get(&path, SystemTime::UNIX_EPOCH).is_some());
        }

        assert_eq!(cache.len(), super::CACHE_LIMIT);
    }

    #[test]
    fn the_burst_window_is_the_slint_ones() {
        assert_eq!(BURST_MS, 500);
        assert_eq!(DEBOUNCE_MS, 200);
        assert_eq!(FADE_MS, 400.0);
    }

    #[test]
    fn a_change_inside_the_window_is_the_same_gesture() {
        let now = Instant::now();
        assert!(is_burst(now + Duration::from_millis(100), now));
        assert!(!is_burst(now + Duration::from_millis(600), now));
    }

    #[test]
    fn the_ease_is_smoothstep() {
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(0.5), 0.5);
        assert_eq!(ease_in_out(1.0), 1.0);
    }

    #[test]
    fn both_halves_move_off_one_clock() {
        let started = Instant::now();
        let fade = Fade {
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

        // Half way: the smoothstep is 0.5, so each side covers half the distance.
        let (incoming, outgoing, done) =
            fade.alphas(started + Duration::from_millis((FADE_MS / 2.0) as u64));
        assert!((incoming.expect("incoming") - 0.6).abs() < 1e-3);
        assert!((outgoing.expect("outgoing") - 0.4).abs() < 1e-3);
        assert!(!done);

        // And it settles at the end.
        let (_, _, done) = fade.alphas(started + Duration::from_millis(FADE_MS as u64 + 1));
        assert!(done);
    }

    #[test]
    fn a_retarget_only_takes_the_first_half_of_a_fade() {
        let started = Instant::now();
        let fade = Fade {
            incoming: Some(0),
            outgoing: None,
            incoming_from: 0.0,
            outgoing_from: 0.0,
            started,
        };

        assert!(fade.may_retarget(started + Duration::from_millis(100), true));
        assert!(!fade.may_retarget(started + Duration::from_millis(300), true));
        // Without the decode in the cache the load in flight may be for another
        // picture, so the retarget waits.
        assert!(!fade.may_retarget(started, false));
    }

    #[test]
    fn the_parallax_is_the_pointer_normalised_to_four_pixels() {
        assert_eq!(
            parallax_target(Some((50.0, 50.0)), (100.0, 100.0), true),
            (0.0, 0.0)
        );
        assert_eq!(
            parallax_target(Some((100.0, 100.0)), (100.0, 100.0), true),
            (4.0, 4.0)
        );
        assert_eq!(
            parallax_target(Some((100.0, 100.0)), (100.0, 100.0), false),
            (0.0, 0.0)
        );
        assert_eq!(parallax_target(None, (100.0, 100.0), true), (0.0, 0.0));
    }

    #[test]
    fn the_edge_overlays_push_the_screen_apart() {
        let settings_width = crate::overlays::settings::drawer_width(840.0) * OVERLAY_OFFSET_RATIO;
        let notifications_width =
            crate::overlays::notifications::PANEL_WIDTH * OVERLAY_OFFSET_RATIO;

        assert_eq!(overlay_offset_target(false, false, 840.0), 0.0);
        assert_eq!(overlay_offset_target(true, false, 840.0), settings_width);
        assert_eq!(
            overlay_offset_target(false, true, 840.0),
            -notifications_width
        );
        assert_eq!(
            overlay_offset_target(true, true, 840.0),
            settings_width - notifications_width
        );
    }

    #[test]
    fn the_overlay_offset_damps_continuously() {
        assert_eq!(damp_continuously(10.0, 30.0, 0.0), 10.0);

        let midway = damp_continuously(0.0, 30.0, 16.0);
        assert!(midway > 0.0 && midway < 15.0);

        let half = damp_continuously(0.0, 30.0, 100.0);
        assert!((half - 15.0).abs() < 1e-3);

        let settled = damp_continuously(0.0, 30.0, 1200.0);
        assert!((settled - 30.0).abs() < 0.01);
    }

    /// The whole fade, driven end to end: a picture is placed without a fade, a
    /// second one arrives over 400ms, and the slot it arrived in is the one shown
    /// afterwards — which is the behaviour the `.slint` had.
    #[test]
    fn a_second_picture_cross_fades_over_four_hundred_milliseconds() {
        let dir = std::env::temp_dir().join("conic-background-fade");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let first = dir.join("first.png");
        let second = dir.join("second.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
            .save(&first)
            .expect("a png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([40, 50, 60, 255]))
            .save(&second)
            .expect("a png");

        let mut shared =
            crate::shared::Shared::new(config_with(Some(first.to_str().expect("a path")), 0));
        let mut background = super::Background::new();

        // The first resolution is placed at once, with no transition.
        let _ = background.refresh(&shared);
        assert_eq!(background.slots[0].opacity, 1.0);
        assert_eq!(background.shown, Some(0));
        assert!(background.fade.is_none());

        // The second picture, decoded into the cache the way a `Loaded` reply would.
        let (decoded, alpha) = super::decode(&second).expect("a decode");
        let modified = std::fs::metadata(&second)
            .and_then(|metadata| metadata.modified())
            .expect("an mtime");
        background.cache.insert(
            second.clone(),
            super::Cached {
                modified,
                alpha,
                image: super::to_handle(&decoded),
            },
        );

        // Past the burst window, so the change starts a fade on the spot.
        background.last_change = std::time::Instant::now() - std::time::Duration::from_secs(1);
        shared.config.appearance.background_image =
            Some(second.to_str().expect("a path").to_owned());
        let _ = background.refresh(&shared);

        let started = background.fade.expect("a fade in flight").started;
        assert_eq!(background.slots[1].target, 1.0);
        assert_eq!(background.slots[0].target, 0.0);

        // At the midpoint the smoothstep is 0.5, so each side covers half of it.
        background.apply_fade(started + std::time::Duration::from_millis(200));
        assert!((background.slots[1].opacity - 0.5).abs() < 1e-3);
        assert!((background.slots[0].opacity - 0.5).abs() < 1e-3);
        assert_eq!(background.shown, Some(0), "the fade has not settled yet");

        // And at 400ms it has: the new picture is the one shown, and the old slot is
        // empty rather than left at a stale alpha.
        background.apply_fade(started + std::time::Duration::from_millis(401));
        assert_eq!(background.shown, Some(1));
        assert_eq!(background.slots[1].opacity, 1.0);
        assert_eq!(background.slots[0].opacity, 0.0);
        assert!(background.slots[0].source.is_none());
        assert!(background.fade.is_none());
    }

    /// A change inside the burst window does not start a fade; it arms the 200ms
    /// debounce, which the clock fires.
    #[test]
    fn a_burst_arms_the_debounce_instead_of_a_fade() {
        let dir = std::env::temp_dir().join("conic-background-burst");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let first = dir.join("a.png");
        let second = dir.join("b.png");
        image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]))
            .save(&first)
            .expect("a png");
        image::RgbaImage::from_pixel(1, 1, image::Rgba([4, 5, 6, 255]))
            .save(&second)
            .expect("a png");

        let mut shared =
            crate::shared::Shared::new(config_with(Some(first.to_str().expect("a path")), 0));
        let mut background = super::Background::new();
        let _ = background.refresh(&shared);

        let (_decoded, alpha) = super::decode(&second).expect("a decode");
        let modified = std::fs::metadata(&second)
            .and_then(|metadata| metadata.modified())
            .expect("an mtime");
        let image = super::to_handle(&super::decode(&second).expect("a decode").0);
        background.cache.insert(
            second.clone(),
            super::Cached {
                modified,
                alpha,
                image,
            },
        );

        // Immediately after the first resolution: inside the 500ms window.
        shared.config.appearance.background_image =
            Some(second.to_str().expect("a path").to_owned());
        let _ = background.refresh(&shared);

        assert!(background.fade.is_none(), "a burst waits");
        assert!(background.debounce.is_some(), "and arms the debounce");
    }

    /// The dim is a composite, not a pick: with one slot opaque its owner's
    /// percentage is the whole of it.
    #[test]
    fn an_opaque_picture_dims_at_its_own_percentage() {
        let mut background = super::Background::new();
        background.slots[0] = super::Slot {
            source: Some(Source::Image {
                path: std::path::PathBuf::from("/picture"),
                global: true,
                modified: std::time::SystemTime::UNIX_EPOCH,
            }),
            image: None,
            alpha: Alpha::Opaque,
            opacity: 1.0,
            target: 1.0,
        };

        let mut shared = crate::shared::Shared::new(config_with(None, 40));
        assert!((background.dim(&shared) - 0.4).abs() < 1e-6);

        // A slot with no picture contributes nothing.
        shared.config.appearance.background_darkness = 90;
        background.slots[0].source = None;
        assert_eq!(background.dim(&shared), 0.0);
    }
    /// Removing the picture and choosing another one later must bring the new
    /// picture in: the non-cached decode path used to leave the slot's target at
    /// zero, so `Loaded` never started the fade until a restart.
    #[test]
    fn a_picture_chosen_after_a_removal_is_wanted_while_it_decodes() {
        let dir = std::env::temp_dir().join("conic-background-remove-readd");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let first = dir.join("first.png");
        let second = dir.join("second.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
            .save(&first)
            .expect("a png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([40, 50, 60, 255]))
            .save(&second)
            .expect("a png");

        let mut shared =
            crate::shared::Shared::new(config_with(Some(first.to_str().expect("a path")), 0));
        let mut background = super::Background::new();
        let _ = background.refresh(&shared);

        // Remove the picture and let its fade out finish.
        background.last_change = Instant::now() - Duration::from_secs(1);
        shared.config.appearance.background_image = None;
        let _ = background.refresh(&shared);
        let fade = background.fade.expect("the removal fade");
        background.apply_fade(fade.started + Duration::from_millis(super::FADE_MS as u64 + 1));
        assert_eq!(background.shown, None);
        assert!(matches!(background.target, Source::Nothing));

        // Choose a different picture: its decode is not cached yet, so the slot
        // must already be wanted when the reply lands.
        background.last_change = Instant::now() - Duration::from_secs(1);
        shared.config.appearance.background_image =
            Some(second.to_str().expect("a path").to_owned());
        let _ = background.refresh(&shared);
        assert!(matches!(background.target, Source::Image { .. }));
        assert_eq!(background.slots[0].target, 1.0);
        assert!(background.fade.is_none());
    }
    /// A change inside the burst window arms the debounce; when the clock
    /// expires it must start the real fade (and its decode), not jump straight to
    /// a cross-fade of an empty slot.
    #[test]
    fn the_debounced_fade_reads_the_picture_it_waited_for() {
        let dir = std::env::temp_dir().join("conic-background-debounce");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("chosen.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
            .save(&path)
            .expect("a png");

        let mut shared = crate::shared::Shared::new(config_with(None, 0));
        let mut background = super::Background::new();
        let _ = background.refresh(&shared);

        background.last_change = Instant::now();
        shared.config.appearance.background_image = Some(path.to_str().expect("a path").to_owned());
        let _ = background.refresh(&shared);
        assert!(background.debounce.is_some());
        assert!(background.fade.is_none());

        background.debounce = Some(Instant::now());
        let _ = background.update(super::Message::Tick, &mut shared);

        assert!(matches!(background.target, Source::Image { .. }));
        assert!(matches!(
            background.slots[0].source,
            Some(Source::Image { .. })
        ));
        assert_eq!(background.slots[0].target, 1.0);
        assert!(background.fade.is_none());
    }
}
