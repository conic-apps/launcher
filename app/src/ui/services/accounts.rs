// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The accounts as the UI reaches them: the list, which one is current,
//! switching, and the facts about an account a surface renders.
//!
//! The store is the launcher's, not one surface's — the title bar chip, the game
//! screen, the launch flow and both account overlays read the same selection — so
//! these reads are here once rather than per overlay.

use chrono::{Datelike, Local, TimeZone};
use slint::ComponentHandle;

use account::Account;

use crate::slint_backend::{App, GameState};
use crate::ui::services::report::report;

/// Every stored account, in the order the account list itself shows them.
pub(crate) fn all() -> Vec<Account> {
    account::store().list()
}

/// The launcher's current account, or `None` when none is selected.
pub(crate) fn current() -> Option<Account> {
    account::store().selected()
}

/// Makes `account` the launcher's current account. Choosing is the same act
/// wherever it happens, so every surface goes through here.
pub(crate) fn set_current(ui: &App, account: &Account) {
    account::store().select(account.id());
    ui.global::<GameState>().invoke_refresh();
}

/// The last token refresh, as `("year-month-day" | "never", y, m, d)`. A Microsoft
/// access token lives 24 hours from its refresh, so the refresh moment is the
/// expiry less that lifetime; a Yggdrasil account's `added_at` is its refresh.
pub(crate) fn refresh_date(account: &Account) -> (&'static str, i32, i32, i32) {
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

/// The auth server an account is shown with before its Yggdrasil API answers: the
/// server's kind, since the store cannot name a server it has not asked.
pub(crate) fn default_auth_server(account: &Account) -> String {
    if matches!(account, Account::Yggdrasil(_)) {
        "Yggdrasil".to_string()
    } else {
        String::new()
    }
}

/// Asks a Yggdrasil account's API for its display name and hands the answer to
/// `apply` on the event loop. Nothing is fetched for any other kind of account.
pub(crate) fn fetch_server_name(
    ui: &App,
    account: &Account,
    apply: impl FnOnce(&App, String) + Send + 'static,
) {
    let Account::Yggdrasil(account) = account else {
        return;
    };
    let api_root = account.api_root.clone();
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        let info = account::yggdrasil::yggdrasil_server::get_server_info(&api_root).await;
        report(&weak, move |ui| {
            let Ok(info) = info else { return };
            let Some(name) = info.meta.get("serverName").and_then(|name| name.as_str()) else {
                return;
            };
            apply(&ui, name.to_string());
        });
    });
}
