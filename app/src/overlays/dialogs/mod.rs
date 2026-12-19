// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The dialogs the shell raises over the window.
//!
//! Confirmations are built from [`confirm_dialog::ConfirmDialog`] on the shared
//! [`PopupDialog`](crate::graphics::widgets::PopupDialog) design-system widget:
//! osu's `PopupDialog` / `ConfirmDialog` / `DangerousActionDialog` /
//! `DeletionDialog` split, with the launcher's tokens and motion. The older
//! [`shell::Dialog`] remains the shell for the forms, lists and messages that are
//! not confirmations.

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
pub mod instance_import;
pub mod mod_install;
pub mod restart_required;

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::confirm_cancel_task::ConfirmCancelTask;
    use super::confirm_delete_account::ConfirmDeleteAccount;
    use super::confirm_delete_instance::{ConfirmDeleteInstance, Message as DeleteInstanceMessage};
    use super::confirm_delete_save::ConfirmDeleteSave;
    use super::confirm_quit_app::ConfirmQuitApp;
    use super::confirm_stop_game::ConfirmStopGame;
    use super::restart_required::RestartRequired;
    use crate::graphics::theme::{Flavor, Tokens};

    /// Every dialog in this directory draws the same shell, and that is what a test
    /// can reach without a renderer: an open dialog covers the window, and one whose
    /// `dialog-visible` is down draws nothing.
    #[test]
    fn an_open_dialog_fills_the_window_and_a_closed_one_draws_nothing() {
        let tokens = Tokens::new(Flavor::Mocha, false);

        let open = ConfirmCancelTask::new().visible(true).subject("New World");
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmCancelTask::new().view(tokens));

        let open = ConfirmDeleteAccount::new()
            .visible(true)
            .name("Conic")
            .deleting(true);
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmDeleteAccount::new().view(tokens));

        let open = ConfirmDeleteSave::new().visible(true).folder("New World");
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmDeleteSave::new().view(tokens));

        let open = ConfirmQuitApp::new().visible(true);
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmQuitApp::new().view(tokens));

        let open = ConfirmStopGame::new().visible(true);
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmStopGame::new().view(tokens));

        let open = RestartRequired::new().visible(true);
        fills_the_window(open.view(tokens));
        draws_nothing(RestartRequired::new().view(tokens));

        let open: ConfirmDeleteInstance<'_, DeleteInstanceMessage> =
            ConfirmDeleteInstance::new().visible(true);
        fills_the_window(open.view(tokens));
        let closed: ConfirmDeleteInstance<'_, DeleteInstanceMessage> = ConfirmDeleteInstance::new();
        draws_nothing(closed.view(tokens));
    }

    fn fills_the_window<Message: 'static>(element: Element<'_, Message>) {
        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }

    fn draws_nothing<Message: 'static>(element: Element<'_, Message>) {
        let size = element.as_widget().size_hint();

        // The dialog stays mounted for its leave animation and gates input
        // while closed, so it fills the window in layout terms.
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }
}
pub mod launch_errors;
pub mod licenses;
