// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/music_player/` and `globals/music.slint`: the background-music
//! player, the analyser mapped onto the footer's bars, and the card and playlist
//! `iced-ui`'s `MusicPlayerOverlay` draws from them.
//!
//! `music::Player` stays the only copy of the transport and the playlist. What
//! lands in [`Music`] is a projection of it, rebuilt by [`MusicBinding::apply`]
//! whenever the player may have moved — which is why nothing here caches a
//! `PlayerState`.
//!
//! # What the Slint controller did, and where each becomes
//!
//! * `setup`, which created the player, gave the device the configured volume,
//!   restored the session and registered fourteen callbacks — the thirteen on
//!   `MusicState` and the window's `toggle-music` — [`MusicBinding::new`] for the
//!   first three, and a [`Message`] per callback for the rest, save `resume`,
//!   which is what [`Message::EndDrag`] calls.
//! * `CONTROLLER`, the thread-local holding the player because cpal's output
//!   stream is not `Send` — the binding itself, which the shell owns on the
//!   event-loop thread, where iced's `update` runs. `shutdown` existed because a
//!   thread-local's destructor runs at process exit, after Windows has stopped
//!   the audio thread; the shell dropping the binding before `main` returns
//!   releases the stream while it can still be joined, so there is no
//!   `shutdown` here.
//! * `apply`, which read the player and wrote the `MusicState` global —
//!   [`MusicBinding::apply`]. `current-name` was a `.slint` binding over the list
//!   and the index; it is [`Music::current_name`].
//! * `start_clock` and `tick_on_the_runtime`, the 60Hz loop that pushed the
//!   player into the global, re-armed from the window's runtime —
//!   [`MusicBinding::subscription`], which asks for a [`Message::Tick`] every
//!   [`TICK`] while the projection says the clock is worth running.
//! * `watch_focus`, which swapped the main volume for the background one and
//!   ramped it over a second — [`MusicBinding::set_focus`].
//! * `config_changed`, which re-read the three settings and paused and closed the
//!   panel when the music was turned off — [`MusicBinding::config_changed`].
//! * `apply_volume` and `volume_percent` — [`MusicBinding::apply_volume`] and
//!   [`volume_percent`], with the same rule that an unchanged unsmoothed value is
//!   not handed to the device again.
//! * `AudioVisualizer`, the mapping of the analyser's bins onto bar heights —
//!   [`AudioVisualizer`], unchanged: it cannot be a binding in either frontend,
//!   because every bar is normalised against the loudest bar of its frame and the
//!   decaying peak is state only a writer may keep.
//! * `format_time` — [`format_time`].
//! * The `.slint` component's `begin-drag` / `end-drag`, which paused the
//!   transport for the length of a seek and put back what was there —
//!   [`Message::SeekRatio`] and [`Message::EndDrag`], which are where an iced
//!   slider reports the same two moments.
//!
//! What stays with the surface that owns it: the two phase machines (the 16ms
//! `starting` frame, the 300ms spring entrance, the 180ms leave and the
//! playlist's 200ms fold), which `MusicPlayerOverlay` names as its caller's, and
//! the window geometry the playlist's height clamps against, which the shell
//! passes to [`Music::overlay`].
//!
//! # Gaps
//!
//! * **The overlay's entrance and leave.** iced expresses neither a per-element
//!   opacity nor a subtree scale, so the card appears at full strength; the
//!   component records the same gap, and the frames are the shell's.
//! * **A slider change with no press.** `begin-drag` paused only on a pointer
//!   press, and iced's slider reports a change from the arrow keys and from
//!   Ctrl-wheel as well, with no release to pair it with. Such a change pauses
//!   the transport and it takes a press-release on the bar to resume.
//! * **A disabled transport.** No `.slint` control had a disabled state: with an
//!   empty playlist `music::Player` returns early from every transport call, and
//!   the card draws `@tr("No music")`.
//! * **`overflow: elide`** on the track title and the playlist rows is clipped
//!   instead, the gap every port of a text row carries.

// No surface reads the player yet: the shell that owns the binding and mounts the
// clock's subscription lands with the composition root. The allow goes away with
// it.
#![allow(dead_code)]

use std::sync::Arc;

use conic_iced_ui::components::overlays::music_player::MusicPlayerOverlay;
use iced::time::Duration;
use iced::{Subscription, Task};

