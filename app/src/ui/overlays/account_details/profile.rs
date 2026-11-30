// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The header: the viewed account's own fields, plus the Yggdrasil server name the
//! API answers with later.

use chrono::{Datelike, Local, TimeZone};
use slint::{ComponentHandle, ModelRc, VecModel};

use account::Account;

use crate::slint_backend::{
    AccountActivity, AccountDay, AccountDetailsState, AccountMonthLabel, App,
};
use crate::ui::services::report::report;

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
    state.set_viewed_key(account.key().into());
    state.set_name(account.get_profile_name().into());
    state.set_kind(account.kind().into());
    state.set_uuid(account.get_profile_uuid().into());
    state.set_auth_server(default_auth_server(&account).into());

    let (kind, year, month, day) = refresh_date(&account);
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

fn default_auth_server(account: &Account) -> String {
    if matches!(account, Account::Yggdrasil(_)) {
        "Yggdrasil".to_string()
    } else {
        String::new()
    }
}

/// The last token refresh, as `("year-month-day" | "never", y, m, d)`. A Microsoft
/// access token lives 24 hours from its refresh, so the refresh moment is the
/// expiry less that lifetime; a Yggdrasil account's `added_at` is its refresh.
fn refresh_date(account: &Account) -> (&'static str, i32, i32, i32) {
    let seconds = match account {
        Account::Microsoft(account) if account.expires_at > 86_400 => account.expires_at - 86_400,
        Account::Yggdrasil(account) => account.added_at,
        _ => return ("never", 0, 0, 0),
    };
    let Some(date) = Local.timestamp_opt(seconds as i64, 0).single() else {
        return ("never", 0, 0, 0);
    };
    let date = date.date_naive();
    (
        "year-month-day",
        date.year(),
        date.month() as i32,
        date.day() as i32,
    )
}

fn fetch_server_name(ui: &App, account: &Account) {
    let Account::Yggdrasil(account) = account else {
        return;
    };
    let api_root = account.api_root.clone();
    let key = format!("yggdrasil-{}", account.identifier);
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        let info = account::yggdrasil::yggdrasil_server::get_server_info(&api_root).await;
        report(&weak, move |ui| {
            let Ok(info) = info else { return };
            let state = ui.global::<AccountDetailsState>();
            if state.get_viewed_key().as_str() != key.as_str() {
                return;
            }
            if let Some(name) = info.meta.get("serverName").and_then(|name| name.as_str()) {
                state.set_auth_server(name.into());
            }
        });
    });
}
