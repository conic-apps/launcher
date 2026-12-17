// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/dialogs/multiplayer/`: the Conic Nexus multiplayer dialog.
//!
//! The dialog's two halves follow two shapes. A component the caller holds — the
//! dialog and the manager — is built once and asked for its `view(&self,
//! tokens)`. A component a parent builds per frame — a screen, a player row, a
//! note — has no owner to borrow from, so its `view(self, tokens)` consumes it
//! and returns an element that borrows the data, not the component.

pub mod controller;
pub mod download_description;

pub mod download_progress;
pub mod multiplayer_extension;
pub mod multiplayer_manager;

pub use download_description::{
    MultiplayerDownloadDescription, MultiplayerDownloadDescriptionMessage,
};
pub use download_progress::{MultiplayerDownloadProgress, MultiplayerDownloadProgressMessage};
pub use multiplayer_extension::{
    Component, MultiplayerConnect, MultiplayerExtension, MultiplayerExtensionMessage,
};
pub use multiplayer_manager::{
    MultiplayerManager, MultiplayerManagerMessage, MultiplayerPlayer, Screen, screen,
    screen_direction,
};
