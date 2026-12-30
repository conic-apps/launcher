// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The add-account overlay's controller: the Microsoft browser and device-code
//! flows, the Yggdrasil server lookup, sign-in and profile chooser, and the
//! offline profile form.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Duration;

use account::microsoft::LoginEvent;
use account::yggdrasil::yggdrasil_user_api::Profile;
use account::{Error, LoginRequest, LoginTaskState, get_uuid_from_username};
use iced::{Element, Task};
use uuid::Uuid;

use crate::overlays::account_add::account_add_microsoft::{self, Link};
use crate::overlays::account_add::account_add_offline;
use crate::overlays::account_add::account_add_yggdrasil::{self, YggdrasilProfileItem};
use crate::overlays::account_add::{
    AccountAddMicrosoft, AccountAddOffline, AccountAddOverlay, AccountAddYggdrasil, LoginProgress,
    MicrosoftView, OverlayMessage, Page, Service, YggdrasilView,
};
use crate::overlays::state::{Message as StateMessage, OverlayContext, Overlays};
use crate::services::account_add::{
    self, AUTH_CODE_TIMEOUT, AuthCodeOutcome, BoundAuthCode, MicrosoftResult, PendingYggdrasil,
    YggAuth, YggdrasilFailure, YggdrasilProfileChoice, YggdrasilServerMetadata,
};
use crate::shared::Shared;
use crate::shell::Message as ShellMessage;
use crate::support::process::open_url;

/// The Microsoft subpage's own state.
#[derive(Clone)]
struct MicrosoftState {
    view: MicrosoftView,
    progress: Option<LoginProgress>,
    error: String,
    user_code: String,
    verification_uri: String,
    expires_in: i32,
    copied_code: bool,
    auth_code_login_url: String,
    device_flow: bool,
}

impl Default for MicrosoftState {
    fn default() -> Self {
        Self {
            view: MicrosoftView::Waiting,
            progress: None,
            error: String::new(),
            user_code: String::new(),
            verification_uri: String::new(),
            expires_in: 0,
            copied_code: false,
            auth_code_login_url: String::new(),
            device_flow: false,
        }
    }
}

/// The Yggdrasil subpage's own state.
#[derive(Clone)]
struct YggdrasilState {
    view: YggdrasilView,
    api_root: String,
    username: String,
    password: String,
    server_name: String,
    server_homepage: String,
    error: String,
    profiles: Vec<YggdrasilProfileItem>,
}

impl Default for YggdrasilState {
    fn default() -> Self {
        Self {
            view: YggdrasilView::ApiRoot,
            api_root: String::new(),
            username: String::new(),
            password: String::new(),
            server_name: String::new(),
            server_homepage: String::new(),
            error: String::new(),
            profiles: Vec::new(),
        }
    }
}

/// The offline subpage's own state.
#[derive(Clone, Default)]
struct OfflineState {
    username: String,
}

#[derive(Clone)]
struct AccountAddSnapshot {
    page: Page,
    microsoft: MicrosoftState,
    yggdrasil: YggdrasilState,
    offline: OfflineState,
}

impl AccountAddSnapshot {
    fn key(&self) -> u64 {
        content_key(self.page, &self.microsoft, &self.yggdrasil)
    }
}