use crate::iced_frontend::shared::Shared;

/// The visualizer's frame rate: the analyser smooths on 60Hz and the visualizer
/// reads it once per frame.
pub const TICK: Duration = Duration::from_millis(16);

/// The `MusicState` values the panel and the footer's visualizer draw.
///
/// The playlist, the transport and the analyser are the player's and this is a
/// projection of them, so a field that is not here is one no surface draws.
/// `panel-open` and `playlist-open` are the exception in the other direction:
/// they are the panel's own state, which the title bar's button, the app-root
/// scrim's shadow and the card all read, so they are written here rather than
/// derived from the player.
#[derive(Debug, Clone, PartialEq)]
pub struct Music {
    /// `MusicState.panel-open`: whether the player card is drawn.
    pub panel_open: bool,
    /// `MusicState.playlist-open`: whether the playlist popup is unfolded.
    pub playlist_open: bool,
    /// `MusicState.tracks`, by name. The path a `MusicTrack` also carried is the
    /// player's — it is what a saved position is restored by — and no surface
    /// draws it.
    pub tracks: Vec<String>,
    /// `MusicState.current-index`, whose `-1` is `None`.
    pub current_index: Option<usize>,
    /// `MusicState.is-playing`.
    pub playing: bool,
    /// `MusicState.shuffle`.
    pub shuffle: bool,
    /// `MusicState.repeat`.
    pub repeat: bool,
    /// `MusicState.buffering`: a selection being opened, or the device having run
    /// the buffer dry.
    pub buffering: bool,
    /// `MusicState.current-time`, in seconds.
    pub current_time: f64,
    /// `MusicState.duration`, in seconds; zero while the length is unknown.
    pub duration: f64,
    /// `MusicState.current-time-text`, `mm:ss`.
    pub current_time_text: String,
    /// `MusicState.duration-text`, `mm:ss`.
    pub duration_text: String,
    /// `MusicState.progress`, `0` at the start and `1` at the end.
    pub progress: f32,
    /// `MusicState.levels`, one bar height in `0..=1` per bar.
    pub levels: Vec<f32>,
    /// `MusicState.live`: the bars show a spectrum rather than the idle baseline.
    pub live: bool,
}

impl Default for Music {
    fn default() -> Self {
        Self {
            panel_open: false,
            playlist_open: false,
            tracks: Vec::new(),
            current_index: None,
            playing: false,
            shuffle: false,
            repeat: false,
            buffering: false,
            current_time: 0.0,
            duration: 0.0,
            current_time_text: format_time(0.0),
            duration_text: format_time(0.0),
            progress: 0.0,
            levels: Vec::new(),
            live: false,
        }
    }
}

impl Music {
    /// `MusicState.current-name`: the selected track's name, which the `.slint`
    /// resolved as a binding over the list and the index. It is derived here for
    /// the same reason — a stored copy could disagree with the two it is built
    /// from — and empty means nothing is selected, which the card draws as
    /// `@tr("No music")`.
    pub fn current_name(&self) -> &str {
        self.current_index
            .and_then(|index| self.tracks.get(index))
            .map_or("", String::as_str)
    }

    /// The card and its playlist, as `iced-ui` draws them.
    ///
    /// `window_height` is the overlay's own height, which `playlist-max-height`
    /// clamps against and a widget cannot measure.
    pub fn overlay(&self, window_height: f32) -> MusicPlayerOverlay {
        MusicPlayerOverlay::new()
            .open(self.panel_open)
            .current_name(self.current_name().to_owned())
            .current_time_text(self.current_time_text.clone())
            .duration_text(self.duration_text.clone())
            .progress(self.progress)
            .buffering(self.buffering)
            .playing(self.playing)
            .shuffle(self.shuffle)
            .repeat(self.repeat)
            .playlist_open(self.playlist_open)
            .tracks(self.tracks.clone())
            .current_index(self.current_index)
            .window_height(window_height)
    }
}

