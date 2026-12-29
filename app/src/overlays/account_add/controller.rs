// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The add-account overlay's controller: the Microsoft browser and device-code
//! flows, the Yggdrasil server lookup, sign-in and profile chooser, and the
//! offline profile form.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use account::authcode::{self, BoundAuthCallback, BrowserRedirectOutcome};
use account::microsoft::{LoginEvent, LoginReporter};
use account::yggdrasil::yggdrasil_user_api::{self, Profile};
use account::{Error, LoginRequest, LoginTaskState, get_uuid_from_username};
use futures::StreamExt;
use futures::channel::mpsc;
use iced::{Element, Task};
use uuid::Uuid;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::display::player_skin;
use crate::overlays::account_add::account_add_microsoft::{self, Link};
use crate::overlays::account_add::account_add_offline;
use crate::overlays::account_add::account_add_yggdrasil::{self, YggdrasilProfileItem};
use crate::overlays::account_add::{
    AccountAddMicrosoft, AccountAddOffline, AccountAddOverlay, AccountAddYggdrasil, LoginProgress,
    MicrosoftView, OverlayMessage, Page, Service, YggdrasilView,
};
use crate::services::accounts;
use crate::shared::Shared;

/// The authorization code's lifetime; the listener is released early when the
/// code arrives, the user switches to the device code, or the overlay closes.
const AUTH_CODE_TIMEOUT: Duration = Duration::from_secs(600);

/// The callback page's font stack, leading with the launcher's embedded body face.
const CALLBACK_FONT_FAMILY: &str = "'Comfortaa Nunito', system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif, 'Yu Gothic UI', 'Microsoft YaHei UI'";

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

/// The credentials and profiles of a successful Yggdrasil sign-in, held between
/// the credentials form and the profile chooser.
#[derive(Clone)]
struct PendingYggdrasil {
    api_root: String,
    username: String,
    password: String,
    access_token: String,
    client_token: String,
    /// The profile the token is already bound to, when the server returned one.
    bound_profile: Option<Uuid>,
    profiles: Vec<Profile>,
}

/// What the Microsoft callbacks carry back, kept cloneable for the shell's
/// message type.
#[derive(Debug, Clone)]
pub enum AuthCodeOutcome {
    Code(String),
    Declined(String),
    NoRedirect,
}

impl From<BrowserRedirectOutcome> for AuthCodeOutcome {
    fn from(outcome: BrowserRedirectOutcome) -> Self {
        match outcome {
            BrowserRedirectOutcome::AuthorizationCode(code) => Self::Code(code),
            BrowserRedirectOutcome::Declined { reason } => Self::Declined(reason),
            BrowserRedirectOutcome::NoRedirect => Self::NoRedirect,
        }
    }
}

/// The Microsoft login task's terminal outcome.
#[derive(Debug, Clone)]
pub enum MicrosoftResult {
    Ok(Uuid),
    Aborted,
    DeviceCodeExpired,
    Error(String),
}

impl From<account::Result<account::microsoft::MicrosoftAccount>> for MicrosoftResult {
    fn from(result: account::Result<account::microsoft::MicrosoftAccount>) -> Self {
        match result {
            Ok(account) => Self::Ok(account.id),
            Err(Error::Aborted(_)) => Self::Aborted,
            Err(Error::DeviceCodeExpired) => Self::DeviceCodeExpired,
            Err(error) => Self::Error(error.to_string()),
        }
    }
}

/// The Yggdrasil server info after resolving ALI.
#[derive(Debug, Clone)]
pub struct YggdrasilServerMetadata {
    pub api_root: String,
    pub name: String,
    pub homepage: String,
}

#[derive(Debug, Clone)]
pub enum YggdrasilFailure {
    InvalidCredentials,
    InvalidToken,
    Network,
    InvalidResponse,
    InvalidApiRoot,
    InvalidAli,
    Server(String),
}

/// A successful Yggdrasil authentication, mapped to owned cloneable values.
#[derive(Clone)]
pub struct YggAuth {
    access_token: String,
    client_token: String,
    available_profiles: Vec<Profile>,
    selected_profile: Option<Profile>,
}

/// What the Microsoft login task and its reporter emit, in one ordered stream.
#[derive(Debug, Clone)]
enum MicrosoftProgress {
    Event(LoginEvent),
    Finished(MicrosoftResult),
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
                    copy_text(&user_code);
                    self.microsoft.view = MicrosoftView::DeviceCode;

