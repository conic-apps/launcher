// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Java step, using the settings drawer's [`SettingsJvm`] section with the
//! wizard's layout.
//!
//! When the step mounts, the controller turns automatic Java installation off on
//! a platform that cannot download a runtime and runs the runtime scan.

use iced::widget::{Space, column};
use iced::{Element, Length};

use crate::graphics::Tokens;
use crate::overlays::settings::jvm::{JavaRuntime, JvmConfig, Message as JvmMessage, SettingsJvm};

use super::wizard_text::{WizardMessage, WizardTitle, WizardWarning};

const GAP: f32 = 16.0;

/// This step's messages: the Java section's own.
#[derive(Debug, Clone)]
pub enum Message {
    /// The section's own message.
    Jvm(JvmMessage),
}

/// The Java step.
pub struct SetupJavaSettings<'a> {
    auto_install_supported: bool,
    prefer_mojang_java: bool,
    scanning: bool,
    scan_error: &'a str,
    runtimes: &'a [JavaRuntime],
}

impl<'a> SetupJavaSettings<'a> {
    pub fn new() -> Self {
        Self {
            auto_install_supported: true,
            prefer_mojang_java: false,
            scanning: false,
            scan_error: "",
            runtimes: &[],
        }
    }

    pub fn auto_install_supported(mut self, supported: bool) -> Self {
        self.auto_install_supported = supported;
        self
    }

    pub fn prefer_mojang_java(mut self, prefer: bool) -> Self {
        self.prefer_mojang_java = prefer;
        self
    }

    pub fn scanning(mut self, scanning: bool) -> Self {
        self.scanning = scanning;
        self
    }

    pub fn scan_error(mut self, scan_error: &'a str) -> Self {
        self.scan_error = scan_error;
        self
    }

    pub fn runtimes(mut self, runtimes: &'a [JavaRuntime]) -> Self {
        self.runtimes = runtimes;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'a, Message> {
        let note: Element<'a, Message> = if self.auto_install_supported {
            WizardMessage::new(crate::localization::setup::setup_java_settings::conic_launcher_can_greatly_simplify_java_environment_configuration_enable_auto_install_java_runtime_to_avoid_manual_installation())
            .view(tokens)
        } else {
            WizardWarning::new(crate::localization::setup::setup_java_settings::note_auto_installation_of_java_may_not_be_available_on_the_current_platform_it_is_recommended_to_install_java_manually_and_disable_auto_install_java_runtime())
            .view(tokens)
        };

        let section = SettingsJvm::new(
            JvmConfig {
                prefer_mojang_java: self.prefer_mojang_java,
                scanning: self.scanning,
                scan_error: self.scan_error,
            },
            self.runtimes,
        )
        .group_inset(0.0)
        .view(tokens)
        .map(Message::Jvm);

        column![
            WizardTitle::new(crate::localization::setup::setup_java_settings::java_settings())
                .view(tokens),
            note,
            Space::new().height(Length::Fixed(GAP)),
            section,
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for SetupJavaSettings<'_> {
    fn default() -> Self {
        Self::new()
    }
}
