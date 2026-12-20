// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/services/accounts.rs` and `ui/services/sessions.rs`: the account list, the
//! one record the launcher is signed in with, the head and the name every surface
//! draws for it, and the launch sessions the app is subscribed to.
//!
//! The store (`account::store()`) stays the only copy of an account. What lands in
//! [`Accounts`] is a projection of it, rebuilt by [`load`] whenever the store may
//! have changed — which is why nothing here caches an `Account`.
//!
//! What the Slint controllers did, and where each becomes:
//!
//! * `accounts::all()` / `accounts::current()` — read by [`load`], which fills
//!   [`Accounts`] instead of returning them to a caller.
//! * `accounts::set_current`, which wrote the selection and called
//!   `GameState.refresh` — [`select`]. There is no refresh call to make: a `view`
//!   reads `Shared` every frame, so writing the projection is the whole signal.
//! * `accounts::refresh_date` and `accounts::default_auth_server` — [`refresh_date`]
//!   and [`default_auth_server`], unchanged.
//! * `accounts::fetch_server_name`, which handed the Yggdrasil API's answer to a
//!   closure and compared the panel's key before writing it — the task [`load`]
//!   returns, whose reply `update` writes to whichever projected account still
//!   has that id.
//! * `account_details::delete`'s store removal — [`delete`], with the same rule that
//!   a Yggdrasil account is dropped by its own module, which tells the server
//!   first, and the other two by the store.
//! * `finish_add`, after the add-account dialog stored an account — [`added`].
//! * `account_avatar::account_head`, the head cropped from the skin or from the
//!   UUID's default — [`account_head`], with one crop per size a surface draws.
//! * `sessions::setup`'s one subscriber and `sessions::observe`'s registry —
//!   [`subscription`] and [`Sessions`]. The registry is gone because there is
//!   nothing to fan out to: an event arrives as a [`Message`] the shell routes, and
//!   the running list it maintains is a field the surfaces that used to observe
//!   read. `sessions::setup` logged how many sessions were already up and threw the
//!   snapshot away; here the snapshot is replayed into the stream, so a field read
//!   before the first event is already right.
//!
//! What stays with the surface that owns it, and is not here: `AccountSummaryState`
//! and `AccountDetailsState` (the two account overlays' own data), which account
//! the details overlay is *looking at* (`account_details`'s `VIEWED`, which is a
//! transient choice and not the launcher's selection), the delete confirmation's
//! `deleting` flag, and the add dialog's login task — including the device-code
//! polling, which is that dialog's, so nothing in this module polls.
//!
//! Two things iced does differently, and what stands in: `AvatarMask`'s
//! `round_image` and `drop_shadow` are not ported, because iced's `image` widget
//! takes the corner radius itself and has no way to blur a subtree's alpha (the
//! `iced-ui` avatar notes the same gap). And the pixels are handed over straight
//! rather than premultiplied: `SharedPixelBuffer` was read as premultiplied, while
//! iced's image pipeline blends with `SrcAlpha`/`OneMinusSrcAlpha`.

// The surfaces that read this are ported but the shell does not route to them yet;
// the allow goes away with the last of the controllers.
#![allow(dead_code)]

use std::collections::HashMap;
use std::convert::identity;
use std::time::Duration;

use account::Account;
use base64::{Engine, engine::general_purpose};
use chrono::{Datelike, Local, TimeZone};
use futures::{StreamExt, channel::mpsc, stream};
use iced::Subscription;
use iced::widget::image::Handle;
use launch::running::{self, RunningInstance, SessionEvent};
use shared::Sink;
use uuid::Uuid;

use crate::shared::{Dialog, Shared};

/// `GameState.current-account-avatar`: the title bar's chip and the game screen's
/// summary both draw it at 56px.
const CHIP_SIZE: u32 = 56;
/// `AccountSummaryState.avatar`: the summary's current-account card.
const CARD_SIZE: u32 = 44;
/// `AccountSummaryState.others[].avatar`: one row of the summary's list.
const ROW_SIZE: u32 = 24;
/// `AccountDetailsState.avatar`: the details overlay's header.
const DETAILS_SIZE: u32 = 64;
/// `LaunchState.account-avatar`: the launch screen's hero avatar.
pub(crate) const HERO_SIZE: u32 = 48;

