// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account model and the flows that create and refresh accounts:
//! Microsoft (OAuth → Xbox Live → XSTS → Minecraft services), offline profiles,
//! and Yggdrasil (authlib-injector) servers.
//!
//! Every account and the selection live in [`store()`]; nothing else keeps a copy
//! of either.

use base64::{Engine, engine::general_purpose};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::microsoft::MicrosoftAccount;
use crate::offline::OfflineAccount;
use crate::yggdrasil::YggdrasilAccount;

pub mod authcode;
mod error;
pub mod microsoft;
mod microsoft_task;
pub mod offline;
mod store;
pub mod yggdrasil;

pub use error::*;
pub use microsoft_task::{LoginRequest, LoginTaskState};
pub use store::{AccountStore, store};

/// What an offline profile passes as its access token. The game asks every
/// profile for one and a server that does not authenticate ignores it.
const OFFLINE_ACCESS_TOKEN: &str = "114514";

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum Account {
    Microsoft(MicrosoftAccount),
    Offline(OfflineAccount),
    Yggdrasil(YggdrasilAccount),
}

impl Account {
    /// The record this account is stored under, which is what the selection and
    /// the interface name it by. It survives a refresh, a rename and a move to
    /// another Yggdrasil server.
    pub fn id(&self) -> Uuid {
        match self {
            Account::Microsoft(account) => account.id,
            Account::Offline(account) => account.id,
            Account::Yggdrasil(account) => account.id,
        }
    }

    pub(crate) fn set_id(&mut self, id: Uuid) {
        match self {
            Account::Microsoft(account) => account.id = id,
            Account::Offline(account) => account.id = id,
            Account::Yggdrasil(account) => account.id = id,
        }
    }

    /// Whether two records stand for the same account, which is what makes a
    /// second sign-in replace the first instead of being added beside it.
    ///
    /// The profile alone is not enough for Yggdrasil: the same profile id exists
    /// on every server that knows it.
    pub(crate) fn same_account(&self, other: &Self) -> bool {
        match (self, other) {
            (Account::Microsoft(a), Account::Microsoft(b)) => a.profile.uuid == b.profile.uuid,
            (Account::Offline(a), Account::Offline(b)) => a.uuid == b.uuid,
            (Account::Yggdrasil(a), Account::Yggdrasil(b)) => {
                a.profile.id == b.profile.id && yggdrasil::same_api_root(&a.api_root, &b.api_root)
            }
            _ => false,
        }
    }

    pub fn get_profile_name(&self) -> String {
        match self {
            Account::Microsoft(account) => account.profile.profile_name.to_string(),
            Account::Yggdrasil(account) => account.profile.name.to_string(),
            Account::Offline(account) => account.name.to_string(),
        }
    }

    pub fn get_profile_uuid(&self) -> String {
        match self {
            Account::Microsoft(account) => account.profile.uuid.to_string(),
            Account::Yggdrasil(account) => account.profile.id.to_string(),
            Account::Offline(account) => account.uuid.to_string(),
        }
    }

    pub fn get_access_token(&self) -> String {
        match self {
            Account::Microsoft(account) => account.minecraft_access_token.to_string(),
            Account::Yggdrasil(account) => account.access_token.to_string(),
            Account::Offline(_) => OFFLINE_ACCESS_TOKEN.to_string(),
        }
    }

    /// The `--userType` a launch passes to the game: `msa` for a Microsoft
    /// account, `mojang` for everything else.
    pub fn get_user_type(&self) -> String {
        match self {
            Account::Microsoft(_) => "msa".to_string(),
            Account::Yggdrasil(_) => "mojang".to_string(),
            Account::Offline(_) => "mojang".to_string(),
        }
    }

    /// The account type: `Microsoft`, `Offline` or `Yggdrasil` — the tag
    /// [`Account`] serializes itself under.
    pub fn kind(&self) -> &'static str {
        match self {
            Account::Microsoft(_) => "Microsoft",
            Account::Offline(_) => "Offline",
            Account::Yggdrasil(_) => "Yggdrasil",
        }
    }
}

/// Refreshes `account` when its token is close to expiry, storing what the flow
/// rotated.
///
/// `None` means the account needed no refresh — an offline profile, or a
/// Yggdrasil session the server still accepts.
pub async fn refresh(account: &Account) -> Result<Option<Account>> {
    match account {
        Account::Microsoft(account) => {
            let refreshed = microsoft::refresh_account(account, false).await?;
            Ok(Some(Account::Microsoft(refreshed)))
        }
        Account::Yggdrasil(account) => {
            if yggdrasil::yggdrasil_user_api::validate(account.clone()).await? {
                return Ok(None);
            }
            let refreshed = yggdrasil::yggdrasil_user_api::refresh(account.clone()).await?;
            let refreshed = Account::Yggdrasil(refreshed);
            store().upsert(refreshed.clone());
            Ok(Some(refreshed))
        }
        Account::Offline(_) => Ok(None),
    }
}

/// A record id for an account deserialized from a file that has none — which is
/// what a list written before the store existed looks like.
pub(crate) fn fresh_id() -> Uuid {
    Uuid::new_v4()
}

/// Writes a skin handed over as a `data:` URL to `path`.
///
/// The value is a Microsoft profile's `skins[].url` — a base64 PNG, with or
/// without the `data:image/png;base64,` prefix.
pub async fn save_skin(base64_skin_url: String, path: String) -> Result<()> {
    let data = base64_skin_url
        .split_once(',')
        .map(|(_, data)| data)
        .unwrap_or(&base64_skin_url)
        .to_string();
    let bytes = general_purpose::STANDARD_NO_PAD
        .decode(&data)
        .or_else(|_| general_purpose::STANDARD.decode(data))?;
    tokio::fs::write(path, bytes).await?;
    Ok(())
}

/// The UUID Minecraft derives for an offline player of `username`.
///
/// The MD5 of `OfflinePlayer:<name>` with the version/variant bits of a
/// name-based (v3) UUID set — the same value the game computes for itself, so
/// an offline profile identifies as the same player on a server.
pub fn get_uuid_from_username(username: &str) -> Uuid {
    let digest = Md5::digest(format!("OfflinePlayer:{username}").as_bytes());
    let mut bytes: [u8; 16] = digest.into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}