/// This flow's messages.
#[derive(Clone)]
pub enum Message {
    /// A service option was picked.
    SelectService(Service),
    /// The Microsoft screen's own.
    Microsoft(account_add_microsoft::Message),
    /// The Yggdrasil screen's own.
    Yggdrasil(account_add_yggdrasil::Message),
    /// The offline screen's own.
    Offline(account_add_offline::Message),
    /// The browser callback answered.
    AuthCodeFinished {
        flow: u64,
        redirect_uri: String,
        outcome: AuthCodeOutcome,
    },
    /// One progress event off the running Microsoft login.
    MicrosoftEvent { flow: u64, event: LoginEvent },
    /// The Microsoft login task ended.
    MicrosoftFinished { flow: u64, result: MicrosoftResult },
    /// One second of the device code's countdown elapsed.
    DeviceCodeTick { flow: u64 },
    /// The Yggdrasil API root's server info lookup answered.
    YggdrasilServer {
        flow: u64,
        result: Result<YggdrasilServerMetadata, YggdrasilFailure>,
    },
    /// The Yggdrasil credentials form answered.
    YggdrasilAuthenticated {
        flow: u64,
        result: Result<YggAuth, YggdrasilFailure>,
    },
    /// Storing the chosen Yggdrasil profiles ended.
    YggdrasilAdded {
        flow: u64,
        result: Result<Uuid, YggdrasilFailure>,
    },
    /// Storing the offline profile ended.
    OfflineAdded {
        flow: u64,
        result: Result<Uuid, String>,
    },
    /// An account was added and the overlay may close.
    Done,
    /// The page transition's outgoing content may be dropped.
    TransitionDone { generation: u64 },
    /// The background half of a login task produced nothing to show.
    Ignore,
}

/// The add-account flow's state.
pub struct AccountAddFlow {
    page: Page,
    microsoft: MicrosoftState,
    yggdrasil: YggdrasilState,
    offline: OfflineState,
    login: LoginTaskState,
    callback: Option<iced::task::Handle>,
    flow: u64,
    pending_yggdrasil: Option<PendingYggdrasil>,
    previous: Option<AccountAddSnapshot>,
    transition_generation: u64,
}

impl AccountAddFlow {
    /// The flow at rest, on the account-type options.
    pub fn new() -> Self {
        Self {
            page: Page::Options,
            microsoft: MicrosoftState::default(),
            yggdrasil: YggdrasilState::default(),
            offline: OfflineState::default(),
            login: LoginTaskState::default(),
            callback: None,
            flow: 0,
            pending_yggdrasil: None,
            previous: None,
            transition_generation: 0,
        }
    }

    /// The overlay to draw this frame.
    pub fn view(&self, shared: &Shared, visible: bool) -> Element<'_, OverlayMessage> {
        let tokens = shared.tokens;

        let previous = self.previous.as_ref().map(|previous| {
            AccountAddOverlay::new()
                .has_microsoft(shared.accounts.has_microsoft)
                .page(previous.page)
                .microsoft(microsoft_view(&previous.microsoft))
                .yggdrasil(yggdrasil_view(&previous.yggdrasil))
                .offline(offline_view(&previous.offline))
                .body(tokens)
        });

