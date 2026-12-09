// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The skin half of the overlay: the model it draws, the file a skin is exported
//! to and the local skin an offline account can set.

use base64::{Engine, engine::general_purpose::STANDARD};

use account::{Account, offline::OfflineAccount};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::slint_backend::{AccountDetailsState, App, GameState};
use crate::ui::services::report::report;

use super::skin;

/// What the `skin-action` callback asks for: `save` | `set` | `clear`.
pub(super) fn action(ui: &App, kind: &str) {
    match kind {
        "save" => save(ui),
        "set" => set_offline(ui),
        "clear" => clear_offline(ui),
        _ => {}
    }
}

fn save(ui: &App) {
    let Some(account) = super::viewed() else {
        return;
    };
    let Some(url) = crate::ui::components::account_avatar::account_skin_url(&account) else {
        return;
    };
    if !url.starts_with("data:") {
        return;
    }
    let picked = crate::ui::services::picker::save_file_named(ui, "Save skin", "skin.png");
    crate::support::runtime::spawn(async move {
        let Some(path) = picked.await else {
            return;
        };
        if let Err(error) = account::save_skin(url, path.to_string_lossy().to_string()).await {
            log::error!("failed to save the skin: {error}");
        }
    });
}

fn set_offline(ui: &App) {
    let Some(Account::Offline(account)) = super::viewed() else {
        return;
    };
    let picked = crate::ui::services::picker::pick_image_file_named(ui, "Select a skin");
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        let Some(path) = picked.await else {
            return;
        };
        let Ok(bytes) = std::fs::read(&path) else {
            log::warn!("failed to read {}", path.display());
            return;
        };
        let data = format!("data:image/png;base64,{}", STANDARD.encode(bytes));
        let mut account = account;
        account.skin = Some(data);
        report(&weak, move |ui| update_offline(&ui, account));
    });
}

fn clear_offline(ui: &App) {
    let Some(Account::Offline(account)) = super::viewed() else {
        return;
    };
    let mut account = account;
    account.skin = None;
    update_offline(ui, account);
}

fn update_offline(ui: &App, account: OfflineAccount) {
    let key = format!("offline-{}", account.uuid);
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        if let Err(error) = account::offline::update_account(account.clone()).await {
            log::error!("failed to update the offline account: {error}");
            return;
        }
        report(&weak, move |ui| {
            let account = Account::Offline(account);
            super::replace_viewed(&key, account.clone());
            if let Some(config) = crate::ui::services::accounts::config() {
                let same = config
                    .borrow()
                    .current_account
                    .as_ref()
                    .is_some_and(|current| current.key() == key);
                if same {
                    config.borrow_mut().current_account = Some(account);
                    if let Err(error) = config::save_config(&config.borrow()) {
                        log::warn!("failed to save the config: {error}");
                    }
                }
            }
            ui.global::<GameState>().invoke_refresh();
            super::profile::refresh(&ui);
        });
    });
}

pub(super) fn build(ui: &App, account: &Account) {
    let state = ui.global::<AccountDetailsState>();
    let uuid = account.get_profile_uuid();
    let own_skin = decode(account);

    let (model, has_own_skin) = match own_skin {
        Some(skin) => {
            let slim = slim_for(account, &skin);
            (Some(skin::model_image(&skin, slim)), true)
        }
        None => {
            let image = crate::ui::components::account_avatar::get_default_skin(&uuid)
                .and_then(|default| {
                    crate::ui::components::account_avatar::decode(default.texture_bytes())
                })
                .map(|skin| {
                    let slim = crate::ui::components::account_avatar::get_default_skin(&uuid)
                        .map(|default| default.is_slim())
                        .unwrap_or_else(|| skin::detect_slim(&skin));
                    skin::model_image(&skin, slim)
                });
            (image, false)
        }
    };
    state.set_has_skin(model.is_some());
    state.set_skin_model(model.unwrap_or_default());

    let capes = super::capes::items(account);
    state.set_capes(ModelRc::new(VecModel::from(capes)));

    // Export needs the skin as a `data:` URL (only a Microsoft profile stores
    // one); setting and clearing a local skin is an offline-account idea.
    state.set_can_save_skin(has_own_skin && is_data_url(account));
    state.set_can_set_skin(matches!(account, Account::Offline(_)));
    state.set_can_clear_skin(matches!(
        account,
        Account::Offline(OfflineAccount { skin: Some(_), .. })
    ));
}

fn is_data_url(account: &Account) -> bool {
    crate::ui::components::account_avatar::account_skin_url(account)
        .is_some_and(|url| url.starts_with("data:"))
}

/// The account's own skin, if it is stored somewhere decodable (a `data:` URL,
/// or an offline account's local file).
fn decode(account: &Account) -> Option<image::RgbaImage> {
    let url = crate::ui::components::account_avatar::account_skin_url(account)?;
    if let Some(image) = crate::ui::components::account_avatar::decode_skin_url(&url) {
        return Some(image);
    }
    // An offline account's skin may be a path on disk.
    if matches!(account, Account::Offline(_)) {
        let path = std::path::Path::new(&url);
        if path.is_file() {
            return std::fs::read(path)
                .ok()
                .and_then(|bytes| crate::ui::components::account_avatar::decode(&bytes));
        }
    }
    None
}

/// Whether a skin texture is a slim model, using the account's own metadata and
/// falling back to the arm's pixel width.
fn slim_for(account: &Account, skin: &image::RgbaImage) -> bool {
    if let Account::Microsoft(account) = account
        && let Some(skin) = account.profile.skins.first()
    {
        return skin.variant == "slim";
    }
    skin::detect_slim(skin)
}
