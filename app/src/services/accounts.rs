// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account list, the one record the launcher is signed in with, the head and
//! the name every surface draws for it, and the launch sessions the app is
//! subscribed to.
//!
//! The store (`account::store()`) stays the only copy of an account. What lands in
//! [`Accounts`] is a projection of it, rebuilt by [`load`] whenever the store may
//! have changed — which is why nothing here caches an `Account`.
//!
//! An event arrives as a [`Message`] the shell routes, and the running list the
//! surface reads is a field [`Sessions`] maintains. A snapshot of the sessions
//! that were already up is replayed into the stream, so a field read before the
//! first event is already right.
//!
//! What stays with the surface that owns it, and is not here: the two account
//! overlays' own data, which account the details overlay is *looking at* (a
//! transient choice and not the launcher's selection), the delete confirmation's
//! flag, and the add dialog's login task — including the device-code polling,
//! which is that dialog's, so nothing in this module polls.

#![allow(dead_code)]

use std::collections::HashMap;
use std::convert::identity;
use std::time::Duration;

use account::Account;
use chrono::{Datelike, Local, TimeZone};
use futures::{StreamExt, channel::mpsc, stream};
use iced::Subscription;
use iced::widget::image::Handle;

use crate::graphics::widgets::AccountKind;
use crate::graphics::widgets::display::player_skin::{self, Heads};
use launch::running::{self, RunningInstance, SessionEvent};
use shared::Sink;
use uuid::Uuid;

use crate::shared::{Dialog, Shared};

/// How long a failed automatic refresh waits before trying again.
const REFRESH_RETRY: Duration = Duration::from_secs(30);
/// How often the automatic refresh rechecks the current account while it is idle.
const REFRESH_INTERVAL: Duration = Duration::from_mins(90);

/// The current account's automatic refresh, as the title bar chip draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RefreshState {
    /// No refresh is in flight and the last one succeeded, or none was needed.
    #[default]
    Idle,
    /// A refresh is in flight.
    Refreshing,
    /// The last refresh failed transiently and another will be tried automatically.
    Failed,
    /// The stored credentials were rejected; automatic retries cannot fix it.
    NeedsLogin,
}

/// The account projection the surfaces read: the current account, the other
/// stored accounts and what the summary panel's cards show.
///
/// The account list is in the store; this is a projection of it.
#[derive(Clone, Default)]
pub struct Accounts {
    /// The launcher's current account, or `None` when none is selected.
    pub current: Option<CurrentAccount>,
    /// The stored accounts that are not current, in the store's own order — the
    /// summary's list under the current account's card.
    pub others: Vec<OtherAccount>,
    /// Whether the store holds any Microsoft account, which is what the add
    /// overlay gates the other account types on.
    pub has_microsoft: bool,
    /// The current account's refresh state, which the title bar shows on its head.
    pub refresh: RefreshState,
    /// Monotonic across account switches so a late refresh cannot land on a newer
    /// attempt for the same account.
    refresh_generation: u64,
}

impl Accounts {
    /// Whether any account is selected.
    pub fn has_account(&self) -> bool {
        self.current.is_some()
    }

    /// The title bar's head: the current account's skin, or the desaturated
    /// default Steve when nobody is signed in.
    pub fn chip_head(&self) -> Option<Handle> {
        self.current
            .as_ref()
            .and_then(|account| account.heads.chip.clone())
            .or_else(|| player_skin::unlogged_head(player_skin::CHIP_SIZE))
    }
}

/// The current account, as the chip, the summary card and the details header
/// draw it.
#[derive(Clone)]
pub struct CurrentAccount {
    /// The record's id; a selection or removal names it, and server-name answers
    /// are matched against it.
    pub id: Uuid,
    /// The profile name.
    pub name: String,
    /// The account kind.
    pub kind: AccountKind,
    /// The profile UUID.
    pub uuid: String,
    /// The Yggdrasil server's display name once its API has answered, or
    /// [`default_auth_server`].
    pub auth_server: String,
    /// The last refresh date.
    pub refresh: RefreshDate,
    /// The head at each size a surface draws it.
    pub heads: Heads,
}

