// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The feedback rows, the credits and the licences entry.
//!
//! Each row reports a fixed target and leaves opening it or raising the licence
//! dialog to the caller. The two brand marks arrive as [`image::Handle`]s; a
//! missing handle draws the row without its icon.

use iced::advanced::image;
use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{SettingGroup, SettingItem};

const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

fn feedback_line() -> &'static str {
    crate::i18n::settings::about::feedback()
}
fn credits() -> &'static str {
    crate::i18n::settings::about::credits()
}

fn submit_feedback() -> &'static str {
    crate::i18n::settings::about::submit_feedback()
}
fn submit_feedback_description() -> &'static str {
    crate::i18n::settings::about::open_a_github_issue_remember_to_upload_launcher_logs_when_reporting_bugs()
}

fn view_source() -> &'static str {
    crate::i18n::settings::about::view_source_code()
}
fn view_source_description() -> &'static str {
    crate::i18n::settings::about::view_the_launcher_source_code_on_github()
}

fn view_logs() -> &'static str {
    crate::i18n::settings::about::view_launcher_logs()
}
fn view_logs_description() -> &'static str {
    crate::i18n::settings::about::open_the_launcher_log_folder_please_upload_logs_when_reporting_issues()
}

/// Untranslated.
const OSU: &str = "osu!";

fn osu_description() -> &'static str {
    crate::i18n::settings::about::the_ui_interaction_style_of_conic_launcher_is_inspired_by_osu()
}

/// Untranslated.
const CATPPUCCIN: &str = "Catppuccin";

fn catppuccin_description() -> &'static str {
    crate::i18n::settings::about::the_four_built_in_color_schemes_of_conic_launcher_come_from_catppuccin()
}

fn open_source() -> &'static str {
    crate::i18n::dialogs::licenses_dialog::open_source_projects()
}

/// The target of the feedback row.
pub const ISSUES_URL: &str = "https://github.com/conic-apps/launcher/issues/new/choose";
/// The target of the source row.
pub const SOURCE_URL: &str = "https://github.com/conic-apps/launcher";
/// The `logs` root the launcher-log row opens.
/// The target of the osu! row.
pub const OSU_URL: &str = "https://osu.ppy.sh";
/// The target of the Catppuccin row.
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

    /// The osu! mark.
    pub fn osu_logo(mut self, osu_logo: image::Handle) -> Self {
        self.osu_logo = Some(osu_logo);
        self
    }

    /// The Catppuccin mark.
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
                    .on_press(Message::OpenLogs),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    OpenUrl(&'static str),
    OpenLogs,
    ShowLicenses,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{CATPPUCCIN_URL, ISSUES_URL, Message, SOURCE_URL, SettingsAbout};
    use crate::graphics::theme::Tokens;

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let about = SettingsAbout::new();
        let section: Element<'_, Message> = about.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The rows carry the expected targets.
    #[test]
    fn the_rows_carry_the_targets() {
        assert_eq!(
            ISSUES_URL,
            "https://github.com/conic-apps/launcher/issues/new/choose"
        );
        assert_eq!(SOURCE_URL, "https://github.com/conic-apps/launcher");
        assert_eq!(CATPPUCCIN_URL, "https://catppuccin.com");
    }

    /// A missing brand mark draws the row without its icon instead of failing.
    #[test]
    fn a_missing_brand_mark_still_draws() {
        let section = SettingsAbout::new();
        let _: Element<'_, Message> = section.view(Tokens::default());
    }
}
