// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-java-settings.slint`: the Java step — the settings
//! Java section with the wizard's full-width layout and a 16px gap.
//!
//! Two things the `.slint` has that this step does not yet:
//!
//! * The `SettingsJvm` body (`ui/overlays/settings/settings-jvm.slint`) is an
//!   overlay component and is not ported yet, so the step draws its title, its
//!   paragraph and the gap that used to separate them from the section. The
//!   section is owed by the overlays wave, and lands here with `group-inset: 0px`
//!   — the wizard drops the settings body's inset.
//! * The `init` block turns `prefer-mojang-java` off on a platform that cannot
//!   download a runtime, because auto-install is pointless there. A `view` has no
//!   `init`, so the screen applies that when it mounts the step: the same moment,
//!   one level up, and it keeps the check where the setting is written.
//!
//! `jvm-auto-install-supported` is a platform fact Rust answers from
//! `platform::PLATFORM_INFO`, so it arrives as a property rather than being
//! worked out here.

use crate::iced_frontend::i18n::tr;

use iced::widget::{Space, column};
use iced::{Element, Length};

use crate::iced_frontend::graphics::Tokens;

use super::wizard_text::{WizardMessage, WizardTitle, WizardWarning};

/// The transparent `Rectangle` between the paragraph and the section.
const GAP: f32 = 16.0;

/// This step's messages: it reports nothing of its own, since the Java controls
/// it will hold belong to the settings overlay.
#[derive(Debug, Clone)]
pub enum Message {}

/// The Java step.
pub struct SetupJavaSettings {
    auto_install_supported: bool,
}

impl SetupJavaSettings {
    pub fn new() -> Self {
        Self {
            // `jvm-auto-install-supported`'s default.
            auto_install_supported: true,
        }
    }

    /// `SetupWizardState.jvm-auto-install-supported`.
    pub fn auto_install_supported(mut self, supported: bool) -> Self {
        self.auto_install_supported = supported;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let note: Element<'_, Message> = if self.auto_install_supported {
            WizardMessage::new(tr(
                "SetupJavaSettings",
                "Conic Launcher can greatly simplify Java environment configuration. Enable \"Auto-install Java runtime\" to avoid manual installation!",
            ))
            .view(tokens)
        } else {
            WizardWarning::new(tr(
                "SetupJavaSettings",
                "Note: Auto-installation of Java may not be available on the current platform. It is recommended to install Java manually and disable \"Auto-install Java runtime\"",
            ))
            .view(tokens)
        };

        column![
            WizardTitle::new(tr("SetupJavaSettings", "Java settings")).view(tokens),
            note,
            Space::new().height(Length::Fixed(GAP)),
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for SetupJavaSettings {
    fn default() -> Self {
        Self::new()
    }
}
