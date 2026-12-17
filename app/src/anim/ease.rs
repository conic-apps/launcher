// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The curves, named the way the design does.
//!
//! A design script says `power3.out`, so the function here is [`power3_out`]:
//! GSAP's `power1..4` are quad, cubic, quart and quint, which is why
//! `power3_out(t)` is `1 - (1 - t)^4` and not `t^3`. The curves GSAP has no name
//! for are here too — a CSS `cubic-bezier` ([`bezier`]), a value that jumps in
//! steps ([`steps`]) and any other function at all ([`custom`]).
//!
//! Input is the fraction of a tween and is clamped to `0..=1`; the output is not,
//! because `back` and `elastic` are curves that run past their ends on purpose.

use std::f32::consts::PI;

/// Which way a curve is bent. Every family reads the same fraction and leans it
/// one of the three ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// Slow to start, fast at the end.
    In,
    /// Fast to start, slow at the end.
    Out,
    /// Slow at both ends.
    InOut,
}

/// How a stepped curve shares a value between two steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPosition {
    /// The value holds and jumps at the end of each step (`steps(n)` in CSS).
    End,
    /// The value jumps at the start of each step (`steps(n, jump-start)`).
    Start,
}

/// A curve from a fraction of a tween to a value.
///
/// Copy and label-free, so one lives in a `const` and a tween carries it by
/// value.
#[derive(Clone, Copy, Debug)]
pub struct Ease(Kind);

