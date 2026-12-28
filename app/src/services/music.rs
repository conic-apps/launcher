// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The background-music player, the analyser mapped onto the footer's bars, and
//! the card and playlist the music-player overlay draws from them.
//!
//! `music::Player` stays the only copy of the transport and the playlist. What
//! lands in [`Music`] is a projection of it, rebuilt by [`MusicBinding::apply`]
//! whenever the player may have moved — which is why nothing here caches a
//! `PlayerState`.
//!
//! The binding owns the player on the event-loop thread, where iced's `update`
//! runs: cpal's output stream is not `Send`. The shell drops the binding before
//! `main` returns, which releases the stream while it can still be joined.
//! [`MusicBinding::subscription`] asks for a [`Message::Tick`] every [`TICK`]
//! while the projection says the clock is worth running, and the seek pauses the
//! transport for the length of a drag, putting back on [`Message::EndDrag`] what
//! it stopped.
#![allow(dead_code)]

use std::sync::Arc;

use iced::{Subscription, Task};

use crate::graphics::widgets::display::audio_visualizer::{BarLevels, TICK};
use crate::shared::Shared;

/// The values the panel and the footer's visualizer draw.
///
/// The playlist, the transport and the analyser are the player's and this is a
/// projection of them, so a field that is not here is one no surface draws.
#[derive(Debug, Clone, PartialEq)]
pub struct Music {
    /// The track names, in order. The path the player keeps is what a saved
    /// position is restored by, and no surface draws it.
    pub tracks: Vec<String>,
    /// The selected track's index, or `None` when nothing is selected.
    pub current_index: Option<usize>,
    /// Whether the player is playing.
    pub playing: bool,
    /// Whether shuffle is on.
    pub shuffle: bool,
    /// Whether repeat is on.
    pub repeat: bool,
    /// Whether a selection is being opened or the device ran the buffer dry.
    pub buffering: bool,
    /// The playback position in seconds.
    pub current_time: f64,
    /// The track length in seconds; zero while unknown.
    pub duration: f64,
    /// The position as `mm:ss`.
    pub current_time_text: String,
    /// The length as `mm:ss`.
    pub duration_text: String,
    /// Playback progress, `0` at the start and `1` at the end.
    pub progress: f32,
    /// One bar height in `0..=1` per bar.
    pub levels: Vec<f32>,
    /// Whether the bars show a spectrum rather than the idle baseline.
    pub live: bool,
}

