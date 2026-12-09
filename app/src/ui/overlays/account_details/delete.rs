// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Deleting the viewed account: the confirmation dialog, then the store's
//! removal, which clears the selection when it named that account.

use slint::ComponentHandle;

use account::Account;

use crate::slint_backend::{App, DeleteAccountState, Dialogs, GameState};
use crate::ui::services::report::report;

pub(super) fn open_dialog(ui: &App) {
    let Some(account) = super::viewed() else {
        return;
    };
    let state = ui.global::<DeleteAccountState>();
    state.set_key(account.id().to_string().into());
    state.set_name(account.get_profile_name().into());
    state.set_deleting(false);
    ui.global::<Dialogs>()
        .set_confirm_delete_account_visible(true);
}

pub(super) fn confirm(ui: &App) {
    let Some(account) = super::viewed() else {
        return;
    };
    ui.global::<DeleteAccountState>().set_deleting(true);
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        match &account {
            // A Yggdrasil account is dropped by its own module, which tells the
            // server first; the store owns the removal of the other two.
            Account::Microsoft(_) | Account::Offline(_) => {
                account::store().remove(account.id());
            }
            Account::Yggdrasil(account) => {
                if let Err(error) = account::yggdrasil::delete_account(account.clone()).await {
                    log::error!("failed to delete the account: {error}");
                }
            }
        }
        report(&weak, move |ui| {
            ui.global::<DeleteAccountState>().set_deleting(false);
            ui.global::<Dialogs>()
                .set_confirm_delete_account_visible(false);
            ui.global::<GameState>().invoke_refresh();
            super::on_accounts_changed(&ui);
        });
    });
}