/// One row of the summary's list of the accounts that are not current.
#[derive(Clone)]
pub struct OtherAccount {
    /// The record's id.
    pub id: Uuid,
    /// The profile name.
    pub name: String,
    /// The account kind.
    pub kind: AccountKind,
    /// The Yggdrasil server's display name once its API has answered.
    pub auth_server: String,
    /// The row's head at the summary list's row size.
    pub avatar: Option<Handle>,
}

/// How much of the refresh date is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RefreshKind {
    /// No refresh on record.
    #[default]
    Never,
    /// A full date is known.
    YearMonthDay,
}

/// The last refresh date, which the summary card and the details header
/// translate into a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefreshDate {
    pub kind: RefreshKind,
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

impl RefreshDate {
    /// An account with no refresh on record: an offline profile, or a Microsoft
    /// token whose expiry says nothing about when it was refreshed.
    pub const NEVER: Self = Self {
        kind: RefreshKind::Never,
        year: 0,
        month: 0,
        day: 0,
    };
}

/// The launch sessions the app is subscribed to.
///
/// `launch::running` is the registry; this is the snapshot the surfaces read, kept
/// in step by `update` and seeded by [`subscription`].
#[derive(Debug, Clone, Default)]
pub struct Sessions {
    /// Every live session, ordered by name and then process id, as the registry
    /// reports them.
    pub running: Vec<RunningInstance>,
}

/// The outcome of one automatic refresh attempt.
#[derive(Debug, Clone)]
pub enum RefreshOutcome {
    /// The account needed no change, or the refresh succeeded.
    Refreshed,
    /// The refresh failed transiently; another attempt will be made.
    Failed(String),
    /// The server rejected the credentials, so the account has to sign in again.
    NeedsLogin(String),
}

/// Whether a failed refresh is worth retrying automatically. A 4xx refusal is a
/// rejected token or request, not a network interruption; only timeouts, rate
/// limits and server-side failures are retried.
fn refresh_retryable(error: &account::Error) -> bool {
    match error {
        account::Error::Network(_) | account::Error::Aborted(_) | account::Error::ToStr(_) => true,
        account::Error::HttpResponse { status, .. }
        | account::Error::YggdrasilApi { status, .. } => {
            !(400..500).contains(status) || *status == 408 || *status == 429
        }
        _ => false,
    }
}

/// What the background work this module starts reports back.
#[derive(Debug, Clone)]
pub enum Message {
    /// A Yggdrasil server answered with its display name; `None` is a server that
    /// did not.
    ServerName { account: Uuid, name: Option<String> },
    /// An account's removal finished, so the confirmation can go and the
    /// projection can be rebuilt.
    Deleted,
    /// One event off the launch crate's session stream.
    Session(SessionEvent),
    /// One automatic refresh attempt finished.
    Refreshed {
        account: Uuid,
        generation: u64,
        outcome: RefreshOutcome,
    },
    /// The periodic refresh interval elapsed.
    RefreshDue,
    /// The retry delay after a failed refresh elapsed.
    RetryRefresh { account: Uuid, generation: u64 },
}

/// Reads the store into `shared` and asks the current account's server who it is.
///
/// The shell calls it once before the first frame, and a surface calls it again
/// whenever the store may have changed — an account overlay opening, a removal
/// landing, an account being added.
///
/// The files are read synchronously, so the projection is right in the frame the
/// caller opens a panel in; only a Yggdrasil server's name lands later.
pub fn load(shared: &mut Shared) -> iced::Task<Message> {
    account::store().select_first_if_none();

    let stored = account::store().list();
    let current = account::store().selected();
    let previous_id = shared.accounts.current.as_ref().map(|account| account.id);
    let refresh = shared.accounts.refresh;
    let generation = shared.accounts.refresh_generation;
    let known_servers = known_server_names(&shared.accounts);
    let mut accounts = project(&stored, current.as_ref());
    accounts.refresh_generation = generation;
    if accounts.current.as_ref().map(|account| account.id) == previous_id {
        accounts.refresh = refresh;
    }
    restore_server_names(&mut accounts, &known_servers);
    let fetch = fetch_missing_server_names(&stored, &accounts, &known_servers);
    shared.accounts = accounts;

    fetch
}

