// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! One property moving from one value to another over a span of time.
//!
//! A tween is a value, not a running thing: given the value it starts from and
//! how long it has been playing, [`Tween::sample`] answers what the property
//! holds. That is what makes an animation interruptible — the caller starts the
//! next tween from whatever the last one had reached — and what makes one
//! testable without a clock.

use std::time::Duration;

use super::ease::{Ease, linear};

/// Where a tween starts from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Start {
    /// The value the property holds when the playhead is created. This is what
    /// GSAP does by default and what lets an interruption pick up mid-flight.
    #[default]
    Current,
    /// A given value, which is what a chain of tweens on one property needs.
    From(f32),
}

/// How many times a tween plays, and whether it plays back on the way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repeat {
    /// Plays once.
    #[default]
    Once,
    /// Extra passes after the first: `Times(2)` plays it three times in all,
    /// which is GSAP's `repeat: 2`.
    Times(u32),
    /// Never stops.
    Forever,
}

/// One property: `field` moves from [`Start`] to `to` over `span`, eased.
pub struct Tween<T> {
    pub(super) field: fn(&mut T) -> &mut f32,
    pub(super) from: Start,
    pub(super) to: f32,
    pub(super) span: Duration,
    pub(super) ease: Ease,
    /// The easing on the way back when the tween yoyos; `None` uses `ease`.
    pub(super) leave: Option<Ease>,
    pub(super) repeat: Repeat,
    pub(super) yoyo: bool,
}

impl<T> Tween<T> {
    pub fn new(field: fn(&mut T) -> &mut f32, to: f32, span: Duration) -> Self {
        Self {
            field,
            from: Start::Current,
            to,
            span,
            ease: linear(),
            leave: None,
            repeat: Repeat::Once,
            yoyo: false,
        }
    }

    /// How long the tween runs in all, repeats included. A tween that repeats
    /// forever has no end, which [`Duration::MAX`] stands in for.
    pub fn total(&self) -> Duration {
        match self.repeat {
            Repeat::Once => self.span,
            Repeat::Times(times) => self.span.saturating_mul(times.saturating_add(1)),
            Repeat::Forever => Duration::MAX,
        }
    }

    /// The value the property holds `at` after the tween started, given the
    /// value it started from.
    ///
    /// `None` means the tween has not begun, which is the caller's cue to leave
    /// the property alone; a tween that has ended keeps answering its last value.
    pub fn sample(&self, from: f32, at: Duration) -> Option<f32> {
        // A tween with no span is a `set`: it holds its target from its start.
        if self.span.is_zero() {
            return Some(self.to);
        }

        let span = self.span.as_secs_f64();
        let elapsed = at.as_secs_f64();

        let (cycle, within) = match self.repeat {
            Repeat::Once => {
                if elapsed >= span {
                    (0, span)
                } else {
                    (0, elapsed)
                }
            }
            Repeat::Times(times) => {
                let plays = u64::from(times) + 1;
                let cycle = (elapsed / span).floor() as u64;

                if cycle >= plays {
                    (plays - 1, span)
                } else {
                    (cycle, elapsed - cycle as f64 * span)
                }
            }
            Repeat::Forever => {
                let cycle = (elapsed / span).floor() as u64;

                (cycle, elapsed - cycle as f64 * span)
            }
        };

        let backward = self.yoyo && cycle % 2 == 1;
        let progress = (within / span) as f32;
        let progress = if backward { 1.0 - progress } else { progress };
        let ease = if backward {
            self.leave.unwrap_or(self.ease)
        } else {
            self.ease
        };

        Some(from + (self.to - from) * ease.eval(progress))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::ease::power2_out;

    #[derive(Default)]
    struct Props {
        x: f32,
    }

    fn x(props: &mut Props) -> &mut f32 {
        &mut props.x
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn a_tween_walks_from_one_value_to_the_other() {
        let tween = Tween::new(x, 10.0, ms(100));

        assert_eq!(tween.sample(0.0, ms(0)), Some(0.0));
        assert_eq!(tween.sample(0.0, ms(50)), Some(5.0));
        assert_eq!(tween.sample(0.0, ms(100)), Some(10.0));
    }

    #[test]
    fn a_tween_holds_its_end_after_it_ends() {
        let tween = Tween::new(x, 10.0, ms(100));

        assert_eq!(tween.sample(0.0, ms(150)), Some(10.0));
        assert_eq!(tween.sample(0.0, ms(1_000_000)), Some(10.0));
    }

    #[test]
    fn a_tween_with_no_span_sets_its_value_at_once() {
        let tween = Tween::new(x, 3.0, ms(0));

        assert_eq!(tween.sample(0.0, ms(0)), Some(3.0));
        assert_eq!(tween.sample(0.0, ms(50)), Some(3.0));
    }

    #[test]
    fn the_easing_bends_the_travel() {
        let mut tween = Tween::new(x, 10.0, ms(100));
        tween.ease = power2_out();

        // power2 is cubic: out at the half is 1 - 0.5^3 = 0.875.
        let value = tween.sample(0.0, ms(50)).expect("halfway");

        assert!((value - 8.75).abs() < 1e-4, "{value}");
    }

    #[test]
    fn a_repeating_tween_starts_over() {
        let mut tween = Tween::new(x, 10.0, ms(100));
        tween.repeat = Repeat::Times(2);

        assert_eq!(tween.sample(0.0, ms(50)), Some(5.0));
        assert_eq!(tween.sample(0.0, ms(150)), Some(5.0));
        assert_eq!(tween.sample(0.0, ms(250)), Some(5.0));
        // Three passes end at 300ms and then hold.
        assert_eq!(tween.sample(0.0, ms(300)), Some(10.0));
        assert_eq!(tween.sample(0.0, ms(400)), Some(10.0));
        assert_eq!(tween.total(), ms(300));
    }

    #[test]
    fn a_yoyo_tween_comes_back_before_it_goes_again() {
        let mut tween = Tween::new(x, 10.0, ms(100));
        tween.repeat = Repeat::Forever;
        tween.yoyo = true;

        assert_eq!(tween.sample(0.0, ms(50)), Some(5.0));
        // The second pass runs backwards, so three quarters into the pass is a
        // quarter of the way home.
        assert_eq!(tween.sample(0.0, ms(150)), Some(5.0));
        assert_eq!(tween.sample(0.0, ms(175)), Some(2.5));
        // And the third forwards again.
        assert_eq!(tween.sample(0.0, ms(250)), Some(5.0));
        assert_eq!(tween.sample(0.0, ms(300)), Some(10.0));
        assert_eq!(tween.total(), Duration::MAX);
    }

    #[test]
    fn a_yoyo_can_leave_on_a_different_curve() {
        let mut tween = Tween::new(x, 10.0, ms(100));
        tween.repeat = Repeat::Times(1);
        tween.yoyo = true;
        tween.leave = Some(power2_out());

        // Going out: linear, so 5.0 at the half. Coming back: cubic out, so the
        // first eighth of the journey home has already been made at 50ms.
        assert_eq!(tween.sample(0.0, ms(50)), Some(5.0));

        let home = tween.sample(0.0, ms(150)).expect("on the way back");

        assert!(home > 5.0 && home < 10.0, "{home}");
    }

    #[test]
    fn a_zero_span_tween_never_repeats_into_an_instant() {
        let mut tween = Tween::new(x, 1.0, ms(0));
        tween.repeat = Repeat::Forever;

        assert_eq!(tween.sample(0.0, ms(0)), Some(1.0));
        assert_eq!(tween.sample(0.0, ms(10_000)), Some(1.0));
    }
}
