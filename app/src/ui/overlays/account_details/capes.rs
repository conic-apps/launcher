// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The cape picker: the list the account owns, and applying the one that is picked.

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use account::Account;

use crate::slint_backend::{AccountDetailsState, App, CapeItem};
use crate::ui::services::report::report;

use super::skin;

/// The account's capes, each cut to its front face, and the leading "no cape"
/// entry the view draws a ban glyph for.
///
/// Only a Microsoft profile carries capes, and one whose texture cannot be
/// decoded is dropped rather than shown as a blank.
pub(super) fn items(account: &Account) -> Vec<CapeItem> {
    let Account::Microsoft(account) = account else {
        return Vec::new();
    };
    // The server promises no order and reshuffles the profile on every cape
    // change, so the list is sorted to stay put across reloads: by the cape's
    // own name, then its id.
    let mut capes: Vec<_> = account.profile.capes.iter().collect();
    capes.sort_by(|a, b| a.alias.cmp(&b.alias).then_with(|| a.id.cmp(&b.id)));
    let mut items: Vec<CapeItem> = capes
        .into_iter()
        .filter_map(|cape| {
            let texture = crate::ui::components::account_avatar::decode_skin_url(&cape.url)?;
            let image = skin::cape_image(&texture)?;
            Some(CapeItem {
                image,
                none: false,
                id: cape.id.clone().into(),
                selected: cape.state == "ACTIVE",
            })
        })
        .collect();
    if !items.is_empty() {
        let any_active = items.iter().any(|cape| cape.selected);
        items.insert(
            0,
            CapeItem {
                image: Default::default(),
                none: true,
                id: "".into(),
                selected: !any_active,
            },
        );
    }
    items
}

/// Applies the cape `index` picks on Mojang's side.
///
/// Only a Microsoft cape can be applied, and the list is rebuilt from the
/// server's own answer, so a failed request leaves the previous selection in
/// place.
pub(super) fn select(ui: &App, index: i32) {
    let Some(Account::Microsoft(account)) = super::viewed() else {
        return;
    };
    let state = ui.global::<AccountDetailsState>();
    let Some(chosen) = state.get_capes().row_data(index.max(0) as usize) else {
        return;
    };
    if chosen.selected {
        return;
    }
    let cape_id = chosen.id.clone();
    let none = chosen.none;
    let uuid = account.profile.uuid;

    state.set_cape_loading(true);

    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        let result = if none {
            account::microsoft::clear_active_cape(uuid).await
        } else {
            account::microsoft::set_active_cape(uuid, &cape_id).await
        };
        report(&weak, move |ui| {
            let state = ui.global::<AccountDetailsState>();
            state.set_cape_loading(false);
            // Adopt the server's answer only if this account is still the shown one.
            let key = format!("microsoft-{uuid}");
            let applied = match result {
                Ok(updated) => {
                    let updated = Account::Microsoft(updated);
                    super::replace_viewed(&key, updated.clone()).then_some(updated)
                }
                Err(error) => {
                    log::error!("failed to change the active cape: {error}");
                    None
                }
            };
            // Rebuild from the account being shown, whether the request changed
            // it (the reloaded profile) or not (the previous selection).
            let account = applied.or_else(super::viewed);
            if let Some(account) = account {
                state.set_capes(ModelRc::new(VecModel::from(items(&account))));
            }
        });
    });
}
