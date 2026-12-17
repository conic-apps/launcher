// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/crash/crash-root.slint`: the overlay layer a crashed game raises
//! over whatever screen the user is on.
//!
//! It is [`OverlayPanel`] around [`CrashPanel`]: the shared shell owns the
//! centred container, its entrance and leave, the wave sheets and the press on
//! the scrim beside it.

use iced::{Element, Size};

use crate::graphics::theme::Tokens;
use crate::overlays::overlay_panel::OverlayPanel;

use super::crash_panel::CrashPanel;

/// The crash overlay layer.
#[derive(Debug, Default)]
pub struct CrashRoot {
    visible: bool,
    window_size: Size,
    panel: CrashPanel,
}

impl CrashRoot {
    /// `CrashState.visible`: down until a game exits abnormally.
    pub fn new() -> Self {
        Self::default()
    }

    /// `panel-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The window the panel is measured against.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// The report the container holds.
    pub fn panel(mut self, panel: CrashPanel) -> Self {
        self.panel = panel;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let body: Element<'_, Message> = self.panel.view(tokens);

        OverlayPanel::new(tokens, body)
            .window_size(self.window_size)
            .panel_visible(self.visible)
            .panel_background(tokens.base)
            .on_closed(Message::Close)
            .view()
    }
}

/// The layer's single callback, `closed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// Hides the overlay.
    Close,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size};

    use super::CrashRoot;
    use crate::graphics::theme::Tokens;

    #[test]
    fn a_closed_layer_still_fills_the_window_for_its_leave() {
        let tokens = Tokens::default();

        let closed = CrashRoot::new().window_size(Size::new(1280.0, 720.0));
        let element: Element<'_, _, iced::Theme, iced::Renderer> = closed.view(tokens);
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);
        assert_eq!(element.as_widget().size_hint().height, Length::Fill);

        let open = CrashRoot::new()
            .window_size(Size::new(1280.0, 720.0))
            .visible(true);
        let element: Element<'_, _, iced::Theme, iced::Renderer> = open.view(tokens);
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);
        assert_eq!(element.as_widget().size_hint().height, Length::Fill);
    }
}
