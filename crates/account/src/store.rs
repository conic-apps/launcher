// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account store: every account, in one ordered list, plus the selected one.
//!
//! `accounts.json` in the launcher's data directory is the only copy an account
//! has. [`AccountStore`] is the single handle every layer writes through, so a
//! rotated token, a changed skin and the selection can never disagree.

use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use log::{error, info};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use storage::LOCATIONS;
use uuid::Uuid;

use crate::Account;

/// The file's whole contents.
#[derive(Clone, Default, Deserialize, Serialize)]
struct Stored {
    /// The selected account's id. It always names an account in `accounts`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    selected: Option<Uuid>,
    #[serde(default)]
    accounts: Vec<Account>,
}

impl Stored {
    /// Adds `account`, or replaces the record it stands for and keeps that
    /// record's id, so a selection made before a refresh still names it.
    fn upsert(&mut self, mut account: Account) -> Uuid {
        let existing = self
            .accounts
            .iter()
            .position(|stored| stored.id() == account.id() || stored.same_account(&account));
        match existing {
            Some(index) => {
                let id = self.accounts[index].id();
                account.set_id(id);
                self.accounts[index] = account;
                id
            }
            None => {
                let id = account.id();
                self.accounts.push(account);
                id
            }
        }
    }

    /// Drops `id`, moving the selection to the next account when it named it:
    /// an empty selection is only valid when no accounts remain.
    fn remove(&mut self, id: Uuid) {
        let was_selected = self.selected == Some(id);
        let Some(index) = self.accounts.iter().position(|account| account.id() == id) else {
            self.ensure_selection();

            return;
        };
        self.accounts.remove(index);

        if was_selected {
            self.selected = self
                .accounts
                .get(index)
                .or_else(|| self.accounts.last())
                .map(Account::id);
        }
        self.ensure_selection();
    }

    fn select(&mut self, id: Uuid) -> bool {
        if self.accounts.iter().any(|account| account.id() == id) {
            self.selected = Some(id);
            true
        } else {
            false
        }
    }

    /// The precedence is Microsoft, then offline, then Yggdrasil — not the order
    /// the switcher lists them in.
    fn select_first(&mut self) {
        fn first(accounts: &[Account], matches: fn(&Account) -> bool) -> Option<Uuid> {
            accounts
                .iter()
                .find(|account| matches(account))
                .map(Account::id)
        }
        let accounts = &self.accounts;
        self.selected = first(accounts, |account| matches!(account, Account::Microsoft(_)))
            .or_else(|| first(accounts, |account| matches!(account, Account::Offline(_))))
            .or_else(|| first(accounts, |account| matches!(account, Account::Yggdrasil(_))));
    }

    fn selected(&self) -> Option<&Account> {
        let id = self.selected?;
        self.accounts.iter().find(|account| account.id() == id)
    }

    /// Repairs a selection that names no stored account. Returns whether the
    /// selection changed, so the caller knows to persist the repair.
    fn ensure_selection(&mut self) -> bool {
        let valid = self
            .selected
            .is_some_and(|id| self.accounts.iter().any(|account| account.id() == id));
        if valid {
            return false;
        }

        let before = self.selected;
        if self.accounts.is_empty() {
            self.selected = None;
        } else {
            self.select_first();
        }
        self.selected != before
    }
}

/// Every stored account and the selected one.
pub struct AccountStore {
    path: PathBuf,
    stored: Mutex<Stored>,
}