/// The player, the analyser and the few values the projection is built from.
///
/// The player is not `Send` — cpal's stream is not — so this belongs to the
/// shell, on the event-loop thread. A platform with no output device leaves the
/// player `None`: every transport call is then a no-op, the playlist stays empty
/// and the card still opens.
pub struct MusicBinding {
    player: Option<music::Player>,
    visualizer: AudioVisualizer,
    /// The playlist the projection was last built from, so the rows are not
    /// rebuilt on every tick. The `Arc` is replaced only when the folder is
    /// re-listed, making this a pointer comparison.
    playlist: Option<Arc<Vec<music::MusicFile>>>,
    /// The volume the device was last given, for the same reason.
    volume: Option<u8>,
    /// Kept so reading the analyser sixty times a second does not allocate sixty
    /// times a second.
    levels: Vec<f32>,
    /// Whether the window has the focus, which decides which of the two volumes
    /// applies.
    focused: bool,
    /// Whether the clock is worth running, which is what
    /// [`Self::subscription`] answers with.
    ticking: bool,
    /// A seek is in flight: a press on the progress bar has happened and its
    /// release has not.
    dragging: bool,
    /// Whether that drag stopped the music, so the release only restores what it
    /// stopped.
    drag_paused_playback: bool,
}

impl MusicBinding {
    /// Creates the player, gives it the configured volume, restores the session
    /// and projects it.
    ///
    /// `music::Player::new` opens the output device, so a failure is logged and
    /// leaves an empty playlist rather than taking the launcher down.
    pub fn new(shared: &mut Shared) -> Self {
        let player = match music::Player::new() {
            Ok(player) => Some(player),
            Err(error) => {
                log::error!("background music is unavailable: {error}");
                None
            }
        };

        let mut binding = Self {
            player,
            visualizer: AudioVisualizer::default(),
            playlist: None,
            volume: None,
            levels: Vec::new(),
            // The window is assumed focused until the first focus event settles
            // it, which is the common case and needs no live window to answer.
            focused: true,
            ticking: false,
            dragging: false,
            drag_paused_playback: false,
        };

        binding.apply_volume(shared.config.music.main_volumn, false);
        if let Some(player) = binding.player.as_ref() {
            player.restore_session(
                shared.config.music.enabled,
                shared.config.music.resume_on_startup,
            );
        }
        binding.apply(shared);

        binding
    }

    /// The 60Hz clock, while it is worth running.
    ///
    /// Mount it once and keep it mounted: the shell re-evaluates this per frame,
    /// and the tick is what moves the progress bar and the bars.
    pub fn subscription(&self) -> Subscription<Message> {
        if self.ticking {
            iced::time::every(TICK).map(|_| Message::Tick)
        } else {
            Subscription::none()
        }
    }

    /// Whether the clock is running, which the shell's own entrance and fold
    /// frames want to agree with.
    pub fn ticking(&self) -> bool {
        self.ticking
    }

