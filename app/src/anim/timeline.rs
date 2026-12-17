// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A script: tweens laid out on one span of time.
//!
//! The layout is GSAP's position parameter in Rust clothes — a tween lands at an
//! absolute time, after the end ([`Pos::End`], the default), on the previous
//! tween's start ([`Pos::WithPrev`], GSAP's `<`) or on its end
//! ([`Pos::AfterPrev`], `>`). A group — one tween, a `set`, or a
//! [`stagger`](Timeline::stagger) — is what the chained [`Timeline::ease`],
//! [`Timeline::at`] and friends reach.
//!
//! A timeline is immutable once built and samples into the state it is handed:
//! `sample` reads nothing back, so two playheads can run the same script, and a
//! test needs only a number of milliseconds.

use std::ops::Range;
use std::time::Duration;

use super::ease::Ease;
use super::tween::{Repeat, Start, Tween};

/// Where a group starts on the timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pos {
    /// An absolute time.
    At(Duration),
    /// A delay after the end of everything placed before this group — GSAP's
    /// `+=`, and what a plain [`Timeline::to`] does with a zero delay.
    End(Duration),
    /// A delay after the previous tween's start — GSAP's `<`.
    WithPrev(Duration),
    /// A delay after the previous tween's end — GSAP's `>`.
    AfterPrev(Duration),
}

struct Entry<T> {
    tween: Tween<T>,
    start: Duration,
}

/// A script of tweens over the fields of `T`.
///
/// The fields are reached through `fn(&mut T) -> &mut f32` accessors, so a
/// timeline is typed by the state it moves and needs no registry of property
/// names.
pub struct Timeline<T> {
    entries: Vec<Entry<T>>,
    /// The entries the last builder call added, which the chained setters and
    /// [`Timeline::at`] reach.
    group: Range<usize>,
    /// The gap between the entries of a stagger group.
    each: Duration,
}