/// The Yggdrasil server names the previous projection already resolved, so a
/// reload does not reset them to `Yggdrasil` while the new request is in flight.
fn known_server_names(accounts: &Accounts) -> HashMap<Uuid, String> {
    let mut names = HashMap::new();
    let is_resolved = |kind: AccountKind, auth_server: &str| {
        kind == AccountKind::Yggdrasil && !auth_server.is_empty() && auth_server != "Yggdrasil"
    };
    if let Some(current) = &accounts.current
        && is_resolved(current.kind, &current.auth_server)
    {
        names.insert(current.id, current.auth_server.clone());
    }
    for other in &accounts.others {
        if is_resolved(other.kind, &other.auth_server) {
            names.insert(other.id, other.auth_server.clone());
        }
    }

    names
}

fn restore_server_names(accounts: &mut Accounts, known: &HashMap<Uuid, String>) {
    if let Some(current) = &mut accounts.current
        && let Some(name) = known.get(&current.id)
    {
        current.auth_server.clone_from(name);
    }
    for other in &mut accounts.others {
        if let Some(name) = known.get(&other.id) {
            other.auth_server.clone_from(name);
        }
    }
}

fn fetch_missing_server_names(
    stored: &[Account],
    accounts: &Accounts,
    known: &HashMap<Uuid, String>,
) -> iced::Task<Message> {
    let tasks: Vec<_> = stored
        .iter()
        .filter(|account| matches!(account, Account::Yggdrasil(_)))
        .filter(|account| !known.contains_key(&account.id()))
        .filter(|account| {
            accounts
                .current
                .as_ref()
                .is_some_and(|current| current.id == account.id())
                || accounts.others.iter().any(|other| other.id == account.id())
        })
        .map(fetch_server_name)
        .collect();

    if tasks.is_empty() {
        iced::Task::none()
    } else {
        iced::Task::batch(tasks)
    }
}

/// Starts an automatic refresh of the current account.
///
/// Offline profiles have nothing to refresh, and a refresh already in flight is
/// shared rather than started twice.
pub fn refresh_current(shared: &mut Shared) -> iced::Task<Message> {
    let Some(current) = shared.accounts.current.as_ref() else {
        shared.accounts.refresh = RefreshState::Idle;

        return iced::Task::none();
    };
    let id = current.id;
    if current.kind == AccountKind::Offline {
        shared.accounts.refresh = RefreshState::Idle;

        return iced::Task::none();
    }
    if shared.accounts.refresh == RefreshState::Refreshing {
        return iced::Task::none();
    }

    let Some(account) = account::store().get(id) else {
        shared.accounts.refresh = RefreshState::Idle;

        return load(shared);
    };
    let generation = shared.accounts.refresh_generation.wrapping_add(1);
    shared.accounts.refresh_generation = generation;
    shared.accounts.refresh = RefreshState::Refreshing;
    // Claim the per-account lock before returning the task, so a launch starting
    // on the next message waits for this refresh instead of slipping past it.
    let refresh = account::refresh(&account);
    let kind = account.kind();

    iced::Task::perform(
        async move {
            let outcome = match refresh.await {
                Ok(_) => RefreshOutcome::Refreshed,
                Err(error) => {
                    log::error!("failed to refresh the {kind} account: {error}");
                    if refresh_retryable(&error) {
                        RefreshOutcome::Failed(error.to_string())
                    } else {
                        RefreshOutcome::NeedsLogin(error.to_string())
                    }
                }
            };

            Message::Refreshed {
                account: id,
                generation,
                outcome,
            }
        },
        identity,
    )
}