        AccountAddOverlay::new()
            .top(crate::screens::game::TITLE_BAR_HEIGHT)
            .window_size(shared.window_size)
            .visible(visible)
            .has_microsoft(shared.accounts.has_microsoft)
            .page(self.page)
            .microsoft(microsoft_view(&self.microsoft))
            .yggdrasil(yggdrasil_view(&self.yggdrasil))
            .offline(offline_view(&self.offline))
            .content_key(self.content_key())
            .previous(previous)
            .view(tokens)
    }

    fn content_key(&self) -> u64 {
        content_key(self.page, &self.microsoft, &self.yggdrasil)
    }

    fn snapshot(&self) -> AccountAddSnapshot {
        AccountAddSnapshot {
            page: self.page,
            microsoft: self.microsoft.clone(),
            yggdrasil: self.yggdrasil.clone(),
            offline: self.offline.clone(),
        }
    }

    /// The overlay opened: back to the first page with every flow cleared.
    pub fn reset(&mut self) {
        self.cancel_flows();
        self.page = Page::Options;
        self.microsoft = MicrosoftState::default();
        self.yggdrasil = YggdrasilState::default();
        self.offline = OfflineState::default();
        self.pending_yggdrasil = None;
        self.previous = None;
        self.transition_generation = self.transition_generation.wrapping_add(1);
    }

    /// The overlay closed: stop every running flow.
    pub fn close(&mut self) {
        self.cancel_flows();
        self.pending_yggdrasil = None;
    }

    /// Applies a press or an asynchronous reply.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        let before = self.snapshot();
        let task = self.update_inner(message, shared);

        if before.key() == self.content_key() {
            return task;
        }

        self.previous = Some(before);
        self.transition_generation = self.transition_generation.wrapping_add(1);
        let generation = self.transition_generation;
        let settle = Task::perform(
            async move {
                tokio::time::sleep(super::content_transition::DURATION + Duration::from_millis(40))
                    .await;
            },
            move |()| Message::TransitionDone { generation },
        );

        Task::batch([task, settle])
    }

    fn update_inner(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::SelectService(service) => self.select_service(service, shared),
            Message::Microsoft(message) => self.microsoft_ui(message, shared),
            Message::Yggdrasil(message) => self.yggdrasil_ui(message),
            Message::Offline(message) => self.offline_ui(message),
            Message::AuthCodeFinished {
                flow,
                redirect_uri,
                outcome,
            } => {
                if flow != self.flow || self.page != Page::Microsoft {
                    return Task::none();
                }
                self.release_auth_code();
                match outcome {
                    AuthCodeOutcome::Code(code) => self.start_microsoft_login(
                        LoginRequest::AuthCode { code, redirect_uri },
                        false,
                    ),
                    AuthCodeOutcome::Declined(reason) => {
                        log::info!("the browser refused the sign-in: {reason}");
                        self.microsoft.error = crate::localization::account::account_add_microsoft::the_sign_in_was_cancelled_or_timed_out().to_owned();
                        self.microsoft.view = MicrosoftView::Error;

                        Task::none()
                    }
                    AuthCodeOutcome::NoRedirect => {
                        log::info!(
                            "no browser came back to the sign-in callback in {AUTH_CODE_TIMEOUT:?}"
                        );
                        self.microsoft.error = crate::localization::account::account_add_microsoft::the_sign_in_was_cancelled_or_timed_out().to_owned();
                        self.microsoft.view = MicrosoftView::Error;

                        Task::none()
                    }
                }
            }
            Message::MicrosoftEvent { flow, event } => {
                if flow != self.flow || self.page != Page::Microsoft {
                    return Task::none();
                }

                if let LoginEvent::WaitingForAuthorization {
                    user_code,
                    verification_uri,
                    expires_in,
                    ..
                } = event
                {
                    self.microsoft.user_code = user_code.clone();
                    self.microsoft.verification_uri = verification_uri;
                    self.microsoft.expires_in = i32::try_from(expires_in).unwrap_or(i32::MAX);
                    account_add::copy_text(&user_code);
                    self.microsoft.view = MicrosoftView::DeviceCode;

                    return account_add::device_code_tick(move || Message::DeviceCodeTick { flow });
                }

                if let Some(kind) = account_add::progress_kind(&event) {
                    self.microsoft.progress = Some(kind);
                    self.microsoft.view = MicrosoftView::Processing;
                }

                Task::none()
            }
            Message::MicrosoftFinished { flow, result } => {
                if flow != self.flow || self.page != Page::Microsoft {
                    return Task::none();
                }

                match result {
                    MicrosoftResult::Ok(account) => {
                        account::store().select(account);

                        Task::done(Message::Done)
                    }
                    MicrosoftResult::Aborted => {
                        if self.microsoft.device_flow {
                            self.microsoft.view = MicrosoftView::DeviceCode;
                        } else {
                            self.microsoft.error = crate::localization::account::account_add_microsoft::the_sign_in_was_cancelled_or_timed_out().to_owned();
                            self.microsoft.view = MicrosoftView::Error;
                        }

                        Task::none()
                    }
                    MicrosoftResult::DeviceCodeExpired if self.microsoft.device_flow => {
                        self.start_microsoft_login(LoginRequest::DeviceCode, true)
                    }
                    MicrosoftResult::DeviceCodeExpired => {
                        self.microsoft.error = Error::DeviceCodeExpired.to_string();
                        self.microsoft.view = MicrosoftView::Error;

                        Task::none()
                    }
                    MicrosoftResult::Error(error) => {
                        self.microsoft.error = error;
                        self.microsoft.view = MicrosoftView::Error;

                        Task::none()
                    }
                }
            }
            Message::DeviceCodeTick { flow } => {
                if flow != self.flow
                    || self.page != Page::Microsoft
                    || self.microsoft.view != MicrosoftView::DeviceCode
                {
                    return Task::none();
                }
                if self.microsoft.expires_in > 0 {
                    self.microsoft.expires_in -= 1;
                    if self.microsoft.expires_in > 0 {
                        return account_add::device_code_tick(move || Message::DeviceCodeTick {
                            flow,
                        });
                    }
                }

                Task::none()
            }
            Message::YggdrasilServer { flow, result } => {
                if flow != self.flow || self.page != Page::Yggdrasil {
                    return Task::none();
                }

                match result {
                    Ok(server) => {
                        self.yggdrasil.api_root = server.api_root;
                        self.yggdrasil.server_name = server.name;
                        self.yggdrasil.server_homepage = server.homepage;
                        self.yggdrasil.error.clear();
                        self.yggdrasil.view = YggdrasilView::Credentials;
                    }
                    Err(error) => {
                        self.yggdrasil.error = account_add::yggdrasil_failure_message(&error);
                        self.yggdrasil.view = YggdrasilView::ApiRoot;
                    }
                }

                Task::none()
            }
            Message::YggdrasilAuthenticated { flow, result } => {
                if flow != self.flow || self.page != Page::Yggdrasil {
                    return Task::none();
                }

                match result {
                    Ok(auth) => self.yggdrasil_authenticated(auth),
                    Err(error) => {
                        self.yggdrasil.error = account_add::yggdrasil_failure_message(&error);
                        self.yggdrasil.view = YggdrasilView::Error;

                        Task::none()
                    }
                }
            }
            Message::YggdrasilAdded { flow, result } => {
                if flow != self.flow || self.page != Page::Yggdrasil {
                    return Task::none();
                }

                match result {
                    Ok(account) => {
                        account::store().select(account);

                        Task::done(Message::Done)
                    }
                    Err(error) => {
                        self.yggdrasil.error = account_add::yggdrasil_failure_message(&error);
                        self.yggdrasil.view = YggdrasilView::Error;

                        Task::none()
                    }
                }
            }
            Message::OfflineAdded { flow, result } => {
                if flow != self.flow || self.page != Page::Offline {
                    return Task::none();
                }

                match result {
                    Ok(account) => {
                        account::store().select(account);

                        Task::done(Message::Done)
                    }
                    Err(error) => {
                        log::error!("failed to add the offline account: {error}");

                        Task::none()
                    }
                }
            }
            Message::TransitionDone { generation } => {
                if generation == self.transition_generation {
                    self.previous = None;
                }

                Task::none()
            }
            Message::Done | Message::Ignore => Task::none(),
        }
    }

    fn select_service(&mut self, service: Service, shared: &Shared) -> Task<Message> {
        if !matches!(service, Service::Microsoft) && !shared.accounts.has_microsoft {
            return Task::none();
        }

        self.cancel_flows();
        self.pending_yggdrasil = None;

        match service {
            Service::Microsoft => {
                self.microsoft = MicrosoftState::default();
                self.page = Page::Microsoft;

                self.prepare_auth_code(shared)
            }
            Service::Yggdrasil => {
                self.yggdrasil = YggdrasilState::default();
                self.page = Page::Yggdrasil;

                Task::none()
            }
            Service::Offline => {
                self.offline = OfflineState::default();
                self.page = Page::Offline;

                Task::none()
            }
        }
    }

    fn microsoft_ui(
        &mut self,
        message: account_add_microsoft::Message,
        shared: &Shared,
    ) -> Task<Message> {
        match message {
            account_add_microsoft::Message::CopyCode => {
                account_add::copy_text(&self.microsoft.user_code);
                self.microsoft.copied_code = true;

                Task::none()
            }
            account_add_microsoft::Message::Link(link) => match link {
                Link::OpenVerification => {
                    open_url(&self.microsoft.verification_uri);

                    Task::none()
                }
                Link::UseAuthCode => {
                    self.login.cancel();
                    self.release_auth_code();
                    self.microsoft.device_flow = false;
                    self.microsoft.user_code.clear();
                    self.microsoft.verification_uri.clear();
                    self.microsoft.expires_in = 0;
                    self.microsoft.view = MicrosoftView::Waiting;

                    self.prepare_auth_code(shared)
                }
                Link::UseDeviceCode => {
                    self.login.cancel();
                    self.release_auth_code();
                    self.microsoft.user_code.clear();
                    self.microsoft.verification_uri.clear();
                    self.microsoft.expires_in = 0;
                    self.microsoft.copied_code = false;

                    self.start_microsoft_login(LoginRequest::DeviceCode, true)
                }
            },
        }
    }

    fn yggdrasil_ui(&mut self, message: account_add_yggdrasil::Message) -> Task<Message> {
        match message {
            account_add_yggdrasil::Message::ApiRoot(value) => {
                self.yggdrasil.api_root = value;
                self.yggdrasil.error.clear();

                Task::none()
            }
            account_add_yggdrasil::Message::ConfirmApiRoot => {
                let api_root = self.yggdrasil.api_root.trim().to_string();
                if api_root.is_empty() {
                    return Task::none();
                }

                let flow = self.next_flow();
                self.yggdrasil.view = YggdrasilView::Checking;
                self.yggdrasil.error.clear();

                account_add::resolve_yggdrasil_server(api_root, move |result| {
                    Message::YggdrasilServer { flow, result }
                })
            }
            account_add_yggdrasil::Message::OpenServerHomepage => {
                open_url(&self.yggdrasil.server_homepage);

                Task::none()
            }
            account_add_yggdrasil::Message::Username(value) => {
                self.yggdrasil.username = value;

                Task::none()
            }
            account_add_yggdrasil::Message::Password(value) => {
                self.yggdrasil.password = value;

                Task::none()
            }
            account_add_yggdrasil::Message::Submit => {
                let api_root = self.yggdrasil.api_root.trim().to_string();
                let username = self.yggdrasil.username.trim().to_string();
                let password = self.yggdrasil.password.clone();
                if api_root.is_empty() || username.is_empty() || password.trim().is_empty() {
                    return Task::none();
                }

                let flow = self.next_flow();
                self.yggdrasil.view = YggdrasilView::Processing;
                self.yggdrasil.error.clear();

                account_add::authenticate_yggdrasil(api_root, username, password, move |result| {
                    Message::YggdrasilAuthenticated { flow, result }
                })
            }
            account_add_yggdrasil::Message::AddProfiles => {
                let Some(credentials) = self.pending_yggdrasil.clone() else {
                    return Task::none();
                };
                let selected: Vec<Profile> = self
                    .yggdrasil
                    .profiles
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.selected && !row.added)
                    .filter_map(|(index, _)| credentials.profiles.get(index).cloned())
                    .collect();
                if selected.is_empty() {
                    return Task::none();
                }

                self.add_yggdrasil_accounts(credentials, selected)
            }
            account_add_yggdrasil::Message::ToggleProfile(index) => {
                if let Some(row) = self.yggdrasil.profiles.get_mut(index)
                    && !row.added
                {
                    row.selected = !row.selected;
                }

                Task::none()
            }
        }
    }

    fn offline_ui(&mut self, message: account_add_offline::Message) -> Task<Message> {
        match message {
            account_add_offline::Message::Username(value) => {
                self.offline.username = value;

                Task::none()
            }
            account_add_offline::Message::Submit => {
                if !self.offline_can_submit() {
                    return Task::none();
                }
                let username = self.offline.username.trim().to_string();
                let uuid = get_uuid_from_username(&username);

                let flow = self.next_flow();
                account_add::add_offline_account(username, uuid, move |result| {
                    Message::OfflineAdded { flow, result }
                })
            }
        }
    }

    fn offline_can_submit(&self) -> bool {
        !self.offline.username.trim().is_empty()
    }

    /// Binds the loopback listener the browser flow's code comes back on and
    /// opens the browser immediately.
    fn prepare_auth_code(&mut self, shared: &Shared) -> Task<Message> {
        if self.callback.is_some() {
            return Task::none();
        }

        let flow = self.next_flow();
        let BoundAuthCode {
            login_url,
            task,
            handle,
        } = match account_add::bind_auth_code(shared, move |redirect_uri, outcome| {
            Message::AuthCodeFinished {
                flow,
                redirect_uri,
                outcome,
            }
        }) {
            Ok(bound) => bound,
            Err(error) => {
                log::error!("cannot listen for the Microsoft sign-in callback: {error}");
                self.microsoft.error = error.to_string();
                self.microsoft.view = MicrosoftView::Error;

                return Task::none();
            }
        };

        self.microsoft.auth_code_login_url = login_url;
        self.microsoft.view = MicrosoftView::Waiting;
        self.callback = Some(handle);
        open_url(&self.microsoft.auth_code_login_url);

        task
    }

    /// Releases the listener and takes the URL off the screen.
    fn release_auth_code(&mut self) {
        if let Some(handle) = self.callback.take() {
            handle.abort();
        }
        self.microsoft.auth_code_login_url.clear();
    }

    fn start_microsoft_login(&mut self, request: LoginRequest, device_flow: bool) -> Task<Message> {
        self.microsoft.device_flow = device_flow;
        self.microsoft.view = MicrosoftView::Processing;
        self.microsoft.progress = Some(LoginProgress::Prepare);
        self.microsoft.error.clear();

        let flow = self.next_flow();
        account_add::spawn_microsoft_login(
            self.login.clone(),
            request,
            move |event| Message::MicrosoftEvent { flow, event },
            move |result| Message::MicrosoftFinished { flow, result },
            Message::Ignore,
        )
    }

    fn yggdrasil_authenticated(&mut self, auth: YggAuth) -> Task<Message> {
        match account_add::classify_yggdrasil_auth(
            &self.yggdrasil.api_root,
            &self.yggdrasil.username,
            &self.yggdrasil.password,
            auth,
        ) {
            YggdrasilProfileChoice::Choose(credentials) => {
                self.yggdrasil.profiles =
                    account_add::yggdrasil_profile_rows(&credentials, |profile, added, avatar| {
                        YggdrasilProfileItem {
                            name: profile.name.clone(),
                            added,
                            selected: false,
                            avatar,
                        }
                    });
                self.yggdrasil.view = YggdrasilView::Profiles;
                self.pending_yggdrasil = Some(credentials);

                Task::none()
            }
            YggdrasilProfileChoice::Single(credentials, profile) => {
                self.add_yggdrasil_accounts(credentials, vec![profile])
            }
            YggdrasilProfileChoice::Empty => {
                self.yggdrasil.error = crate::localization::account::account_add_yggdrasil::this_account_has_no_game_profile().to_owned();
                self.yggdrasil.view = YggdrasilView::Error;

                Task::none()
            }
        }
    }

    fn add_yggdrasil_accounts(
        &mut self,
        credentials: PendingYggdrasil,
        profiles: Vec<Profile>,
    ) -> Task<Message> {
        let flow = self.next_flow();
        self.yggdrasil.view = YggdrasilView::Processing;
        self.yggdrasil.error.clear();

        account_add::add_yggdrasil_accounts(credentials, profiles, move |result| {
            Message::YggdrasilAdded { flow, result }
        })
    }

    fn next_flow(&mut self) -> u64 {
        self.flow = self.flow.wrapping_add(1);
        self.flow
    }

    fn cancel_flows(&mut self) {
        self.flow = self.flow.wrapping_add(1);
        self.login.cancel();
        self.release_auth_code();
    }
}

