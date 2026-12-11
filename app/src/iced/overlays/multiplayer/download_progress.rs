// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `multiplayer/download-progress.slint`: the Conic Nexus library download
//! screen.
//!
//! The `.slint` starts the download from `init`. A `view` runs no callbacks, so
//! starting it belongs to the caller: it starts the download as it mounts this
//! screen.
//!
//! `horizontal-stretch: 1` on the stop button becomes a fixed width — iced's
//! [`Button`] takes a `button-width` — so the screen needs the width it is given.
//!
//! `@tr()` strings are the catalogue's English source, since the iced frontend
//! has no message catalogue yet.

use crate::iced_frontend::i18n::tr;

use iced::widget::{self, text};
use iced::{Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::components::{AppIcon, Button, Progress};
use crate::iced_frontend::graphics::theme::Tokens;

/// The icon row's `height: 50px`, its `spacing: 16px`, and the 16px between the
/// two lines and the bar.
const ICON_SIZE: f32 = 50.0;
const ROW_SPACING: f32 = 16.0;
const BAR_GAP: f32 = 16.0;

/// The phase text's `font-size: 16px`, and the byte counter's 14px.
const PHASE_SIZE: f32 = 16.0;
const BYTES_SIZE: f32 = 14.0;

/// The action row's `padding-top: 16px` and `spacing: 12px`.
const ACTIONS_TOP: f32 = 16.0;

/// `transparentize(0.1)`, the alpha of every label.
const LABEL_ALPHA: f32 = 0.9;

/// `Theme.red.with-alpha(0.6)`, the stop button's border.
const STOP_BORDER_ALPHA: f32 = 0.6;

/// `@tr("Stop download")`.
fn stop() -> &'static str {
    tr("Multiplayer", "Stop download")
}

/// `MultiplayerDownloadProgress`'s callbacks.
#[derive(Debug, Clone, PartialEq)]
pub enum MultiplayerDownloadProgressMessage {
    /// `MultiplayerState.cancel-download()`.
    CancelDownload,
}

/// The library download screen.
#[derive(Debug, Clone, Default)]
pub struct MultiplayerDownloadProgress {
    content_width: f32,
    download_phase_text: String,
    show_download_bytes: bool,
    download_value_text: String,
    download_max_text: String,
    download_loading: bool,
    download_value: f32,
    download_max: f32,
}

impl MultiplayerDownloadProgress {
    /// The `.slint` component's defaults: the preparing phase, a loading bar at
    /// zero, no byte counter.
    pub fn new() -> Self {
        Self {
            download_loading: true,
            ..Self::default()
        }
    }

    /// The width the panel gives the screen, which the stop button takes.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `MultiplayerState.download-phase-text`.
    pub fn download_phase_text(mut self, download_phase_text: impl Into<String>) -> Self {
        self.download_phase_text = download_phase_text.into();
        self
    }

    /// `MultiplayerState.show-download-bytes`: the counter is drawn once both
    /// values are known.
    pub fn show_download_bytes(mut self, show_download_bytes: bool) -> Self {
        self.show_download_bytes = show_download_bytes;
        self
    }

    /// `MultiplayerState.download-value-text`.
    pub fn download_value_text(mut self, download_value_text: impl Into<String>) -> Self {
        self.download_value_text = download_value_text.into();
        self
    }

    /// `MultiplayerState.download-max-text`.
    pub fn download_max_text(mut self, download_max_text: impl Into<String>) -> Self {
        self.download_max_text = download_max_text.into();
        self
    }

    /// `MultiplayerState.download-loading`.
    pub fn download_loading(mut self, download_loading: bool) -> Self {
        self.download_loading = download_loading;
        self
    }

    /// `MultiplayerState.download-value`.
    pub fn download_value(mut self, download_value: f32) -> Self {
        self.download_value = download_value;
        self
    }

    /// `MultiplayerState.download-max`.
    pub fn download_max(mut self, download_max: f32) -> Self {
        self.download_max = download_max;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerDownloadProgressMessage> {
        // The phase text wraps rather than pushing the counter out of the panel,
        // so it takes the free space and the counter keeps its own width.
        let mut header = widget::row![
            text(self.download_phase_text.clone())
                .size(Pixels(PHASE_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill)
                .align_y(iced::alignment::Vertical::Bottom)
        ]
        .align_y(iced::alignment::Vertical::Bottom);

        if self.show_download_bytes {
            header = header.push(
                text(format!(
                    "{} / {}",
                    self.download_value_text, self.download_max_text
                ))
                .size(Pixels(BYTES_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .align_y(iced::alignment::Vertical::Bottom),
            );
        }

        let details = widget::column![
            header,
            widget::space().height(Length::Fixed(BAR_GAP)),
            Progress::new(tokens)
                .loading(self.download_loading)
                .value(self.download_value)
                .max(self.download_max),
        ]
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Left);

        // The 50px icon sets the row height; the message centres against it.
        let body = widget::row![
            AppIcon::new(tokens, ICON).size(ICON_SIZE),
            widget::container(details)
                .width(Length::Fill)
                .align_y(iced::alignment::Vertical::Center)
        ]
        .spacing(ROW_SPACING)
        .height(Length::Fixed(ICON_SIZE))
        .align_y(iced::alignment::Vertical::Center);

        // The row is the button itself; the 12px gap is dead for a single child.
        let actions = widget::container(
            Button::new(tokens, stop())
                .width(Some(self.content_width))
                .text_color(tokens.red)
                .border_color(fade(tokens.red, STOP_BORDER_ALPHA))
                .hover_background(tokens.red)
                .hover_text_color(tokens.text_inverse)
                .on_press(MultiplayerDownloadProgressMessage::CancelDownload),
        )
        .padding(Padding {
            top: ACTIONS_TOP,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);

        widget::column![body, actions].width(Length::Fill).into()
    }
}

/// `AppIcon { name: "download" }`.
const ICON: &str = "download";

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn fade(mut color: iced::Color, factor: f32) -> iced::Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{MultiplayerDownloadProgress, MultiplayerDownloadProgressMessage};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_screen_builds_without_the_byte_counter() {
        let screen = MultiplayerDownloadProgress::new()
            .content_width(448.0)
            .download_phase_text("Downloading the Conic Nexus extension")
            .download_value(1.0)
            .download_max(10.0);

        let element: Element<'_, MultiplayerDownloadProgressMessage, Theme> =
            screen.view(Tokens::default());

        let _ = element;
    }

    #[test]
    fn the_screen_builds_with_the_byte_counter() {
        let screen = MultiplayerDownloadProgress::new()
            .content_width(448.0)
            .download_phase_text("Downloading the Conic Nexus extension")
            .show_download_bytes(true)
            .download_value_text("1 MB")
            .download_max_text("10 MB");

        let element: Element<'_, MultiplayerDownloadProgressMessage, Theme> =
            screen.view(Tokens::default());

        let _ = element;
    }
}
