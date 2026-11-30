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

use std::{cell::RefCell, rc::Rc};

use slint::ComponentHandle;

use account::Account;

use crate::slint_backend::{AccountDetailsState, App, GameState};

pub(crate) use wiring::setup;

// Kept here rather than in the global: the global carries the rendered fields,
// and an `Account` is not a Slint type.
thread_local! {
    static VIEWED: RefCell<Option<Account>> = const { RefCell::new(None) };
    /// The launcher's config, accessed on the UI thread only.
    static CONFIG: RefCell<Option<Rc<RefCell<config::Config>>>> = const { RefCell::new(None) };
}

fn config() -> Option<Rc<RefCell<config::Config>>> {
    CONFIG.with(|cell| cell.borrow().clone())
}

fn set_config(config: Rc<RefCell<config::Config>>) {
    CONFIG.with(|cell| *cell.borrow_mut() = Some(config));
}

fn viewed() -> Option<Account> {
    VIEWED.with(|cell| cell.borrow().clone())
}

fn set_viewed(account: Option<Account>) {
    VIEWED.with(|cell| *cell.borrow_mut() = account);
}

/// Shows `account` in place of the one `key` names, and reports whether it did:
/// a reply that races an account switch must not overwrite the newer account.
fn replace_viewed(key: &str, account: Account) -> bool {
    VIEWED.with(|cell| {
        if cell.borrow().as_ref().map(Account::key).as_deref() == Some(key) {
            *cell.borrow_mut() = Some(account);
            true
        } else {
            false
        }
    })
}

fn all_accounts() -> Vec<Account> {
    let accounts = account::list_accounts();
    accounts
        .microsoft
        .into_iter()
        .map(Account::Microsoft)
        .chain(accounts.offline.into_iter().map(Account::Offline))
        .chain(accounts.yggdrasil.into_iter().map(Account::Yggdrasil))
        .collect()
}

/// Opens the overlay on the launcher's current account, or the first stored one.
pub fn open(ui: &App) {
    let accounts = all_accounts();
    let current = config().and_then(|config| config.borrow().current_account.clone());
    let shown = current
        .filter(|account| accounts.iter().any(|stored| stored.key() == account.key()))
        .or_else(|| accounts.first().cloned());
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
    let accounts = all_accounts();
    let shown = viewed()
        .filter(|account| accounts.iter().any(|stored| stored.key() == account.key()))
        .or_else(|| accounts.first().cloned());
    set_viewed(shown);
    profile::refresh(ui);
}

fn select(ui: &App, key: &str) {
    let account = all_accounts()
        .into_iter()
        .find(|account| account.key() == key);
    let Some(account) = account else {
        return;
    };
    // Choosing here is the same act as the title bar's account chip: it changes the
    // launcher's *current* account, not just what the overlay is looking at, so the
    // chip and the launch screen follow. The overlay shows that account too.
    if let Some(config) = config() {
        config.borrow_mut().current_account = Some(account.clone());
        if let Err(error) = config::save_config(&config.borrow()) {
            log::warn!("failed to save the config: {error}");
        }
    }
    set_viewed(Some(account));
    ui.global::<GameState>().invoke_refresh();
    profile::refresh(ui);
}
