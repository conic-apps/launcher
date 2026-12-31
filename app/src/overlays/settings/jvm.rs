// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The auto-install switch and the detected Java runtimes.
//!
//! The view takes the scan's result as [`JvmConfig`] and reports changes as
//! [`Message`]. `JavaRuntimeList`'s three branches are exclusive (an error, no
//! runtime, or the list), so its last drawn row carries the group-last flag.

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{
    Loading, SettingCollapse, SettingGroup, SettingItem, Switch, TooltipArea,
};
use crate::localization::settings::jvm;

/// Whether automatic Java runtime download is supported on the current host.
///
/// Mojang publishes runtimes for x86-64 and arm64 on Windows and macOS and
/// x86-64 on Linux; `api.conicmc.app/meta/v1/java` supplies Linux arm64 and
/// arm32 runtimes. FreeBSD relies on system OpenJDK packages.
pub fn auto_install_supported() -> bool {
    let platform = &platform::PLATFORM_INFO;

    match platform.os_family {
        platform::OsFamily::Windows | platform::OsFamily::Macos => matches!(
            platform.arch,
            platform::OsArch::X64 | platform::OsArch::Aarch64
        ),
        platform::OsFamily::Linux => matches!(
            platform.arch,
            platform::OsArch::X64 | platform::OsArch::Aarch64 | platform::OsArch::Arm
        ),
        platform::OsFamily::FreeBsd => false,
    }
}

pub const GROUP_INSET: f32 = 8.0;

const SECTION_SPACING: f32 = 16.0;
const LIST_SPACING: f32 = 1.0;

const JAVA_PREFIX: &str = "Java ";

const LOADING_SIZE: f32 = 16.0;
const LOADING_STROKE: f32 = 8.0;
const LOADING_GAP: f32 = 8.0;

/// One row of the detected-runtime list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaRuntime {
    /// Drawn as `Java <major>`.
    pub major: String,
    pub vendor: String,
    pub version: String,
    pub arch: String,
    pub display_path: String,
    pub path: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct JvmConfig<'a> {
    pub auto_install_supported: bool,
    pub prefer_mojang_java: bool,
    pub scanning: bool,
    /// Empty when the scan succeeded.
    pub scan_error: &'a str,
}

impl Default for JvmConfig<'_> {
    fn default() -> Self {
        Self {
            auto_install_supported: true,
            prefer_mojang_java: false,
            scanning: false,
            scan_error: "",
        }
    }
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

    /// The inset the setup wizard drops by passing `0.0`.
    pub fn group_inset(mut self, group_inset: f32) -> Self {
        self.group_inset = group_inset;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let auto_supported = self.config.auto_install_supported;
        let auto_switch = if auto_supported {
            Switch::new(tokens)
                .checked(self.config.prefer_mojang_java)
                .on_toggle(Message::PreferMojangJava(!self.config.prefer_mojang_java))
        } else {
            Switch::new(tokens).checked(false).disabled(true)
        };
        let auto_group = SettingGroup::new(
            tokens,
            [SettingItem::new(tokens, jvm::auto_install())
                .description(jvm::auto_install_description())
                .group_first(true)
                .group_last(true)
                .item_disabled(!auto_supported)
                .trailing(auto_switch)],
        )
        .group_disabled(!auto_supported);
        let auto_install: Element<'a, Message> = if auto_supported {
            auto_group.into()
        } else {
            TooltipArea::new(tokens, jvm::auto_install_unsupported()).view(auto_group)
        };

        let list: Element<'_, Message> = if self.config.scanning {
            SettingItem::new(tokens, jvm::scanning())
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

        let runtimes = SettingCollapse::new(tokens, jvm::allow_system_java_runtimes()).push(list);

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(auto_install)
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

/// The scan's error, an empty state, or a row per runtime.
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

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let mut column = Column::new().width(Length::Fill).spacing(LIST_SPACING);

        if !self.scan_error.is_empty() {
            return column
                .push(
                    SettingItem::new(tokens, jvm::scan_failed())
                        .description(self.scan_error)
                        .group_last(self.group_last),
                )
                .into();
        }

        if self.runtimes.is_empty() {
            return column
                .push(
                    SettingItem::new(tokens, jvm::no_runtimes())
                        .description(jvm::no_runtimes_description())
                        .group_last(self.group_last),
                )
                .into();
        }

        let count = self.runtimes.len();

        for (index, runtime) in self.runtimes.iter().enumerate() {
            // A wrapping description never wraps at its preferred width.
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    PreferMojangJava(bool),
    SetJavaEnabled {
        path: String,
        /// What the switch is being moved to.
        enabled: bool,
    },
    /// The caller scans when the drawer opens.
    RescanJava,
}
