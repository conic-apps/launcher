// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Every third-party crate the launcher links against, then the embedded
//! typefaces, one card each, opening the project's own page.
//!
//! The caller passes the entries in and answers [`Message::OpenCrate`],
//! [`Message::OpenFont`] and [`Message::Dismiss`] itself. iced's scrollable
//! virtualises nothing, so every row is built; `ScrollView::on_scroll` reports
//! the viewport if the caller wants to skip rows itself.

use iced::widget::{column, container};
use iced::{Element, Length};

mod row;

use row::LicenseRow;

use super::Dialog;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::ScrollView;

/// `dialog-width: 520px`, `dialog-height: 480px`.
const WIDTH: f32 = 520.0;
const HEIGHT: f32 = 480.0;

/// The body's inset from the shell's content slot (`x: 4px` and the 8px padding).
const PADDING: f32 = 8.0;
const SPACING: f32 = 8.0;

/// `@tr("License not declared")`.
fn no_license() -> &'static str {
    crate::i18n::dialogs::licenses_dialog::license_not_declared()
}

/// One row of either list, as the `Licenses` global holds it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LicenseEntry {
    pub name: String,
    pub version: String,
    pub license: String,
    pub author: String,
    pub url: String,
}

impl LicenseEntry {
    /// A crate the launcher links: name, version, license and its page.
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        license: impl Into<String>,
        author: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            license: license.into(),
            author: author.into(),
            url: url.into(),
        }
    }

    /// A typeface, which carries no version: `Licenses.fonts` rows read the name
    /// alone.
    pub fn font(
        name: impl Into<String>,
        license: impl Into<String>,
        author: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: String::new(),
            license: license.into(),
            author: author.into(),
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
        let mut rows: Vec<Element<'static, Message>> =
            Vec::with_capacity(self.crates.len() + self.fonts.len());

        for (index, entry) in self.crates.iter().enumerate() {
            rows.push(
                LicenseRow::new(tokens, entry.title())
                    .license(license_text(entry))
                    .author(author_text(entry))
                    .clickable(true)
                    .on_press(Message::OpenCrate(index))
                    .into(),
            );
        }

        for (index, entry) in self.fonts.iter().enumerate() {
            rows.push(
                LicenseRow::new(tokens, entry.title())
                    .license(license_text(entry))
                    .author(author_text(entry))
                    .clickable(true)
                    .on_press(Message::OpenFont(index))
                    .into(),
            );
        }

        let list = column(rows).spacing(SPACING).width(Length::Fill);

        let body = container(ScrollView::new(tokens, list).view())
            .padding(PADDING)
            .width(Length::Fill)
            .height(Length::Fill);

        Dialog::new(tokens, body)
            .dialog_visible(self.visible)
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

fn license_text(entry: &LicenseEntry) -> String {
    if entry.license.is_empty() {
        no_license().to_owned()
    } else {
        entry.license.clone()
    }
}

fn author_text(entry: &LicenseEntry) -> String {
    if entry.author.is_empty() {
        String::new()
    } else {
        format!("by {}", entry.author)
    }
}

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

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{LicenseEntry, LicensesDialog, Message};
    use crate::graphics::Tokens;

    #[test]
    fn the_two_lists_share_one_row_count() {
        let dialog = LicensesDialog::new()
            .crates([LicenseEntry::new(
                "iced",
                "0.14",
                "MIT",
                "Héctor Ramón Jiménez",
                "https://example.com",
            )])
            .fonts([LicenseEntry::font(
                "Inter",
                "OFL-1.1",
                "Rasmus Andersson",
                "https://example.com",
            )]);
        assert_eq!(dialog.rows(), 2);
        assert_eq!(dialog.crates[0].title(), "iced 0.14");
        assert_eq!(dialog.fonts[0].title(), "Inter");
    }

    #[test]
    fn a_closed_dialog_stays_mounted_for_its_leave() {
        let closed = LicensesDialog::new();
        let view: Element<'_, Message, Theme> = closed.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
}
