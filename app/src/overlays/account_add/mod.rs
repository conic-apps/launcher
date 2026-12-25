// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The add-account overlay: the panel the account summary's last row opens, in
//! the window's top-right corner with the summary's own look and motion.
//!
//! The first page offers the three account types; selecting one swaps the
//! overlay to that service's flow. The controller below owns the asynchronous
//! work — Microsoft's browser listener, device code and login task, the
//! Yggdrasil server lookup, sign-in and profile chooser, and the offline write.

#[allow(clippy::module_inception)]
pub mod account_add;
pub mod account_add_microsoft;
pub mod account_add_offline;
pub mod account_add_yggdrasil;
mod action_button;
mod content_transition;
pub mod controller;

pub use account_add::{AccountAddOverlay, Message as OverlayMessage};
pub use account_add_microsoft::{AccountAddMicrosoft, Link, LoginProgress, MicrosoftView};
pub use account_add_offline::AccountAddOffline;
pub use account_add_yggdrasil::{AccountAddYggdrasil, YggdrasilProfileItem, YggdrasilView};
pub use controller::AccountAddFlow;

/// The three account types the add overlay offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Service {
    #[default]
    Microsoft,
    Yggdrasil,
    Offline,
}

/// Which page of the add overlay is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    /// The three account-type options.
    #[default]
    Options,
    Microsoft,
    Yggdrasil,
    Offline,
}
