// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/mod-install.slint`: the confirmation before dropped jars are copied
//! into the selected instance.
//!
//! The rows are what was read out of the files, so the user sees which mods the
//! drop carries before anything is written.
//!
//! The panel is 460px once the list has more than three rows and 360px below
//! that; like the import dialog it hands that height to [`Dialog`], where the
//! `.slint`'s eased resize has no counterpart.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{column, container, row, text};
use iced::{Background, Border, Color, Element, Length, alignment};

use super::Dialog;
use crate::iced_frontend::graphics::components::{AppIcon, Button, ScrollView};
use crate::iced_frontend::graphics::theme::Tokens;

/// `dialog-width: 520px`, and the two `dialog-height`s.
const WIDTH: f32 = 520.0;
const HEIGHT_SHORT: f32 = 360.0;
const HEIGHT_TALL: f32 = 460.0;
/// More than this many files and the panel takes the taller height.
const TALL_FROM: usize = 3;

/// The root `VerticalLayout`.
const PADDING: f32 = 8.0;
const SPACING: f32 = 12.0;

/// The header.
const HEADER_HEIGHT: f32 = 50.0;
const HEADER_SPACING: f32 = 16.0;
const ICON_SIZE: f32 = 50.0;
const TITLE_SPACING: f32 = 4.0;
const TITLE_SIZE: f32 = 17.0;
const SUBTITLE_SIZE: f32 = 13.0;

/// The list box and its two line sizes.
const LIST_RADIUS: f32 = 6.0;
const LIST_PADDING: f32 = 8.0;
const LIST_SPACING: f32 = 10.0;
const ROW_SPACING: f32 = 2.0;
const NAME_SIZE: f32 = 13.0;
const DETAIL_SIZE: f32 = 11.0;

/// The gap between the two equally stretched buttons.
const BUTTON_GAP: f32 = 8.0;
const BUTTON_RADIUS: f32 = 4.0;

/// `transparentize(t)` leaves this alpha.
const LABEL: f32 = 0.9;
const MUTED: f32 = 0.65;
const DETAIL: f32 = 0.6;

/// One row of the list: what the file holds and where it came from.
#[derive(Debug, Clone, Copy)]
pub struct ModInstallFile<'a> {
    /// `file.name`: the mod or resource name read out of the jar.
    pub name: &'a str,
    /// `file.detail`: the kind, or empty when it could not be read.
    pub detail: &'a str,
    /// `file.file-name`: the name on disk.
    pub file_name: &'a str,
}

impl<'a> ModInstallFile<'a> {
    pub fn new(name: &'a str, detail: &'a str, file_name: &'a str) -> Self {
        Self {
            name,
            detail,
            file_name,
        }
    }
}

/// This dialog's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `cancel()`.
    Cancel,
    /// `confirm()`.
    Confirm,
}

/// "Install these mods".
pub struct ModInstallDialog<'a> {
    visible: bool,
    many_title: &'a str,
    one_title: &'a str,
    target_label: &'a str,
    instance_name: &'a str,
    detail_text: &'a str,
    files: &'a [ModInstallFile<'a>],
    cancel_text: &'a str,
    install_text: &'a str,
}

impl<'a> ModInstallDialog<'a> {
    /// Nothing dropped yet, so the list is empty.
    pub fn new() -> Self {
        Self {
            visible: false,
            many_title: "",
            one_title: "",
            target_label: "",
            instance_name: "",
            detail_text: "",
            files: &[],
            cancel_text: "",
            install_text: "",
        }
    }

    /// `ModInstallState.visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `many-title`: more than one file was dropped.
    pub fn many_title(mut self, title: &'a str) -> Self {
        self.many_title = title;
        self
    }

    /// `one-title`.
    pub fn one_title(mut self, title: &'a str) -> Self {
        self.one_title = title;
        self
    }

    /// `target-label`.
    pub fn target_label(mut self, label: &'a str) -> Self {
        self.target_label = label;
        self
    }

    /// `instance-name`.
    pub fn instance_name(mut self, name: &'a str) -> Self {
        self.instance_name = name;
        self
    }

    /// `detail-text`.
    pub fn detail_text(mut self, detail: &'a str) -> Self {
        self.detail_text = detail;
        self
    }

