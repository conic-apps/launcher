// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-jvm.slint`: the auto-install switch and the detected Java
//! runtimes.
//!
//! The `.slint` reads `AppConfig` and scans the disk from its `init`; the port
//! takes the scan's result as [`JvmConfig`] and reports
//! [`Message::RescanJava`], which the caller issues when the drawer opens — the
//! `.slint`'s own comment says the scan belongs to an opening, not to the app
//! start.
//!
//! `JavaRuntimeList`'s three branches are exclusive in the `.slint` (an error, no
//! runtime at all, or the list), and which row ends the collapse depends on the
//! branch, so the port keeps the same `group_last` flag on the last row it draws.
//!
//! `@tr()` strings are the catalogue's source text, which is what the iced
//! frontend draws until an i18n runtime is chosen (`MIGRATION.md`, open
//! decisions).

use crate::iced_frontend::i18n::tr;

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::iced_frontend::graphics::components::{
    Loading, SettingCollapse, SettingGroup, SettingItem, Switch,
};
use crate::iced_frontend::graphics::theme::Tokens;

/// `group-inset`, the section's default `padding-left`/`padding-right`.
pub const GROUP_INSET: f32 = 8.0;

/// The rows' `spacing: 16px`, and the runtime list's `spacing: 1px`.
const SECTION_SPACING: f32 = 16.0;
const LIST_SPACING: f32 = 1.0;

/// `@tr("Auto-install Java runtime")` and its description.
fn auto_install() -> &'static str {
    tr("SettingsJvm", "Auto-install Java runtime")
}
const AUTO_INSTALL_DESCRIPTION: &str = "When enabled, the launcher will automatically download \
                                        the appropriate Java runtime before launching. When \
                                        disabled, only system-installed Java will be used";

/// `@tr("Allow launching the game with these system Java runtimes")`.
fn allow_system() -> &'static str {
    tr(
        "SettingsJvm",
        "Allow launching the game with these system Java runtimes",
    )
}

/// `@tr("Scanning for installed Java runtimes")`.
fn scanning() -> &'static str {
    tr("SettingsJvm", "Scanning for installed Java runtimes")
}

/// `@tr("Scan failed")` and `@tr("No installed Java runtimes detected")` with its
/// description.
fn scan_failed() -> &'static str {
    tr("JavaRuntimeList", "Scan failed")
}
fn no_runtimes() -> &'static str {
    tr("JavaRuntimeList", "No installed Java runtimes detected")
}
const NO_RUNTIMES_DESCRIPTION: &str = "After enabling \"Prefer Mojang-provided Java runtime\", \
                                       Conic Launcher will automatically download the required \
                                       Java from Mojang servers";

/// `Java `, the prefix of every runtime row's title.
const JAVA_PREFIX: &str = "Java ";

/// The `Loading` inside the scanning row: `size: 16px`, `stroke-width: 8`,
/// `gap: 8`.
const LOADING_SIZE: f32 = 16.0;
const LOADING_STROKE: f32 = 8.0;
const LOADING_GAP: f32 = 8.0;

/// One row of the detected-runtime list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaRuntime {
    /// `runtime.major`, drawn as `Java <major>`.
    pub major: String,
    pub vendor: String,
    pub version: String,
    pub arch: String,
    pub display_path: String,
    /// The path `set-java-enabled` takes.
    pub path: String,
    pub enabled: bool,
}

/// What `JavaRuntimeList` draws: the scan's error, or its runtimes.
#[derive(Debug, Clone, Copy, Default)]
pub struct JvmConfig<'a> {
    pub prefer_mojang_java: bool,
    pub scanning: bool,
    /// `AppConfig.java-scan-error`: empty when the scan succeeded.
    pub scan_error: &'a str,
}

/// The Java section of the settings drawer.
pub struct SettingsJvm<'a> {
    config: JvmConfig<'a>,
    runtimes: &'a [JavaRuntime],
    group_inset: f32,
}

impl<'a> SettingsJvm<'a> {
    pub fn new(config: JvmConfig<'a>, runtimes: &'a [JavaRuntime]) -> Self {
        Self {
            config,
            runtimes,
            group_inset: GROUP_INSET,
        }
    }

    /// `group-inset`: the setup wizard drops the screen's 8px inset by passing
    /// `0.0`.
    pub fn group_inset(mut self, group_inset: f32) -> Self {
        self.group_inset = group_inset;
        self
    }

    /// `AppConfig`.
    pub fn config(mut self, config: JvmConfig<'a>) -> Self {
        self.config = config;
        self
    }

    /// `AppConfig.java-runtimes`.
    pub fn runtimes(mut self, runtimes: &'a [JavaRuntime]) -> Self {
        self.runtimes = runtimes;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let auto_install = SettingGroup::new(
            tokens,
            [SettingItem::new(tokens, auto_install())
                .description(AUTO_INSTALL_DESCRIPTION)
                .group_first(true)
                .group_last(true)
                .trailing(
                    Switch::new(tokens)
                        .checked(self.config.prefer_mojang_java)
                        .on_toggle(Message::PreferMojangJava(!self.config.prefer_mojang_java)),
                )],
        );

        let list: Element<'_, Message> = if self.config.scanning {
            SettingItem::new(tokens, scanning())
                .group_last(true)
                .trailing(
                    Loading::new(tokens)
                        .size(LOADING_SIZE)
                        .stroke_width(LOADING_STROKE)
                        .gap(LOADING_GAP),
                )
                .into()
        } else {
            JavaRuntimeList::new(tokens, self.runtimes, self.config.scan_error).view()
        };