impl Default for AccountAddFlow {
    fn default() -> Self {
        Self::new()
    }
}

fn microsoft_view(state: &MicrosoftState) -> AccountAddMicrosoft<'_> {
    AccountAddMicrosoft::new()
        .shown(state.view)
        .progress(state.progress)
        .error(&state.error)
        .user_code(&state.user_code)
        .verification_uri(&state.verification_uri)
        .expires_in(state.expires_in)
        .copied_code(state.copied_code)
}

fn yggdrasil_view(state: &YggdrasilState) -> AccountAddYggdrasil<'_> {
    AccountAddYggdrasil::new()
        .view_state(state.view)
        .api_root(&state.api_root)
        .username(&state.username)
        .password(&state.password)
        .error(&state.error)
        .server_name(&state.server_name)
        .server_homepage(&state.server_homepage)
        .profiles(&state.profiles)
        .has_selection(
            state
                .profiles
                .iter()
                .any(|profile| profile.selected && !profile.added),
        )
}

fn offline_view(state: &OfflineState) -> AccountAddOffline<'_> {
    AccountAddOffline::new()
        .username(&state.username)
        .can_submit(!state.username.trim().is_empty())
}

fn content_key(page: Page, microsoft: &MicrosoftState, yggdrasil: &YggdrasilState) -> u64 {
    let mut hasher = DefaultHasher::new();

    let page = match page {
        Page::Options => 0_u8,
        Page::Microsoft => 1_u8,
        Page::Yggdrasil => 2_u8,
        Page::Offline => 3_u8,
    };

    page.hash(&mut hasher);
    microsoft.view.hash(&mut hasher);
    microsoft.error.hash(&mut hasher);
    yggdrasil.view.hash(&mut hasher);
    yggdrasil.error.hash(&mut hasher);
    yggdrasil.server_name.hash(&mut hasher);
    yggdrasil.server_homepage.hash(&mut hasher);
    yggdrasil.profiles.len().hash(&mut hasher);

    hasher.finish()
}

