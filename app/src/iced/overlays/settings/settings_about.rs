// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-about.slint`: the feedback rows, the credits and the
//! licences entry.
//!
//! Each row's `clicked` handler calls `AppConfig.open-url` or
//! `AppConfig.open-path` with a fixed target, so the port reports the target and
//! leaves opening it to the caller. The last row sets `Dialogs.licenses-visible`,
//! which is the caller's dialog state.
//!
//! The two brand marks are `@image-url` bitmaps. iced decodes those at runtime,
//! so the caller hands them in as [`image::Handle`]s; a missing handle draws the
//! row without its icon (`MIGRATION.md`, capability gaps).
//!
//! `@tr()` strings are the catalogue's source text, which is what the iced
//! frontend draws until an i18n runtime is chosen (`MIGRATION.md`, open
//! decisions).

use crate::iced_frontend::i18n::tr;

use iced::advanced::image;
use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::iced_frontend::graphics::components::{SettingGroup, SettingItem};
use crate::iced_frontend::graphics::theme::Tokens;

/// The section's `padding-left`/`padding-right` and its `spacing: 16px`.
const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

/// `@tr("Feedback")` and `@tr("Credits")`.
fn feedback_line() -> &'static str {
    tr("SettingsAbout", "Feedback")
}
fn credits() -> &'static str {
    tr("SettingsAbout", "Credits")
}

/// `@tr("Submit feedback")` and its description.
fn submit_feedback() -> &'static str {
    tr("SettingsAbout", "Submit feedback")
}
fn submit_feedback_description() -> &'static str {
    tr(
        "SettingsAbout",
        "Open a GitHub Issue. Remember to upload launcher logs when reporting bugs",
    )
}

/// `@tr("View source code")` and its description.
fn view_source() -> &'static str {
    tr("SettingsAbout", "View source code")
}
fn view_source_description() -> &'static str {
    tr("SettingsAbout", "View the launcher source code on GitHub")
}

/// `@tr("View launcher logs")` and its description.
fn view_logs() -> &'static str {
    tr("SettingsAbout", "View launcher logs")
}
fn view_logs_description() -> &'static str {
    tr(
        "SettingsAbout",
        "Open the launcher log folder. Please upload logs when reporting issues",
    )
}

/// `osu!`, untranslated.
const OSU: &str = "osu!";

/// `@tr("The UI interaction style of Conic Launcher is inspired by osu!")`.
fn osu_description() -> &'static str {
    tr(
        "SettingsAbout",
        "The UI interaction style of Conic Launcher is inspired by osu!",
    )
}

/// `Catppuccin`, untranslated.
const CATPPUCCIN: &str = "Catppuccin";

/// `@tr("The four built-in color schemes of Conic Launcher come from Catppuccin")`.
fn catppuccin_description() -> &'static str {
    tr(
        "SettingsAbout",
        "The four built-in color schemes of Conic Launcher come from Catppuccin",
    )
}

/// `@tr("Open source projects")`.
fn open_source() -> &'static str {
    tr("LicensesDialog", "Open source projects")
}

/// The target of the feedback row's `AppConfig.open-url`.
pub const ISSUES_URL: &str = "https://github.com/conic-apps/launcher/issues/new/choose";
/// The target of the source row's `AppConfig.open-url`.
pub const SOURCE_URL: &str = "https://github.com/conic-apps/launcher";
/// The `logs` root the launcher-log row's `AppConfig.open-path` names.
pub const LOGS_PATH: &str = "logs";
/// The target of the osu! row's `AppConfig.open-url`.
pub const OSU_URL: &str = "https://osu.ppy.sh";
/// The target of the Catppuccin row's `AppConfig.open-url`.
pub const CATPPUCCIN_URL: &str = "https://catppuccin.com";

/// The about section of the settings drawer.
pub struct SettingsAbout {
    osu_logo: Option<image::Handle>,
    catppuccin_mark: Option<image::Handle>,
}

