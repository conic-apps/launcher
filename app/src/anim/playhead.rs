// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Where a script is, and what drives it.
//!
//! The script is the piece that does not move; the playhead is the piece that
//! does. It turns a wall clock into a position on the script — pausable,
//! seekable, reversible, at a time scale — and answers the one question a driver
//! has: when does the next frame matter? Between [`Playhead::next_wakeup`] and
//! the frame it names nothing moves, so the interface can be still.
//!
//! A playhead captures the starting value of every tween when it is created,
//! which is what makes an interrupted animation continue from where it stood:
//! sample the interrupted script, then build the next one from the same state.

use std::time::{Duration, Instant};

use super::timeline::Timeline;

pub struct Playhead {
    /// The instant `offset` was the position.
    origin: Instant,
    /// The position at `origin`.
    offset: Duration,
    /// How fast the clock runs, in script time per wall time.
    speed: f32,
    reversed: bool,
    paused: bool,
    /// The resolved starting value of every tween in the script.
    starts: Vec<f32>,
}

impl Playhead {
    /// A playhead at the start of `script`, running, with the starting values
    /// taken from `state`.
    pub fn new<T>(script: &Timeline<T>, state: &mut T, now: Instant) -> Self {
        Self {
            origin: now,
            offset: Duration::ZERO,
            speed: 1.0,
            reversed: false,
            paused: false,
            starts: script.capture(state),
        }
    }

    /// A playhead at the start of `script` that does not run until
    /// [`Playhead::resume`].
    pub fn paused<T>(script: &Timeline<T>, state: &mut T, now: Instant) -> Self {
        let mut playhead = Self::new(script, state, now);

        playhead.paused = true;

        playhead
    }

    /// How far into the script the playhead is.
    pub fn position<T>(&self, script: &Timeline<T>, now: Instant) -> Duration {
        if self.paused {
            return self.offset.min(script.total());
        }

        let elapsed = scaled(now.saturating_duration_since(self.origin), self.speed);
        let position = if self.reversed {
            self.offset.saturating_sub(elapsed)
        } else {
            self.offset.saturating_add(elapsed)
        };

        position.min(script.total())
    }

    /// Writes `script`'s values at the playhead into `out`.
    pub fn sample<T>(&self, script: &Timeline<T>, now: Instant, out: &mut T) {
        script.sample(self.position(script, now), &self.starts, out);
    }

    /// Whether the playhead has reached the end it is travelling towards: the
    /// script's end when playing forwards, its start when playing backwards.
    pub fn finished<T>(&self, script: &Timeline<T>, now: Instant) -> bool {
        let position = self.position(script, now);

        if self.reversed {
            position.is_zero()
        } else {
            position >= script.total()
        }
    }

    /// Whether the playhead is running rather than held at a position.
    pub fn playing(&self) -> bool {
        !self.paused
    }

    /// Holds the playhead where it is.
    pub fn pause<T>(&mut self, script: &Timeline<T>, now: Instant) {
        self.offset = self.position(script, now);
        self.origin = now;
        self.paused = true;
    }

    /// Sets the playhead running from where it is held.
    pub fn resume(&mut self, now: Instant) {
        self.origin = now;
        self.paused = false;
    }

    /// Moves the playhead, clamping to the script's span.
    pub fn seek<T>(&mut self, script: &Timeline<T>, now: Instant, to: Duration) {
        self.offset = to.min(script.total());
        self.origin = now;
    }

    /// Turns the playhead round where it stands, so a half-run script plays back
    /// to its start without being rebuilt.
    pub fn reverse<T>(&mut self, script: &Timeline<T>, now: Instant) {
        self.offset = self.position(script, now);
        self.origin = now;
        self.reversed = !self.reversed;
    }

    /// Changes how fast the clock runs, without moving the position.
    pub fn time_scale<T>(&mut self, script: &Timeline<T>, now: Instant, speed: f32) {
        self.offset = self.position(script, now);
        self.origin = now;
        self.speed = speed.max(0.0);
    }

    /// Puts the playhead at the end of the script and holds it there: what the
    /// interface does when animations are switched off.
    pub fn jump_to_end<T>(&mut self, script: &Timeline<T>, now: Instant) {
        self.offset = script.total();
        self.origin = now;
        self.paused = true;
    }