/// How long a failed automatic refresh waits before trying again.
const REFRESH_RETRY: Duration = Duration::from_secs(30);
/// How often the automatic refresh rechecks the current account while it is idle.
const REFRESH_INTERVAL: Duration = Duration::from_secs(30 * 60);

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

/// The account data the surfaces read: `GameState.has-account`,
/// `current-account-name`, `-kind` and `-avatar`, plus what the summary panel's
/// cards show.
///
/// The account list is in the store and this is a projection of it, so a field
/// that is not here is one no surface draws.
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
    /// `GameState.has-account`, which the chip draws logged out without.
    pub fn has_account(&self) -> bool {
        self.current.is_some()
    }

    /// The title bar's head: the current account's skin, or the desaturated
    /// default Steve when nobody is signed in.
    pub fn chip_head(&self) -> Option<Handle> {
        self.current
            .as_ref()
            .and_then(|account| account.heads.chip.clone())
            .or_else(|| account_head(None, CHIP_SIZE))
    }
}

/// The account summary panel, as the overlay mounts it.
///
/// The panel is rebuilt every frame from the store, so everything it draws is
/// owned; the only thing the shell adds is whether it is up.
pub fn summary(shared: &Shared) -> crate::overlays::account_summary::AccountSummary {
    use crate::overlays::account_summary::{AccountSummary, CurrentAccountCard, SummaryAccount};

    let accounts = &shared.accounts;

    let card = accounts
        .current
        .as_ref()
        .map_or_else(CurrentAccountCard::new, |current| {
            CurrentAccountCard::new()
                .name(current.name.clone())
                .avatar(current.heads.card.clone())
                .kind(current.kind)
                .auth_server(current.auth_server.clone())
                .uuid(current.uuid.clone())
        });

    let others: Vec<SummaryAccount> = accounts
        .others
        .iter()
        .map(|other| SummaryAccount {
            key: other.id.to_string(),
            name: other.name.clone(),
            kind: other.kind.to_owned(),
            auth_server: other.auth_server.clone(),
            avatar: other.avatar.clone(),
        })
        .collect();

    AccountSummary::new()
        .top(crate::screens::game::TITLE_BAR_HEIGHT)
        .window_size(shared.window_size)
        .has_account(accounts.has_account())
        .card(card)
        .others(others)
}

/// The current account, as the chip, the summary card and the details header
/// draw it.
#[derive(Clone)]
pub struct CurrentAccount {
    /// The record's id, which is what a selection or a removal names and what
    /// `update` compares a server name against.
    pub id: Uuid,
    /// `GameState.current-account-name`.
    pub name: String,
    /// `GameState.current-account-kind`, and the summary card's `kind`.
    pub kind: &'static str,
    /// `AccountSummaryState.uuid`.
    pub uuid: String,
    /// `AccountSummaryState.auth_server`: the Yggdrasil server's own name once its
    /// API has answered, and [`default_auth_server`] until then.
    pub auth_server: String,
    /// `refresh-kind` / `-year` / `-month` / `-day`.
    pub refresh: RefreshDate,
    /// The head at each size a surface draws it.
    pub heads: Heads,
}

/// The current account's head, cropped once per size it is drawn at.
///
/// The Slint game screen memoised the same crops by `<id>@<size>`; here the sizes
/// the account surfaces ask for are part of the projection, so a `view` never
/// decodes a skin.
#[derive(Clone, Default)]
pub struct Heads {
    /// [`CHIP_SIZE`]: the title bar's chip and the game screen's summary.
    pub chip: Option<Handle>,
    /// [`CARD_SIZE`]: the summary's current-account card.
    pub card: Option<Handle>,
    /// [`DETAILS_SIZE`]: the details overlay's header.
    pub details: Option<Handle>,
    /// [`HERO_SIZE`]: the launch screen's hero avatar.
    pub hero: Option<Handle>,
}