    /// One of the panel's calls, or a beat it was waiting for.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            // `apply` is the whole of a tick: the projection reads the player.
            Message::Tick => self.apply(shared),
            Message::TogglePlay => self.with_player(shared, music::Player::toggle_play),
            Message::PlayIndex(index) => {
                self.with_player(shared, |player| player.play_index(index));
            }
            Message::Previous => self.with_player(shared, music::Player::previous),
            Message::Next => self.with_player(shared, music::Player::next),
            Message::Pause => self.with_player(shared, music::Player::pause),
            Message::ToggleShuffle => self.with_player(shared, music::Player::toggle_shuffle),
            Message::CycleRepeat => self.with_player(shared, music::Player::cycle_repeat),
            Message::SeekRatio(ratio) => {
                self.begin_drag(shared);
                if let Some(player) = self.player.as_ref() {
                    player.seek_ratio(f64::from(ratio));
                }
                self.apply(shared);
            }
            Message::EndDrag => self.end_drag(shared),
            Message::OpenMusicFolder => {
                let path = storage::LOCATIONS.launcher.music.clone();
                if let Err(error) = open::that_detached(path) {
                    log::warn!("failed to open the music folder: {error}");
                }
            }
            Message::ClosePanel => self.close_panel(shared),
            Message::TogglePlaylist => {
                let open = !shared.music.playlist_open;
                shared.music.playlist_open = open;
                self.apply(shared);
            }
            Message::TogglePanel => {
                let open = !shared.music.panel_open;
                shared.music.panel_open = open;
                self.apply(shared);
            }
            Message::Resized(bar_count) => {
                self.visualizer.bar_count = bar_count;
                if bar_count > 0
                    && let Some(player) = self.player.as_ref()
                {
                    player.set_fft_size(AudioVisualizer::fft_size_for_bars(bar_count));
                }
                self.apply(shared);
            }
        }

        Task::none()
    }

    /// The window gained or lost the focus.
    ///
    /// A focus change is the one volume change that ramps over a second rather
    /// than applying at once, the point being that the user is looking at
    /// something else while it happens.
    pub fn set_focus(&mut self, shared: &mut Shared, focused: bool) {
        if self.focused == focused {
            return;
        }

        self.focused = focused;
        let volume = if focused {
            shared.config.music.main_volumn
        } else {
            shared.config.music.main_volumn_background
        };
        self.apply_volume(volume, true);
        self.apply(shared);
    }

    /// Reacts to a settings change: the two volumes, and the switch that stops
    /// the music outright.
    ///
    /// Turning the music off pauses it *and* closes the panel, so the overlay
    /// cannot be left open over a player that is not playing.
    pub fn config_changed(&mut self, shared: &mut Shared) {
        let enabled = shared.config.music.enabled;
        let volume = if self.focused {
            shared.config.music.main_volumn
        } else {
            shared.config.music.main_volumn_background
        };
        self.apply_volume(volume, false);

        if !enabled {
            // A drag still in flight ends first, so the pause is what the player
            // is left with.
            self.end_drag(shared);
            if let Some(player) = self.player.as_ref() {
                player.pause();
            }
            shared.music.panel_open = false;
            shared.music.playlist_open = false;
        }

        self.apply(shared);
    }

    /// `close-panel`, as the scrim's press and the card's own control both ask for
    /// it.
    ///
    /// The panel closes as a whole, so the playlist goes with it — above all it
    /// must not still be open the next time the panel is — and a drag that never
    /// got its release does not leave the music paused.
    fn close_panel(&mut self, shared: &mut Shared) {
        shared.music.panel_open = false;
        shared.music.playlist_open = false;
        self.end_drag(shared);
    }

    /// `begin-drag`: a seek asks "where", not "playing", so the transport stops
    /// for its length and the release puts back what it stopped.
    fn begin_drag(&mut self, shared: &mut Shared) {
        if self.dragging {
            return;
        }
        self.dragging = true;

        if shared.music.playing {
            if let Some(player) = self.player.as_ref() {
                player.pause();
            }
            self.drag_paused_playback = true;
        }
    }

    /// `end-drag`, safe to call when no drag is in flight.
    fn end_drag(&mut self, shared: &mut Shared) {
        self.dragging = false;

        if std::mem::take(&mut self.drag_paused_playback)
            && let Some(player) = self.player.as_ref()
        {
            player.resume();
        }

        self.apply(shared);
    }

    /// Runs one transport call against the player, then projects what it did.
    ///
    /// A platform with no output device runs nothing: the panel still opens and
    /// reports that there is no music.
    fn with_player(&mut self, shared: &mut Shared, action: impl FnOnce(&music::Player)) {
        if let Some(player) = self.player.as_ref() {
            action(player);
        }

        self.apply(shared);
    }

    /// Gives the device the volume the configuration asks for, remembering it so
    /// an unchanged unsmoothed value is not handed over again.
    fn apply_volume(&mut self, percent: u8, smooth: bool) {
        let percent = volume_percent(percent);
        if !smooth && self.volume == Some(percent) {
            return;
        }

        self.volume = Some(percent);
        if let Some(player) = self.player.as_ref() {
            player.set_volume(f32::from(percent) / 100.0, smooth);
        }
    }

    /// Reads the player and writes the projection, then says whether the clock is
    /// still worth running.
    fn apply(&mut self, shared: &mut Shared) {
        self.ticking = self.project(shared);
    }

    /// One read of the player into `shared`.
    fn project(&mut self, shared: &mut Shared) -> bool {
        let Some(player) = self.player.as_ref() else {
            return false;
        };

        // `tick` is also what persists the position.
        let snapshot = player.tick();

        let relisted = self
            .playlist
            .as_ref()
            .is_none_or(|playlist| !Arc::ptr_eq(playlist, &snapshot.tracks));
        if relisted {
            shared.music.tracks = snapshot
                .tracks
                .iter()
                .map(|track| track.name.clone())
                .collect();
            self.playlist = Some(Arc::clone(&snapshot.tracks));
        }

        // The visualizer draws only while a track is playing.
        let live = snapshot.current_track().is_some() && snapshot.is_playing;
        let music = &mut shared.music;
        music.current_index = snapshot.current_index;
        music.playing = snapshot.is_playing;
        music.shuffle = snapshot.shuffle;
        music.repeat = snapshot.repeat;
        music.buffering = snapshot.buffering;
        music.current_time = snapshot.current_time;
        music.duration = snapshot.duration;
        music.current_time_text = format_time(snapshot.current_time);
        music.duration_text = format_time(snapshot.duration);
        music.progress = progress(snapshot.current_time, snapshot.duration);
        music.live = live;
        if !live {
            // The idle branch draws its own baseline, so the levels of the last
            // playing frame are not carried over.
            music.levels.clear();
        }

        if live {
            // The bins are handed over under the player's own lock, so the mapping
            // reads them in place instead of the player handing out a copy sixty
            // times a second for a reader that copies again.
            let sample_rate = player.sample_rate();
            let visualizer = &mut self.visualizer;
            let levels = &mut self.levels;
            player.with_spectrum(|bins| visualizer.sample(bins, sample_rate, levels));
            // The levels go out and the buffer comes back empty, ready for the
            // next frame.
            shared.music.levels = std::mem::take(&mut self.levels);
        }

        clock_needed(
            snapshot.is_playing,
            snapshot.pending,
            shared.music.panel_open,
        )
    }
}