/// Makes the account `key` names the launcher's current account.
///
/// Choosing is the same act wherever it happens — the summary's list, the details
/// overlay's own list — so every surface goes through here. A key that names no
/// stored account changes nothing.
pub fn select(shared: &mut Shared, key: &str) -> iced::Task<Message> {
    let Ok(id) = Uuid::parse_str(key) else {
        return iced::Task::none();
    };

    if !account::store().select(id) {
        return iced::Task::none();
    }

    let loaded = load(shared);
    let refresh = refresh_current(shared);

    iced::Task::batch([loaded, refresh])
}

/// Drops `account`, telling a Yggdrasil server to end the session first.
///
/// The confirmation is the caller's to raise; `update` closes it when the
/// removal lands.
pub fn delete(account: &Account) -> iced::Task<Message> {
    let account = account.clone();

    iced::Task::perform(
        async move {
            match &account {
                // A Yggdrasil account is dropped by its own module, which tells
                // the server first; the store owns the removal of the other two.
                Account::Microsoft(_) | Account::Offline(_) => {
                    account::store().remove(account.id());
                }
                Account::Yggdrasil(account) => {
                    // The crate removes the record either way, so a server that
                    // refuses the logout costs the account, not the removal.
                    if let Err(error) = account::yggdrasil::delete_account(account.clone()).await {
                        log::error!("failed to delete the account: {error}");
                    }
                }
            }
        },
        |()| Message::Deleted,
    )
}

/// Rebuilds the projection after the add-account dialog stored an account.
///
/// `finish_add` also selected an account when none was, which is what a first
/// sign-in needs; the dialog closes itself.
pub fn added(shared: &mut Shared) -> iced::Task<Message> {
    account::store().select_first_if_none();

    let loaded = load(shared);
    let refresh = refresh_current(shared);

    iced::Task::batch([loaded, refresh])
}

/// Applies what the background work reported.
pub fn update(shared: &mut Shared, message: Message) -> iced::Task<Message> {
    match message {
        // The reply belongs to whichever projected account still has this id.
        // A switch may have moved it from current to the list, or removed it, so
        // both projections are checked before the answer is dropped.
        Message::ServerName { account, name } => {
            let Some(name) = name else {
                return iced::Task::none();
            };

            if let Some(current) = &mut shared.accounts.current
                && current.id == account
            {
                current.auth_server = name;
            } else if let Some(other) = shared
                .accounts
                .others
                .iter_mut()
                .find(|other| other.id == account)
            {
                other.auth_server = name;
            }

            iced::Task::none()
        }
        // The store has already removed the account; the confirmation was asking
        // about a record that no longer exists.
        Message::Deleted => {
            if shared.dialogs.open == Some(Dialog::DeleteAccount) {
                shared.dialogs.close();
            }

            let previous = shared.accounts.current.as_ref().map(|current| current.id);
            let loaded = load(shared);
            if shared.accounts.current.as_ref().map(|current| current.id) != previous {
                let refresh = refresh_current(shared);

                iced::Task::batch([loaded, refresh])
            } else {
                loaded
            }
        }
        Message::Session(event) => {
            apply_session(&mut shared.sessions, &event);

            iced::Task::none()
        }
        Message::Refreshed {
            account,
            generation,
            outcome,
        } => {
            let current = shared.accounts.current.as_ref().map(|current| current.id);
            if current != Some(account) || shared.accounts.refresh_generation != generation {
                return iced::Task::none();
            }

            match outcome {
                RefreshOutcome::Refreshed => {
                    shared.accounts.refresh = RefreshState::Idle;

                    load(shared)
                }
                RefreshOutcome::Failed(_) => {
                    shared.accounts.refresh = RefreshState::Failed;

                    iced::Task::perform(
                        async move {
                            tokio::time::sleep(REFRESH_RETRY).await;
                        },
                        move |()| Message::RetryRefresh {
                            account,
                            generation,
                        },
                    )
                }
                RefreshOutcome::NeedsLogin(_) => {
                    shared.accounts.refresh = RefreshState::NeedsLogin;

                    iced::Task::none()
                }
            }
        }
        Message::RefreshDue => {
            if shared.accounts.refresh == RefreshState::Idle {
                refresh_current(shared)
            } else {
                iced::Task::none()
            }
        }
        Message::RetryRefresh {
            account,
            generation,
        } => {
            let current = shared.accounts.current.as_ref().map(|current| current.id);
            if current == Some(account)
                && shared.accounts.refresh_generation == generation
                && shared.accounts.refresh == RefreshState::Failed
            {
                refresh_current(shared)
            } else {
                iced::Task::none()
            }
        }
    }
}