                    return device_code_tick(flow);
                }

                if let Some(kind) = progress_kind(&event) {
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
                        return device_code_tick(flow);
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
                        self.yggdrasil.error = yggdrasil_failure_message(&error);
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
                        self.yggdrasil.error = yggdrasil_failure_message(&error);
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
                        self.yggdrasil.error = yggdrasil_failure_message(&error);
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
                copy_text(&self.microsoft.user_code);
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

                Task::perform(
                    async move {
                        match account::yggdrasil::yggdrasil_server::resolve_server(&api_root).await
                        {
                            Ok(resolved) => {
                                let (name, homepage) =
                                    server_details(&resolved.api_root, &resolved.info);
                                Ok(YggdrasilServerMetadata {
                                    api_root: resolved.api_root,
                                    name,
                                    homepage,
                                })
                            }
                            Err(error) => Err(classify_yggdrasil_error(&error)),
                        }
                    },
                    move |result| Message::YggdrasilServer { flow, result },
                )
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

                Task::perform(
                    async move {
                        match yggdrasil_user_api::authenticate(&api_root, username, password).await
                        {
                            Ok(response) => Ok(YggAuth {
                                access_token: response.access_token,
                                client_token: response.client_token,
                                available_profiles: response.available_profiles,
                                selected_profile: response.selected_profile,
                            }),
                            Err(error) => Err(classify_yggdrasil_error(&error)),
                        }
                    },
                    move |result| Message::YggdrasilAuthenticated { flow, result },
                )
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
                Task::perform(
                    async move {
                        account::offline::add_account(username, uuid)
                            .await
                            .map_err(|error| error.to_string())
                    },
                    move |result| Message::OfflineAdded { flow, result },
                )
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

        let callback = match BoundAuthCallback::start(
            callback_palette(shared.tokens),
            callback_messages(shared),
        ) {
            Ok(callback) => callback,
            Err(error) => {
                log::error!("cannot listen for the Microsoft sign-in callback: {error}");
                self.microsoft.error = error.to_string();
                self.microsoft.view = MicrosoftView::Error;

                return Task::none();
            }
        };

        let redirect_uri = callback.redirect_uri();
        self.microsoft.auth_code_login_url = authorize_url(&redirect_uri, callback.state());
        self.microsoft.view = MicrosoftView::Waiting;

        let flow = self.next_flow();
        let for_the_token_request = redirect_uri;
        let (task, abort) = Task::perform(
            async move { callback.wait(AUTH_CODE_TIMEOUT).await },
            move |outcome| Message::AuthCodeFinished {
                flow,
                redirect_uri: for_the_token_request,
                outcome: outcome.into(),
            },
        )
        .abortable();
        self.callback = Some(abort);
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
        let (sender, receiver) = mpsc::unbounded::<MicrosoftProgress>();
        let sender = Arc::new(Mutex::new(sender));
        let finish_sender = Arc::clone(&sender);
        let reporter = LoginReporter::new(move |event| {
            if let Ok(sender) = sender.lock() {
                let _ = sender.unbounded_send(MicrosoftProgress::Event(event));
            }
        });
        let login = self.login.clone();

        let progress = Task::stream(receiver.map(move |message| match message {
            MicrosoftProgress::Event(event) => Message::MicrosoftEvent { flow, event },
            MicrosoftProgress::Finished(result) => Message::MicrosoftFinished { flow, result },
        }));
        let run = Task::perform(
            async move {
                let result = login.spawn(request, reporter).await;
                let result = MicrosoftResult::from(result);
                if let Ok(sender) = finish_sender.lock() {
                    let _ = sender.unbounded_send(MicrosoftProgress::Finished(result));
                }
            },
            |()| Message::Ignore,
        );

        Task::batch([run, progress])
    }

    fn yggdrasil_authenticated(&mut self, auth: YggAuth) -> Task<Message> {
        let bound_profile = auth.selected_profile.as_ref().map(|profile| profile.id);
        let credentials = PendingYggdrasil {
            api_root: self.yggdrasil.api_root.trim().to_string(),
            username: self.yggdrasil.username.trim().to_string(),
            password: self.yggdrasil.password.clone(),
            access_token: auth.access_token,
            client_token: auth.client_token,
            bound_profile,
            profiles: auth.available_profiles,
        };

        if credentials.profiles.len() > 1 && auth.selected_profile.is_none() {
            self.yggdrasil.profiles = self.profile_items(&credentials);
            self.yggdrasil.view = YggdrasilView::Profiles;
            self.pending_yggdrasil = Some(credentials);

            return Task::none();
        }

        let profile = auth
            .selected_profile
            .or_else(|| credentials.profiles.first().cloned());
        let Some(profile) = profile else {
            self.yggdrasil.error =
                crate::localization::account::account_add_yggdrasil::this_account_has_no_game_profile()
                    .to_owned();
            self.yggdrasil.view = YggdrasilView::Error;

            return Task::none();
        };

        self.add_yggdrasil_accounts(credentials, vec![profile])
    }

    fn profile_items(&self, credentials: &PendingYggdrasil) -> Vec<YggdrasilProfileItem> {
        let stored: Vec<account::yggdrasil::YggdrasilAccount> = account::store()
            .list()
            .into_iter()
            .filter_map(|account| match account {
                account::Account::Yggdrasil(account) => Some(account),
                _ => None,
            })
            .collect();

        credentials
            .profiles
            .iter()
            .map(|profile| {
                let added = stored.iter().any(|account| {
                    account::yggdrasil::same_api_root(&account.api_root, &credentials.api_root)
                        && account.profile.id == profile.id
                });

                YggdrasilProfileItem {
                    name: profile.name.clone(),
                    added,
                    selected: false,
                    avatar: accounts::yggdrasil_profile_head(
                        profile,
                        player_skin::PROFILE_HEAD_SIZE,
                    ),
                }
            })
            .collect()
    }

    fn add_yggdrasil_accounts(
        &mut self,
        credentials: PendingYggdrasil,
        profiles: Vec<Profile>,
    ) -> Task<Message> {
        let added_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as u64)
            .unwrap_or_default();
        let flow = self.next_flow();
        self.yggdrasil.view = YggdrasilView::Processing;
        self.yggdrasil.error.clear();

        Task::perform(
            async move {
                let mut selected = None;

                for (index, profile) in profiles.into_iter().enumerate() {
                    // Each stored account needs its own token bound to its own
                    // profile: Yggdrasil revokes the old token on refresh, and a
                    // token can only select a profile while it is unbound.
                    let (access_token, client_token, already_bound) = if index == 0 {
                        (
                            credentials.access_token.clone(),
                            credentials.client_token.clone(),
                            credentials.bound_profile == Some(profile.id),
                        )
                    } else {
                        let auth = yggdrasil_user_api::authenticate_credentials(
                            &credentials.api_root,
                            credentials.username.clone(),
                            credentials.password.clone(),
                        )
                        .await
                        .map_err(|error| classify_yggdrasil_error(&error))?;
                        let bound = auth.selected_profile.as_ref().map(|profile| profile.id);
                        (
                            auth.access_token,
                            auth.client_token,
                            bound == Some(profile.id),
                        )
                    };

                    let mut account = account::yggdrasil::YggdrasilAccount {
                        id: Uuid::new_v4(),
                        api_root: credentials.api_root.clone(),
                        username: credentials.username.clone(),
                        access_token,
                        client_token,
                        identifier: profile.id,
                        profile: profile.clone(),
                        textures: Default::default(),
                        added_at,
                    };
                    if !already_bound {
                        account = yggdrasil_user_api::refresh(account)
                            .await
                            .map_err(|error| classify_yggdrasil_error(&error))?;
                        if account.profile.id != profile.id {
                            return Err(YggdrasilFailure::Server(
                                "could not select the chosen profile".to_owned(),
                            ));
                        }
                    }

                    match account::yggdrasil::add_account(account).await {
                        Ok(id) => selected = Some(id),
                        Err(error) => return Err(classify_yggdrasil_error(&error)),
                    }
                }

                selected.ok_or_else(|| YggdrasilFailure::Server("no profiles to add".to_owned()))
            },
            move |result| Message::YggdrasilAdded { flow, result },
        )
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

