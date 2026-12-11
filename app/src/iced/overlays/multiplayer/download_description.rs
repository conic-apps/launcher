// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `multiplayer/download-description.slint`: the "download the Conic Nexus
//! extension" screen.
//!
//! Two measurements and two behaviours have no iced counterpart:
//!
//! * the Important note is placed by hand in the `.slint` because a wrapping
//!   `Text` one layout level deeper measures a single line. iced measures a
//!   wrapped `text` inside a padded `container` correctly, so the note is a
//!   plain container here.
//! * `width: (root.width - 12px) / 2` on the two buttons — `horizontal-stretch`
//!   alone only splits what the labels leave over, which would make "Start
//!   download" the wider one. iced's [`Button`] takes a fixed `button-width`, so
//!   the screen needs the width it is given.
//!
//! `@tr()` strings are the catalogue's English source, since the iced frontend
//! has no message catalogue yet.

use crate::iced_frontend::i18n::tr;

use iced::widget::{self, container, text};
use iced::{Background, Border, Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::components::Button;
use crate::iced_frontend::graphics::theme::Tokens;

/// The `VerticalLayout`'s 8px gaps.
const GAP: f32 = 8.0;

/// The title's `font-size: 22px`, at `line-height-factor: 1`.
const TITLE_SIZE: f32 = 22.0;

/// The paragraphs' `font-size: 14px`, at `line-height-factor: 1.5`.
const BODY_SIZE: f32 = 14.0;
const BODY_LINE_FACTOR: f32 = 1.5;

/// The Important note's box: `x: 16px`, `y: 8px`, `width: parent.width - 34px`,
/// `border-radius: 8px` and a 1px border.
const NOTE_PADDING: Padding = Padding {
    top: 8.0,
    right: 18.0,
    bottom: 10.0,
    left: 16.0,
};
const NOTE_RADIUS: f32 = 8.0;

/// `Theme.red.with-alpha(0.15)` behind the note.
const NOTE_ALPHA: f32 = 0.15;

/// The action row's `spacing: 12px`, and the `<length>` half each button takes.
const ACTIONS_SPACING: f32 = 12.0;

/// `transparentize(0.1)`, the alpha of every label.
const LABEL_ALPHA: f32 = 0.9;

/// `@tr("Download the Conic Nexus extension")`.
fn title() -> &'static str {
    tr("Multiplayer", "Download the Conic Nexus extension")
}

/// `@tr("The Conic Nexus extension is built on EasyTier and implements the
/// Scaffolding protocol, …")`.
fn first() -> &'static str {
    tr(
        "Multiplayer",
        "The Conic Nexus extension is built on EasyTier and implements the Scaffolding protocol, so it can play together with many other launchers, HMCL included.",
    )
}

/// `@tr("Conic Nexus only uses P2P connections. …")`.
fn second() -> &'static str {
    tr(
        "Multiplayer",
        "Conic Nexus only uses P2P connections. Once the room is up, its members connect to each other directly; no third-party server relays your traffic. How well it works depends on the network conditions of everyone taking part.",
    )
}

/// `@tr("Please note that you must strictly obey all laws and regulations …")`.
fn note() -> &'static str {
    tr(
        "Multiplayer",
        "Please note that you must strictly obey all laws and regulations of your country and region throughout the whole multiplayer session.",
    )
}

fn cancel() -> &'static str {
    tr("AccountAddMicrosoft", "Cancel")
}
fn start() -> &'static str {
    tr("Multiplayer", "Start download")
}

/// `MultiplayerDownloadDescription`'s callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum MultiplayerDownloadDescriptionMessage {
    /// `MultiplayerState.close()`.
    Close,
    /// `MultiplayerState.component = "downloadProgress"`.
    StartDownload,
}

/// The extension download screen.
#[derive(Debug, Clone, Default)]
pub struct MultiplayerDownloadDescription {
    content_width: f32,
}

impl MultiplayerDownloadDescription {
    /// The `.slint` component's defaults: no width given yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The width the panel gives the screen, which the two buttons split.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `root.action-width`: an exact half each.
    fn action_width(&self) -> f32 {
        ((self.content_width - ACTIONS_SPACING) / 2.0).max(0.0)
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerDownloadDescriptionMessage> {
        let title = text(title())
            .size(Pixels(TITLE_SIZE))
            .line_height(1.0)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA))
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center);

        let actions = widget::row![
            Button::new(tokens, cancel())
                .width(Some(self.action_width()))
                .on_press(MultiplayerDownloadDescriptionMessage::Close),
            Button::new(tokens, start())
                .width(Some(self.action_width()))
                .text_color(tokens.text_inverse)
                .background(tokens.blue)
                .on_press(MultiplayerDownloadDescriptionMessage::StartDownload),
        ]
        .spacing(ACTIONS_SPACING);

        widget::column![
            title,
            widget::space().height(Length::Fixed(GAP)),
            paragraph(tokens, first().to_owned()),
            widget::space().height(Length::Fixed(GAP)),
            paragraph(tokens, second().to_owned()),
            widget::space().height(Length::Fixed(GAP)),
            self.note(tokens),
            widget::space().height(Length::Fixed(GAP)),
            actions,
        ]
        .width(Length::Fill)
        .into()
    }

    /// The red note: 15% `Theme.red` behind it, a `Theme.red` border and the
    /// text in `Theme.red`.
    fn note(&self, tokens: Tokens) -> Element<'static, MultiplayerDownloadDescriptionMessage> {
        container(
            text(note())
                .size(Pixels(BODY_SIZE))
                .line_height(BODY_LINE_FACTOR)
                .font(tokens.body_font())
                .color(tokens.red)
                .width(Length::Fill)
                .align_y(iced::alignment::Vertical::Top),
        )
        .padding(NOTE_PADDING)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(fade(tokens.red, NOTE_ALPHA))),
            border: Border {
                color: tokens.red,
                width: 1.0,
                radius: NOTE_RADIUS.into(),
            },
            ..container::Style::default()
        })
        .into()
    }
}

fn paragraph(
    tokens: Tokens,
    body: impl Into<String>,
) -> Element<'static, MultiplayerDownloadDescriptionMessage> {
    text(body.into())
        .size(Pixels(BODY_SIZE))
        .line_height(BODY_LINE_FACTOR)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, LABEL_ALPHA))
        .width(Length::Fill)
        .into()
}

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn fade(mut color: iced::Color, factor: f32) -> iced::Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{
        ACTIONS_SPACING, MultiplayerDownloadDescription, MultiplayerDownloadDescriptionMessage,
    };
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_two_buttons_are_an_exact_half_each() {
        let screen = MultiplayerDownloadDescription::new().content_width(548.0);

        assert_eq!(screen.action_width() * 2.0 + ACTIONS_SPACING, 548.0);
    }

    #[test]
    fn the_screen_builds() {
        let screen = MultiplayerDownloadDescription::new().content_width(548.0);

        let element: Element<'_, MultiplayerDownloadDescriptionMessage, Theme> =
            screen.view(Tokens::default());

        let _ = element;
    }
}