/// One row of the summary's list of the accounts that are not current.
#[derive(Clone)]
pub struct OtherAccount {
    /// The record's id.
    pub id: Uuid,
    /// `name`.
    pub name: String,
    /// `kind`.
    pub kind: &'static str,
    /// The Yggdrasil server's own name once its API has answered.
    pub auth_server: String,
    /// [`ROW_SIZE`]: the row's head.
    pub avatar: Option<Handle>,
}

/// `refresh-kind`/`-year`/`-month`/`-day`, which the summary card and the details
/// header translate into a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefreshDate {
    /// `"year-month-day"`, or `"never"`.
    pub kind: &'static str,
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

impl RefreshDate {
    /// An account with no refresh on record: an offline profile, or a Microsoft
    /// token whose expiry says nothing about when it was refreshed.
    pub const NEVER: Self = Self {
        kind: "never",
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
    let is_resolved = |kind: &str, auth_server: &str| {
        kind == "Yggdrasil" && !auth_server.is_empty() && auth_server != "Yggdrasil"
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
    if current.kind == "Offline" {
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
            kind: current.kind(),
            uuid: current.get_profile_uuid(),
            auth_server: default_auth_server(current),
            refresh: refresh_date(current),
            heads: Heads {
                chip: account_head(Some(current), CHIP_SIZE),
                card: account_head(Some(current), CARD_SIZE),
                details: account_head(Some(current), DETAILS_SIZE),
                hero: account_head(Some(current), HERO_SIZE),
            },
        }),
        others: stored
            .iter()
            .filter(|account| account.id() != current.id())
            .map(|account| OtherAccount {
                id: account.id(),
                name: account.get_profile_name(),
                kind: account.kind(),
                auth_server: default_auth_server(account),
                avatar: account_head(Some(account), ROW_SIZE),
            })
            .collect(),
        ..Accounts::default()
    }
}

/// The Yggdrasil API's own name for the account's server, as a task.
///
/// Nothing is fetched for any other kind of account, and a server that does not
/// answer leaves [`default_auth_server`]'s value in place — which is what the
/// `.slint`'s `fetch_server_name` did with a failed request. [`load`] asks this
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
        kind: "year-month-day",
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
    let size = size.max(1);
    let uuid = profile.id.to_string();
    let pixels = skin_pixels(
        account::yggdrasil::get_skin_url(profile).as_deref(),
        &uuid,
        size,
    )?;

    Some(Handle::from_rgba(size, size, pixels))
}

/// The head a surface draws for `account` at `size` pixels square.
///
/// `None` is logged out, where the bundled wide Steve is drawn desaturated because
/// iced's image widget has no filter to do it at draw time.
pub fn account_head(account: Option<&Account>, size: u32) -> Option<Handle> {
    let size = size.max(1);
    let pixels = match account {
        Some(account) => skin_pixels(
            account_skin_url(account).as_deref(),
            &account.get_profile_uuid(),
            size,
        )?,
        None => grayscale(&default_skin_pixels("steve", "wide", size)?),
    };

    Some(Handle::from_rgba(size, size, pixels))
}

/// The head of an account's own skin, or of the default its UUID picks when it
/// has none or the stored URL was not downloaded into a data URL.
fn skin_pixels(skin_url: Option<&str>, uuid: &str, size: u32) -> Option<Vec<u8>> {
    let texture = skin_url
        .and_then(decode_skin_url)
        .or_else(|| decode(default_skin(uuid)?.texture))?;

    Some(head(&texture, size))
}

/// The head of a bundled default skin, by the two names a [`DefaultSkin`] carries.
fn default_skin_pixels(texture_name: &str, model_type: &str, size: u32) -> Option<Vec<u8>> {
    let skin = DEFAULT_SKINS
        .iter()
        .find(|skin| skin.texture_name == texture_name && skin.model_type == model_type)?;

    Some(head(&decode(skin.texture)?, size))
}