pub(crate) fn classify_yggdrasil_error(error: &account::Error) -> YggdrasilFailure {
    use YggdrasilFailure::*;

    match error {
        Error::Network(_) => Network,
        Error::UrlParse(_) | Error::InvalidBaseUrl(_) => InvalidApiRoot,
        Error::InvalidALIResponse | Error::ToStr(_) => InvalidAli,
        Error::JsonParse(_) => InvalidResponse,
        Error::YggdrasilApi {
            status,
            error,
            error_message,
        } => {
            let message = error_message.to_lowercase();

            if error == "ForbiddenOperationException" && message.contains("invalid token") {
                InvalidToken
            } else if error == "ForbiddenOperationException"
                && message.contains("invalid credentials")
            {
                InvalidCredentials
            } else if error_message.trim().is_empty() {
                Server(format!("{error} (HTTP {status})"))
            } else {
                Server(error_message.clone())
            }
        }
        Error::HttpResponse { status, .. } => Server(format!("HTTP {status}")),
        other => Server(other.to_string()),
    }
}

pub(crate) fn yggdrasil_failure_message(failure: &YggdrasilFailure) -> String {
    use crate::localization::account::account_add_yggdrasil as text;
    use YggdrasilFailure::*;

    match failure {
        InvalidCredentials => text::invalid_credentials().to_owned(),
        InvalidToken => text::invalid_token().to_owned(),
        Network => text::network_error().to_owned(),
        InvalidResponse => text::invalid_response().to_owned(),
        InvalidApiRoot => text::invalid_api_root().to_owned(),
        InvalidAli => text::invalid_ali().to_owned(),
        Server(detail) => text::server_error().replace("{}", detail),
    }
}