    /// `files`: the rows the drop carried.
    pub fn files(mut self, files: &'a [ModInstallFile<'a>]) -> Self {
        self.files = files;
        self
    }

    /// `cancel-text`.
    pub fn cancel_text(mut self, text: &'a str) -> Self {
        self.cancel_text = text;
        self
    }

    /// `install-text`.
    pub fn install_text(mut self, text: &'a str) -> Self {
        self.install_text = text;
        self
    }

    /// `dialog-height`: room for four rows before the list scrolls.
    pub fn height(&self) -> f32 {
        if self.files.len() > TALL_FROM {
            HEIGHT_TALL
        } else {
            HEIGHT_SHORT
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let title = if self.files.len() > 1 {
            self.many_title
        } else {
            self.one_title
        };

        let header = row![
            AppIcon::new(tokens, "package").size(ICON_SIZE).view(),
            column![
                wrapped(title, TITLE_SIZE, fade(tokens.default_text_color, LABEL)),
                wrapped(
                    &format!("{} · {}", self.target_label, self.instance_name),
                    SUBTITLE_SIZE,
                    fade(tokens.default_text_color, MUTED),
                ),
            ]
            .spacing(TITLE_SPACING)
            .width(Length::Fill),
        ]
        .spacing(HEADER_SPACING)
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(HEADER_HEIGHT))
        .width(Length::Fill);

        let mut rows = column![].spacing(LIST_SPACING).padding(LIST_PADDING);

        for file in self.files {
            let detail = if file.detail.is_empty() {
                file.file_name.to_owned()
            } else {
                format!("{} · {}", file.detail, file.file_name)
            };

            rows = rows.push(
                column![
                    wrapped(file.name, NAME_SIZE, fade(tokens.default_text_color, LABEL)),
                    wrapped(
                        &detail,
                        DETAIL_SIZE,
                        fade(tokens.default_text_color, DETAIL)
                    ),
                ]
                .spacing(ROW_SPACING)
                .width(Length::Fill),
            );
        }

        let list = container(ScrollView::new(tokens, rows.width(Length::Fill)).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(0)
            .style(move |_| container::Style {
                text_color: None,
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    radius: LIST_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        let button_width = (WIDTH - PADDING * 2.0 - 2.0 - BUTTON_GAP) / 2.0;

        let buttons = row![
            Button::new(tokens, self.cancel_text)
                .width(button_width)
                .radius(BUTTON_RADIUS)
                .background(tokens.blue)
                .text_color(tokens.text_inverse)
                .on_press(Message::Cancel),
            Button::new(tokens, self.install_text)
                .width(button_width)
                .radius(BUTTON_RADIUS)
                .background(tokens.red)
                .text_color(tokens.text_inverse)
                .on_press(Message::Confirm),
        ]
        .spacing(BUTTON_GAP)
        .width(Length::Fill);

        let body = column![
            header,
            wrapped(
                self.detail_text,
                DETAIL_SIZE,
                fade(tokens.default_text_color, MUTED)
            ),
            list,
            buttons,
        ]
        .spacing(SPACING)
        .padding(PADDING)
        .width(Length::Fill)
        .height(Length::Fill);

        Dialog::new(tokens, body)
            .dialog_visible(self.visible)
            .dialog_width(WIDTH)
            .dialog_height(self.height())
            .view()
    }
}

impl Default for ModInstallDialog<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn wrapped<'a>(value: &str, size: f32, color: Color) -> iced::widget::Text<'a> {
    text(value.to_owned())
        .size(size)
        .color(color)
        .wrapping(Wrapping::Word)
        .line_height(LineHeight::Relative(1.3))
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::{HEIGHT_SHORT, HEIGHT_TALL, ModInstallDialog, ModInstallFile};

    fn files(count: usize) -> Vec<ModInstallFile<'static>> {
        (0..count)
            .map(|_| ModInstallFile::new("Mod", "fabric", "mod.jar"))
            .collect()
    }

    #[test]
    fn the_panel_grows_past_three_rows() {
        let short = files(3);
        let tall = files(4);

        assert_eq!(ModInstallDialog::new().files(&short).height(), HEIGHT_SHORT);
        assert_eq!(ModInstallDialog::new().files(&tall).height(), HEIGHT_TALL);
    }
}
