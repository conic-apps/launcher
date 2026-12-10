// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What every screen may read and the few things they may write.
//!
//! Slint's 55 globals were reachable from any component. Here a screen's `view`
//! gets `&Shared` and its `update` gets `&mut self` plus `&mut Shared`, so a
//! screen cannot reach another screen's state — the compiler refuses it. Every
//! global that a screen legitimately needs must therefore appear in this struct,
//! which is what keeps the surface honest as the screens land.

use conic_iced_ui::Tokens;

use super::app::Screen;

/// State more than one screen reads.
pub struct Shared {
    /// The resolved theme. `Theme` in the `.slint` tree, minus the global.
    pub tokens: Tokens,
    /// The active catalogue, `None` for the system language.
    pub language: Option<String>,
    /// `Navigation`: the current screen and the one being left, which is what
    /// the transitions animate between.
    pub navigation: Navigation,
}

impl Shared {
    pub fn new(tokens: Tokens, language: Option<String>) -> Self {
        Self {
            tokens,
            language,
            navigation: Navigation::default(),
        }
    }
}

/// `globals/navigation.slint`, as a value.
#[derive(Debug, Clone, Default)]
pub struct Navigation {
    pub current: Screen,
    /// The screen being left while a swap plays; `None` at rest.
    pub leaving: Option<Screen>,
    /// Whether the in-flight move is a `back`, for the directional animations.
    pub back: bool,
}

impl Navigation {
    /// `navigate`: leaving `launch` keeps `previous` alone, so back returns to
    /// wherever the launch was started from.
    pub fn navigate(&mut self, screen: Screen) {
        if self.current == screen {
            return;
        }

        self.leaving = Some(self.current);
        self.back = false;
        self.current = screen;
    }
}
