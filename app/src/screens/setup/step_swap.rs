// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The out-in beat the wizard's two flow hosts share: which screen is mounted,
//! one 80ms leave behind the one the state asks for, and the slide the swap
//! plays.
//!
//! Both `.slint` flows — the wizard's step card and the add-account step — keep
//! five private properties for it (`shown`, `direction`, `leaving`, `leave-armed`,
//! `enter-armed`, `arrive-phase`) and two `Timer`s. The state is the same in both,
//! so it is one type here; what differs is only how a caller derives the
//! direction, which is why [`StepSwap::go`] takes it.
//!
//! A `.slint` `Timer` has no counterpart in a `view`: iced runs a delay as a
//! [`Task`](iced::Task) the caller schedules. So neither method starts a timer —
//! each says whether a half of the beat is now running and how long it lasts, and
//! the screen turns that into `Task::perform(sleep(..), ..)` and calls back in
//! when the sleep reports.

use std::time::Duration;

use crate::graphics::widgets::containers::slide_transition::{Direction, Phase};

/// The `leave-timer`'s interval: the outgoing screen plays its exit first.
pub const LEAVE: Duration = Duration::from_millis(80);

/// The `enter-timer`'s interval. The arriving screen is mounted at the start of
/// its enter half and moved to rest a frame later; an element created and
/// finished in the same frame has nothing to animate from.
pub const ENTER: Duration = Duration::from_millis(16);

/// Which view is mounted, and the half of the slide it is playing.
#[derive(Debug, Clone)]
pub struct StepSwap {
    shown: String,
    leaving: bool,
    entering: bool,
    direction: Direction,
}

impl Default for StepSwap {
    fn default() -> Self {
        Self::new("")
    }
}

impl StepSwap {
    /// Mounted on `shown`, at rest.
    pub fn new(shown: impl Into<String>) -> Self {
        Self {
            shown: shown.into(),
            leaving: false,
            entering: false,
            direction: Direction::default(),
        }
    }

    /// The view to draw: the one that has finished arriving, not the requested
    /// one.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    /// `phase: leaving ? "leave" : arrive-phase`.
    pub fn phase(&self) -> Phase {
        if self.leaving {
            Phase::Leave
        } else if self.entering {
            Phase::Enter
        } else {
            Phase::Shown
        }
    }

    /// `direction`: fixed when the swap starts, so both halves travel the same
    /// way.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// `changed service` / `changed view`: the requested view moved. Starts the
    /// leave half when the mounted view differs, and answers how long it plays.
    pub fn go(&mut self, wanted: &str, direction: Direction) -> Option<Duration> {
        if wanted == self.shown {
            self.leaving = false;

            return None;
        }

        self.direction = direction;
        self.leaving = true;

        Some(LEAVE)
    }

    /// The leave half elapsed: mount the arriving view at the start of its enter
    /// half, and answer how long to wait before it may come to rest.
    pub fn leave_elapsed(&mut self, wanted: &str) -> Option<Duration> {
        self.leaving = false;

        if wanted == self.shown {
            return None;
        }

        self.shown = wanted.to_owned();
        self.entering = true;

        Some(ENTER)
    }

    /// The enter half reached its rest.
    pub fn enter_elapsed(&mut self) {
        self.entering = false;
    }
}
