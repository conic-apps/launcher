// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-import-instances.slint`: the last step — the import
//! button, and the two "create a blank instance" buttons under it.
//!
//! `ImportButton` is 240×36 with a white wash over its fill, painted red once an
//! attempt has failed and held at 70% while one is running. The wash is a
//! separate `Rectangle` in the `.slint` so the error variant can repaint the fill
//! underneath it; [`PointerFill`] keeps that order.
//!
//! The `.slint` gives the "Import instances" button no click handler — the
//! comment calls it a known dead button — so it is drawn here without a message,
//! with its wash and its pointer state, exactly as dead as it was.
//!
//! `SetupWizardState`'s four flags arrive as properties: `creating-release` and
//! `release-error` (and their snapshot twins) are Rust's to set while it fetches
//! the Mojang manifest and writes the `instance.toml`, and `created-release`
//! doubles as the button's label once it has. The two names a new instance is
//! created under are `@tr` strings in the global; they are the adapter's, so the
//! labels here are the source strings.

use std::time::Duration;

use crate::iced_frontend::i18n::tr;

use iced::widget::{Space, column, row};
use iced::{Color, Element, Length};

use crate::iced_frontend::graphics::Tokens;

use super::pointer_fill::{Durations, PointerFill, centred};
use super::wizard_text::{WizardMessage, WizardTitle};

/// The button's box, radius and the wash it layers over its fill.
const BUTTON_WIDTH: f32 = 240.0;
const BUTTON_HEIGHT: f32 = 36.0;
const BUTTON_RADIUS: f32 = 8.0;
const WASH_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0x2f as f32 / 255.0);
const WASH_PRESSED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0x6f as f32 / 255.0);

/// The button's label: `font-size: 12px`.
const LABEL_SIZE: f32 = 12.0;
/// `opacity: inactive ? 0.7 : 1.0`.
const INACTIVE_OPACITY: f32 = 0.7;

/// `animate background { duration: 100ms }`.
const DURATION: Duration = Duration::from_millis(100);

/// The transparent `Rectangle`s the `.slint` uses as margins, and the gap between
/// the two create buttons.
const GAP: f32 = 12.0;
const BUTTON_GAP: f32 = 16.0;

/// This step's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `create-latest-release`.
    CreateRelease,
    /// `create-latest-snapshot`.
    CreateSnapshot,
}

/// One import/create button.
pub struct ImportButton<'a> {
    text: &'a str,
    error: bool,
    inactive: bool,
    on_press: Option<Message>,
}

impl<'a> ImportButton<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            error: false,
            inactive: false,
            on_press: None,
        }
    }

    /// `text`.
    pub fn text(mut self, text: &'a str) -> Self {
        self.text = text;
        self
    }

    /// `error`: paints the button red, over the lavender.
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// `inactive`: 70% opacity, and the pointer stops reaching it.
    pub fn inactive(mut self, inactive: bool) -> Self {
        self.inactive = inactive;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let opacity = if self.inactive { INACTIVE_OPACITY } else { 1.0 };
        let fill = if self.error {
            tokens.red
        } else {
            tokens.lavender
        };

        let mut button = PointerFill::new(centred(
            iced::widget::text(self.text)
                .size(LABEL_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.text_inverse, opacity)),
        ))
        .rest(fill)
        .hover(fill)
        .press(fill)
        .wash(WASH_HOVER, WASH_PRESSED)
        .border(iced::Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: BUTTON_RADIUS.into(),
        })
        .size(Length::Fixed(BUTTON_WIDTH), BUTTON_HEIGHT)
        .opacity(opacity)
        .enabled(!self.inactive)
        .durations(Durations::uniform(DURATION));

        if let Some(message) = &self.on_press {
            button = button.on_press(message.clone());
        }

        button.into()
    }
}

/// The import instances step.
pub struct SetupImportInstances<'a> {
    creating_release: bool,
    creating_snapshot: bool,
    release_error: bool,
    snapshot_error: bool,
    created_release: &'a str,
    created_snapshot: &'a str,
}

impl<'a> SetupImportInstances<'a> {
    pub fn new() -> Self {
        Self {
            creating_release: false,
            creating_snapshot: false,
            release_error: false,
            snapshot_error: false,
            created_release: "",
            created_snapshot: "",
        }
    }

    /// `SetupWizardState.creating-release`.
    pub fn creating_release(mut self, creating: bool) -> Self {
        self.creating_release = creating;
        self
    }

    /// `SetupWizardState.creating-snapshot`.
    pub fn creating_snapshot(mut self, creating: bool) -> Self {
        self.creating_snapshot = creating;
        self
    }

    /// `SetupWizardState.release-error`: never cleared, so a failed attempt stays
    /// red for the rest of the session.
    pub fn release_error(mut self, error: bool) -> Self {
        self.release_error = error;
        self
    }

    /// `SetupWizardState.snapshot-error`.
    pub fn snapshot_error(mut self, error: bool) -> Self {
        self.snapshot_error = error;
        self
    }

    /// `SetupWizardState.created-release`: the version the instance is on, or
    /// empty; the button reads it as its label.
    pub fn created_release(mut self, version: &'a str) -> Self {
        self.created_release = version;
        self
    }

    /// `SetupWizardState.created-snapshot`.
    pub fn created_snapshot(mut self, version: &'a str) -> Self {
        self.created_snapshot = version;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let release = ImportButton::new(create_label(
            self.release_error,
            self.creating_release,
            self.created_release,
            tr(
                "SetupImportInstances",
                "Create instance with latest release",
            ),
        ))
        .error(self.release_error)
        .inactive(self.creating_release || self.release_error)
        .on_press(Message::CreateRelease)
        .view(tokens);

        let snapshot = ImportButton::new(create_label(
            self.snapshot_error,
            self.creating_snapshot,
            self.created_snapshot,
            tr(
                "SetupImportInstances",
                "Create instance with latest snapshot",
            ),
        ))
        .error(self.snapshot_error)
        .inactive(self.creating_snapshot || self.snapshot_error)
        .on_press(Message::CreateSnapshot)
        .view(tokens);

        column![
            WizardTitle::new(tr("SetupImportInstances", "Import instances")).view(tokens),
            WizardMessage::new(
                tr("SetupImportInstances", "Import previously played instances from other launchers to get started quickly")
            )
            .view(tokens),
            margin(),
            centred(ImportButton::new(tr("SetupImportInstances", "Import instances")).view(tokens)),
            margin(),
            WizardMessage::new(
                tr("SetupImportInstances", "If you're new to Minecraft, you can also create a blank instance with the latest version right away")
            )
            .view(tokens),
            margin(),
            centred(row![release, snapshot].spacing(BUTTON_GAP)),
            margin(),
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for SetupImportInstances<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The label a create button carries: the error, the wait, the version it
/// created, or its own name.
fn create_label<'a>(error: bool, creating: bool, created: &'a str, idle: &'a str) -> &'a str {
    if error {
        tr("SetupImportInstances", "An error occurred")
    } else if creating {
        tr("SetupImportInstances", "Creating...")
    } else if created.is_empty() {
        idle
    } else {
        created
    }
}

/// A `Rectangle { width: 100%; height: 12px; background: transparent }`.
fn margin() -> Element<'static, Message> {
    Space::new()
        .width(Length::Fill)
        .height(Length::Fixed(GAP))
        .into()
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
