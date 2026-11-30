// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The overlay's callbacks, registered on `AccountDetailsState` and the delete
//! confirmation's state. Nothing here holds state of its own.

use std::{cell::RefCell, rc::Rc};

use slint::ComponentHandle;

use crate::slint_backend::{AccountDetailsState, App, DeleteAccountState, Dialogs};

use super::{capes, delete, select, set_config, skins};

pub(crate) fn setup(ui: &App, config: Rc<RefCell<config::Config>>) {
    set_config(config);
    let state = ui.global::<AccountDetailsState>();
    {
        let weak = ui.as_weak();
        state.on_close(move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<AccountDetailsState>().set_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_select_account(move |key| {
            if let Some(ui) = weak.upgrade() {
                select(&ui, key.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_add_account(move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<Dialogs>().set_account_add_visible(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_delete_account(move || {
            if let Some(ui) = weak.upgrade() {
                delete::open_dialog(&ui);
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_skin_action(move |kind| {
            if let Some(ui) = weak.upgrade() {
                skins::action(&ui, kind.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_select_cape(move |index| {
            if let Some(ui) = weak.upgrade() {
                capes::select(&ui, index);
            }
        });
    }

    let confirmation = ui.global::<DeleteAccountState>();
    {
        let weak = ui.as_weak();
        confirmation.on_cancel(move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<Dialogs>()
                    .set_confirm_delete_account_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        confirmation.on_confirm(move || {
            if let Some(ui) = weak.upgrade() {
                delete::confirm(&ui);
            }
        });
    }
}
