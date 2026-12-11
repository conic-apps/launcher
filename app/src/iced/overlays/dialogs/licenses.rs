// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/licenses.slint`: every third-party crate the launcher links against,
//! then the embedded typefaces, one row each, opening the project's own page.
//!
//! The `.slint` reads both lists out of the `Licenses` global, opens the URL
//! through `AppConfig` and closes on `Dialogs.licenses-visible`; the caller passes
//! the entries in and answers [`Message::OpenCrate`], [`Message::OpenFont`] and
//! [`Message::Dismiss`] itself.
//!
//! What the `.slint` does that this port cannot:
//!
//! * The visible-slice windowing (`window-top`/`window-bottom` against the
//!   scroll view's `content-y`). iced's scrollable virtualises nothing, so every
//!   row is built; `ScrollView::on_scroll` reports the viewport if the caller
//!   wants to skip rows itself.
//! * `row-height: 54px`, which the `.slint` needs to place rows in its
//!   full-height box. [`ListItem`] is already that tall, so the rows stack
//!   themselves.
//! * The list's `clip: true`. iced clips a scrollable's content to its own box,
//!   so the rows stay inside the border, but the 8px radius does not cut them.
//!
//! The body is the shared dialog shell; see [`super::shell`] for what its enter
//! and leave cost the port.

use crate::iced_frontend::i18n::tr;

use iced::widget::{column, container, text};
use iced::{Background, Border, Color, Element, Length, Pixels};

use super::Dialog;
use crate::iced_frontend::graphics::components::{ListItem, ScrollView};
use crate::iced_frontend::graphics::theme::Tokens;

/// `dialog-width: 520px`, `dialog-height: 480px`.
const WIDTH: f32 = 520.0;
const HEIGHT: f32 = 480.0;

/// The body's inset from the shell's content slot (`x: 4px` and the 8px padding).
const PADDING: f32 = 8.0;
const SPACING: f32 = 8.0;
const TITLE_BOX: f32 = 24.0;

/// `@tr("Open source projects")` at `font-size: 16px`.
fn title() -> &'static str {
    tr("LicensesDialog", "Open source projects")
}
const TITLE_SIZE: f32 = 16.0;

/// `@tr("License not declared")`.
fn no_license() -> &'static str {
    tr("LicensesDialog", "License not declared")
}

/// `transparentize(0.1)` on the title and the rows' labels.
const LABEL_ALPHA: f32 = 0.9;

/// The list's box: `border-color: #00000029`, `border-radius: 8px`.
const LIST_BORDER: Color = Color::from_rgba(0.0, 0.0, 0.0, 41.0 / 255.0);
const LIST_RADIUS: f32 = 8.0;

/// One row of either list, as the `Licenses` global holds it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LicenseEntry {
    pub name: String,
    pub version: String,
    pub license: String,
    pub url: String,
}

impl LicenseEntry {
    /// A crate the launcher links: name, version, license and its page.
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        license: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            license: license.into(),
            url: url.into(),
        }
    }

    /// A typeface, which carries no version: `Licenses.fonts` rows read the name
    /// alone.
    pub fn font(
        name: impl Into<String>,
        license: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: String::new(),
            license: license.into(),
            url: url.into(),
        }
    }

    /// `entry.name + " " + entry.version`, or the bare name when there is no
    /// version to add.
    fn title(&self) -> String {
        if self.version.is_empty() {
            self.name.clone()
        } else {
            format!("{} {}", self.name, self.version)
        }
    }
}

/// The open-source licenses panel.
#[derive(Debug, Clone, PartialEq)]
pub struct LicensesDialog {
    visible: bool,
    crates: Vec<LicenseEntry>,
    fonts: Vec<LicenseEntry>,
}

impl LicensesDialog {
    /// The `.slint` default: closed, both lists empty.
    pub fn new() -> Self {
        Self {
            visible: false,
            crates: Vec::new(),
            fonts: Vec::new(),
        }
    }

    /// `Dialogs.licenses-visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `Licenses.crates`.
    pub fn crates(mut self, crates: impl IntoIterator<Item = LicenseEntry>) -> Self {
        self.crates = crates.into_iter().collect();
        self
    }

    /// `Licenses.fonts`.
    pub fn fonts(mut self, fonts: impl IntoIterator<Item = LicenseEntry>) -> Self {
        self.fonts = fonts.into_iter().collect();
        self
    }

    /// `rows`: the two lists behind one scrollbar.
    pub fn rows(&self) -> usize {
        self.crates.len() + self.fonts.len()
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        if !self.visible {
            return iced::widget::space().into();
        }

        let crates: Vec<Element<'_, Message>> = self
            .crates
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                ListItem::new(tokens, entry.title())
                    .description(if entry.license.is_empty() {
                        no_license().to_owned()
                    } else {
                        entry.license.clone()
                    })
                    .clickable(true)
                    .on_press(Message::OpenCrate(index))
                    .into()
            })
            .collect();

        let fonts: Vec<Element<'_, Message>> = self
            .fonts
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                ListItem::new(tokens, entry.title())
                    .description(entry.license.clone())
                    .clickable(true)
                    .on_press(Message::OpenFont(index))
                    .into()
            })
            .collect();

        let list = container(ScrollView::new(tokens, column(crates).push(column(fonts))).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    color: LIST_BORDER,
                    width: LIST_BORDER_WIDTH,
                    radius: LIST_RADIUS.into(),
                },
                ..container::Style::default()
            });

        let title = container(
            text(title())
                .size(Pixels(TITLE_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(TITLE_BOX));

        let body = column![title, list]
            .spacing(SPACING)
            .padding(PADDING)
            .width(Length::Fill)
            .height(Length::Fill);

        Dialog::new(tokens, body)
            .dialog_visible(true)
            .dialog_width(WIDTH)
            .dialog_height(HEIGHT)
            .dismissible(true)
            .on_dismiss(Message::Dismiss)
            .view()
    }
}

impl Default for LicensesDialog {
    fn default() -> Self {
        Self::new()
    }
}

/// The list's `border-width: 1px`.
const LIST_BORDER_WIDTH: f32 = 1.0;

/// `LicensesDialog`'s three callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// A crate row was pressed: its URL is opened.
    OpenCrate(usize),
    /// A typeface row was pressed.
    OpenFont(usize),
    /// `dismissed`: the dim was pressed, which closes the dialog.
    Dismiss,
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{LicenseEntry, LicensesDialog, Message};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_two_lists_share_one_row_count() {
        let dialog = LicensesDialog::new()
            .crates([LicenseEntry::new(
                "iced",
                "0.14",
                "MIT",
                "https://example.com",
            )])
            .fonts([LicenseEntry::font(
                "Inter",
                "OFL-1.1",
                "https://example.com",
            )]);
        assert_eq!(dialog.rows(), 2);
        assert_eq!(dialog.crates[0].title(), "iced 0.14");
        assert_eq!(dialog.fonts[0].title(), "Inter");
    }

    #[test]
    fn a_closed_dialog_draws_nothing() {
        let closed = LicensesDialog::new();
        let view: Element<'_, Message, Theme> = closed.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Shrink);
    }
}