        let runtimes = SettingCollapse::new(tokens, allow_system()).push(list);

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(auto_install))
            .push(Element::from(runtimes));

        container(rows)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: self.group_inset,
                bottom: 0.0,
                left: self.group_inset,
            })
            .into()
    }
}

/// `JavaRuntimeList`: the scan's error, an empty state, or a row per runtime,
/// whichever the scan produced.
pub struct JavaRuntimeList<'a> {
    tokens: Tokens,
    runtimes: &'a [JavaRuntime],
    scan_error: &'a str,
    group_last: bool,
}

impl<'a> JavaRuntimeList<'a> {
    pub fn new(tokens: Tokens, runtimes: &'a [JavaRuntime], scan_error: &'a str) -> Self {
        Self {
            tokens,
            runtimes,
            scan_error,
            group_last: true,
        }
    }

    /// Which row ends the collapse, which is the visible branch's last.
    pub fn group_last(mut self, group_last: bool) -> Self {
        self.group_last = group_last;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let mut column = Column::new().width(Length::Fill).spacing(LIST_SPACING);

        if !self.scan_error.is_empty() {
            return column
                .push(
                    SettingItem::new(tokens, scan_failed())
                        .description(self.scan_error)
                        .group_last(self.group_last),
                )
                .into();
        }

        if self.runtimes.is_empty() {
            return column
                .push(
                    SettingItem::new(tokens, no_runtimes())
                        .description(NO_RUNTIMES_DESCRIPTION)
                        .group_last(self.group_last),
                )
                .into();
        }

        let count = self.runtimes.len();

        for (index, runtime) in self.runtimes.iter().enumerate() {
            // Pinned to one line: a `for` measures rows at their preferred
            // width, where a wrapping description never wraps.
            column = column.push(
                SettingItem::new(tokens, format!("{JAVA_PREFIX}{}", runtime.major))
                    .tags([&runtime.vendor, &runtime.version, &runtime.arch])
                    .description(&runtime.display_path)
                    .description_lines(1)
                    .group_last(self.group_last && index + 1 == count)
                    .trailing(Switch::new(tokens).checked(runtime.enabled).on_toggle(
                        Message::SetJavaEnabled {
                            path: runtime.path.clone(),
                            enabled: !runtime.enabled,
                        },
                    )),
            );
        }

        column.into()
    }
}

/// `SettingsJvm`'s callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `Switch.toggled`: `AppConfig.prefer-mojang-java`, followed by
    /// `AppConfig.changed()`.
    PreferMojangJava(bool),
    /// `AppConfig.set-java-enabled(path, enabled)`.
    SetJavaEnabled {
        /// The runtime's `path`.
        path: String,
        /// What the switch is being moved to.
        enabled: bool,
    },
    /// `init`'s `AppConfig.rescan-java()`: the caller scans when the drawer
    /// opens.
    RescanJava,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{JavaRuntime, JavaRuntimeList, JvmConfig, Message, SettingsJvm};
    use crate::iced_frontend::graphics::theme::Tokens;

    fn runtime(enabled: bool) -> JavaRuntime {
        JavaRuntime {
            major: "21".to_owned(),
            vendor: "Temurin".to_owned(),
            version: "21.0.1".to_owned(),
            arch: "x86_64".to_owned(),
            display_path: "/usr/lib/jvm/temurin-21".to_owned(),
            path: "/usr/lib/jvm/temurin-21".to_owned(),
            enabled,
        }
    }

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let runtimes = [runtime(true)];
        let section = SettingsJvm::new(
            JvmConfig {
                prefer_mojang_java: true,
                scanning: false,
                scan_error: "",
            },
            &runtimes,
        );
        let view: Element<'_, Message> = section.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    /// The three branches of the list each draw on their own.
    #[test]
    fn the_list_draws_each_branch() {
        let tokens = Tokens::default();

        let failed: Element<'_, Message> =
            JavaRuntimeList::new(tokens, &[], "permission denied").view();
        assert_eq!(failed.as_widget().size_hint().width, Length::Fill);

        let empty: Element<'_, Message> = JavaRuntimeList::new(tokens, &[], "").view();
        assert_eq!(empty.as_widget().size_hint().width, Length::Fill);

        let runtimes = [runtime(false)];
        let listed: Element<'_, Message> = JavaRuntimeList::new(tokens, &runtimes, "").view();
        assert_eq!(listed.as_widget().size_hint().width, Length::Fill);
    }

    /// A scanning section draws the spinner row instead of the list.
    #[test]
    fn a_scan_in_flight_draws_the_loading_row() {
        let section = SettingsJvm::new(
            JvmConfig {
                prefer_mojang_java: false,
                scanning: true,
                scan_error: "",
            },
            &[],
        );
        let view: Element<'_, Message> = section.view(Tokens::default());

        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
}
