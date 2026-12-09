// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account summary: the panel the title bar's account chip opens. It shows the
//! current account, the other stored ones and the way into the add-account dialog,
//! and it is the account details' own entrance.
//!
//! The account files are read synchronously, so the panel is drawn whole in the
//! frame it opens in; only a Yggdrasil server's display name lands later.

mod wiring;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::slint_backend::{AccountItem, AccountSummaryState, App, Dialogs};
use crate::ui::services::accounts;

pub(crate) use wiring::setup;

/// Opens the panel in the window's top-right corner.
pub(crate) fn open(ui: &App) {
    ui.global::<AccountSummaryState>().set_visible(true);
    refresh(ui);
}

/// Rewrites the panel from the config and the stored accounts.
fn refresh(ui: &App) {
    let state = ui.global::<AccountSummaryState>();
    let Some(current) = accounts::current() else {
        state.set_has_account(false);
        state.set_key("".into());
        state.set_others(ModelRc::new(VecModel::from(Vec::<AccountItem>::new())));
        return;
    };

    let key = current.id().to_string();
    state.set_has_account(true);
    state.set_key(key.clone().into());
    state.set_name(current.get_profile_name().into());
    state.set_kind(current.kind().into());
    state.set_uuid(current.get_profile_uuid().into());
    state.set_auth_server(accounts::default_auth_server(&current).into());
    state.set_avatar(
        crate::ui::components::account_avatar::account_head(Some(&current), 44).unwrap_or_default(),
    );

    let (kind, year, month, day) = accounts::refresh_date(&current);
    state.set_refresh_kind(kind.into());
    state.set_refresh_year(year);
    state.set_refresh_month(month);
    state.set_refresh_day(day);

    let others: Vec<AccountItem> = accounts::all()
        .into_iter()
        .filter(|account| account.id().to_string() != key)
        .map(|account| AccountItem {
            key: account.id().to_string().into(),
            name: account.get_profile_name().into(),
            kind: account.kind().into(),
            avatar: crate::ui::components::account_avatar::account_head(Some(&account), 24)
                .unwrap_or_default(),
        })
        .collect();
    state.set_others(ModelRc::new(VecModel::from(others)));

    accounts::fetch_server_name(ui, &current, move |ui, name| {
        let state = ui.global::<AccountSummaryState>();
        if state.get_key().as_str() != key.as_str() {
            return;
        }
        state.set_auth_server(name.into());
    });
}

/// Picks another stored account. This is the same act as the chip's switcher: it
/// changes the launcher's current account, which the chip shows at once.
///
/// The panel closes, as the chip's own switcher does. Picking is done, and a menu
/// whose rows are rebuilt under the pointer is one the next click can land in by
/// accident.
fn select(ui: &App, key: &str) {
    let Some(account) = accounts::all()
        .into_iter()
        .find(|account| account.id().to_string() == key)
    else {
        return;
    };
    accounts::set_current(ui, &account);
    ui.global::<AccountSummaryState>().set_visible(false);
}

/// The current account's card: the account details overlay, which is drawn over
/// any screen and must not have this panel on top of it.
fn details(ui: &App) {
    ui.global::<AccountSummaryState>().set_visible(false);
    crate::ui::overlays::account_details::open(ui);
}

fn add(ui: &App) {
    ui.global::<AccountSummaryState>().set_visible(false);
    ui.global::<Dialogs>().set_account_add_visible(true);
}