impl<T> Default for Timeline<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Timeline<T> {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            group: 0..0,
            each: Duration::ZERO,
        }
    }

    /// Adds a tween that ends at `to`, after everything placed so far.
    pub fn to(mut self, field: fn(&mut T) -> &mut f32, to: f32, span: Duration) -> Self {
        let start = self.end();

        self.push(Tween::new(field, to, span), start);
        self.group = self.entries.len() - 1..self.entries.len();
        self.each = Duration::ZERO;

        self
    }

    /// Adds a tween that runs from one given value to another, which a chain of
    /// tweens on one property needs.
    pub fn between(
        self,
        field: fn(&mut T) -> &mut f32,
        from: f32,
        to: f32,
        span: Duration,
    ) -> Self {
        self.to(field, to, span).from(from)
    }

    /// Sets a property at once, with no travel.
    pub fn set(self, field: fn(&mut T) -> &mut f32, to: f32) -> Self {
        self.to(field, to, Duration::ZERO)
    }

    /// Adds one tween per property, each `each` later than the one before.
    pub fn stagger<const N: usize>(
        mut self,
        fields: [fn(&mut T) -> &mut f32; N],
        to: f32,
        span: Duration,
        each: Duration,
    ) -> Self {
        let base = self.end();
        let first = self.entries.len();

        for (index, field) in fields.into_iter().enumerate() {
            let start = base.saturating_add(each.saturating_mul(index as u32));

            self.push(Tween::new(field, to, span), start);
        }

        self.group = first..self.entries.len();
        self.each = each;

        self
    }

    /// Moves the last group to `pos`.
    pub fn at(mut self, pos: Pos) -> Self {
        let base = match pos {
            Pos::At(time) => time,
            Pos::End(delay) => self.end_before_group().saturating_add(delay),
            Pos::WithPrev(delay) => self.previous().0.saturating_add(delay),
            Pos::AfterPrev(delay) => self
                .previous()
                .0
                .saturating_add(self.previous().1)
                .saturating_add(delay),
        };

        for (index, entry) in self.entries[self.group.clone()].iter_mut().enumerate() {
            entry.start = base.saturating_add(self.each.saturating_mul(index as u32));
        }

        self
    }

    /// A delay after the current end; [`Timeline::at`] with [`Pos::End`].
    pub fn after(self, delay: Duration) -> Self {
        self.at(Pos::End(delay))
    }

    /// The previous tween's start, plus a delay; GSAP's `<`.
    pub fn with_prev(self, delay: Duration) -> Self {
        self.at(Pos::WithPrev(delay))
    }

    /// The previous tween's end, plus a delay; GSAP's `>`.
    pub fn after_prev(self, delay: Duration) -> Self {
        self.at(Pos::AfterPrev(delay))
    }

    /// The curve of every tween in the last group.
    pub fn ease(mut self, ease: Ease) -> Self {
        for entry in &mut self.entries[self.group.clone()] {
            entry.tween.ease = ease;
        }

        self
    }

    /// The curve on the way back, for a tween that yoyos or is reversed.
    pub fn leave_ease(mut self, ease: Ease) -> Self {
        for entry in &mut self.entries[self.group.clone()] {
            entry.tween.leave = Some(ease);
        }

        self
    }

    /// The value every tween in the last group starts from.
    pub fn from(mut self, from: f32) -> Self {
        for entry in &mut self.entries[self.group.clone()] {
            entry.tween.from = Start::From(from);
        }

        self
    }

    /// How many times every tween in the last group plays.
    pub fn repeat(mut self, repeat: Repeat) -> Self {
        for entry in &mut self.entries[self.group.clone()] {
            entry.tween.repeat = repeat;
        }

        self
    }

    /// Whether every tween in the last group plays back on the way.
    pub fn yoyo(mut self, yoyo: bool) -> Self {
        for entry in &mut self.entries[self.group.clone()] {
            entry.tween.yoyo = yoyo;
        }

        self
    }

    /// How long the whole script runs. A script holding a tween that repeats
    /// forever has no end, which [`Duration::MAX`] stands in for.
    pub fn total(&self) -> Duration {
        self.entries.iter().fold(Duration::ZERO, |longest, entry| {
            longest.max(entry.start.saturating_add(entry.tween.total()))
        })
    }

    /// How many tweens the script holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the script holds no tweens at all.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The values every tween starts from: an explicit one, or the value the
    /// property holds now for a tween that starts from the current one.
    pub fn capture(&self, state: &mut T) -> Vec<f32> {
        self.entries
            .iter()
            .map(|entry| match entry.tween.from {
                Start::From(value) => value,
                Start::Current => *(entry.tween.field)(state),
            })
            .collect()
    }

    /// Writes the values the script holds `at` into `out`.
    ///
    /// A property whose tween has not begun is left alone, so a script does not
    /// clobber state it has not reached yet; once a tween has ended its last
    /// value is held.
    pub fn sample(&self, at: Duration, starts: &[f32], out: &mut T) {
        for (index, entry) in self.entries.iter().enumerate() {
            let Some(local) = at.checked_sub(entry.start) else {
                continue;
            };

            let Some(from) = starts.get(index).copied() else {
                continue;
            };

            if let Some(value) = entry.tween.sample(from, local) {
                *(entry.tween.field)(out) = value;
            }
        }
    }

    /// Captures the starting values and samples in one call — the whole script
    /// applied to one state, with no playhead.
    pub fn apply(&self, at: Duration, state: &mut T) {
        let starts = self.capture(state);

        self.sample(at, &starts, state);
    }

    /// Whether anything is in flight `at`, which is when the next frame has to be
    /// drawn.
    pub(super) fn animating_at(&self, at: Duration) -> bool {
        self.entries.iter().any(|entry| {
            !entry.tween.span.is_zero()
                && at >= entry.start
                && at < entry.start.saturating_add(entry.tween.total())
        })
    }

    /// The nearest moment something starts, ends or starts over, strictly after
    /// (or before, when `forward` is false) `at`.
    ///
    /// This is what the driver wakes up for: between two of these nothing moves,
    /// so no frame has to be drawn.
    pub(super) fn next_boundary(&self, at: Duration, forward: bool) -> Option<Duration> {
        self.entries
            .iter()
            .filter_map(|entry| boundary_of(entry, at, forward))
            .reduce(|nearest, candidate| {
                if forward {
                    nearest.min(candidate)
                } else {
                    nearest.max(candidate)
                }
            })
    }

    fn push(&mut self, tween: Tween<T>, start: Duration) {
        self.entries.push(Entry { tween, start });
    }

    fn end(&self) -> Duration {
        self.end_of(&self.entries)
    }

    fn end_before_group(&self) -> Duration {
        self.end_of(&self.entries[..self.group.start])
    }

    /// The previous tween's start and length; a script with nothing before the
    /// group measures from zero.
    fn previous(&self) -> (Duration, Duration) {
        match self
            .group
            .start
            .checked_sub(1)
            .and_then(|index| self.entries.get(index))
        {
            Some(entry) => (entry.start, entry.tween.total()),
            None => (Duration::ZERO, Duration::ZERO),
        }
    }

    fn end_of(&self, entries: &[Entry<T>]) -> Duration {
        entries.iter().fold(Duration::ZERO, |longest, entry| {
            longest.max(entry.start.saturating_add(entry.tween.total()))
        })
    }
}