/// The app's one subscriber to `launch::running`, as one stream.
///
/// `launch::running` keeps a single subscriber, so this subscription must be
/// mounted exactly once for the life of the app. Re-mounting it replaces the sink
/// and replays the sessions already running, which [`apply_session`] treats as
/// idempotent rather than as a second start.
pub fn subscription() -> Subscription<Message> {
    Subscription::batch([
        Subscription::run(session_events).map(Message::Session),
        iced::time::every(REFRESH_INTERVAL).map(|_| Message::RefreshDue),
    ])
}

fn session_events() -> impl futures::Stream<Item = SessionEvent> {
    let (sender, receiver) = mpsc::unbounded();
    let sink: Sink<SessionEvent> = std::sync::Arc::new(move |event| {
        // A closed receiver means the shell dropped the subscription; the
        // session goes on running whether or not anyone is watching it.
        let _ = sender.unbounded_send(event);
    });
    let running = running::subscribe(sink);
    log::debug!(
        "subscribed to the launch session events; {} session(s) already running",
        running.len()
    );

    // Those sessions reported `Started` before this subscriber existed, so the
    // snapshot is replayed as the stream's first events.
    stream::iter(running.into_iter().map(SessionEvent::Started)).chain(receiver)
}

fn apply_session(sessions: &mut Sessions, event: &SessionEvent) {
    match event {
        SessionEvent::Started(instance) => {
            if sessions
                .running
                .iter()
                .any(|running| running.pid == instance.pid)
            {
                return;
            }

            sessions.running.push(instance.clone());
            sort_sessions(&mut sessions.running);
        }
        // The pid is unique among the live sessions, and a reaped one is not
        // reused while its entry is still here.
        SessionEvent::Exited { instance, .. } => {
            sessions
                .running
                .retain(|running| running.pid != instance.pid);
        }
    }
}

/// The order `launch::running` reports a snapshot in: by name, then process id.
fn sort_sessions(sessions: &mut [RunningInstance]) {
    sessions.sort_by(|a, b| a.name.cmp(&b.name).then(a.pid.cmp(&b.pid)));
}

/// Maps a stored account to the kind the surfaces display.
pub fn account_kind(account: &Account) -> AccountKind {
    match account {
        Account::Microsoft(_) => AccountKind::Microsoft,
        Account::Yggdrasil(_) => AccountKind::Yggdrasil,
        Account::Offline(_) => AccountKind::Offline,
    }
}