impl AccountStore {
    fn open(path: PathBuf) -> Self {
        let parsed = match std::fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<Stored>(&raw) {
                Ok(stored) => Some(stored),
                Err(error) => {
                    // Moved aside instead of overwritten: this file is the only
                    // copy of every refresh token, so a damaged one is kept for
                    // a support case rather than replaced by the next sign-in.
                    let aside = path.with_extension("json.invalid");
                    error!(
                        "{} is not a valid account store ({error}); moving it to {} and \
                         starting a fresh one",
                        path.display(),
                        aside.display()
                    );
                    let _ = std::fs::rename(&path, &aside);
                    None
                }
            },
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                error!("could not read {}: {error}", path.display());
                None
            }
        };
        let (mut stored, imported) = match parsed {
            Some(stored) => (stored, false),
            None => match import(&path) {
                Some(stored) => (stored, true),
                None => (Stored::default(), false),
            },
        };
        let repaired = stored.ensure_selection();
        let store = Self {
            path,
            stored: Mutex::new(stored),
        };
        if imported || repaired {
            let stored = store.lock();
            store.persist(&stored);
        }
        if imported {
            info!(
                "Imported the accounts of an older build into {}",
                store.path.display()
            );
        }
        store
    }

    /// Every account, in the order the switcher shows them.
    pub fn list(&self) -> Vec<Account> {
        self.lock().accounts.clone()
    }

    /// The selected account, or `None` when nothing is selected.
    pub fn selected(&self) -> Option<Account> {
        self.lock().selected().cloned()
    }

    /// The account stored under `id`, or `None` when it is gone.
    pub fn get(&self, id: Uuid) -> Option<Account> {
        self.lock()
            .accounts
            .iter()
            .find(|account| account.id() == id)
            .cloned()
    }

    /// Selects `id`, reporting whether it named a stored account.
    pub fn select(&self, id: Uuid) -> bool {
        let mut stored = self.lock();
        let selected = stored.select(id);
        if selected {
            self.persist(&stored);
        }
        selected
    }

    /// Selects an account when none is selected or the selected one is gone,
    /// keeping an unlogged store to the case where it holds no accounts.
    pub fn select_first_if_none(&self) {
        let mut stored = self.lock();
        if stored.ensure_selection() {
            self.persist(&stored);
        }
    }

    /// Stores `account`, replacing the record it stands for, and reports the id
    /// the store recorded it under.
    pub fn upsert(&self, account: Account) -> Uuid {
        let mut stored = self.lock();
        let id = stored.upsert(account);
        self.persist(&stored);
        id
    }

    /// Removes the account, selecting the next stored one when it was current.
    pub fn remove(&self, id: Uuid) {
        let mut stored = self.lock();
        stored.remove(id);
        self.persist(&stored);
    }

    fn lock(&self) -> MutexGuard<'_, Stored> {
        // A panic while the lock was held leaves the store a plain value that
        // the next write repairs; refusing to read it would be the worse failure.
        self.stored
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Writes the whole store. The lock is held across the write, so two threads
    /// cannot interleave their temporary files.
    fn persist(&self, stored: &Stored) {
        let path = &self.path;
        if let Some(parent) = path.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            error!(
                "could not create the account directory {}: {error}",
                parent.display()
            );
            return;
        }
        let bytes = match serde_json::to_vec_pretty(stored) {
            Ok(bytes) => bytes,
            Err(error) => {
                error!("the accounts cannot be serialised ({error}); nothing was saved");
                return;
            }
        };
        // A rename over the old file: a crash mid-write then costs the attempt,
        // never the file — which holds the refresh token of every account.
        let temporary = path.with_extension("json.tmp");
        if let Err(error) =
            std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, path))
        {
            error!("could not save the accounts to {}: {error}", path.display());
            let _ = std::fs::remove_file(&temporary);
        }
    }
}

/// The process's account store, opened on first use.
pub fn store() -> &'static AccountStore {
    static STORE: once_cell::sync::Lazy<AccountStore> =
        once_cell::sync::Lazy::new(|| AccountStore::open(LOCATIONS.launcher.accounts.clone()));
    &STORE
}

