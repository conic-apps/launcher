// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account details overlay: builds its state and answers its callbacks. The
//! account files are read synchronously so the header is drawn in the same frame;
//! the slower statistics and server-name reads land later.
//!
//! `profile` writes the header, `skins` the model and the skin files, `capes` the
//! cape picker, `stats` the graph and the activity list, `delete` the confirmation
//! and `skin` draws the image Slint cannot cut out itself.

mod capes;
mod delete;
mod profile;
mod skin;
mod skins;
mod stats;
mod wiring;

use std::cell::RefCell;

use slint::ComponentHandle;
use uuid::Uuid;

use account::Account;

use crate::slint_backend::{AccountDetailsState, App};
use crate::ui::services::accounts;

pub(crate) use wiring::setup;

// Kept here rather than in the global: the global carries the rendered fields,
// and an `Account` is not a Slint type.
thread_local! {
    /// The account the overlay looks at, which is the selected one until another
    /// is picked from its list.
    static VIEWED: RefCell<Option<Account>> = const { RefCell::new(None) };
}

fn viewed() -> Option<Account> {
    VIEWED.with(|cell| cell.borrow().clone())
}

fn set_viewed(account: Option<Account>) {
    VIEWED.with(|cell| *cell.borrow_mut() = account);
}

/// Shows `account` in place of the one `id` names, and reports whether it did:
/// a reply that races an account switch must not overwrite the newer account.
fn replace_viewed(id: Uuid, account: Account) -> bool {
    VIEWED.with(|cell| {
        if cell.borrow().as_ref().map(Account::id) == Some(id) {
            *cell.borrow_mut() = Some(account);
            true
        } else {
            false
        }
    })
}

/// Opens the overlay on the launcher's current account, or the first stored one.
pub(crate) fn open(ui: &App) {
    let stored = accounts::all();
    let shown = accounts::current().or_else(|| stored.first().cloned());
    set_viewed(shown);
    ui.global::<AccountDetailsState>().set_visible(true);
    profile::refresh(ui);
}

/// Called after the add-account dialog finishes: if the overlay is up, keep it
/// consistent with what was just written.
pub fn on_accounts_changed(ui: &App) {
    if !ui.global::<AccountDetailsState>().get_visible() {
        return;
    }
    let stored = accounts::all();
    let shown = viewed()
        .filter(|account| stored.iter().any(|other| other.id() == account.id()))
        .or_else(|| stored.first().cloned());
    set_viewed(shown);
    profile::refresh(ui);
}

fn select(ui: &App, key: &str) {
    let Ok(id) = Uuid::parse_str(key) else {
        return;
    };
    let Some(account) = accounts::all()
        .into_iter()
        .find(|account| account.id() == id)
    else {
        return;
    };
    // Choosing here is the same act as the title bar's chip: it changes the
    // launcher's *current* account, not just what the overlay is looking at, so
    // the chip and the launch screen follow. The overlay shows that account too.
    accounts::set_current(ui, &account);
    set_viewed(Some(account));
    profile::refresh(ui);
}