/// The controller message for one overlay press, or `None` when the press is
/// the overlay's own close.
pub fn from_overlay(message: OverlayMessage) -> Option<Message> {
    match message {
        OverlayMessage::Close => None,
        OverlayMessage::Select(service) => Some(Message::SelectService(service)),
        OverlayMessage::Microsoft(message) => Some(Message::Microsoft(message)),
        OverlayMessage::Yggdrasil(message) => Some(Message::Yggdrasil(message)),
        OverlayMessage::Offline(message) => Some(Message::Offline(message)),
    }
}

impl Overlays {
    /// Opens the add-account overlay from whichever surface asked for it.
    pub(crate) fn open_account_add(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        self.account_panels.summary_open = false;
        self.account_panels.details_open = false;
        self.account_panels.add_open = true;
        self.account_panels.add.reset();

        crate::services::accounts::load(&mut *cx.shared).map(ShellMessage::Accounts)
    }

    /// Closes the add-account overlay, stopping every running flow.
    pub(crate) fn close_account_add(&mut self, _cx: &mut OverlayContext<'_>) {
        self.account_panels.add_open = false;
        self.account_panels.add.close();
    }

    /// The add-account overlay's presses.
    pub(crate) fn account_add_ui(
        &mut self,
        message: crate::overlays::account_add::OverlayMessage,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        match crate::overlays::account_add::controller::from_overlay(message) {
            Some(message) => self
                .account_panels
                .add
                .update(message, &mut *cx.shared)
                .map(|inner| ShellMessage::Overlays(StateMessage::AccountAdd(inner))),
            None => {
                self.close_account_add(cx);

                Task::none()
            }
        }
    }

