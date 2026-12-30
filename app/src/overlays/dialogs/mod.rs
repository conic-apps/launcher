// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The dialogs the shell raises over the window.
//!
//! Confirmations are built from [`confirm_dialog::ConfirmDialog`] on the shared
//! [`PopupDialog`](popup_dialog::PopupDialog) widget; [`shell::Dialog`] is the
//! shell for the forms, lists and messages that are not confirmations.

pub mod controller;
pub mod shell;

pub use shell::Dialog;

pub mod confirm_cancel_task;
pub mod confirm_delete_account;
pub mod confirm_delete_instance;
pub mod confirm_delete_save;
pub mod confirm_dialog;
pub mod confirm_quit_app;
pub mod confirm_stop_game;
pub mod popup_dialog;
pub mod restart_required;

pub mod launch_errors;
pub mod licenses;