#[derive(Clone, Copy, Debug)]
enum Kind {
    Linear,
    Power {
        level: u8,
        dir: Dir,
    },
    Sine(Dir),
    Expo(Dir),
    Circ(Dir),
    Bounce(Dir),
    Back {
        dir: Dir,
        overshoot: f32,
    },
    Elastic {
        dir: Dir,
        amplitude: f32,
        period: f32,
    },
    Bezier {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    Steps {
        count: u32,
        at: StepPosition,
    },
    Custom(fn(f32) -> f32),
}

/// The overshoot `back.out()` takes when the design does not name one — GSAP's
/// 1.70158, the same constant CSS calls `back`.
pub const DEFAULT_BACK: f32 = 1.70158;

/// The period `elastic.out()` takes when the design does not name one.
pub const DEFAULT_ELASTIC_PERIOD: f32 = 0.3;

/// No easing at all: the value moves with time.
pub const fn linear() -> Ease {
    Ease(Kind::Linear)
}

/// Any `f32 -> f32` curve of your own, input clamped like every other one.
pub const fn custom(f: fn(f32) -> f32) -> Ease {
    Ease(Kind::Custom(f))
}

const fn power(level: u8, dir: Dir) -> Ease {
    Ease(Kind::Power { level, dir })
}

// GSAP's `powerN` family: power1 is quad, power2 cubic, power3 quart, power4 quint.

pub const fn power1_in() -> Ease {
    power(1, Dir::In)
}

pub const fn power1_out() -> Ease {
    power(1, Dir::Out)
}

pub const fn power1_in_out() -> Ease {
    power(1, Dir::InOut)
}

pub const fn power2_in() -> Ease {
    power(2, Dir::In)
}

pub const fn power2_out() -> Ease {
    power(2, Dir::Out)
}

pub const fn power2_in_out() -> Ease {
    power(2, Dir::InOut)
}

pub const fn power3_in() -> Ease {
    power(3, Dir::In)
}

pub const fn power3_out() -> Ease {
    power(3, Dir::Out)
}

pub const fn power3_in_out() -> Ease {
    power(3, Dir::InOut)
}

pub const fn power4_in() -> Ease {
    power(4, Dir::In)
}

pub const fn power4_out() -> Ease {
    power(4, Dir::Out)
}

pub const fn power4_in_out() -> Ease {
    power(4, Dir::InOut)
}

pub const fn sine_in() -> Ease {
    Ease(Kind::Sine(Dir::In))
}

pub const fn sine_out() -> Ease {
    Ease(Kind::Sine(Dir::Out))
}

pub const fn sine_in_out() -> Ease {
    Ease(Kind::Sine(Dir::InOut))
}

pub const fn expo_in() -> Ease {
    Ease(Kind::Expo(Dir::In))
}

pub const fn expo_out() -> Ease {
    Ease(Kind::Expo(Dir::Out))
}

pub const fn expo_in_out() -> Ease {
    Ease(Kind::Expo(Dir::InOut))
}

pub const fn circ_in() -> Ease {
    Ease(Kind::Circ(Dir::In))
}

pub const fn circ_out() -> Ease {
    Ease(Kind::Circ(Dir::Out))
}

pub const fn circ_in_out() -> Ease {
    Ease(Kind::Circ(Dir::InOut))
}

pub const fn bounce_in() -> Ease {
    Ease(Kind::Bounce(Dir::In))
}

pub const fn bounce_out() -> Ease {
    Ease(Kind::Bounce(Dir::Out))
}

pub const fn bounce_in_out() -> Ease {
    Ease(Kind::Bounce(Dir::InOut))
}

/// `back` with the default overshoot; the family swings past its target and
/// settles back.
pub const fn back_in() -> Ease {
    back_in_by(DEFAULT_BACK)
}

/// `back.out`
pub const fn back_out() -> Ease {
    back_out_by(DEFAULT_BACK)
}

/// `back.inOut`
pub const fn back_in_out() -> Ease {
    back_in_out_by(DEFAULT_BACK)
}

/// `back.in(overshoot)`
pub const fn back_in_by(overshoot: f32) -> Ease {
    Ease(Kind::Back {
        dir: Dir::In,
        overshoot,
    })
}

/// `back.out(overshoot)`
pub const fn back_out_by(overshoot: f32) -> Ease {
    Ease(Kind::Back {
        dir: Dir::Out,
        overshoot,
    })
}

/// `back.inOut(overshoot)`
pub const fn back_in_out_by(overshoot: f32) -> Ease {
    Ease(Kind::Back {
        dir: Dir::InOut,
        overshoot,
    })
}

/// `elastic` with GSAP's default amplitude and period.
pub const fn elastic_in() -> Ease {
    elastic_in_by(1.0, DEFAULT_ELASTIC_PERIOD)
}

/// `elastic.out`
pub const fn elastic_out() -> Ease {
    elastic_out_by(1.0, DEFAULT_ELASTIC_PERIOD)
}

/// `elastic.inOut`
pub const fn elastic_in_out() -> Ease {
    elastic_in_out_by(1.0, DEFAULT_ELASTIC_PERIOD)
}

/// `elastic.in(amplitude, period)`
pub const fn elastic_in_by(amplitude: f32, period: f32) -> Ease {
    Ease(Kind::Elastic {
        dir: Dir::In,
        amplitude,
        period,
    })
}

/// `elastic.out(amplitude, period)`
pub const fn elastic_out_by(amplitude: f32, period: f32) -> Ease {
    Ease(Kind::Elastic {
        dir: Dir::Out,
        amplitude,
        period,
    })
}

/// `elastic.inOut(amplitude, period)`
pub const fn elastic_in_out_by(amplitude: f32, period: f32) -> Ease {
    Ease(Kind::Elastic {
        dir: Dir::InOut,
        amplitude,
        period,
    })
}

/// A CSS `cubic-bezier(x1, y1, x2, y2)`; the `.slint` tree's `Easing.ease` is
/// `bezier(0.25, 0.1, 0.25, 1.0)`.
pub const fn bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Ease {
    Ease(Kind::Bezier { x1, y1, x2, y2 })
}

/// A curve that holds still and jumps; `count` is the number of steps.
pub const fn steps(count: u32, at: StepPosition) -> Ease {
    Ease(Kind::Steps { count, at })
}

impl Ease {
    /// The value of the curve at `t`, a fraction of the tween.
    pub fn eval(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);

        match self.0 {
            Kind::Linear => t,
            Kind::Custom(f) => f(t),
            Kind::Bezier { x1, y1, x2, y2 } => bezier_at(t, x1, y1, x2, y2),
            Kind::Steps { count, at } => steps_at(t, count, at),
            Kind::Power { level, dir } => power_at(t, level, dir),
            Kind::Sine(dir) => sine_at(t, dir),
            Kind::Expo(dir) => expo_at(t, dir),
            Kind::Circ(dir) => circ_at(t, dir),
            Kind::Bounce(dir) => bounce_at(t, dir),
            Kind::Back { dir, overshoot } => back_at(t, dir, overshoot),
            Kind::Elastic {
                dir,
                amplitude,
                period,
            } => elastic_at(t, dir, amplitude, period),
        }
    }
}