fn server_details(
    api_root: &str,
    info: &account::yggdrasil::yggdrasil_server::YggdrasilServerInfo,
) -> (String, String) {
    let name = info
        .meta
        .get("serverName")
        .and_then(|name| name.as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| api_root.to_owned());

    let homepage = info
        .meta
        .get("links")
        .and_then(|links| links.get("homepage"))
        .and_then(|homepage| homepage.as_str())
        .map(str::trim)
        .filter(|url| {
            url::Url::parse(url).is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https"))
        })
        .unwrap_or_default()
        .to_owned();

    (name, homepage)
}

pub(crate) fn progress_kind(event: &LoginEvent) -> Option<LoginProgress> {
    Some(match event {
        LoginEvent::Prepare => LoginProgress::Prepare,
        LoginEvent::RequestDeviceCode => LoginProgress::RequestDeviceCode,
        LoginEvent::RedeemAccessToken => LoginProgress::RedeemAccessToken,
        LoginEvent::XboxAuthenticate => LoginProgress::XboxAuthenticate,
        LoginEvent::XstsAuthenticate => LoginProgress::XstsAuthenticate,
        LoginEvent::MinecraftAuthenticate => LoginProgress::MinecraftAuthenticate,
        LoginEvent::GetProfile => LoginProgress::GetProfile,
        LoginEvent::SaveAccount => LoginProgress::SaveAccount,
        LoginEvent::WaitingForAuthorization { .. } => return None,
    })
}

fn device_code_tick(flow: u64) -> Task<Message> {
    Task::perform(
        async {
            tokio::time::sleep(Duration::from_secs(1)).await;
        },
        move |()| Message::DeviceCodeTick { flow },
    )
}

pub(crate) fn copy_text(text: &str) {
    if let Err(error) = crate::services::config::copy_to_clipboard(text) {
        log::warn!("failed to write to the clipboard: {error}");
    }
}

pub(crate) fn open_url(url: &str) {
    if url.is_empty() {
        return;
    }
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open '{url}': {error}");
    }
}

/// The callback page's colours, off the live theme tokens.
pub(crate) fn callback_palette(tokens: Tokens) -> authcode::Palette {
    // In Latte, `dialog_background` and `dialog_border` both equal `crust`
    // because in-app dialogs sit over a dark scrim. On the standalone browser
    // page there is no scrim, so light flavors lift the card onto `base` with
    // a visible hairline border.
    let (card, card_border) = if tokens.is_dark() {
        (tokens.dialog_background, tokens.dialog_border)
    } else {
        (
            tokens.base,
            if tokens.high_contrast {
                tokens.overlay_2
            } else {
                tokens.surface_0
            },
        )
    };

    authcode::Palette {
        window: rgba(tokens.crust),
        card: rgba(card),
        card_border: rgba(card_border),
        surface: rgba(tokens.surface_0),
        brand: rgba(tokens.lavender),
        title: rgba(fade(tokens.default_text_color, 0.9)),
        body: rgba(fade(tokens.default_text_color, 0.7)),
        success: rgba(tokens.green),
        danger: rgba(tokens.red),
        dark: tokens.is_dark(),
        font_family: CALLBACK_FONT_FAMILY.to_owned(),
        font: Some(authcode::EmbeddedFont {
            family: crate::graphics::fonts::BODY_FAMILY,
            bytes: crate::graphics::fonts::BODY_BYTES,
        }),
    }
}