/// The stores' accounts as the surfaces draw them.
fn project(stored: &[Account], current: Option<&Account>) -> Accounts {
    let has_microsoft = stored
        .iter()
        .any(|account| matches!(account, Account::Microsoft(_)));
    let Some(current) = current else {
        return Accounts {
            has_microsoft,
            ..Accounts::default()
        };
    };

    Accounts {
        has_microsoft,
        current: Some(CurrentAccount {
            id: current.id(),
            name: current.get_profile_name(),
            kind: account_kind(current),
            uuid: current.get_profile_uuid(),
            auth_server: default_auth_server(current),
            refresh: refresh_date(current),
            heads: player_skin::heads(
                account_skin_url(current).as_deref(),
                &current.get_profile_uuid(),
            ),
        }),
        others: stored
            .iter()
            .filter(|account| account.id() != current.id())
            .map(|account| OtherAccount {
                id: account.id(),
                name: account.get_profile_name(),
                kind: account_kind(account),
                auth_server: default_auth_server(account),
                avatar: player_skin::head(
                    account_skin_url(account).as_deref(),
                    &account.get_profile_uuid(),
                    player_skin::ROW_SIZE,
                ),
            })
            .collect(),
        ..Accounts::default()
    }
}

/// The Yggdrasil API's own name for the account's server, as a task.
///
/// Nothing is fetched for any other kind of account, and a server that does not
/// answer leaves [`default_auth_server`]'s value in place. [`load`] asks this
/// for every projected Yggdrasil account, current or not; see `update` for who
/// the answer lands with.
pub fn fetch_server_name(account: &Account) -> iced::Task<Message> {
    let Account::Yggdrasil(account) = account else {
        return iced::Task::none();
    };

    let api_root = account.api_root.clone();
    let id = account.id;
    iced::Task::perform(
        async move {
            let info = account::yggdrasil::yggdrasil_server::get_server_info(&api_root).await;
            let name = info.ok().and_then(|info| {
                info.meta
                    .get("serverName")
                    .and_then(|name| name.as_str())
                    .map(str::to_owned)
            });

            Message::ServerName { account: id, name }
        },
        identity,
    )
}

/// The last refresh of `account`, as the three fields a surface translates.
///
/// A Microsoft access token lives 24 hours from its refresh, so the refresh moment
/// is the expiry less that lifetime; a Yggdrasil account's `added_at` is its
/// refresh. An offline profile has none.
pub fn refresh_date(account: &Account) -> RefreshDate {
    refresh_moment(account).map_or(RefreshDate::NEVER, refresh_date_at)
}

fn refresh_date_at(seconds: u64) -> RefreshDate {
    let Some(moment) = Local.timestamp_opt(seconds as i64, 0).single() else {
        return RefreshDate::NEVER;
    };
    let date = moment.date_naive();

    RefreshDate {
        kind: RefreshKind::YearMonthDay,
        year: date.year(),
        month: date.month() as i32,
        day: date.day() as i32,
    }
}

/// The 24 hours a Microsoft access token is good for.
const MICROSOFT_TOKEN_LIFETIME: u64 = 86_400;

fn refresh_moment(account: &Account) -> Option<u64> {
    match account {
        Account::Microsoft(account) => microsoft_refresh_moment(account.expires_at),
        Account::Yggdrasil(account) => Some(account.added_at),
        Account::Offline(_) => None,
    }
}

/// An expiry of one lifetime or less was never refreshed: it is the moment the
/// token was stored, not a refresh of it.
fn microsoft_refresh_moment(expires_at: u64) -> Option<u64> {
    (expires_at > MICROSOFT_TOKEN_LIFETIME).then(|| expires_at - MICROSOFT_TOKEN_LIFETIME)
}

/// The name an account is shown with before its server answers: a Yggdrasil
/// account's server cannot be named until it has been asked, and the local kinds
/// have no server at all.
pub fn default_auth_server(account: &Account) -> String {
    if matches!(account, Account::Yggdrasil(_)) {
        "Yggdrasil".to_owned()
    } else {
        String::new()
    }
}

/// The head a surface draws for a Yggdrasil profile before it is stored.
pub fn yggdrasil_profile_head(
    profile: &account::yggdrasil::yggdrasil_user_api::Profile,
    size: u32,
) -> Option<Handle> {
    player_skin::profile_head(
        account::yggdrasil::get_skin_url(profile).as_deref(),
        &profile.id.to_string(),
        size,
    )
}

