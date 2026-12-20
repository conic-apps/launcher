// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account model and the flows that create and refresh accounts:
//! Microsoft (OAuth → Xbox Live → XSTS → Minecraft services), offline profiles,
//! and Yggdrasil (authlib-injector) servers.
//!
//! Every account and the selection live in [`store()`]; nothing else keeps a copy
//! of either.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use base64::{Engine, engine::general_purpose};
use md5::{Digest, Md5};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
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

/// What the last completed refresh of an account left behind.
struct Completion {
    at: Instant,
    outcome: std::result::Result<(), String>,
}

/// One account's refresh lock: at most one flow runs, and a `watch` version wakes
/// every caller waiting for it.
struct SlotState {
    in_flight: bool,
    completion: Option<Completion>,
    version: u64,
}

struct RefreshSlot {
    state: Mutex<SlotState>,
    changed: watch::Sender<u64>,
}

fn refresh_slot(id: Uuid) -> Arc<RefreshSlot> {
    static SLOTS: Lazy<Mutex<HashMap<Uuid, Arc<RefreshSlot>>>> =
        Lazy::new(|| Mutex::new(HashMap::new()));

    let mut slots = SLOTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    slots
        .entry(id)
        .or_insert_with(|| {
            let (changed, _receiver) = watch::channel(0);
            Arc::new(RefreshSlot {
                state: Mutex::new(SlotState {
                    in_flight: false,
                    completion: None,
                    version: 0,
                }),
                changed,
            })
        })
        .clone()
}

fn lock_state(slot: &RefreshSlot) -> std::sync::MutexGuard<'_, SlotState> {
    slot.state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn outcome_to_result(
    outcome: &std::result::Result<(), String>,
    id: Uuid,
) -> Result<Option<Account>> {
    match outcome {
        Ok(()) => Ok(store().get(id)),
        Err(message) => Err(Error::RefreshFailed(message.clone())),
    }
}

/// The owner's claim on the account's refresh slot; dropping it before the flow
/// completes releases the slot so a cancelled task cannot wedge later callers.
struct Claim {
    slot: Arc<RefreshSlot>,
    armed: bool,
}

impl Claim {
    fn complete(mut self, outcome: std::result::Result<(), String>) {
        let version = {
            let mut state = lock_state(&self.slot);
            state.in_flight = false;
            state.completion = Some(Completion {
                at: Instant::now(),
                outcome,
            });
            state.version = state.version.wrapping_add(1);
            state.version
        };
        self.slot.changed.send_replace(version);
        self.armed = false;
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }

        let version = {
            let mut state = lock_state(&self.slot);
            state.in_flight = false;
            state.version = state.version.wrapping_add(1);
            state.version
        };
        self.slot.changed.send_replace(version);
    }
}

enum Start {
    Run(Claim),
    Wait(watch::Receiver<u64>),
    Ready(std::result::Result<(), String>),
}

/// Refreshes `account` when its token is close to expiry, storing what the flow
/// rotated.
///
/// `None` means the account needed no refresh — an offline profile, or a
/// Yggdrasil session the server still accepts. Only one refresh per account runs
/// at a time; a caller that arrives while one is in flight waits for its outcome
/// instead of using the old token again.
pub fn refresh(
    account: &Account,
) -> impl Future<Output = Result<Option<Account>>> + Send + 'static {
    let id = account.id();
    let started = Instant::now();
    let slot = refresh_slot(id);

    let start = {
        let mut state = lock_state(&slot);
        if !state.in_flight {
            if let Some(done) = state.completion.as_ref()
                && done.at >= started
            {
                Start::Ready(done.outcome.clone())
            } else {
                state.in_flight = true;
                Start::Run(Claim {
                    slot: Arc::clone(&slot),
                    armed: true,
                })
            }
        } else {
            Start::Wait(slot.changed.subscribe())
        }
    };

    async move {
        match start {
            Start::Ready(outcome) => outcome_to_result(&outcome, id),
            Start::Wait(receiver) => wait_for_slot(&slot, receiver, id).await,
            Start::Run(claim) => run_refresh(claim, id).await,
        }
    }
}

async fn wait_for_slot(
    slot: &RefreshSlot,
    mut receiver: watch::Receiver<u64>,
    id: Uuid,
) -> Result<Option<Account>> {
    loop {
        {
            let state = lock_state(slot);
            if !state.in_flight {
                return match state.completion.as_ref() {
                    Some(done) => outcome_to_result(&done.outcome, id),
                    None => Ok(store().get(id)),
                };
            }
        }

        if receiver.changed().await.is_err() {
            return Ok(store().get(id));
        }
    }
}

async fn run_refresh(claim: Claim, id: Uuid) -> Result<Option<Account>> {
    let result = match store().get(id) {
        Some(account) => refresh_account(&account).await,
        None => Ok(None),
    };
    let outcome = match &result {
        Ok(_) => Ok(()),
        Err(error) => Err(error.to_string()),
    };
    claim.complete(outcome);

    result
}

/// Waits for any refresh of `account` already in flight and returns the account
/// now stored for it.
///
/// A caller does not start a refresh itself: the automatic refresh owns that. A
/// completed failure is surfaced until a later refresh succeeds, so a launch
/// does not use credentials the refresh just rejected.
pub async fn wait_for_refresh(account: &Account) -> Result<Option<Account>> {
    let id = account.id();
    let slot = refresh_slot(id);

    let receiver = {
        let state = lock_state(&slot);
        if !state.in_flight {
            return match state.completion.as_ref() {
                Some(done) => outcome_to_result(&done.outcome, id),
                None => Ok(store().get(id)),
            };
        }

        slot.changed.subscribe()
    };

    wait_for_slot(&slot, receiver, id).await
}

async fn refresh_account(account: &Account) -> Result<Option<Account>> {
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