/// The nearest edge of `entry` — its start, or one of the ends of its passes —
/// after (or, going backwards, before) `at`.
fn boundary_of<T>(entry: &Entry<T>, at: Duration, forward: bool) -> Option<Duration> {
    let span = entry.tween.span;
    let cycles = match entry.tween.repeat {
        Repeat::Once => 1,
        Repeat::Times(times) => u64::from(times) + 1,
        Repeat::Forever => u64::MAX,
    };

    let mut nearest: Option<Duration> = None;
    let mut offer = |candidate: Duration| {
        nearest = Some(match nearest {
            Some(current) if forward => current.min(candidate),
            Some(current) => current.max(candidate),
            None => candidate,
        });
    };

    if (forward && entry.start > at) || (!forward && entry.start < at) {
        offer(entry.start);
    }

    if span.is_zero() {
        return nearest;
    }

    // The end of each pass: `entry.start + k * span`, `k` in `1..=cycles`.
    if forward {
        let k = match at.checked_sub(entry.start) {
            // The tween has not started, so its first pass is still to come.
            None => 1,
            Some(since) => since.as_nanos() / span.as_nanos() + 1,
        };

        if k <= u128::from(cycles) {
            offer(entry.start.saturating_add(passes(span, k)));
        }
    } else if let Some(since) = at.checked_sub(entry.start) {
        let since = since.as_nanos();
        let span_ns = span.as_nanos();

        if since >= span_ns {
            // Only a pass that had already ended is a boundary before `at`.
            let k = ((since - 1) / span_ns).min(u128::from(cycles));

            if k >= 1 {
                offer(entry.start.saturating_add(passes(span, k)));
            }
        }
    }

    nearest
}

