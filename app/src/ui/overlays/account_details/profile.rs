// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The header: the viewed account's own fields, plus the Yggdrasil server name the
//! API answers with later.

use slint::{ComponentHandle, ModelRc, VecModel};

use account::Account;

use crate::slint_backend::{
    AccountActivity, AccountDay, AccountDetailsState, AccountMonthLabel, App,
};
use crate::ui::services::accounts;

use super::viewed;

/// Writes the viewed account into the global, or empties it when there is none.
pub(super) fn refresh(ui: &App) {
    let state = ui.global::<AccountDetailsState>();
    let Some(account) = viewed() else {
        state.set_has_account(false);
        state.set_stats_loaded(false);
        state.set_activities_empty(true);
        state.set_days(ModelRc::new(VecModel::from(Vec::<AccountDay>::new())));
        state.set_months(ModelRc::new(
            VecModel::from(Vec::<AccountMonthLabel>::new()),
        ));
        state.set_activities(ModelRc::new(VecModel::from(Vec::<AccountActivity>::new())));
        return;
    };

    state.set_has_account(true);
    state.set_viewed_key(account.id().to_string().into());
    state.set_name(account.get_profile_name().into());
    state.set_kind(account.kind().into());
    state.set_uuid(account.get_profile_uuid().into());
    state.set_auth_server(accounts::default_auth_server(&account).into());

    let (kind, year, month, day) = accounts::refresh_date(&account);
    state.set_refresh_kind(kind.into());
    state.set_refresh_year(year);
    state.set_refresh_month(month);
    state.set_refresh_day(day);

    state.set_avatar(
        crate::ui::components::account_avatar::account_head(Some(&account), 64).unwrap_or_default(),
    );

    super::skins::build(ui, &account);
    fetch_server_name(ui, &account);
    super::stats::fetch(ui, &account);
}

fn fetch_server_name(ui: &App, account: &Account) {
    let key = account.id().to_string();
    accounts::fetch_server_name(ui, account, move |ui, name| {
        let state = ui.global::<AccountDetailsState>();
        if state.get_viewed_key().as_str() != key.as_str() {
            return;
        }
        state.set_auth_server(name.into());
    });
}
