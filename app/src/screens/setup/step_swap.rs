// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The out-in beat the wizard's flow hosts share: which screen is mounted, one
//! 80ms leave behind the state's requested screen, and the direction the slide
//! plays.
//!
//! iced runs a delay as a [`Task`](iced::Task) the caller schedules, so neither
//! method starts a timer: each says whether a half of the beat is running and
//! how long it lasts, and the caller turns that into a task and calls back when
//! the sleep reports.

use std::time::Duration;

use crate::graphics::widgets::containers::slide_transition::{Direction, Phase};

/// The leave beat's interval: the outgoing screen plays its exit first.
pub const LEAVE: Duration = Duration::from_millis(80);

/// The enter beat's interval. The arriving screen is mounted at the start of its
/// enter half and moved to rest a frame later; an element created and finished in
/// the same frame has nothing to animate from.
pub const ENTER: Duration = Duration::from_millis(16);

/// Which view is mounted, and the half of the slide it is playing.
#[derive(Debug, Clone)]
pub struct StepSwap<T> {
    shown: T,
    leaving: bool,
    entering: bool,
    direction: Direction,
}

impl<T: Default + Copy + PartialEq> Default for StepSwap<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: Copy + PartialEq> StepSwap<T> {
    /// Mounted on `shown`, at rest.
    pub fn new(shown: T) -> Self {
        Self {
            shown,
            leaving: false,
            entering: false,
            direction: Direction::default(),
        }
    }

    /// The view to draw: the one that has finished arriving, not the requested
    /// one.
    pub fn shown(&self) -> T {
        self.shown
    }

    pub fn phase(&self) -> Phase {
        if self.leaving {
            Phase::Leave
        } else if self.entering {
            Phase::Enter
        } else {
            Phase::Shown
        }
    }

    /// The slide direction, fixed when the swap starts so both halves travel the
    /// same way.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// The requested view moved. Starts the leave half when the mounted view
    /// differs, and answers how long it plays.
    pub fn go(&mut self, wanted: T, direction: Direction) -> Option<Duration> {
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
    pub fn leave_elapsed(&mut self, wanted: T) -> Option<Duration> {
        self.leaving = false;

        if wanted == self.shown {
            return None;
        }

        self.shown = wanted;
        self.entering = true;

        Some(ENTER)
    }

    /// The enter half reached its rest.
    pub fn enter_elapsed(&mut self) {
        self.entering = false;
    }
}