/// The callback page's sentences, in the launcher's language.
pub(crate) fn callback_messages(shared: &Shared) -> authcode::Messages {
    use crate::localization::account::account_add_microsoft as text;

    authcode::Messages {
        waiting_title: text::waiting_for_the_sign_in().to_owned(),
        waiting_body:
            text::finish_signing_in_in_your_browser_this_page_will_change_when_it_is_done()
                .to_owned(),
        success_title: text::signed_in().to_owned(),
        success_body: text::you_can_close_this_tab_and_go_back_to_conic_launcher().to_owned(),
        failure_title: text::sign_in_failed().to_owned(),
        failure_body:
            text::no_valid_sign_in_was_received_return_to_conic_launcher_to_sign_in_again()
                .to_owned(),
        language_tag: crate::services::config::language_tag(shared.locale),
    }
}

fn rgba(color: iced::Color) -> authcode::Rgba {
    authcode::Rgba::new(
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8,
        color.a,
    )
}

/// The authorize URL of the browser flow, pointed at the loopback listener and
/// carrying its `state`.
pub(crate) fn authorize_url(redirect_uri: &str, state: &str) -> String {
    format!(
        "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize\
         ?client_id=94a1414e-e9ad-4bda-94f0-3368d979b0cc\
         &response_type=code\
         &redirect_uri={}\
         &response_mode=query\
         &prompt=select_account\
         &scope=XboxLive.signin%20XboxLive.offline_access\
         &state={}",
        urlencoding(redirect_uri),
        urlencoding(state),
    )
}

/// Percent-encodes a string for a query value.
fn urlencoding(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(char::from(byte))
            }
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }
    encoded
}

fn fade(mut color: iced::Color, alpha: f32) -> iced::Color {
    color.a *= alpha;
    color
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

use crate::overlays::state::Message as StateMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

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
    use std::collections::HashMap;

    use super::{AccountAddFlow, Message, Page, Service, YggdrasilView, authorize_url};
    use crate::overlays::account_add::account_add_offline;
    use crate::shared::Shared;

    fn query_of(url: &str) -> HashMap<String, String> {
        let (base, query) = url.split_once('?').expect("the authorize url has a query");
        assert_eq!(
            base,
            "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize"
        );
        query
            .split('&')
            .map(|pair| {
                let (key, value) = pair.split_once('=').expect("every pair has an '='");
                (key.to_string(), value.to_string())
            })
            .collect()
    }

    #[test]
    fn the_authorize_url_points_at_the_listener() {
        let url = authorize_url("http://localhost:53421/callback", "abc123");
        let query = query_of(&url);

        assert_eq!(
            query["redirect_uri"],
            "http%3A%2F%2Flocalhost%3A53421%2Fcallback"
        );
        assert!(!url.contains("conic-launcher"), "{url}");
    }

    #[test]
    fn the_url_has_no_stray_whitespace_from_its_own_formatting() {
        let url = authorize_url("http://localhost:1/callback", "abc");
        assert!(!url.contains(' '), "{url}");
        assert!(!url.contains('\n'), "{url}");
        assert!(
            url.starts_with("https://login.microsoftonline.com/"),
            "{url}"
        );
    }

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
                result: Err(super::YggdrasilFailure::Server("offline".to_owned())),
            },
            &mut shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::ApiRoot);
        assert!(flow.yggdrasil.error.contains("offline"));

        let flow_id = flow.flow;
        let _ = flow.update(
            Message::YggdrasilServer {
                flow: flow_id,
                result: Ok(super::YggdrasilServerMetadata {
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
        use super::YggAuth;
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

    #[test]
    fn callback_palette_keeps_the_card_distinct_in_every_flavor() {
        use crate::graphics::theme::{Flavor, Tokens};

        for flavor in [
            Flavor::Latte,
            Flavor::Frappe,
            Flavor::Macchiato,
            Flavor::Mocha,
        ] {
            let tokens = Tokens::new(flavor, false);
            let palette = super::callback_palette(tokens);

            assert_eq!(palette.dark, flavor.is_dark(), "{flavor:?}");
            assert_ne!(palette.window, palette.card, "{flavor:?}");
            assert_ne!(palette.card, palette.card_border, "{flavor:?}");
            assert_eq!(palette.brand, super::rgba(tokens.lavender), "{flavor:?}");
            assert_eq!(palette.surface, super::rgba(tokens.surface_0), "{flavor:?}");
            assert_eq!(
                palette.font.map(|font| font.family),
                Some(crate::graphics::fonts::BODY_FAMILY),
                "{flavor:?}"
            );
        }
    }
}