/// `power1` is the quadratic curve, so the level names the exponent less one.
fn power_at(t: f32, level: u8, dir: Dir) -> f32 {
    let exponent = i32::from(level) + 1;

    match dir {
        Dir::In => t.powi(exponent),
        Dir::Out => 1.0 - (1.0 - t).powi(exponent),
        Dir::InOut => {
            if t < 0.5 {
                (2.0 * t).powi(exponent) / 2.0
            } else {
                1.0 - (2.0 - 2.0 * t).powi(exponent) / 2.0
            }
        }
    }
}

fn sine_at(t: f32, dir: Dir) -> f32 {
    match dir {
        Dir::In => 1.0 - (t * PI / 2.0).cos(),
        Dir::Out => (t * PI / 2.0).sin(),
        Dir::InOut => -((PI * t).cos() - 1.0) / 2.0,
    }
}

fn expo_at(t: f32, dir: Dir) -> f32 {
    match dir {
        // The formula is 2^(10t-10) everywhere except at zero, where it is 2^-10
        // rather than 0 — the two endpoints are pinned so a tween lands exactly.
        Dir::In => {
            if t <= 0.0 {
                0.0
            } else {
                2.0_f32.powf(10.0 * t - 10.0)
            }
        }
        Dir::Out => {
            if t >= 1.0 {
                1.0
            } else {
                1.0 - 2.0_f32.powf(-10.0 * t)
            }
        }
        Dir::InOut => {
            if t <= 0.0 {
                0.0
            } else if t >= 1.0 {
                1.0
            } else if t < 0.5 {
                2.0_f32.powf(20.0 * t - 10.0) / 2.0
            } else {
                (2.0 - 2.0_f32.powf(10.0 - 20.0 * t)) / 2.0
            }
        }
    }
}

fn circ_at(t: f32, dir: Dir) -> f32 {
    match dir {
        Dir::In => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
        Dir::Out => {
            let t = t - 1.0;

            (1.0 - t * t).max(0.0).sqrt()
        }
        Dir::InOut => {
            if t < 0.5 {
                (1.0 - (1.0 - 4.0 * t * t).max(0.0).sqrt()) / 2.0
            } else {
                let t = 2.0 - 2.0 * t;

                ((1.0 - t * t).max(0.0).sqrt() + 1.0) / 2.0
            }
        }
    }
}

fn bounce_at(t: f32, dir: Dir) -> f32 {
    match dir {
        Dir::Out => bounce_out_at(t),
        Dir::In => 1.0 - bounce_out_at(1.0 - t),
        Dir::InOut => {
            if t < 0.5 {
                (1.0 - bounce_out_at(1.0 - 2.0 * t)) / 2.0
            } else {
                (1.0 + bounce_out_at(2.0 * t - 1.0)) / 2.0
            }
        }
    }
}

fn bounce_out_at(t: f32) -> f32 {
    const N: f32 = 7.5625;
    const D: f32 = 2.75;

    if t < 1.0 / D {
        N * t * t
    } else if t < 2.0 / D {
        let t = t - 1.5 / D;

        N * t * t + 0.75
    } else if t < 2.5 / D {
        let t = t - 2.25 / D;

        N * t * t + 0.9375
    } else {
        let t = t - 2.625 / D;

        N * t * t + 0.984_375
    }
}

fn back_at(t: f32, dir: Dir, overshoot: f32) -> f32 {
    match dir {
        Dir::In => (overshoot + 1.0) * t * t * t - overshoot * t * t,
        Dir::Out => {
            let t = t - 1.0;

            1.0 + (overshoot + 1.0) * t * t * t + overshoot * t * t
        }
        // The middle of an in-out curve has twice the travel, so the overshoot
        // is scaled the way CSS scales it.
        Dir::InOut => {
            let s = overshoot * 1.525;

            if t < 0.5 {
                let t = 2.0 * t;

                (t * t * ((s + 1.0) * t - s)) / 2.0
            } else {
                let t = 2.0 * t - 2.0;

                (t * t * ((s + 1.0) * t + s) + 2.0) / 2.0
            }
        }
    }
}

fn elastic_at(t: f32, dir: Dir, amplitude: f32, period: f32) -> f32 {
    // `asin(1 / amplitude)` only has an answer for an amplitude of at least one,
    // and an amplitude below it does not change the curve.
    let amplitude = amplitude.max(1.0);
    let period = if period > 0.0 {
        period
    } else {
        DEFAULT_ELASTIC_PERIOD
    };

    match dir {
        Dir::Out => elastic_out_at(t, amplitude, period),
        Dir::In => 1.0 - elastic_out_at(1.0 - t, amplitude, period),
        Dir::InOut => {
            if t < 0.5 {
                (1.0 - elastic_out_at(1.0 - 2.0 * t, amplitude, period)) / 2.0
            } else {
                (1.0 + elastic_out_at(2.0 * t - 1.0, amplitude, period)) / 2.0
            }
        }
    }
}

