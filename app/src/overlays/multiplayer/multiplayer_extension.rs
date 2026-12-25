// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The multiplayer dialog: the mounted component, swapped with a left slide,
//! inside a panel whose width follows the component.
//!
//! The caller runs the slide timing and hands the mounted half over through
//! [`MultiplayerConnect::phase`]. A `view` cannot measure its body, so the
//! panel's height belongs to the host; [`MultiplayerExtension::dialog_width`] is
//! what this module can state.

use iced::widget::{self, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::slide_transition::SlideTransition;
use crate::graphics::widgets::containers::slide_transition::{
    Direction as SlideDirection, Phase as SlidePhase,
};

use super::download_description::{
    MultiplayerDownloadDescription, MultiplayerDownloadDescriptionMessage,
};
use super::download_progress::{MultiplayerDownloadProgress, MultiplayerDownloadProgressMessage};
use super::multiplayer_manager::{MultiplayerManager, MultiplayerManagerMessage};

const CONNECT_PADDING: f32 = 8.0;

const MANAGER_WIDTH: f32 = 600.0;
const DOWNLOAD_WIDTH: f32 = 480.0;
const DESCRIPTION_WIDTH: f32 = 580.0;

const DIALOG_PADDING: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum Component {
    /// `""`: nothing mounted, which is what a closed dialog leaves behind.
    #[default]
    None,
    DownloadDescription,
    DownloadProgress,
    MultiplayerManager,
}

/// The extension dialog's callbacks: one variant per mounted component.
#[derive(Debug, Clone, PartialEq)]
pub enum MultiplayerExtensionMessage {
    Description(MultiplayerDownloadDescriptionMessage),
    Progress(MultiplayerDownloadProgressMessage),
    Manager(MultiplayerManagerMessage),
}

/// The dialog body: the mounted component inside its left slide.
#[derive(Debug, Clone)]
pub struct MultiplayerConnect {
    shown: Component,
    phase: SlidePhase,
    content_width: f32,
    description: MultiplayerDownloadDescription,
    progress: MultiplayerDownloadProgress,
    manager: MultiplayerManager,
}

impl MultiplayerConnect {
    /// The defaults: nothing mounted, at rest.
    pub fn new() -> Self {
        Self {
            shown: Component::default(),
            phase: SlidePhase::default(),
            content_width: 0.0,
            description: MultiplayerDownloadDescription::new(),
            progress: MultiplayerDownloadProgress::new(),
            manager: MultiplayerManager::new(),
        }
    }

    pub fn shown(mut self, shown: Component) -> Self {
        self.shown = shown;
        self
    }

    pub fn phase(mut self, phase: SlidePhase) -> Self {
        self.phase = phase;
        self
    }

    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// The `downloadDescription` screen.
    pub fn description(mut self, description: MultiplayerDownloadDescription) -> Self {
        self.description = description;
        self
    }

    /// The `downloadProgress` screen.
    pub fn progress(mut self, progress: MultiplayerDownloadProgress) -> Self {
        self.progress = progress;
        self
    }

    /// The `multiplayerManager` screen.
    pub fn manager(mut self, manager: MultiplayerManager) -> Self {
        self.manager = manager;
        self
    }

    pub fn screen_width(&self) -> f32 {
        (self.content_width - 2.0 * CONNECT_PADDING).max(0.0)
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerExtensionMessage> {
        let screen: Element<'_, MultiplayerExtensionMessage> = match self.shown {
            Component::DownloadDescription => self
                .description
                .view(tokens)
                .map(MultiplayerExtensionMessage::Description),
            Component::DownloadProgress => self
                .progress
                .view(tokens)
                .map(MultiplayerExtensionMessage::Progress),
            Component::MultiplayerManager => self
                .manager
                .view(tokens)
                .map(MultiplayerExtensionMessage::Manager),
            Component::None => widget::space().into(),
        };

        let slide: Element<'_, MultiplayerExtensionMessage> = SlideTransition::new(screen)
            .phase(self.phase)
            .direction(SlideDirection::Left)
            .into();

        container(slide)
            .padding(Padding::from(CONNECT_PADDING))
            .width(Length::Fixed(self.content_width))
            .into()
    }
}

impl Default for MultiplayerConnect {
    fn default() -> Self {
        Self::new()
    }
}

/// The multiplayer dialog's content.
#[derive(Debug, Clone)]
pub struct MultiplayerExtension {
    component: Component,
    connect: MultiplayerConnect,
}

impl MultiplayerExtension {
    pub fn new() -> Self {
        Self {
            component: Component::default(),
            connect: MultiplayerConnect::new(),
        }
    }

    pub fn component(mut self, component: Component) -> Self {
        self.component = component;
        self
    }

    /// The dialog body, with the phase and the two widths this panel gives it.
    pub fn connect(mut self, connect: MultiplayerConnect) -> Self {
        self.connect = connect;
        self
    }

    pub fn dialog_width(&self) -> f32 {
        match self.component {
            Component::MultiplayerManager => MANAGER_WIDTH,
            Component::DownloadProgress => DOWNLOAD_WIDTH,
            _ => DESCRIPTION_WIDTH,
        }
    }

    pub fn content_width(&self) -> f32 {
        (self.dialog_width() - 2.0 * DIALOG_PADDING).max(0.0)
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerExtensionMessage> {
        self.connect.view(tokens)
    }
}

impl Default for MultiplayerExtension {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{Component, MultiplayerExtension, MultiplayerExtensionMessage};
    use crate::graphics::Tokens;

    #[test]
    fn the_panel_width_follows_the_mounted_component() {
        assert_eq!(
            MultiplayerExtension::new()
                .component(Component::MultiplayerManager)
                .dialog_width(),
            600.0
        );
        assert_eq!(
            MultiplayerExtension::new()
                .component(Component::DownloadProgress)
                .dialog_width(),
            480.0
        );
        assert_eq!(
            MultiplayerExtension::new()
                .component(Component::DownloadDescription)
                .dialog_width(),
            580.0
        );
    }

    #[test]
    fn the_body_is_the_panel_less_its_padding() {
        let dialog = MultiplayerExtension::new().component(Component::MultiplayerManager);

        assert_eq!(dialog.content_width(), 568.0);
    }

    #[test]
    fn the_dialog_builds_whichever_component_is_mounted() {
        for component in [
            Component::None,
            Component::DownloadDescription,
            Component::DownloadProgress,
            Component::MultiplayerManager,
        ] {
            let dialog = MultiplayerExtension::new().component(component);

            let element: Element<'_, MultiplayerExtensionMessage, Theme> =
                dialog.view(Tokens::default());

            let _ = element;
        }
    }
}