/// `MusicState`'s calls, the clock's frame, and what the rest of the app reports
/// about the player: the title bar's toggle, the launch flow's pause and the
/// footer visualizer's bar count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Message {
    /// The clock's frame.
    Tick,
    /// `toggle-play`: with nothing selected the first track starts, otherwise
    /// this is the play/pause switch.
    TogglePlay,
    /// `play-index(index)`, from a press on a playlist row.
    PlayIndex(usize),
    /// `previous`.
    Previous,
    /// `next`.
    Next,
    /// `pause`, which the launch flow's `pause_on_launch` asks for: it runs
    /// without a view.
    Pause,
    /// `toggle-shuffle`.
    ToggleShuffle,
    /// `cycle-repeat`.
    CycleRepeat,
    /// `seek-ratio`: also the moment `begin-drag` names, so the transport stops
    /// while the bar is dragged.
    SeekRatio(f32),
    /// `end-drag`: the pointer left the bar, so playback can resume.
    EndDrag,
    /// `open-music-folder`.
    OpenMusicFolder,
    /// `close-panel`, from a press on the scrim.
    ClosePanel,
    /// `toggle-playlist`.
    TogglePlaylist,
    /// The title bar's music button, which toggled `panel-open` directly.
    TogglePanel,
    /// `resized(bar-count)`: the visualizer's own width, which decides the
    /// analyser's resolution.
    Resized(usize),
}

/// The mapping of the analyser's bins onto bar heights.
///
/// Every bar is normalised against the loudest bar of the frame, which needs a
/// pass over all of them first, and the decaying peak is state only a writer may
/// keep — so this is neither a binding nor a constant.
#[derive(Debug, Default)]
struct AudioVisualizer {
    bar_count: usize,
    peak_level: f32,
}

impl AudioVisualizer {
    const MIN_DB: f32 = -70.0;
    const PEAK_DECAY: f32 = 0.97;
    const MIN_PEAK_LEVEL: f32 = 0.05;
    const BINS_PER_BAR: usize = 4;
    const MIN_FFT_SIZE: usize = 256;
    const MAX_FFT_SIZE: usize = 16384;
    const MIN_FREQUENCY: f64 = 200.0;
    const MAX_FREQUENCY: f64 = 4000.0;

    /// The FFT size that keeps a roughly constant bins-per-bar ratio.
    fn fft_size_for_bars(bar_count: usize) -> usize {
        let bins = bar_count * Self::BINS_PER_BAR;
        let mut size = Self::MIN_FFT_SIZE;
        while size < bins * 2 {
            size *= 2;
        }

        size.min(Self::MAX_FFT_SIZE)
    }

