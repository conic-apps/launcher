// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/crash/crash-root.slint`: the overlay layer a crashed game raises
//! over whatever screen the user is on.
//!
//! It is `OverlayPanel` around [`CrashPanel`]: the container is the window less
//! 150px on the right, filled with `Theme.base` under a 10px shadow, and a press
//! on the strip beside it closes the overlay.
//!
//! `shell/overlay-panel.slint` is not ported yet, so what its machine adds is
//! this module's gap and the caller's: the container slides up from two window
//! heights below the frame over 800ms (`ease-out-quint`), leaves over 500ms
//! (`ease-in-quad`), the four tinted wave sheets lead it in, and `disappeared`
//! fires once the exit has been drawn. A `view` owns no state and builds the
//! panel from scratch each frame, so here the panel is at its resting place and
//! appears and disappears with `visible` instead of travelling. The dim behind it
//! is the window band's `Scrim`, mounted by the shell rather than by this layer,
//! exactly as the `.slint` file has it.

use iced::widget::{Space, container, mouse_area, row};
use iced::{Background, Color, Element, Length, Shadow, Vector, mouse};

use crate::iced_frontend::graphics::theme::Tokens;

use super::crash_panel::CrashPanel;

/// `panel-width: max(0px, root.width - 150px)`: the strip of the window the
/// container leaves on its right.
const STRIP_WIDTH: f32 = 150.0;

/// `drop-shadow-color: #00000033; drop-shadow-blur: 10px`.
const PANEL_SHADOW: Shadow = Shadow {
    color: Color::from_rgba8(0x00, 0x00, 0x00, 0x33 as f32 / 255.0),
    offset: Vector::ZERO,
    blur_radius: 10.0,
};

/// The crash overlay layer.
#[derive(Debug, Default)]
pub struct CrashRoot {
    visible: bool,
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

    /// The report the container holds.
    pub fn panel(mut self, panel: CrashPanel) -> Self {
        self.panel = panel;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        if !self.visible {
            return Space::new()
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into();
        }

        let sheet = container(self.panel.view(tokens))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.base)),
                shadow: PANEL_SHADOW,
                ..container::Style::default()
            });

        // The only part of the layer a press can reach is this strip: the
        // container covers the rest, and closing on it is `closed`.
        let strip = mouse_area(
            Space::new()
                .width(Length::Fixed(STRIP_WIDTH))
                .height(Length::Fill),
        )
        .interaction(mouse::Interaction::Idle)
        .on_press(Message::Close);

        row![
            container(sheet).width(Length::Fill).height(Length::Fill),
            container(strip)
                .width(Length::Fixed(STRIP_WIDTH))
                .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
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
    use iced::{Element, Length};

    use super::CrashRoot;
    use crate::iced_frontend::graphics::theme::Tokens;

    #[test]
    fn a_closed_layer_draws_nothing_and_an_open_one_fills_the_window() {
        let tokens = Tokens::default();

        let closed = CrashRoot::new();
        let element: Element<'_, _, iced::Theme, iced::Renderer> = closed.view(tokens);
        assert_eq!(element.as_widget().size_hint().width, Length::Shrink);

        let open = CrashRoot::new().visible(true);
        let element: Element<'_, _, iced::Theme, iced::Renderer> = open.view(tokens);
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);
        assert_eq!(element.as_widget().size_hint().height, Length::Fill);
    }
}