/// `filter: grayscale(1)`, in the CSS filter's own luminance weights.
fn grayscale(pixels: &[u8]) -> Vec<u8> {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| {
            let luminance =
                (0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32)
                    .round() as u8;

            [luminance, luminance, luminance, pixel[3]]
        })
        .collect()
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

/// Decodes a `data:` URL, which is how a downloaded skin is stored. A skin that
/// could not be downloaded stays an http URL, which is not one of these.
pub(crate) fn decode_skin_url(url: &str) -> Option<image::RgbaImage> {
    if !url.starts_with("data:") {
        return None;
    }
    let (_, data) = url.split_once(',')?;
    let bytes = general_purpose::STANDARD_NO_PAD
        .decode(data)
        .or_else(|_| general_purpose::STANDARD.decode(data))
        .ok()?;

    decode(&bytes)
}

fn decode(bytes: &[u8]) -> Option<image::RgbaImage> {
    image::load_from_memory(bytes)
        .ok()
        .map(|image| image.into_rgba8())
}

/// The head of `skin`, square and straight-alpha: the face, inset by the margin the
/// avatar's ring sits in, with the hat layer composited over it.
///
/// The corners are left square — iced's `image` widget rounds the raster with its
/// own border radius, which is what the Slint `AvatarMask` global did in pixels.
fn head(skin: &image::RgbaImage, size: u32) -> Vec<u8> {
    let size = size.max(1);
    // An HD skin crops the same face: the texture is scaled from its 64px width.
    let scale = skin.width() as f32 / 64.0;
    let inset = ((size as f32) / 18.0).round() as u32;
    let inner = size.saturating_sub(inset.saturating_mul(2)).max(1);

    let face = Layer {
        region: (8.0, 8.0),
        origin: inset,
        side: inner,
    };
    let hat = Layer {
        region: (40.0, 8.0),
        origin: 0,
        side: size,
    };

    let mut pixels = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut pixel = [0f32; 4];
            if x >= inset
                && x < size.saturating_sub(inset)
                && y >= inset
                && y < size.saturating_sub(inset)
                && let Some(sample) = face.sample(skin, scale, x, y)
            {
                pixel = to_float(sample);
            }
            if let Some(sample) = hat.sample(skin, scale, x, y) {
                pixel = over(to_float(sample), pixel);
            }
            let index = ((y * size + x) * 4) as usize;
            pixels[index..index + 4].copy_from_slice(&to_bytes(pixel));
        }
    }

    pixels
}

/// One draw layer: the source region in skin pixels, and where the destination
/// square sits in the image.
struct Layer {
    region: (f32, f32),
    origin: u32,
    side: u32,
}

impl Layer {
    fn sample(
        &self,
        skin: &image::RgbaImage,
        scale: f32,
        dest_x: u32,
        dest_y: u32,
    ) -> Option<[u8; 4]> {
        let local =
            |dest: u32| (dest as f32 + 0.5 - self.origin as f32) * (8.0 * scale) / self.side as f32;
        let source_x = (self.region.0 * scale + local(dest_x)).floor();
        let source_y = (self.region.1 * scale + local(dest_y)).floor();
        if source_x < 0.0 || source_y < 0.0 {
            return None;
        }
        let (source_x, source_y) = (source_x as u32, source_y as u32);

        (source_x < skin.width() && source_y < skin.height())
            .then(|| skin.get_pixel(source_x, source_y).0)
    }
}

fn to_float(pixel: [u8; 4]) -> [f32; 4] {
    pixel.map(|channel| channel as f32 / 255.0)
}

fn to_bytes(pixel: [f32; 4]) -> [u8; 4] {
    pixel.map(|channel| (channel * 255.0).round().clamp(0.0, 255.0) as u8)
}