    /// The add-account flow's asynchronous replies.
    pub(crate) fn account_add_flow(
        &mut self,
        message: crate::overlays::account_add::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let done = matches!(
            message,
            crate::overlays::account_add::controller::Message::Done
        );
        let task = self
            .account_panels
            .add
            .update(message, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(StateMessage::AccountAdd(inner)));

        if done {
            self.close_account_add(cx);

            Task::batch([
                task,
                crate::services::accounts::added(&mut *cx.shared).map(ShellMessage::Accounts),
            ])
        } else {
            task
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AccountAddFlow, Message, Page, Service, YggAuth, YggdrasilFailure, YggdrasilServerMetadata,
        YggdrasilView,
    };
    use crate::overlays::account_add::account_add_offline;
    use crate::shared::Shared;

    #[test]
    fn the_other_services_wait_for_a_microsoft_account() {
        let mut shared = Shared::new(config::Config::default());
        let mut flow = AccountAddFlow::new();

        shared.accounts.has_microsoft = false;
        let _ = flow.update(Message::SelectService(Service::Yggdrasil), &mut shared);
        let _ = flow.update(Message::SelectService(Service::Offline), &mut shared);
        assert_eq!(flow.page, Page::Options);

        shared.accounts.has_microsoft = true;
        let _ = flow.update(Message::SelectService(Service::Offline), &mut shared);
        assert_eq!(flow.page, Page::Offline);
    }

    #[test]
    fn the_offline_form_needs_only_a_username() {
        let mut shared = Shared::new(config::Config::default());
        shared.accounts.has_microsoft = true;
        let mut flow = AccountAddFlow::new();
        assert!(!flow.offline_can_submit());

        let _ = flow.update(Message::SelectService(Service::Offline), &mut shared);
        let _ = flow.update(
            Message::Offline(account_add_offline::Message::Username("Steve".to_owned())),
            &mut shared,
        );
        assert!(flow.offline_can_submit());
    }

    #[test]
    fn yggdrasil_asks_for_credentials_only_after_the_root_answers() {
        let mut shared = Shared::new(config::Config::default());
        shared.accounts.has_microsoft = true;
        let mut flow = AccountAddFlow::new();
        let _ = flow.update(Message::SelectService(Service::Yggdrasil), &mut shared);
        assert_eq!(flow.page, Page::Yggdrasil);
        assert_eq!(flow.yggdrasil.view, YggdrasilView::ApiRoot);

        let flow_id = flow.flow;
        let _ = flow.update(
            Message::YggdrasilServer {
                flow: flow_id,
                result: Err(YggdrasilFailure::Server("offline".to_owned())),
            },
            &mut shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::ApiRoot);
        assert!(flow.yggdrasil.error.contains("offline"));

        let flow_id = flow.flow;
        let _ = flow.update(
            Message::YggdrasilServer {
                flow: flow_id,
                result: Ok(YggdrasilServerMetadata {
                    api_root: "https://example.invalid/api".to_owned(),
                    name: "Example auth".to_owned(),
                    homepage: "https://example.invalid".to_owned(),
                }),
            },
            &mut shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::Credentials);
        assert_eq!(flow.yggdrasil.api_root, "https://example.invalid/api");
        assert_eq!(flow.yggdrasil.server_name, "Example auth");
        assert_eq!(flow.yggdrasil.server_homepage, "https://example.invalid");
    }

    #[test]
    fn a_choice_of_yggdrasil_profiles_opens_the_chooser() {
        use account::yggdrasil::yggdrasil_user_api::Profile;

        let mut shared = Shared::new(config::Config::default());
        shared.accounts.has_microsoft = true;
        let mut flow = AccountAddFlow::new();
        let _ = flow.update(Message::SelectService(Service::Yggdrasil), &mut shared);
        flow.yggdrasil.api_root = "https://example.invalid/api".to_owned();
        flow.yggdrasil.username = "user".to_owned();

        let profiles = vec![
            Profile {
                id: uuid::Uuid::new_v4(),
                name: "First".to_owned(),
                properties: None,
            },
            Profile {
                id: uuid::Uuid::new_v4(),
                name: "Second".to_owned(),
                properties: None,
            },
        ];
        let flow_id = flow.flow;
        let _ = flow.update(
            Message::YggdrasilAuthenticated {
                flow: flow_id,
                result: Ok(YggAuth {
                    access_token: "access".to_owned(),
                    client_token: "client".to_owned(),
                    available_profiles: profiles,
                    selected_profile: None,
                }),
            },
            &mut shared,
        );

        assert_eq!(flow.yggdrasil.view, YggdrasilView::Profiles);
        assert_eq!(flow.yggdrasil.profiles.len(), 2);
        assert!(flow.pending_yggdrasil.is_some());
    }
}
