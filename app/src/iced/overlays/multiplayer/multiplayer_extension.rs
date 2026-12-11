// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `multiplayer/multiplayer-extension.slint`: the multiplayer dialog — the
//! mounted component, swapped with a left slide, inside a panel that changes
//! width per component.
//!
//! `MultiplayerConnect` runs the same out-in machine as the create-instance
//! dialog: `component` is the screen asked for, `shown` the one mounted, and the
//! 80ms leave plus the 16ms frame before `shown` are timers a `view` cannot run.
//! The caller owns the beat and hands the mounted screen's half over through
//! [`MultiplayerConnect::phase`].
//!
//! `MultiplayerExtension` hosts the panel. Two of its bindings belong to the
//! dialog shell (`ui/overlays/shell/dialog.slint`, the shell wave):
//! `dialog-visible` and `dismissed`. The third, `dialog-height:
//! body.preferred-height + 32px`, cannot be a property of a `view` either —
//! iced measures after the fact — so the panel's height is the host's, and
//! [`MultiplayerExtension::dialog_width`] is what this module can state.
//!
//! `@tr()` strings do not appear here; the screens carry their own.

use iced::widget::{self, container};
use iced::{Element, Length, Padding};

use crate::iced_frontend::graphics::components::slide_transition::SlideTransition;
use crate::iced_frontend::graphics::components::slide_transition::{
    Direction as SlideDirection, Phase as SlidePhase,
};
use crate::iced_frontend::graphics::theme::Tokens;

use super::download_description::{
    MultiplayerDownloadDescription, MultiplayerDownloadDescriptionMessage,
};
use super::download_progress::{MultiplayerDownloadProgress, MultiplayerDownloadProgressMessage};
use super::multiplayer_manager::{MultiplayerManager, MultiplayerManagerMessage};

/// `MultiplayerConnect`'s `padding: 8px`.
const CONNECT_PADDING: f32 = 8.0;

/// `dialog-width: 600px` for the manager, 480px for the download, and 580px for
/// the description.
const MANAGER_WIDTH: f32 = 600.0;
const DOWNLOAD_WIDTH: f32 = 480.0;
const DESCRIPTION_WIDTH: f32 = 580.0;

/// The panel's own 16px padding: `dialog-width` less this is what the connect
/// body is given.
const DIALOG_PADDING: f32 = 16.0;

/// `MultiplayerState.component`: which body the dialog has mounted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum Component {
    /// `""`: nothing mounted, which is what a closed dialog leaves behind.
    #[default]
    None,
    /// `"downloadDescription"`.
    DownloadDescription,
    /// `"downloadProgress"`.
    DownloadProgress,
    /// `"multiplayerManager"`.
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
pub struct MultiplayerConnect<'a> {
    shown: Component,
    phase: SlidePhase,
    content_width: f32,
    description: MultiplayerDownloadDescription,
    progress: MultiplayerDownloadProgress<'a>,
    manager: MultiplayerManager<'a>,
}

impl<'a> MultiplayerConnect<'a> {
    /// The `.slint` component's defaults: nothing mounted, at rest.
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

    /// `shown`: the component actually mounted, following `component` only after
    /// the leave. Driving the leave from the mounted component is what makes it
    /// play.
    pub fn shown(mut self, shown: Component) -> Self {
        self.shown = shown;
        self
    }

    /// `phase`: which half of the slide the mounted component is playing. The
    /// `.slint` always slides left here.
    pub fn phase(mut self, phase: SlidePhase) -> Self {
        self.phase = phase;
        self
    }

    /// `content-width`: the panel minus its 16px padding.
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
    pub fn progress(mut self, progress: MultiplayerDownloadProgress<'a>) -> Self {
        self.progress = progress;
        self
    }

    /// The `multiplayerManager` screen.
    pub fn manager(mut self, manager: MultiplayerManager<'a>) -> Self {
        self.manager = manager;
        self
    }

    /// `content-width - 16px`: the width a screen fills once this body's own 8px
    /// padding is taken off, which the two screens that size a button from their
    /// root width need.
    pub fn screen_width(&self) -> f32 {
        (self.content_width - 2.0 * CONNECT_PADDING).max(0.0)
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, MultiplayerExtensionMessage> {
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

impl Default for MultiplayerConnect<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The multiplayer dialog's content.
#[derive(Debug, Clone)]
pub struct MultiplayerExtension<'a> {
    component: Component,
    connect: MultiplayerConnect<'a>,
}

impl<'a> MultiplayerExtension<'a> {
    /// The `.slint` component's defaults: the description screen's 580px panel.
    pub fn new() -> Self {
        Self {
            component: Component::default(),
            connect: MultiplayerConnect::new(),
        }
    }

    /// `MultiplayerState.component`: which body is asked for. The dialog's width
    /// follows it at once, before the slide plays.
    pub fn component(mut self, component: Component) -> Self {
        self.component = component;
        self
    }

    /// The dialog body, with the phase and the two widths this panel gives it.
    pub fn connect(mut self, connect: MultiplayerConnect<'a>) -> Self {
        self.connect = connect;
        self
    }

    /// `dialog-width`: the manager needs 600px, the download 480px and the
    /// description 580px.
    pub fn dialog_width(&self) -> f32 {
        match self.component {
            Component::MultiplayerManager => MANAGER_WIDTH,
            Component::DownloadProgress => DOWNLOAD_WIDTH,
            _ => DESCRIPTION_WIDTH,
        }
    }

    /// `dialog.content-width`: the panel less its 16px padding, which is what
    /// [`MultiplayerConnect::content_width`] takes.
    pub fn content_width(&self) -> f32 {
        (self.dialog_width() - 2.0 * DIALOG_PADDING).max(0.0)
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, MultiplayerExtensionMessage> {
        self.connect.view(tokens)
    }
}

impl Default for MultiplayerExtension<'_> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{Component, MultiplayerExtension, MultiplayerExtensionMessage};
    use crate::iced_frontend::graphics::Tokens;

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
