// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The app-wide Escape shortcut. Every transient surface must close too, so each
//! is closed through its own path (cancelling work and clearing models) rather
//! than by hiding it.

use slint::ComponentHandle;

use crate::slint_backend::{
    AccountAddState, AccountDetailsState, AccountSummaryState, App, CommandPaletteState,
    ContentState, CrashState, DeleteAccountState, DeleteInstanceState, DeleteSaveState, Dialogs,
    Dropdown, FocusManager, InstanceImportState, InstanceMenu, InstanceSettingsState,
    ModInstallState, MultiplayerState, MusicState, Navigation, NewsState, NotificationState,
    SettingsShell, TaskState,
};

pub(crate) fn setup(ui: &App) {
    let weak = ui.as_weak();
    ui.global::<Navigation>().on_escape(move || {
        let Some(ui) = weak.upgrade() else { return };
        let screen = ui.global::<Navigation>().get_current_screen();
        close(&ui);
        ui.global::<Navigation>().invoke_navigate("game".into());
        log::debug!(target: "shell", "escape: {screen} -> game");
    });
}

fn close(ui: &App) {
    // Surfaces with a close path of their own. These clear models and cancel
    // work, so they are used instead of writing their visibility flags.
    ui.global::<InstanceImportState>().invoke_cancel();
    ui.global::<ModInstallState>().invoke_cancel();
    ui.global::<AccountAddState>().invoke_close();
    ui.global::<NewsState>().invoke_close();
    ui.global::<ContentState>().invoke_close();
    ui.global::<CrashState>().set_visible(false);
    ui.global::<NotificationState>().invoke_close();
    // Previews are a second, independent layer: close the centre's cards and
    // drop the floating previews.
    ui.global::<NotificationState>().invoke_expire_all();
    ui.global::<TaskState>().invoke_dismiss_cancel();
    ui.global::<AccountDetailsState>().invoke_close();
    ui.global::<AccountSummaryState>().invoke_close();
    ui.global::<InstanceSettingsState>().invoke_close();
    ui.global::<MultiplayerState>().invoke_close();
    ui.global::<MusicState>().invoke_close_panel();
    ui.global::<SettingsShell>().set_overlay_open(false);
    ui.global::<CommandPaletteState>().invoke_close();
    ui.global::<InstanceMenu>().set_visible(false);
    ui.global::<Dropdown>().set_open(false);
    ui.global::<FocusManager>().invoke_clear();

    // The delete dialogs cancel through their own callbacks; the rest only
    // have the visibility flag.
    ui.global::<DeleteInstanceState>().invoke_cancel();
    ui.global::<DeleteSaveState>().invoke_cancel();
    ui.global::<DeleteAccountState>().invoke_cancel();
    let dialogs = ui.global::<Dialogs>();
    dialogs.set_account_add_visible(false);
    dialogs.set_create_instance_visible(false);
    dialogs.set_licenses_visible(false);
    dialogs.set_no_account_error_visible(false);
    dialogs.set_no_microsoft_account_error_visible(false);
    dialogs.set_account_refresh_failed_visible(false);
    dialogs.set_no_suitable_java_error_visible(false);
    dialogs.set_confirm_delete_instance_visible(false);
    dialogs.set_confirm_delete_save_visible(false);
    dialogs.set_confirm_quit_app_visible(false);
    dialogs.set_restart_required_visible(false);
    dialogs.set_confirm_delete_account_visible(false);
}
