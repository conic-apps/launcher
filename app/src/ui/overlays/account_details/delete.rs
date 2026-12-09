// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Deleting the viewed account: the confirmation dialog, then the account crate's
//! delete, then the config's current account if that was the one.

use slint::ComponentHandle;

use account::Account;

use crate::slint_backend::{App, DeleteAccountState, Dialogs, GameState};
use crate::ui::services::report::report;

pub(super) fn open_dialog(ui: &App) {
    let Some(account) = super::viewed() else {
        return;
    };
    let state = ui.global::<DeleteAccountState>();
    state.set_key(account.key().into());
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
        let result = match &account {
            Account::Microsoft(account) => {
                account::microsoft::delete_account(account.profile.uuid).await
            }
            Account::Offline(account) => account::offline::delete_account(account.uuid).await,
            Account::Yggdrasil(account) => {
                account::yggdrasil::delete_account(account.clone()).await
            }
        };
        if let Err(error) = result {
            log::error!("failed to delete the account: {error}");
        }
        let key = account.key();
        report(&weak, move |ui| {
            ui.global::<DeleteAccountState>().set_deleting(false);
            ui.global::<Dialogs>()
                .set_confirm_delete_account_visible(false);
            if let Some(config) = crate::ui::services::accounts::config() {
                let same = config
                    .borrow()
                    .current_account
                    .as_ref()
                    .is_some_and(|account| account.key() == key);
                if same {
                    config.borrow_mut().current_account = None;
                    if let Err(error) = config::save_config(&config.borrow()) {
                        log::warn!("failed to save the config: {error}");
                    }
                }
            }
            ui.global::<GameState>().invoke_refresh();
            super::on_accounts_changed(&ui);
        });
    });
}