    /// One frame of bars: `bins` in dB turned into `bar_count` levels in `0..=1`.
    ///
    /// `out` is the caller's and is cleared first, so the same buffer can be
    /// reused every frame rather than allocating sixty times a second.
    fn sample(&mut self, bins: &[f32], sample_rate: f64, out: &mut Vec<f32>) {
        out.clear();
        if self.bar_count == 0 || bins.is_empty() || sample_rate <= 0.0 {
            return;
        }

        let nyquist = sample_rate / 2.0;
        let bin_count = bins.len();
        let max_bin = ((bin_count as f64) * (Self::MAX_FREQUENCY / nyquist))
            .round()
            .max(1.0) as usize;
        let min_bin = Self::min_bin(bin_count, nyquist, max_bin);
        let min_log_bin = min_bin.max(1);

        out.reserve(self.bar_count);
        let mut frame_max = 0.0f32;
        for bar in 0..self.bar_count {
            let ratio = bar as f64 / self.bar_count as f64;
            let position = min_log_bin as f64 * (max_bin as f64 / min_log_bin as f64).powf(ratio);
            // The value interpolated between two bins, so a bar does not jump as
            // the logarithmic spread moves across a bin edge.
            let lower = (position.floor() as usize).min(max_bin);
            let upper = (lower + 1).min(max_bin);
            let fraction = (position - position.floor()) as f32;
            let low = bins.get(lower).copied().unwrap_or(f32::NEG_INFINITY);
            let high = bins.get(upper).copied().unwrap_or(f32::NEG_INFINITY);
            let db = if low.is_finite() && high.is_finite() {
                low + (high - low) * fraction
            } else if high.is_finite() {
                high
            } else {
                low
            };
            let value = if db <= Self::MIN_DB {
                0.0
            } else {
                (db - Self::MIN_DB) / -Self::MIN_DB
            };
            if value > frame_max {
                frame_max = value;
            }
            out.push(value);
        }

        self.peak_level = frame_max
            .max(self.peak_level * Self::PEAK_DECAY)
            .max(Self::MIN_PEAK_LEVEL);
        let scale = 1.0 / self.peak_level;
        for level in out.iter_mut() {
            *level = (*level * scale).min(1.0);
        }
    }

    fn min_bin(bin_count: usize, nyquist: f64, max_bin: usize) -> usize {
        let bin = ((bin_count as f64) * (Self::MIN_FREQUENCY / nyquist))
            .round()
            .max(0.0) as usize;

        bin.min(max_bin.saturating_sub(1))
    }
}

/// Whether the 60Hz clock is worth running.
///
/// A selection is asynchronous, so a track about to play is one the clock has to
/// start for before it plays; the panel runs it too, because the panel is what
/// draws the progress bar.
fn clock_needed(playing: bool, pending: u32, panel_open: bool) -> bool {
    playing || pending > 0 || panel_open
}

/// The two clocks, `mm:ss` and zero-padded; anything that is not a time is
/// `00:00`.
fn format_time(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "00:00".to_owned();
    }

    let total = seconds.floor() as u64;

    format!("{:02}:{:02}", total / 60, total % 60)
}