impl Default for Music {
    fn default() -> Self {
        Self {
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
    /// The selected track's name, derived from the list and the index — a stored
    /// copy could disagree with the two it is built from. Empty means nothing is
    /// selected, which the card draws as the i18n "No music" sentence.
    pub fn current_name(&self) -> &str {
        self.current_index
            .and_then(|index| self.tracks.get(index))
            .map_or("", String::as_str)
    }
}

/// The player, the analyser and the few values the projection is built from.
///
/// The player is not `Send` — cpal's stream is not — so this belongs to the
/// shell, on the event-loop thread. A platform with no output device leaves the
/// player `None`: every transport call is then a no-op, the playlist stays empty
/// and the card still opens.
pub struct MusicBinding {
    /// Whether the player card is drawn.
    panel_open: bool,
    /// Whether the playlist popup is unfolded.
    playlist_open: bool,
    player: Option<music::Player>,
    bars: BarLevels,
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
    /// The ratio the pointer last dragged to, kept so the progress bar and clock
    /// follow the pointer smoothly while the worker decodes the seek.
    drag_ratio: Option<f32>,
}

impl MusicBinding {
    /// Creates the binding and, when background music is enabled, opens the
    /// player, applies the configured volume, restores the session and projects
    /// it.
    ///
    /// Leaving the player unopened while music is disabled avoids opening an
    /// audio device (and its backend stream) when the feature is off.
    pub fn new(shared: &mut Shared) -> Self {
        let mut binding = Self {
            panel_open: false,
            playlist_open: false,
            player: None,
            bars: BarLevels::default(),
            playlist: None,
            volume: None,
            levels: Vec::new(),
            // The window is assumed focused until the first focus event settles
            // it, which is the common case and needs no live window to answer.
            focused: true,
            ticking: false,
            dragging: false,
            drag_paused_playback: false,
            drag_ratio: None,
        };

        if shared.config.music.enabled {
            binding.ensure_player(shared, shared.config.music.resume_on_startup);
        }
        binding.apply(shared);

        binding
    }

    /// Opens the player on demand if it is not already open, applies the active
    /// volume and FFT size, and restores the saved session.
    fn ensure_player(&mut self, shared: &Shared, resume_on_startup: bool) {
        if self.player.is_some() {
            return;
        }

        let player = match music::Player::new() {
            Ok(player) => player,
            Err(error) => {
                log::error!("background music is unavailable: {error}");
                return;
            }
        };

        let bar_count = self.bars.bar_count();
        if bar_count > 0 {
            player.set_fft_size(BarLevels::fft_size_for_bars(bar_count));
        }

        self.player = Some(player);
        let volume = if self.focused {
            shared.config.music.main_volumn
        } else {
            shared.config.music.main_volumn_background
        };
        self.apply_volume(volume, false);

        if let Some(player) = self.player.as_ref() {
            player.restore_session(shared.config.music.enabled, resume_on_startup);
        }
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

    /// Whether the clock is running.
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
                if shared.music.duration <= 0.0 || !ratio.is_finite() {
                    return Task::none();
                }
                let ratio = ratio.clamp(0.0, 1.0);
                self.begin_drag(shared);
                self.drag_ratio = Some(ratio);
                if let Some(player) = self.player.as_ref() {
                    player.seek_ratio(f64::from(ratio));
                }
                self.apply(shared);
            }
            Message::EndDrag => self.end_drag(shared),
            Message::OpenMusicFolder => {
                let path = storage::LOCATIONS.launcher.music.clone();
                if let Err(error) = std::fs::create_dir_all(&path) {
                    log::warn!("failed to create the music folder: {error}");
                }
                if let Err(error) = open::that_detached(path) {
                    log::warn!("failed to open the music folder: {error}");
                }
            }
            Message::ClosePanel => self.close_panel(shared),
            Message::TogglePlaylist => {
                self.playlist_open = !self.playlist_open;
                if self.playlist_open
                    && let Some(player) = self.player.as_ref()
                {
                    player.refresh_tracks();
                }
                self.apply(shared);
            }
            Message::TogglePanel => {
                if self.panel_open {
                    self.close_panel(shared);
                } else {
                    self.panel_open = true;
                    if let Some(player) = self.player.as_ref() {
                        player.refresh_tracks();
                    }
                    self.apply(shared);
                }
            }
            Message::Resized(bar_count) => {
                self.bars.resize(bar_count);
                if bar_count > 0
                    && let Some(player) = self.player.as_ref()
                {
                    player.set_fft_size(BarLevels::fft_size_for_bars(bar_count));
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
        if focused
            && self.panel_open
            && let Some(player) = self.player.as_ref()
        {
            player.refresh_tracks();
        }
        self.apply(shared);
    }

    /// Reacts to a settings change: the two volumes, and the switch that enables
    /// or stops the music outright.
    ///
    /// Turning the music off pauses it, releases the output device and closes
    /// the panel; turning it back on re-opens the player paused on the saved
    /// track.
    pub fn config_changed(&mut self, shared: &mut Shared) {
        let enabled = shared.config.music.enabled;
        if enabled {
            if self.player.is_none() {
                self.ensure_player(shared, false);
            } else {
                let volume = if self.focused {
                    shared.config.music.main_volumn
                } else {
                    shared.config.music.main_volumn_background
                };
                self.apply_volume(volume, false);
            }
        } else {
            self.dragging = false;
            self.drag_paused_playback = false;
            self.drag_ratio = None;
            if let Some(player) = self.player.take() {
                player.pause();
            }
            self.playlist = None;
            self.volume = None;
            self.panel_open = false;
            self.playlist_open = false;
            shared.music = Music::default();
        }

        self.apply(shared);
    }

    /// Closes the panel from the scrim's press or the card's own control. The
    /// playlist closes with it, and a drag that never got its release does not
    /// leave the music paused.
    fn close_panel(&mut self, shared: &mut Shared) {
        self.panel_open = false;
        self.playlist_open = false;
        self.end_drag(shared);
    }

    /// A seek asks where, not whether playing, so the transport stops for the drag
    /// and the release puts back what it stopped.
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

    /// Ends a drag; safe to call when no drag is in flight.
    fn end_drag(&mut self, shared: &mut Shared) {
        self.dragging = false;
        self.drag_ratio = None;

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

        let (display_time, display_progress) = match self.drag_ratio {
            Some(ratio) if self.dragging && snapshot.duration > 0.0 => {
                (f64::from(ratio) * snapshot.duration, ratio)
            }
            _ => (
                snapshot.current_time,
                progress(snapshot.current_time, snapshot.duration),
            ),
        };

        // The visualizer draws only while a track is playing.
        let live = snapshot.current_track().is_some() && snapshot.is_playing;
        let music = &mut shared.music;
        music.current_index = snapshot.current_index;
        music.playing = snapshot.is_playing;
        music.shuffle = snapshot.shuffle;
        music.repeat = snapshot.repeat;
        music.buffering = snapshot.buffering;
        music.current_time = display_time;
        music.duration = snapshot.duration;
        music.current_time_text = format_time(display_time);
        music.duration_text = format_time(snapshot.duration);
        music.progress = display_progress;
        music.live = live;
        if !live {
            // The idle branch draws its own baseline, so the levels of the last
            // playing frame are not kept.
            music.levels.clear();
        }

        if live {
            // The bins are handed over under the player's own lock, so the mapping
            // reads them in place instead of the player handing out a copy sixty
            // times a second for a reader that copies again.
            let sample_rate = player.sample_rate();
            let bars = &mut self.bars;
            let levels = &mut self.levels;
            player.with_spectrum(|bins| bars.sample(bins, sample_rate, levels));
            // The levels go out and the buffer comes back empty, ready for the
            // next frame.
            shared.music.levels = std::mem::take(&mut self.levels);
        }

        clock_needed(snapshot.is_playing, snapshot.pending, self.panel_open)
    }

    /// Whether the player card is drawn.
    pub fn panel_open(&self) -> bool {
        self.panel_open
    }

    /// Whether the playlist popup is unfolded.
    pub fn playlist_open(&self) -> bool {
        self.playlist_open
    }
}

/// The player's calls, the clock's frame, and what the rest of the app reports
/// about the player: the title bar's toggle, the launch flow's pause and the
/// footer visualizer's bar count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Message {
    /// The clock's frame.
    Tick,
    /// With nothing selected the first track starts; otherwise this is the
    /// play/pause switch.
    TogglePlay,
    /// A press on a playlist row.
    PlayIndex(usize),
    Previous,
    Next,
    /// A pause request from the launch flow's pause-on-launch, which runs without
    /// a view.
    Pause,
    ToggleShuffle,
    CycleRepeat,
    /// The position the bar picked, from `0` to `1`; also pauses the transport
    /// while the bar is dragged.
    SeekRatio(f32),
    /// The pointer left the bar, so playback can resume.
    EndDrag,
    OpenMusicFolder,
    /// Closes the panel, from a press on the scrim.
    ClosePanel,
    TogglePlaylist,
    /// The title bar's music button toggles the panel.
    TogglePanel,
    /// The visualizer's width changed, which decides the analyser's resolution.
    Resized(usize),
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

/// `0` while the duration is unknown, so the bar is empty rather than a division
/// by zero.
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

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// A music player press. The component draws the card and transport; the
    /// binding owns the player
    /// behind them.
    pub(crate) fn player(
        &mut self,
        message: crate::overlays::music_player::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let converted = crate::overlays::music_player::binding_message(message);

        self.music
            .update(converted, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Music(inner)))
    }

    pub(crate) fn music_message(
        &mut self,
        inner: crate::services::music::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.music
            .update(inner, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Music(inner)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding() -> MusicBinding {
        MusicBinding {
            panel_open: false,
            playlist_open: false,
            player: None,
            bars: BarLevels::default(),
            playlist: None,
            volume: None,
            levels: Vec::new(),
            focused: true,
            ticking: false,
            dragging: false,
            drag_paused_playback: false,
            drag_ratio: None,
        }
    }

    fn shared() -> Shared {
        Shared::new(config::Config::default())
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
        assert!(music.levels.is_empty());
    }

    #[test]
    fn the_card_is_built_from_the_projection() {
        let music = Music {
            tracks: vec!["one.mp3".to_owned(), "two.mp3".to_owned()],
            current_index: Some(0),
            playing: true,
            shuffle: true,
            repeat: true,
            buffering: true,
            progress: 0.5,
            ..Music::default()
        };

        assert_eq!(music.current_name(), "one.mp3");
    }

    #[test]
    fn the_panel_opens_and_closes_with_no_output_device() {
        let mut binding = binding();
        let mut shared = shared();

        let _ = binding.update(Message::TogglePanel, &mut shared);
        assert!(binding.panel_open());
        assert!(!binding.ticking(), "no player, so no clock");

        let _ = binding.update(Message::TogglePlaylist, &mut shared);
        assert!(binding.playlist_open());

        // Closing the panel takes the playlist with it.
        let _ = binding.update(Message::ClosePanel, &mut shared);
        assert!(!binding.panel_open());
        assert!(!binding.playlist_open());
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
        shared.music.duration = 120.0;

        // Nothing is playing, so a seek is a seek and the release has nothing to
        // put back.
        let _ = binding.update(Message::SeekRatio(0.5), &mut shared);
        assert!(binding.dragging);
        assert_eq!(binding.drag_ratio, Some(0.5));
        assert!(!binding.drag_paused_playback);
        let _ = binding.update(Message::EndDrag, &mut shared);
        assert!(!binding.dragging);
        assert_eq!(binding.drag_ratio, None);

        // A second change within one drag neither re-pauses nor re-marks it.
        shared.music.playing = true;
        let _ = binding.update(Message::SeekRatio(0.25), &mut shared);
        assert!(binding.drag_paused_playback);
        let _ = binding.update(Message::SeekRatio(0.75), &mut shared);
        assert!(binding.drag_paused_playback);
        assert_eq!(binding.drag_ratio, Some(0.75));
    }

    #[test]
    fn seeking_without_a_loaded_duration_does_not_start_a_drag() {
        let mut binding = binding();
        let mut shared = shared();

        let _ = binding.update(Message::SeekRatio(0.5), &mut shared);

        assert!(!binding.dragging);
        assert_eq!(binding.drag_ratio, None);
    }

    #[test]
    fn toggling_the_panel_closed_also_closes_the_playlist_and_ends_a_drag() {
        let mut binding = binding();
        let mut shared = shared();
        shared.music.duration = 100.0;
        shared.music.playing = true;

        let _ = binding.update(Message::TogglePanel, &mut shared);
        let _ = binding.update(Message::TogglePlaylist, &mut shared);
        let _ = binding.update(Message::SeekRatio(0.4), &mut shared);
        assert!(binding.panel_open());
        assert!(binding.playlist_open());
        assert!(binding.dragging);

        let _ = binding.update(Message::TogglePanel, &mut shared);
        assert!(!binding.panel_open());
        assert!(!binding.playlist_open());
        assert!(!binding.dragging);
        assert!(!binding.drag_paused_playback);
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
        binding.panel_open = true;
        binding.playlist_open = true;
        shared.config.music.enabled = false;

        binding.config_changed(&mut shared);

        assert!(!binding.panel_open());
        assert!(!binding.playlist_open());
    }

    #[test]
    fn the_clock_runs_while_something_moves_or_is_about_to() {
        assert!(clock_needed(true, 0, false), "a track is playing");
        assert!(clock_needed(false, 1, false), "a selection is being opened");
        assert!(clock_needed(false, 0, true), "the panel draws it");
        assert!(!clock_needed(false, 0, false));
    }
}