fn elastic_out_at(t: f32, amplitude: f32, period: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }

    if t >= 1.0 {
        return 1.0;
    }

    let shift = period / (2.0 * PI) * (1.0 / amplitude).asin();

    amplitude * 2.0_f32.powf(-10.0 * t) * (((t - shift) * 2.0 * PI) / period).sin() + 1.0
}

fn bezier_at(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    // The curve is parametric — `(x(u), y(u))` for `u` in `[0, 1]` — so `x(u)` is
    // inverted by bisection and `y(u)` read off the same `u`.
    let (mut low, mut high) = (0.0_f32, 1.0_f32);

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier_axis(mid, x1, x2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier_axis((low + high) / 2.0, y1, y2)
}

fn bezier_axis(u: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - u;

    3.0 * inverse * inverse * u * p1 + 3.0 * inverse * u * u * p2 + u * u * u
}

fn steps_at(t: f32, count: u32, at: StepPosition) -> f32 {
    if count == 0 {
        return t;
    }

    let scaled = t * count as f32;

    let step = match at {
        StepPosition::End => scaled.floor(),
        StepPosition::Start => scaled.ceil(),
    };

    step / count as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_1_SQRT_2;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    /// Every curve in the table, so the endpoints can be checked for all of them
    /// at once. `powerN` and the named families, in, out and in-out.
    fn every_curve() -> Vec<Ease> {
        let mut curves = vec![
            linear(),
            power1_in(),
            power1_out(),
            power1_in_out(),
            power2_in(),
            power2_out(),
            power2_in_out(),
            power3_in(),
            power3_out(),
            power3_in_out(),
            power4_in(),
            power4_out(),
            power4_in_out(),
            sine_in(),
            sine_out(),
            sine_in_out(),
            expo_in(),
            expo_out(),
            expo_in_out(),
            circ_in(),
            circ_out(),
            circ_in_out(),
            bounce_in(),
            bounce_out(),
            bounce_in_out(),
            back_in(),
            back_out(),
            back_in_out(),
            elastic_in(),
            elastic_out(),
            elastic_in_out(),
        ];

        curves.push(bezier(0.25, 0.1, 0.25, 1.0));
        curves.push(steps(4, StepPosition::End));

        curves
    }

    #[test]
    fn every_curve_runs_from_zero_to_one() {
        for curve in every_curve() {
            assert!(
                close(curve.eval(0.0), 0.0),
                "{curve:?} starts at {}",
                curve.eval(0.0)
            );
            assert!(
                close(curve.eval(1.0), 1.0),
                "{curve:?} ends at {}",
                curve.eval(1.0)
            );
        }
    }

    #[test]
    fn the_input_is_clamped() {
        for curve in every_curve() {
            assert_eq!(curve.eval(-1.0), curve.eval(0.0));
            assert_eq!(curve.eval(2.0), curve.eval(1.0));
        }
    }

    /// GSAP's `power3` is the quart curve, so at the half it is `1 - 0.5^4`.
    #[test]
    fn the_power_names_are_gsap_s() {
        assert!(close(power1_in().eval(0.5), 0.25)); // quad
        assert!(close(power2_in().eval(0.5), 0.125)); // cubic
        assert!(close(power3_in().eval(0.5), 0.0625)); // quart
        assert!(close(power4_in().eval(0.5), 0.03125)); // quint

        assert!(close(power3_out().eval(0.5), 0.9375));
        assert!(close(power3_out().eval(0.25), 1.0 - 0.75_f32.powi(4)));
        assert!(close(power3_in_out().eval(0.25), 0.03125));
        assert!(close(power3_in_out().eval(0.5), 0.5));
        assert!(close(power3_in_out().eval(0.75), 0.96875));
    }

    #[test]
    fn the_named_curves_hit_their_halves() {
        // The half of a sine in-out is `1 - cos(pi/4)`, which is 1 - 1/sqrt(2).
        assert!(close(sine_in().eval(0.5), 1.0 - FRAC_1_SQRT_2));
        assert!(close(sine_out().eval(0.5), FRAC_1_SQRT_2));
        assert!(close(sine_in_out().eval(0.5), 0.5));

        assert!(close(expo_out().eval(0.5), 1.0 - 2.0_f32.powf(-5.0)));
        assert!(close(circ_in().eval(0.5), 1.0 - 0.75_f32.sqrt()));
        assert!(close(circ_out().eval(0.5), 0.75_f32.sqrt()));
        assert!(close(circ_in_out().eval(0.5), 0.5));

        assert!(close(bounce_out().eval(1.0), 1.0));
        assert!(bounce_out().eval(0.5) > 0.0);
        assert!(close(bounce_in().eval(0.5), 1.0 - bounce_out().eval(0.5)));
    }

    #[test]
    fn back_and_elastic_overshoot_and_settle() {
        let peaks: Vec<f32> = (0..=100)
            .map(|step| back_out().eval(step as f32 / 100.0))
            .collect();

        assert!(peaks.iter().copied().fold(f32::MIN, f32::max) > 1.05);
        assert!(close(back_out().eval(1.0), 1.0));

        // A larger overshoot swings further out.
        assert!(back_out_by(3.0).eval(0.8) > back_out_by(1.7).eval(0.8));

        let wave: Vec<f32> = (0..=100)
            .map(|step| elastic_out().eval(step as f32 / 100.0))
            .collect();

        assert!(wave.iter().copied().fold(f32::MIN, f32::max) > 1.2);
        // It rings back down under its target before it settles.
        assert!(wave.iter().copied().fold(f32::MAX, f32::min) < 0.9);
    }

    #[test]
    fn a_curve_without_overshoot_never_runs_backwards() {
        let monotonic = [
            power1_out(),
            power2_out(),
            power3_out(),
            power4_out(),
            sine_in_out(),
            expo_out(),
            circ_out(),
        ];

        for curve in monotonic {
            let mut previous = curve.eval(0.0);

            for step in 1..=100 {
                let value = curve.eval(step as f32 / 100.0);

                assert!(value >= previous - 1e-4, "{curve:?} fell at {step}");
                previous = value;
            }
        }
    }

    #[test]
    fn a_bezier_is_a_curve_through_its_control_points() {
        let identity = bezier(0.0, 0.0, 1.0, 1.0);

        for step in 0..=10 {
            let t = step as f32 / 10.0;

            assert!(close(identity.eval(t), t), "identity fell at {t}");
        }

        // CSS `ease`, which the `.slint` design's hover fades used.
        let ease = bezier(0.25, 0.1, 0.25, 1.0);

        assert!(close(ease.eval(0.0), 0.0));
        assert!(close(ease.eval(1.0), 1.0));
        assert!(ease.eval(0.25) > 0.25);
        assert!(ease.eval(0.75) > 0.75);

        let mut previous = ease.eval(0.0);

        for step in 1..=100 {
            let value = ease.eval(step as f32 / 100.0);

            assert!(value >= previous - 1e-4, "ease fell at {step}");
            previous = value;
        }
    }

    #[test]
    fn steps_hold_and_jump() {
        let four = steps(4, StepPosition::End);

        assert!(close(four.eval(0.0), 0.0));
        assert!(close(four.eval(0.2), 0.0));
        assert!(close(four.eval(0.25), 0.25));
        assert!(close(four.eval(0.5), 0.5));
        assert!(close(four.eval(0.99), 0.75));
        assert!(close(four.eval(1.0), 1.0));

        let jumping_early = steps(4, StepPosition::Start);

        assert!(close(jumping_early.eval(0.01), 0.25));
        assert!(close(jumping_early.eval(0.25), 0.25));
        assert!(close(jumping_early.eval(0.26), 0.5));

        assert!(close(steps(0, StepPosition::End).eval(0.3), 0.3));
    }

    #[test]
    fn a_custom_curve_is_called_with_the_clamped_input() {
        fn hold(x: f32) -> f32 {
            0.5 + x * 0.25
        }

        let curve = custom(hold);

        assert!(close(curve.eval(0.0), 0.5));
        assert!(close(curve.eval(1.0), 0.75));
        assert!(close(curve.eval(2.0), 0.75));
    }

    #[test]
    fn elastic_with_a_tiny_amplitude_still_runs_clean() {
        let curve = elastic_out_by(0.5, DEFAULT_ELASTIC_PERIOD);

        assert!(curve.eval(0.5).is_finite());
        assert!(close(curve.eval(1.0), 1.0));
    }
}
