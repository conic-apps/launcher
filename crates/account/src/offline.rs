// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Locally created ("offline") accounts: no server, no token, no login.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{Account, error::*, store::store};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineAccount {
    /// The record this account is stored under.
    #[serde(default = "crate::fresh_id")]
    pub id: Uuid,
    pub name: String,
    /// The player's uuid, which the game derives from the name unless the user
    /// typed another one.
    pub uuid: Uuid,
    pub skin: Option<String>,
}

impl OfflineAccount {
    fn new(name: String, uuid: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            uuid,
            skin: None,
        }
    }
}

/// Adds an offline profile, replacing the one with the same uuid, and returns
/// the record id the store filed it under.
pub async fn add_account(name: String, uuid: Uuid) -> Result<Uuid> {
    Ok(store().upsert(Account::Offline(OfflineAccount::new(name, uuid))))
}

/// Stores a changed skin.
pub async fn update_account(account: OfflineAccount) -> Result<()> {
    store().upsert(Account::Offline(account));
    Ok(())
}