/// Reads the three files a build before the store wrote, so an existing install
/// keeps its accounts and the refresh tokens in them.
///
/// `None` when there is nothing to import. The old files stay where they are:
/// naming them is a support case, not a reason to delete a user's data.
fn import(path: &Path) -> Option<Stored> {
    let directory = path.parent()?.join("accounts");
    if !directory.exists() {
        return None;
    }
    fn read<T: DeserializeOwned>(file: PathBuf) -> Vec<T> {
        let Ok(raw) = std::fs::read_to_string(&file) else {
            return Vec::new();
        };
        match serde_json::from_str(&raw) {
            Ok(accounts) => accounts,
            Err(error) => {
                log::warn!(
                    "could not read the old account list {}: {error}",
                    file.display()
                );
                Vec::new()
            }
        }
    }
    let accounts = read::<crate::microsoft::MicrosoftAccount>(directory.join("microsoft.json"))
        .into_iter()
        .map(Account::Microsoft)
        .chain(
            read::<crate::offline::OfflineAccount>(directory.join("offline.json"))
                .into_iter()
                .map(Account::Offline),
        )
        .chain(
            read::<crate::yggdrasil::YggdrasilAccount>(directory.join("yggdrasil-accounts.json"))
                .into_iter()
                .map(Account::Yggdrasil),
        );
    let mut stored = Stored::default();
    for account in accounts {
        stored.upsert(account);
    }
    if stored.accounts.is_empty() {
        return None;
    }
    stored.select_first();
    Some(stored)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offline::OfflineAccount;
    use crate::yggdrasil::YggdrasilAccount;
    use crate::yggdrasil::yggdrasil_user_api::Profile;
    use std::collections::HashMap;

    fn offline(name: &str) -> Account {
        Account::Offline(OfflineAccount {
            id: Uuid::new_v4(),
            name: name.to_string(),
            uuid: crate::get_uuid_from_username(name),
            skin: None,
        })
    }

    fn yggdrasil(name: &str) -> Account {
        Account::Yggdrasil(YggdrasilAccount {
            id: Uuid::new_v4(),
            api_root: "https://example.invalid/api".to_string(),
            username: name.to_string(),
            access_token: String::new(),
            client_token: String::new(),
            identifier: Uuid::new_v4(),
            profile: Profile {
                id: Uuid::new_v4(),
                name: name.to_string(),
                properties: None,
            },
            textures: HashMap::new(),
            added_at: 0,
        })
    }

    #[test]
    fn upserting_the_same_account_keeps_its_record_id() {
        let mut stored = Stored::default();
        let id = stored.upsert(offline("Steve"));

        let mut signed_in_again = offline("Steve");
        signed_in_again.set_id(Uuid::new_v4());
        assert_eq!(stored.upsert(signed_in_again), id);
        assert_eq!(stored.accounts.len(), 1);
        assert_eq!(stored.accounts[0].id(), id);
    }

    #[test]
    fn removing_the_last_account_clears_the_selection() {
        let mut stored = Stored::default();
        let id = stored.upsert(offline("Steve"));
        assert!(stored.select(id));

        stored.remove(id);
        assert!(stored.selected.is_none());
        assert!(stored.accounts.is_empty());
    }

    #[test]
    fn removing_the_selected_account_selects_the_next_one() {
        let mut stored = Stored::default();
        let first = stored.upsert(offline("Alex"));
        let second = stored.upsert(offline("Steve"));
        let third = stored.upsert(offline("Alex2"));
        assert!(stored.select(second));

        stored.remove(second);
        assert_eq!(
            stored.selected,
            Some(third),
            "the following account takes over"
        );
        assert_eq!(stored.selected().map(Account::id), Some(third));

        stored.remove(third);
        assert_eq!(
            stored.selected,
            Some(first),
            "the previous account is the fallback"
        );
    }

    #[test]
    fn a_store_with_accounts_repairs_a_missing_selection() {
        let mut stored = Stored::default();
        let first = stored.upsert(offline("Alex"));
        assert!(stored.selected.is_none());
        assert!(stored.ensure_selection());
        assert_eq!(stored.selected, Some(first));
        assert!(!stored.ensure_selection());
    }

    #[test]
    fn a_selection_is_only_a_stored_account() {
        let mut stored = Stored::default();
        assert!(!stored.select(Uuid::new_v4()));
        assert!(stored.selected.is_none());
    }

    #[test]
    fn the_first_account_follows_the_documented_precedence() {
        let mut stored = Stored::default();
        stored.upsert(yggdrasil("Alex"));
        let chosen = stored.upsert(offline("Steve"));

        stored.select_first();
        assert_eq!(stored.selected, Some(chosen));
    }

    #[test]
    fn a_selected_account_survives_a_round_trip_through_the_file() {
        let dir = std::env::temp_dir().join(format!("conic-accounts-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("accounts.json");

        let store = AccountStore::open(path.clone());
        let id = store.upsert(offline("Steve"));
        store.select(id);

        let reopened = AccountStore::open(path);
        assert_eq!(reopened.list().len(), 1);
        assert_eq!(reopened.selected().map(|account| account.id()), Some(id));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_old_account_files_are_imported_and_selected() {
        let dir = std::env::temp_dir().join(format!("conic-accounts-{}", Uuid::new_v4()));
        let legacy = dir.join("accounts");
        std::fs::create_dir_all(&legacy).expect("a temp dir");
        std::fs::write(
            legacy.join("offline.json"),
            br#"[{"name":"Steve","uuid":"11111111-1111-1111-1111-111111111111","skin":null}]"#,
        )
        .expect("an old account list");

        let store = AccountStore::open(dir.join("accounts.json"));
        let imported = store.list();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].get_profile_name(), "Steve");
        // Imported accounts are selectable, which is what a lone account means.
        assert_eq!(
            store.selected().map(|account| account.id()),
            Some(imported[0].id())
        );
        assert!(dir.join("accounts.json").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_damaged_file_is_kept_beside_the_fresh_one() {
        let dir = std::env::temp_dir().join(format!("conic-accounts-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("accounts.json");
        std::fs::write(&path, b"{ not json").expect("a damaged file");

        let store = AccountStore::open(path.clone());
        assert!(store.list().is_empty());
        assert!(dir.join("accounts.json.invalid").exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