/// The head a surface draws for `account` at `size` pixels square.
///
/// `None` is logged out, where the bundled wide Steve is drawn desaturated because
/// iced's image widget has no filter to do it at draw time.
pub fn account_head(account: Option<&Account>, size: u32) -> Option<Handle> {
    let Some(account) = account else {
        return player_skin::unlogged_head(size);
    };

    player_skin::head(
        account_skin_url(account).as_deref(),
        &account.get_profile_uuid(),
        size,
    )
}

/// The skin an account's profile carries, or the file an offline profile was
/// given.
fn account_skin_url(account: &Account) -> Option<String> {
    match account {
        Account::Microsoft(account) => account.profile.skins.first().map(|skin| skin.url.clone()),
        Account::Yggdrasil(account) => account
            .textures
            .get("SKIN")
            .map(|texture| texture.url.clone())
            .or_else(|| account::yggdrasil::get_skin_url(&account.profile)),
        Account::Offline(account) => account.skin.clone(),
    }
}

use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;
use iced::Task;

impl Overlays {
    pub(crate) fn accounts_message(
        &mut self,
        inner: crate::services::accounts::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let exited_instance = match &inner {
            crate::services::accounts::Message::Session(
                launch::running::SessionEvent::Exited { instance, .. },
            ) => Some(instance.id.clone()),
            _ => None,
        };
        let notice = match &inner {
            crate::services::accounts::Message::Session(event) => self.crash.crashed(event),
            _ => None,
        };
        let accounts =
            crate::services::accounts::update(&mut *cx.shared, inner).map(ShellMessage::Accounts);

        let mut tasks = vec![accounts];
        if let Some(instance_id) = exited_instance {
            cx.screens.invalidate_quick_join(&instance_id);
            if cx.screens.game_binding.list.current_id() == Some(instance_id.as_str()) {
                tasks.push(cx.screens.refresh_quick_join());
            }
        }
        if let Some(notice) = notice {
            tasks.push(
                cx.services
                    .notifications
                    .push(notice)
                    .map(ShellMessage::Notifications),
            );
        }

        Task::batch(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use account::offline::OfflineAccount;

    fn offline(name: &str, skin: Option<String>) -> Account {
        Account::Offline(OfflineAccount {
            id: Uuid::new_v4(),
            name: name.to_owned(),
            uuid: Uuid::new_v4(),
            skin,
        })
    }

    #[test]
    fn an_offline_account_has_no_refresh_and_no_server() {
        let account = offline("Steve", None);

        assert_eq!(refresh_date(&account), RefreshDate::NEVER);
        assert_eq!(default_auth_server(&account), "");
    }

    #[test]
    fn a_microsoft_expiry_dates_the_refresh_a_day_earlier() {
        assert_eq!(microsoft_refresh_moment(86_400), None, "never refreshed");
        assert_eq!(microsoft_refresh_moment(86_500), Some(100));
    }

    #[test]
    fn a_refresh_moment_is_dated_in_local_time() {
        let refresh = refresh_date_at(86_500);

        assert_eq!(refresh.kind, RefreshKind::YearMonthDay);
        assert!(refresh.year >= 1970);
        assert!((1..=12).contains(&refresh.month));
        assert!((1..=31).contains(&refresh.day));
    }

    #[test]
    fn the_projection_keeps_the_current_account_out_of_the_list() {
        let current = offline("Alex", None);
        let other = offline("Steve", None);
        let stored = vec![current.clone(), other.clone()];

        let accounts = project(&stored, Some(&current));

        let shown = accounts.current.expect("the current account");
        assert_eq!(shown.id, current.id());
        assert_eq!(shown.name, "Alex");
        assert_eq!(shown.kind, AccountKind::Offline);
        assert_eq!(shown.auth_server, "");
        assert!(shown.heads.chip.is_some() && shown.heads.card.is_some());
        assert!(shown.heads.details.is_some());
        assert!(shown.heads.hero.is_some());
        assert_eq!(accounts.others.len(), 1);
        assert_eq!(accounts.others[0].id, other.id());
        assert_eq!(accounts.others[0].auth_server, "");
        assert!(accounts.others[0].avatar.is_some());
    }

    #[test]
    fn no_selection_draws_no_account_at_all() {
        let accounts = project(&[offline("Alex", None)], None);

        assert!(!accounts.has_account());
        assert!(accounts.others.is_empty());
    }

    #[test]
    fn a_server_name_that_races_a_switch_is_dropped() {
        let mut shared = Shared::new(config::Config::default());
        let current = offline("Alex", None);
        shared.accounts = project(std::slice::from_ref(&current), Some(&current));

        // The reply names an account that is no longer the current one.
        let _ = update(
            &mut shared,
            Message::ServerName {
                account: Uuid::new_v4(),
                name: Some("littleskin.cn".to_owned()),
            },
        );

        assert_eq!(
            shared
                .accounts
                .current
                .as_ref()
                .map(|account| account.auth_server.as_str()),
            Some("")
        );
    }

    #[test]
    fn a_server_name_lands_on_another_projected_account() {
        let mut shared = Shared::new(config::Config::default());
        let current = offline("Alex", None);
        let other = Uuid::new_v4();
        shared.accounts.current = Some(CurrentAccount {
            id: current.id(),
            name: "Alex".to_owned(),
            kind: AccountKind::Offline,
            uuid: "0000".to_owned(),
            auth_server: String::new(),
            refresh: RefreshDate::NEVER,
            heads: Heads::default(),
        });
        shared.accounts.others = vec![OtherAccount {
            id: other,
            name: "Little".to_owned(),
            kind: AccountKind::Yggdrasil,
            auth_server: "Yggdrasil".to_owned(),
            avatar: None,
        }];

        let _ = update(
            &mut shared,
            Message::ServerName {
                account: other,
                name: Some("LittleSkin".to_owned()),
            },
        );

        assert_eq!(shared.accounts.others[0].auth_server, "LittleSkin");
        assert_eq!(
            shared
                .accounts
                .current
                .as_ref()
                .map(|account| account.auth_server.as_str()),
            Some("")
        );
    }

    #[test]
    fn a_session_is_added_once_and_removed_by_its_pid() {
        let mut sessions = Sessions::default();
        let instance = RunningInstance {
            id: "1.20.1".to_owned(),
            name: "Vanilla".to_owned(),
            pid: 42,
        };
        let started = SessionEvent::Started(instance.clone());

        apply_session(&mut sessions, &started);
        apply_session(&mut sessions, &started);
        assert_eq!(
            sessions.running.len(),
            1,
            "a replayed start is not a second"
        );

        apply_session(
            &mut sessions,
            &SessionEvent::Exited {
                instance,
                abnormal: false,
                crash: None,
            },
        );
        assert!(sessions.running.is_empty());
    }

    #[test]
    fn the_running_sessions_keep_the_order_the_registry_reports() {
        let mut sessions = Sessions {
            running: vec![
                RunningInstance {
                    id: "b".to_owned(),
                    name: "Beta".to_owned(),
                    pid: 2,
                },
                RunningInstance {
                    id: "a".to_owned(),
                    name: "Alpha".to_owned(),
                    pid: 9,
                },
            ],
        };

        apply_session(
            &mut sessions,
            &SessionEvent::Started(RunningInstance {
                id: "a".to_owned(),
                name: "Alpha".to_owned(),
                pid: 1,
            }),
        );

        assert_eq!(
            sessions
                .running
                .iter()
                .map(|session| (session.name.as_str(), session.pid))
                .collect::<Vec<_>>(),
            vec![("Alpha", 1), ("Alpha", 9), ("Beta", 2)]
        );
    }
}