impl Default for SettingsAbout {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsAbout {
    /// The section with neither brand mark; both are the caller's to load.
    pub fn new() -> Self {
        Self {
            osu_logo: None,
            catppuccin_mark: None,
        }
    }

    /// `@image-url("../../assets/images/osu-logo.png")`.
    pub fn osu_logo(mut self, osu_logo: image::Handle) -> Self {
        self.osu_logo = Some(osu_logo);
        self
    }

    /// `@image-url("../../assets/images/catppuccin-circle.png")`.
    pub fn catppuccin_mark(mut self, catppuccin_mark: image::Handle) -> Self {
        self.catppuccin_mark = Some(catppuccin_mark);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let feedback = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, submit_feedback())
                    .description(submit_feedback_description())
                    .icon("flag")
                    .group_first(true)
                    .navigable(true)
                    .on_press(Message::OpenUrl(ISSUES_URL)),
                SettingItem::new(tokens, view_source())
                    .description(view_source_description())
                    .icon("github")
                    .navigable(true)
                    .on_press(Message::OpenUrl(SOURCE_URL)),
                SettingItem::new(tokens, view_logs())
                    .description(view_logs_description())
                    .icon("document-text")
                    .group_last(true)
                    .navigable(true)
                    .on_press(Message::OpenPath(LOGS_PATH)),
            ],
        );
        let feedback = feedback.title(feedback_line());

        let osu = SettingItem::new(tokens, OSU)
            .description(osu_description())
            .group_first(true)
            .navigable(true)
            .on_press(Message::OpenUrl(OSU_URL));
        let osu = match self.osu_logo.clone() {
            Some(handle) => osu.custom_icon(handle),
            None => osu,
        };

        let catppuccin = SettingItem::new(tokens, CATPPUCCIN)
            .description(catppuccin_description())
            .navigable(true)
            .on_press(Message::OpenUrl(CATPPUCCIN_URL));
        let catppuccin = match self.catppuccin_mark.clone() {
            Some(handle) => catppuccin.custom_icon(handle),
            None => catppuccin,
        };

        let credits = SettingGroup::new(
            tokens,
            [
                osu,
                catppuccin,
                SettingItem::new(tokens, open_source())
                    .icon("code-slash-outline")
                    .group_last(true)
                    .navigable(true)
                    .on_press(Message::ShowLicenses),
            ],
        )
        .title(credits());

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(feedback))
            .push(Element::from(credits));

        container(rows)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: SECTION_INSET,
                bottom: 0.0,
                left: SECTION_INSET,
            })
            .into()
    }
}

/// `SettingsAbout`'s callbacks: the three `AppConfig` open calls, each with its
/// fixed target, plus `Dialogs.licenses-visible = true`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// `AppConfig.open-url(…)`.
    OpenUrl(&'static str),
    /// `AppConfig.open-path(…)`.
    OpenPath(&'static str),
    /// `Dialogs.licenses-visible = true`.
    ShowLicenses,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{CATPPUCCIN_URL, ISSUES_URL, LOGS_PATH, Message, SOURCE_URL, SettingsAbout};
    use crate::iced_frontend::graphics::theme::Tokens;

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let about = SettingsAbout::new();
        let section: Element<'_, Message> = about.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The rows open the same targets the `.slint` does.
    #[test]
    fn the_rows_carry_the_slint_targets() {
        assert_eq!(
            ISSUES_URL,
            "https://github.com/conic-apps/launcher/issues/new/choose"
        );
        assert_eq!(SOURCE_URL, "https://github.com/conic-apps/launcher");
        assert_eq!(LOGS_PATH, "logs");
        assert_eq!(CATPPUCCIN_URL, "https://catppuccin.com");
    }

    /// A missing brand mark draws the row without its icon instead of failing.
    #[test]
    fn a_missing_brand_mark_still_draws() {
        let section = SettingsAbout::new();
        let _: Element<'_, Message> = section.view(Tokens::default());
    }
}