/// Source-over compositing, the blend the hat layer is drawn with.
fn over(source: [f32; 4], destination: [f32; 4]) -> [f32; 4] {
    let alpha = source[3] + destination[3] * (1.0 - source[3]);
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let channel = |index: usize| {
        (source[index] * source[3] + destination[index] * destination[3] * (1.0 - source[3]))
            / alpha
    };

    [channel(0), channel(1), channel(2), alpha]
}

/// One bundled default skin: the texture, and the two names a surface may ask for
/// it by.
struct DefaultSkin {
    texture_name: &'static str,
    model_type: &'static str,
    texture: &'static [u8],
}

/// Slim models first, then wide, each in the same order; [`default_skin`] indexes
/// into this, so it must not be sorted.
const DEFAULT_SKINS: [DefaultSkin; 18] = [
    DefaultSkin {
        texture_name: "alex",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_ALEX,
    },
    DefaultSkin {
        texture_name: "ari",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_ARI,
    },
    DefaultSkin {
        texture_name: "efe",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_EFE,
    },
    DefaultSkin {
        texture_name: "kai",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_KAI,
    },
    DefaultSkin {
        texture_name: "makena",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_MAKENA,
    },
    DefaultSkin {
        texture_name: "noor",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_NOOR,
    },
    DefaultSkin {
        texture_name: "steve",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_STEVE,
    },
    DefaultSkin {
        texture_name: "sunny",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_SUNNY,
    },
    DefaultSkin {
        texture_name: "zuri",
        model_type: "slim",
        texture: crate::assets::skins::SLIM_ZURI,
    },
    DefaultSkin {
        texture_name: "alex",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_ALEX,
    },
    DefaultSkin {
        texture_name: "ari",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_ARI,
    },
    DefaultSkin {
        texture_name: "efe",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_EFE,
    },
    DefaultSkin {
        texture_name: "kai",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_KAI,
    },
    DefaultSkin {
        texture_name: "makena",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_MAKENA,
    },
    DefaultSkin {
        texture_name: "noor",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_NOOR,
    },
    DefaultSkin {
        texture_name: "steve",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_STEVE,
    },
    DefaultSkin {
        texture_name: "sunny",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_SUNNY,
    },
    DefaultSkin {
        texture_name: "zuri",
        model_type: "wide",
        texture: crate::assets::skins::WIDE_ZURI,
    },
];

/// The default skin a UUID picks, hashed the way Java's `UUID.hashCode()` does.
/// `None` for a UUID that does not parse.
fn default_skin(uuid: &str) -> Option<&'static DefaultSkin> {
    let hash = uuid_hash_code(uuid)?;

    Some(&DEFAULT_SKINS[hash.rem_euclid(DEFAULT_SKINS.len() as i32) as usize])
}