    /// When the next frame matters, if it does.
    ///
    /// `Some(now)` while something is in flight, because a moving value has to
    /// be drawn every frame; `Some(later)` when the script is only waiting for
    /// the next tween; `None` when a held or finished playhead will never ask
    /// for another frame. This is what lets a driver use `request_redraw_at`
    /// instead of redrawing until the script ends.
    pub fn next_wakeup<T>(&self, script: &Timeline<T>, now: Instant) -> Option<Instant> {
        if self.paused || self.finished(script, now) {
            return None;
        }

        let position = self.position(script, now);

        if script.animating_at(position) {
            return Some(now);
        }

        let forward = !self.reversed;
        let boundary = script.next_boundary(position, forward)?;
        let distance = if forward {
            boundary.saturating_sub(position)
        } else {
            position.saturating_sub(boundary)
        };

        if self.speed <= 0.0 {
            return None;
        }

        let wait = scaled(distance, 1.0 / self.speed);

        now.checked_add(wait)
    }
}

/// `duration` scaled by `factor`, saturating at [`Duration::MAX`] rather than
/// panicking the way `mul_f32` does on an overflowing factor.
fn scaled(duration: Duration, factor: f32) -> Duration {
    let factor = f64::from(factor);

    if !factor.is_finite() || factor <= 0.0 {
        return Duration::ZERO;
    }

    let seconds = (duration.as_secs_f64() * factor).min(u64::MAX as f64);

    Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::ease;
    use crate::anim::timeline::{Pos, Timeline};
    use crate::anim::tween::Repeat;

    #[derive(Debug, Default)]
    struct Panel {
        fade: f32,
        x: f32,
    }

    fn fade(panel: &mut Panel) -> &mut f32 {
        &mut panel.fade
    }

    fn x(panel: &mut Panel) -> &mut f32 {
        &mut panel.x
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn at(base: Instant, millis: u64) -> Instant {
        base + ms(millis)
    }

    fn script() -> Timeline<Panel> {
        Timeline::new()
            .to(fade, 1.0, ms(100))
            .to(x, 10.0, ms(100))
            .after(ms(50))
    }

    #[test]
    fn a_playhead_walks_the_script_with_the_clock() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let head = Playhead::new(&script, &mut panel, base);

        head.sample(&script, at(base, 50), &mut panel);
        assert_eq!(panel.fade, 0.5);

        head.sample(&script, at(base, 200), &mut panel);
        assert_eq!(panel.fade, 1.0);
        assert_eq!(panel.x, 5.0);

        head.sample(&script, at(base, 250), &mut panel);
        assert_eq!(panel.x, 10.0);
        assert!(head.finished(&script, at(base, 250)));
    }

    #[test]
    fn a_paused_playhead_holds_its_position() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let mut head = Playhead::new(&script, &mut panel, base);
        let mut later = Panel::default();

        head.pause(&script, at(base, 50));
        head.sample(&script, at(base, 5_000), &mut later);

        assert_eq!(later.fade, 0.5);
        assert!(!head.playing());

        head.resume(at(base, 5_000));
        head.sample(&script, at(base, 5_050), &mut later);

        assert_eq!(later.fade, 1.0);
    }

    #[test]
    fn seeking_moves_the_playhead_at_once() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let mut head = Playhead::new(&script, &mut panel, base);

        head.seek(&script, base, ms(200));
        head.sample(&script, base, &mut panel);

        assert_eq!(panel.x, 5.0);

        // Past the end it clamps rather than running off.
        head.seek(&script, base, ms(10_000));
        assert_eq!(head.position(&script, base), script.total());
    }

    #[test]
    fn reversing_plays_the_script_back_to_its_start() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let mut head = Playhead::new(&script, &mut panel, base);

        head.seek(&script, at(base, 200), ms(200));
        head.reverse(&script, at(base, 200));
        head.sample(&script, at(base, 250), &mut panel);

        assert_eq!(panel.x, 0.0, "back at the start of the second tween");
        assert_eq!(panel.fade, 1.0);

        head.sample(&script, at(base, 350), &mut panel);
        assert_eq!(panel.fade, 0.5, "halfway back through the first tween");

        assert!(head.finished(&script, at(base, 400)));
        assert_eq!(head.position(&script, at(base, 500)), Duration::ZERO);
    }

    #[test]
    fn the_time_scale_bends_the_clock() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let mut head = Playhead::new(&script, &mut panel, base);

        head.time_scale(&script, base, 2.0);
        assert_eq!(head.position(&script, at(base, 50)), ms(100));

        head.time_scale(&script, at(base, 50), 0.0);
        assert_eq!(head.position(&script, at(base, 500)), ms(100));
    }

    #[test]
    fn off_means_at_the_end() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let mut head = Playhead::new(&script, &mut panel, base);

        head.jump_to_end(&script, base);
        head.sample(&script, base, &mut panel);

        assert_eq!(panel.fade, 1.0);
        assert_eq!(panel.x, 10.0);
        assert!(!head.playing());
        assert_eq!(head.next_wakeup(&script, base), None);
    }

    #[test]
    fn a_moving_script_asks_for_the_next_frame() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let head = Playhead::new(&script, &mut panel, base);

        assert_eq!(head.next_wakeup(&script, at(base, 50)), Some(at(base, 50)));
    }

    #[test]
    fn a_waiting_script_wakes_at_the_next_tween() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let head = Playhead::new(&script, &mut panel, base);

        // 100..150 is the gap the delay opened; nothing moves in it.
        assert_eq!(
            head.next_wakeup(&script, at(base, 120)),
            Some(at(base, 150))
        );
    }

    #[test]
    fn a_held_or_finished_playhead_asks_for_nothing() {
        let base = Instant::now();
        let script = script();
        let mut panel = Panel::default();
        let mut head = Playhead::paused(&script, &mut panel, base);

        assert_eq!(head.next_wakeup(&script, base), None);

        head.resume(base);
        assert_eq!(
            head.next_wakeup(&script, at(base, 1_000)),
            None,
            "the script is over"
        );
    }

    #[test]
    fn a_repeating_script_wakes_at_every_pass() {
        let base = Instant::now();
        let script = Timeline::new()
            .to(fade, 1.0, ms(100))
            .repeat(Repeat::Forever);
        let mut panel = Panel::default();
        let head = Playhead::new(&script, &mut panel, base);

        // Inside the pass a frame is owed; at the pass boundary it is still
        // running, so the answer stays "now".
        assert_eq!(
            head.next_wakeup(&script, at(base, 150)),
            Some(at(base, 150))
        );

        let mut head = head;

        head.pause(&script, at(base, 250));
        assert_eq!(head.next_wakeup(&script, at(base, 250)), None);
    }

    #[test]
    fn an_interruption_continues_from_where_the_last_script_stood() {
        let base = Instant::now();
        let first = Timeline::new()
            .to(fade, 1.0, ms(100))
            .ease(ease::power1_in());
        let mut panel = Panel::default();
        let head = Playhead::new(&first, &mut panel, base);

        // Interrupt a quarter of the way in.
        head.sample(&first, at(base, 25), &mut panel);
        assert!((panel.fade - 0.0625).abs() < 1e-4);

        let held = panel.fade;
        let second = Timeline::new().to(fade, 0.0, ms(100));
        let next = Playhead::new(&second, &mut panel, at(base, 25));

        next.sample(&second, at(base, 25), &mut panel);
        assert!((panel.fade - held).abs() < 1e-4, "no jump at the hand-over");

        next.sample(&second, at(base, 75), &mut panel);
        assert!((panel.fade - held / 2.0).abs() < 1e-4);
    }

    #[test]
    fn a_script_reaching_past_the_window_can_start_late() {
        let base = Instant::now();
        let script = Timeline::new()
            .to(fade, 1.0, ms(100))
            .to(x, 10.0, ms(100))
            .at(Pos::WithPrev(Duration::ZERO));

        let mut panel = Panel::default();
        let head = Playhead::new(&script, &mut panel, base);

        head.sample(&script, at(base, 50), &mut panel);
        assert_eq!(panel.fade, 0.5);
        assert_eq!(panel.x, 5.0);
    }
}