/// `span * k`, clamped so an absurd pass count cannot overflow.
fn passes(span: Duration, k: u128) -> Duration {
    span.saturating_mul(k.min(u128::from(u32::MAX)) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::ease;
    use std::time::Duration;

    #[derive(Debug, Default, PartialEq)]
    struct Panel {
        fade: f32,
        x: f32,
        y: f32,
    }

    fn fade(panel: &mut Panel) -> &mut f32 {
        &mut panel.fade
    }

    fn x(panel: &mut Panel) -> &mut f32 {
        &mut panel.x
    }

    fn y(panel: &mut Panel) -> &mut f32 {
        &mut panel.y
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn tweens_append_to_the_end() {
        let script = Timeline::new().to(fade, 1.0, ms(100)).to(x, 10.0, ms(100));

        assert_eq!(script.total(), ms(200));

        let mut panel = Panel::default();

        script.apply(ms(50), &mut panel);
        assert_eq!(panel.fade, 0.5);
        assert_eq!(panel.x, 0.0, "the second tween has not started");

        script.apply(ms(150), &mut panel);
        assert_eq!(panel.fade, 1.0);
        assert_eq!(panel.x, 5.0);
    }

    #[test]
    fn a_delay_after_the_end_holds_the_script_open() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(100))
            .to(x, 10.0, ms(100))
            .after(ms(50));

        assert_eq!(script.total(), ms(250));

        let mut panel = Panel::default();

        script.apply(ms(125), &mut panel);
        assert_eq!(panel.x, 0.0, "waiting out the delay");

        script.apply(ms(200), &mut panel);
        assert_eq!(panel.x, 5.0);

        script.apply(ms(250), &mut panel);
        assert_eq!(panel.x, 10.0);
    }

    #[test]
    fn a_tween_can_start_with_the_previous_one() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(200))
            .to(x, 10.0, ms(100))
            .with_prev(Duration::ZERO);

        assert_eq!(
            script.total(),
            ms(200),
            "in parallel, not one after the other"
        );

        let mut panel = Panel::default();

        script.apply(ms(100), &mut panel);
        assert_eq!(panel.fade, 0.5);
        assert_eq!(panel.x, 10.0);
    }

    #[test]
    fn a_tween_can_start_before_the_previous_one_ends() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(200))
            .to(x, 10.0, ms(100))
            .at(Pos::At(ms(150)));

        assert_eq!(script.total(), ms(250));

        let mut panel = Panel::default();

        script.apply(ms(200), &mut panel);
        assert_eq!(panel.x, 5.0);
    }

    #[test]
    fn a_tween_can_start_at_the_previous_one_s_end() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(200))
            .to(x, 10.0, ms(100))
            .after_prev(Duration::ZERO);

        assert_eq!(script.total(), ms(300));
    }

    #[test]
    fn a_stagger_spaces_a_group_of_tweens() {
        let script = Timeline::new().stagger([fade, x, y], 1.0, ms(100), ms(50));

        assert_eq!(script.total(), ms(200));

        let mut panel = Panel::default();

        script.apply(ms(50), &mut panel);
        assert_eq!(panel.fade, 0.5);
        assert_eq!(panel.x, 0.0, "the second one starts at 50ms");
        assert_eq!(panel.y, 0.0);

        script.apply(ms(100), &mut panel);
        assert_eq!(panel.fade, 1.0);
        assert_eq!(panel.x, 0.5);
        assert_eq!(panel.y, 0.0);
    }

    #[test]
    fn the_group_setters_reach_every_tween_of_a_stagger() {
        let script = Timeline::new()
            .stagger([fade, x, y], 10.0, ms(100), ms(50))
            .ease(ease::power1_in())
            .repeat(Repeat::Times(1))
            .from(0.0);

        assert_eq!(script.total(), ms(300));

        let mut panel = Panel::default();

        // power1 in is t^2, so a quarter of the first pass is 1/16 of the way.
        script.apply(ms(25), &mut panel);
        assert_eq!(panel.fade, 10.0 * (0.25_f32).powi(2));
    }

    #[test]
    fn a_set_writes_its_value_at_its_start() {
        let script = Timeline::new().to(fade, 1.0, ms(100)).set(x, 42.0);

        let mut panel = Panel::default();

        script.apply(ms(50), &mut panel);
        assert_eq!(panel.x, 0.0);

        script.apply(ms(100), &mut panel);
        assert_eq!(panel.x, 42.0);
    }

    #[test]
    fn a_later_tween_on_the_same_property_wins() {
        let script =
            Timeline::new()
                .between(fade, 0.0, 1.0, ms(100))
                .between(fade, 1.0, 0.0, ms(100));

        let mut panel = Panel::default();

        script.apply(ms(50), &mut panel);
        assert_eq!(panel.fade, 0.5);

        script.apply(ms(150), &mut panel);
        assert_eq!(panel.fade, 0.5, "on the way back down");
    }

    #[test]
    fn a_tween_starts_from_the_value_the_state_holds() {
        let script = Timeline::new().to(fade, 1.0, ms(100));
        let mut panel = Panel {
            fade: 0.25,
            ..Panel::default()
        };

        script.apply(ms(50), &mut panel);

        assert_eq!(panel.fade, 0.625, "halfway from 0.25 to 1.0");
    }

    #[test]
    fn nothing_moves_before_its_tween_starts() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(100))
            .to(x, 99.0, ms(100))
            .after(ms(50));

        let mut panel = Panel {
            x: 7.0,
            ..Panel::default()
        };

        script.apply(ms(100), &mut panel);
        assert_eq!(panel.x, 7.0, "the second tween has not started");
    }

    #[test]
    fn an_empty_script_has_no_length_and_changes_nothing() {
        let script: Timeline<Panel> = Timeline::new();

        assert!(script.is_empty());
        assert_eq!(script.len(), 0);
        assert_eq!(script.total(), Duration::ZERO);

        let mut panel = Panel {
            fade: 0.5,
            ..Panel::default()
        };

        script.apply(ms(100), &mut panel);
        assert_eq!(panel.fade, 0.5);
    }

    #[test]
    fn a_forever_tween_never_ends() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(100))
            .repeat(Repeat::Forever);

        assert_eq!(script.total(), Duration::MAX);
    }

    #[test]
    fn the_starting_values_are_captured_once() {
        let script = Timeline::new()
            .to(fade, 1.0, ms(100))
            .to(x, 10.0, ms(100))
            .from(2.0);

        let mut panel = Panel {
            fade: 0.5,
            x: 7.0,
            ..Panel::default()
        };
        let starts = script.capture(&mut panel);

        assert_eq!(starts, vec![0.5, 2.0]);
    }
}