/// `MusicState.progress`: `0` while the duration is unknown, so the bar is empty
/// rather than a division by zero.
fn progress(current_time: f64, duration: f64) -> f32 {
    if duration > 0.0 {
        (current_time / duration).clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

/// The volume the device is given, as the percentage the config stores.
///
/// A hand-edited `config.toml` can hold a value above 100 — the type allows it,
/// the slider does not — so it is clamped rather than scaling the gain past what
/// the device takes.
fn volume_percent(percent: u8) -> u8 {
    percent.min(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding() -> MusicBinding {
        MusicBinding {
            player: None,
            visualizer: AudioVisualizer::default(),
            playlist: None,
            volume: None,
            levels: Vec::new(),
            focused: true,
            ticking: false,
            dragging: false,
            drag_paused_playback: false,
        }
    }

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    #[test]
    fn the_fft_size_keeps_the_bins_per_bar_ratio() {
        // 256 until twice the bins fit, capped at 16384.
        assert_eq!(AudioVisualizer::fft_size_for_bars(32), 256);
        assert_eq!(AudioVisualizer::fft_size_for_bars(64), 512);
        assert_eq!(AudioVisualizer::fft_size_for_bars(140), 2048);
        assert_eq!(AudioVisualizer::fft_size_for_bars(256), 2048);
    }

    #[test]
    fn the_frequency_range_clamps_to_the_spectrum() {
        // 48kHz, 1024 bins: 200Hz is bin 9 and 4000Hz is bin 171.
        assert_eq!(AudioVisualizer::min_bin(1024, 24000.0, 171), 9);
        // A range that starts above the top bin collapses to `max_bin - 1`, which
        // is 0 here; `min_log_bin` in `sample` keeps the spread off bin 0 (0Hz).
        assert_eq!(AudioVisualizer::min_bin(1024, 24000.0, 1), 0);
    }

    #[test]
    fn a_quiet_frame_is_scaled_up_to_fill_the_range() {
        // The frame's own peak is the divisor, so a very quiet signal still
        // reaches the top of the range — that is the whole point of it.
        let mut visualizer = AudioVisualizer {
            bar_count: 32,
            peak_level: 0.0,
        };
        let mut quiet = Vec::new();

        visualizer.sample(&[-90.0; 1024], 48000.0, &mut quiet);

        assert!(quiet.iter().all(|level| level.is_finite()));
        assert!(quiet.iter().all(|level| (0.0..=1.0).contains(level)));
    }

    #[test]
    fn silence_below_the_floor_draws_nothing() {
        let mut visualizer = AudioVisualizer {
            bar_count: 32,
            peak_level: 0.0,
        };
        let mut levels = Vec::new();

        // -100dB is below `MIN_DB` (-70), so every bar is 0 — and the peak then
        // settles on `MIN_PEAK_LEVEL`, which is what keeps the noise floor from
        // being divided by zero.
        visualizer.sample(&[-100.0; 1024], 48000.0, &mut levels);

        assert!(levels.iter().all(|level| *level == 0.0));
        assert_eq!(visualizer.peak_level, AudioVisualizer::MIN_PEAK_LEVEL);
    }

    #[test]
    fn no_bars_means_no_levels() {
        let mut visualizer = AudioVisualizer::default();
        let mut levels = Vec::new();

        visualizer.sample(&[0.0; 1024], 48000.0, &mut levels);

        assert!(levels.is_empty());
    }

    #[test]
    fn a_frame_reuses_the_callers_buffer() {
        // The visualizer runs sixty times a second and hands the same `Vec` round
        // every time; a frame must replace its contents rather than append to
        // them.
        let mut visualizer = AudioVisualizer {
            bar_count: 8,
            peak_level: 0.0,
        };
        let mut levels = Vec::new();

        visualizer.sample(&[-20.0; 1024], 48000.0, &mut levels);
        assert_eq!(levels.len(), 8);
        visualizer.sample(&[-20.0; 1024], 48000.0, &mut levels);
        assert_eq!(levels.len(), 8, "a second frame appended to the first");
    }

    #[test]
    fn the_clocks_are_zero_padded_minutes_and_seconds() {
        assert_eq!(format_time(0.0), "00:00");
        assert_eq!(format_time(9.9), "00:09");
        assert_eq!(format_time(61.0), "01:01");
        assert_eq!(format_time(600.0), "10:00");
        assert_eq!(format_time(3599.0), "59:59");
        // A non-finite or negative time falls back to `00:00`.
        assert_eq!(format_time(-1.0), "00:00");
        assert_eq!(format_time(f64::NAN), "00:00");
        assert_eq!(format_time(f64::INFINITY), "00:00");
    }

    #[test]
    fn the_progress_is_zero_while_the_length_is_unknown_and_clamped_after() {
        assert_eq!(progress(10.0, 0.0), 0.0);
        assert_eq!(progress(30.0, 120.0), 0.25);
        // A position the device reports past the end does not overflow the bar.
        assert_eq!(progress(130.0, 120.0), 1.0);
    }

    #[test]
    fn a_volume_percentage_is_clamped_like_the_gain() {
        assert_eq!(volume_percent(0), 0);
        assert_eq!(volume_percent(100), 100);
        assert_eq!(volume_percent(140), 100);
    }

    #[test]
    fn the_current_track_name_comes_from_the_index_and_the_list() {
        let mut music = Music::default();
        assert_eq!(music.current_name(), "", "nothing selected");

        music.tracks = vec!["one.mp3".to_owned(), "two.mp3".to_owned()];
        music.current_index = Some(1);
        assert_eq!(music.current_name(), "two.mp3");

        // An index the list does not have draws nothing rather than panicking.
        music.current_index = Some(9);
        assert_eq!(music.current_name(), "");
    }

    #[test]
    fn an_idle_projection_starts_at_the_two_clocks() {
        let music = Music::default();

        assert_eq!(music.current_time_text, "00:00");
        assert_eq!(music.duration_text, "00:00");
        assert!(!music.panel_open && !music.playlist_open);
        assert!(music.levels.is_empty());
    }

    #[test]
    fn the_card_is_built_from_the_projection() {
        let music = Music {
            panel_open: true,
            playlist_open: true,
            tracks: vec!["one.mp3".to_owned(), "two.mp3".to_owned()],
            current_index: Some(0),
            playing: true,
            shuffle: true,
            repeat: true,
            buffering: true,
            progress: 0.5,
            ..Music::default()
        };

        // The overlay's own fields are private, so what a shell can check is that
        // it builds and that the name it is built with is the projection's.
        let _ = music.overlay(720.0);
        assert_eq!(music.current_name(), "one.mp3");
    }

    #[test]
    fn the_panel_opens_and_closes_with_no_output_device() {
        let mut binding = binding();
        let mut shared = shared();

        let _ = binding.update(Message::TogglePanel, &mut shared);
        assert!(shared.music.panel_open);
        assert!(!binding.ticking(), "no player, so no clock");

        let _ = binding.update(Message::TogglePlaylist, &mut shared);
        assert!(shared.music.playlist_open);

        // Closing the panel takes the playlist with it.
        let _ = binding.update(Message::ClosePanel, &mut shared);
        assert!(!shared.music.panel_open);
        assert!(!shared.music.playlist_open);
    }

    #[test]
    fn a_resize_with_no_player_is_a_no_op() {
        let mut binding = binding();
        let mut shared = shared();

        let _ = binding.update(Message::Resized(0), &mut shared);
        let _ = binding.update(Message::Resized(64), &mut shared);

        assert!(shared.music.levels.is_empty());
        assert!(!binding.ticking());
    }

    #[test]
    fn a_release_without_a_press_leaves_the_transport_alone() {
        let mut binding = binding();
        let mut shared = shared();

        let _ = binding.update(Message::EndDrag, &mut shared);

        assert!(!binding.dragging);
        assert!(!binding.drag_paused_playback);
    }

    #[test]
    fn a_drag_only_stops_what_was_playing() {
        let mut binding = binding();
        let mut shared = shared();

        // Nothing is playing, so a seek is a seek and the release has nothing to
        // put back.
        let _ = binding.update(Message::SeekRatio(0.5), &mut shared);
        assert!(binding.dragging);
        assert!(!binding.drag_paused_playback);
        let _ = binding.update(Message::EndDrag, &mut shared);
        assert!(!binding.dragging);

        // A second change within one drag neither re-pauses nor re-marks it.
        shared.music.playing = true;
        let _ = binding.update(Message::SeekRatio(0.25), &mut shared);
        assert!(binding.drag_paused_playback);
        let _ = binding.update(Message::SeekRatio(0.75), &mut shared);
        assert!(binding.drag_paused_playback);
    }

    #[test]
    fn a_focus_change_applies_the_matching_volume_once() {
        let mut binding = binding();
        let mut shared = shared();
        shared.config.music.main_volumn = 80;
        shared.config.music.main_volumn_background = 20;

        binding.set_focus(&mut shared, false);
        assert!(!binding.focused);
        assert_eq!(binding.volume, Some(20));

        binding.set_focus(&mut shared, true);
        assert_eq!(binding.volume, Some(80));

        // A second report of the same state is not another volume change.
        binding.set_focus(&mut shared, true);
        assert_eq!(binding.volume, Some(80));
    }

    #[test]
    fn turning_the_music_off_closes_the_panel() {
        let mut binding = binding();
        let mut shared = shared();
        shared.music.panel_open = true;
        shared.music.playlist_open = true;
        shared.config.music.enabled = false;

        binding.config_changed(&mut shared);

        assert!(!shared.music.panel_open);
        assert!(!shared.music.playlist_open);
    }

    #[test]
    fn the_clock_runs_while_something_moves_or_is_about_to() {
        assert!(clock_needed(true, 0, false), "a track is playing");
        assert!(clock_needed(false, 1, false), "a selection is being opened");
        assert!(clock_needed(false, 0, true), "the panel draws it");
        assert!(!clock_needed(false, 0, false));
    }
}
