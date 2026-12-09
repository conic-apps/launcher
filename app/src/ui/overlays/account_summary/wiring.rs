// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The summary's callbacks, registered on `AccountSummaryState`. Nothing here
//! holds state of its own.

use slint::ComponentHandle;

use crate::slint_backend::{AccountSummaryState, App};

use super::{add, details, open, select};

pub(crate) fn setup(ui: &App) {
    let state = ui.global::<AccountSummaryState>();
    {
        let weak = ui.as_weak();
        state.on_open(move || {
            if let Some(ui) = weak.upgrade() {
                open(&ui);
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_close(move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<AccountSummaryState>().set_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        state.on_details(move || {
            if let Some(ui) = weak.upgrade() {
                details(&ui);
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
                add(&ui);
            }
        });
    }
}