/// Java's `UUID.hashCode()`, accepting both the hyphenated and plain forms.
fn uuid_hash_code(uuid: &str) -> Option<i32> {
    let hex: String = uuid.chars().filter(|character| *character != '-').collect();
    if hex.len() != 32 || !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return None;
    }
    let most_significant = u64::from_str_radix(&hex[..16], 16).ok()?;
    let least_significant = u64::from_str_radix(&hex[16..], 16).ok()?;
    let hilo = most_significant ^ least_significant;

    Some(((hilo >> 32) as u32 ^ hilo as u32) as i32)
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

    /// Opaque everywhere, so every drawn pixel is opaque and what comes back is the
    /// drawing alone.
    fn opaque_skin() -> image::RgbaImage {
        image::RgbaImage::from_pixel(64, 64, image::Rgba([255, 0, 0, 255]))
    }

    fn data_url(bytes: &[u8]) -> String {
        format!(
            "data:image/png;base64,{}",
            general_purpose::STANDARD.encode(bytes)
        )
    }

    #[test]
    fn the_head_is_a_square_of_the_skin_it_was_cut_from() {
        const SIZE: u32 = 56;
        let pixels = head(&opaque_skin(), SIZE);

        assert_eq!(pixels.len(), (SIZE * SIZE * 4) as usize);
        // The skin is opaque red, so a straight-alpha pixel stays fully red.
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| *pixel == [255, 0, 0, 255]),
            "every pixel is the skin's own"
        );
    }

    #[test]
    fn a_skin_smaller_than_the_margin_still_draws_a_head() {
        // One pixel square is a texture `head` cannot cut a face out of, and it must
        // not divide by zero or leave the buffer unwritten.
        let pixels = head(&opaque_skin(), 1);

        assert_eq!(pixels.len(), 4);
    }

    #[test]
    fn the_logged_out_head_is_the_bundled_steve_desaturated() {
        let pixels = default_skin_pixels("steve", "wide", ROW_SIZE).expect("the bundled skin");

        // One pixel of the bundled head, before the filter, and the same after.
        let logged_out = grayscale(&pixels);

        assert_eq!(logged_out.len(), pixels.len());
        assert!(
            logged_out
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]),
            "every pixel is grey"
        );
        assert!(
            logged_out
                .as_chunks::<4>()
                .0
                .iter()
                .zip(pixels.as_chunks::<4>().0)
                .all(|(grey, before)| grey[3] == before[3]),
            "the filter leaves the alpha alone"
        );
    }

    #[test]
    fn an_account_without_a_skin_draws_the_default_its_uuid_picks() {
        let account = offline("Steve", None);
        let uuid = account.get_profile_uuid();
        let picked = default_skin(&uuid).expect("the UUID picks a skin");

        assert_eq!(
            skin_pixels(account_skin_url(&account).as_deref(), &uuid, ROW_SIZE),
            Some(head(
                &decode(picked.texture).expect("the bundled texture"),
                ROW_SIZE
            )),
            "an account with no skin is drawn as its UUID's default"
        );
        // The handles themselves carry a fresh id each time they are built, so
        // what a logged-in head is worth checking for is that there is one.
        assert!(account_head(Some(&account), ROW_SIZE).is_some());
        assert!(
            account_head(None, ROW_SIZE).is_some(),
            "the logged-out head"
        );
    }

    #[test]
    fn a_stored_skin_is_decoded_from_its_data_url() {
        let skin = image::DynamicImage::ImageRgba8(opaque_skin());
        let mut png = std::io::Cursor::new(Vec::new());
        skin.write_to(&mut png, image::ImageFormat::Png)
            .expect("the skin encodes");
        let account = offline("Steve", Some(data_url(png.get_ref())));

        assert_eq!(
            skin_pixels(account_skin_url(&account).as_deref(), "", ROW_SIZE)
                .expect("the head of the stored skin")
                .as_chunks::<4>()
                .0
                .first(),
            Some(&[255, 0, 0, 255]),
            "the skin's own colour is what is drawn"
        );
        // A URL that is not a stored skin is not fetched here, so there is nothing
        // to draw and the surface falls back to its placeholder.
        assert!(decode_skin_url("https://example.invalid/skin.png").is_none());
    }

    #[test]
    fn the_default_skin_is_picked_by_java_hash_code() {
        // The same UUID always picks the same skin, and both spellings of it agree.
        let uuid = "8f1e0a1f-0dcb-4f5b-9f1a-2b9a1c2d3e4f";
        let plain = uuid.replace('-', "");

        assert_eq!(
            default_skin(uuid).map(|skin| skin.texture_name),
            default_skin(&plain).map(|skin| skin.texture_name),
        );
        assert!(default_skin("not-a-uuid").is_none());
        assert_eq!(DEFAULT_SKINS.len(), 18, "nine textures, two model types");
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

        assert_eq!(refresh.kind, "year-month-day");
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
        assert_eq!(shown.kind, "Offline");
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
            kind: "Offline",
            uuid: "0000".to_owned(),
            auth_server: String::new(),
            refresh: RefreshDate::NEVER,
            heads: Heads::default(),
        });
        shared.accounts.others = vec![OtherAccount {
            id: other,
            name: "Little".to_owned(),
            kind: "Yggdrasil",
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
