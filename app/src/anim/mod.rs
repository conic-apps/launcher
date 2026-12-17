// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Animation: a script of tweened properties, and a playhead that runs it.
//!
//! The pieces are four small ones, each only knowing the one under it:
//!
//! * [`ease`] — the curves, under the names the design uses (`power3_out`,
//!   `back_out_by`, `bezier`, `steps`);
//! * [`tween`] — one property moving from one value to another over a span,
//!   which can repeat and yoyo;
//! * [`timeline`] — tweens laid out on one span of time, with GSAP's position
//!   parameter (`at`, `after`, `with_prev`, `after_prev`) and `stagger`;
//! * [`playhead`] — where a script is: pausable, seekable, reversible, at a time
//!   scale, and able to say when the next frame matters.
//!
//! Three rules hold the design together.
//!
//! **Time is handed in.** A script is sampled as a function of a position, not
//! advanced by a delta, so a test is arithmetic on milliseconds, two playheads can
//! run one script, and a paused or reversed playhead is the same sampling at a
//! different number. Nothing here reads a clock.
//!
//! **State is owned by the caller.** A tween names a field through a
//! `fn(&mut T) -> &mut f32` accessor and sampling writes into the state it is
//! handed; the module holds no registry of names and no map of live animations.
//!
//! **Interruption is spelled out.** A playhead captures the starting values of
//! its tweens when it is created ([`Start::Current`]), so an interrupted
//! animation hands over to the next one from exactly the value it had reached:
//! sample the old script, build the new timeline, create a playhead.
//!
//! ```ignore
//! // A panel slides up and fades in: two properties, one script, overlapping.
//! #[derive(Default)]
//! struct Panel { fade: f32, y: f32 }
//!
//! let script = Timeline::new()
//!     .to(|p: &mut Panel| &mut p.fade, 1.0, Duration::from_millis(200))
//!     .to(|p: &mut Panel| &mut p.y, 0.0, Duration::from_millis(800))
//!         .with_prev(Duration::ZERO)
//!         .ease(ease::power3_out());
//!
//! let mut panel = Panel { fade: 0.0, y: 240.0 };
//! let head = Playhead::new(&script, &mut panel, Instant::now());
//!
//! // Every frame, before drawing:
//! head.sample(&script, Instant::now(), &mut panel);
//!
//! // And once, to decide whether another frame is owed:
//! match head.next_wakeup(&script, Instant::now()) {
//!     Some(when) if when <= Instant::now() => request_next_frame(),
//!     Some(when) => request_frame_at(when),
//!     None => {}
//! }
//! ```

// Nothing drives the interface through this module yet; the allow goes away with
// the first component that animates through it.
#![allow(dead_code)]

pub mod ease;
mod playhead;
mod timeline;
mod tween;

// The module's public face; nothing outside it names these types yet, which is
// the same reason the `dead_code` allow above is here.
#[allow(unused_imports)]
pub use {
    ease::Ease,
    playhead::Playhead,
    timeline::{Pos, Timeline},
    tween::{Repeat, Start},
};
