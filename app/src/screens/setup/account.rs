// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `AccountAddState`: the wizard's add-account step's flows.
//!
//! The wizard's copy shares the state machine and callbacks the add-account
//! overlay drives, but its screens differ — it opens straight on a service, has
//! no options page, and its Microsoft flow binds the loopback listener without
//! opening the browser until the user presses "Log in". This module owns that
//! state, the two slide beats, the device-code countdown, the Yggdrasil server
//! lookup debounce and the profile chooser.

use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ::account::authcode::BoundAuthCallback;
use ::account::microsoft::{LoginEvent, LoginReporter};
use ::account::yggdrasil::yggdrasil_user_api::{self, Profile};
use ::account::{Error, LoginRequest, LoginTaskState, get_uuid_from_username};
use futures::StreamExt;
use futures::channel::mpsc;
use iced::Task;
use uuid::Uuid;

use crate::overlays::account_add::controller::{
    AuthCodeOutcome, MicrosoftResult, YggdrasilFailure, authorize_url, callback_messages,
    callback_palette, classify_yggdrasil_error, copy_text, open_url, progress_kind,
    yggdrasil_failure_message,
};

use super::setup_account_add;
use super::setup_account_add_microsoft::{self, Link};
use super::setup_account_add_offline;
use super::setup_account_add_yggdrasil::{self, Profile as ProfileRow};
use super::step_swap::StepSwap;
use super::{AccountAddData, Beat, MicrosoftData, OfflineData, YggdrasilData};

/// The authorization code is good for ten minutes.
const AUTH_CODE_TIMEOUT: Duration = Duration::from_secs(600);
/// The Yggdrasil server name lookup waits this long after the API root's last
/// keystroke.
const SERVER_LOOKUP_DELAY: Duration = Duration::from_millis(500);
/// The profile chooser cuts heads at 28px.
const PROFILE_HEAD_SIZE: u32 = 28;

impl std::fmt::Debug for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("setup::account::Message")
    }
}

impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

impl Eq for Message {}

/// The wizard's add-account messages.
#[derive(Clone)]
pub enum Message {
    /// A screen component's own press.
    Component(setup_account_add::Message),
    /// The service swap's 80ms leave beat elapsed.
    ServiceBeat(Beat),
    /// The Microsoft view swap's 80ms leave beat elapsed.
    MicrosoftBeat(Beat),
    /// The add-account step was mounted.
    Mounted,
    /// Leaving the step: cancel any running flow and release the listener.
    Close,
    /// The browser callback answered.
    AuthCodeFinished {
        generation: u64,
        redirect_uri: String,
        outcome: AuthCodeOutcome,
    },
    /// One Microsoft login progress event.
    MicrosoftEvent { flow: u64, event: LoginEvent },
    /// The Microsoft login ended.
    MicrosoftFinished { flow: u64, result: MicrosoftResult },
    /// One second of the device code's countdown elapsed.
    DeviceCodeTick { flow: u64 },
    /// The debounced server-name lookup answered.
    ServerLookup {
        generation: u64,
        name: Option<String>,
    },
    /// The Yggdrasil credentials form answered.
    YggdrasilAuthenticated {
        flow: u64,
        result: Result<YggAuthData, String>,
    },
    /// Storing the selected Yggdrasil profiles ended.
    YggdrasilAdded {
        flow: u64,
        result: Result<Uuid, YggdrasilFailure>,
    },
    /// Storing the offline profile ended.
    OfflineAdded {
        flow: u64,
        result: Result<Uuid, String>,
    },
    /// An account was added; the account list is due a reload.
    Added,
    /// A background half with nothing to report.
    Ignore,
}

/// What a successful Microsoft login task emits.
#[derive(Clone)]
enum MicrosoftProgress {
    Event(LoginEvent),
    Finished(MicrosoftResult),
}

/// The credentials a successful Yggdrasil sign-in carries between the form and
/// the profile chooser.
#[derive(Clone)]
struct PendingYggdrasil {
    api_root: String,
    username: String,
    password: String,
    access_token: String,
    client_token: String,
    bound_profile: Option<Uuid>,
    profiles: Vec<Profile>,
}

/// The result of authenticating against a Yggdrasil server, ready to hand to
/// the UI thread.
#[derive(Clone)]
pub struct YggAuthData {
    access_token: String,
    client_token: String,
    available_profiles: Vec<Profile>,
    selected_profile: Option<Profile>,
}

#[derive(Clone)]
struct MicrosoftState {
    view: &'static str,
    progress: &'static str,
    error: String,
    user_code: String,
    verification_uri: String,
    expires_in: i32,
    copied: bool,
    copied_code: bool,
    auth_code_login_url: String,
    device_flow: bool,
    swap: StepSwap,
    tick_pending: bool,
}

impl Default for MicrosoftState {
    fn default() -> Self {
        Self {
            view: "auth-code",
            progress: "",
            error: String::new(),
            user_code: String::new(),
            verification_uri: String::new(),
            expires_in: 0,
            copied: false,
            copied_code: false,
            auth_code_login_url: String::new(),
            device_flow: false,
            swap: StepSwap::new("auth-code"),
            tick_pending: false,
        }
    }
}

#[derive(Clone)]
struct YggdrasilState {
    view: &'static str,
    api_root: String,
    username: String,
    password: String,
    error: String,
    server_name: String,
    can_submit: bool,
    has_selection: bool,
    profiles: Vec<ProfileRow>,
    pending: Option<PendingYggdrasil>,
    server_generation: u64,
}

impl Default for YggdrasilState {
    fn default() -> Self {
        Self {
            view: "form",
            api_root: String::new(),
            username: String::new(),
            password: String::new(),
            error: String::new(),
            server_name: String::new(),
            can_submit: false,
            has_selection: false,
            profiles: Vec::new(),
            pending: None,
            server_generation: 0,
        }
    }
}

#[derive(Clone)]
struct OfflineState {
    username: String,
    uuid: String,
    advanced: bool,
    uuid_invalid: bool,
    can_submit: bool,
}

impl Default for OfflineState {
    fn default() -> Self {
        Self {
            username: String::new(),
            uuid: get_uuid_from_username("").to_string(),
            advanced: false,
            uuid_invalid: false,
            can_submit: false,
        }
    }
}

/// The add-account step's flows.
pub struct SetupAccountFlow {
    service: String,
    swap: StepSwap,
    microsoft: MicrosoftState,
    yggdrasil: YggdrasilState,
    offline: OfflineState,
    login: LoginTaskState,
    callback: Option<iced::task::Handle>,
    callback_generation: u64,
    browser_flow_on_screen: bool,
    flow: u64,
}

impl SetupAccountFlow {
    pub fn new() -> Self {
        Self {
            service: "microsoft".to_owned(),
            swap: StepSwap::new("microsoft"),
            microsoft: MicrosoftState::default(),
            yggdrasil: YggdrasilState::default(),
            offline: OfflineState::default(),
            login: LoginTaskState::default(),
            callback: None,
            callback_generation: 0,
            browser_flow_on_screen: false,
            flow: 0,
        }
    }

    /// The wizard starts (or restarts) on the first visit's defaults.
    pub fn reset(&mut self) {
        self.cancel_flows();
        self.service = "microsoft".to_owned();
        self.swap = StepSwap::new("microsoft");
        self.microsoft = MicrosoftState::default();
        self.yggdrasil = YggdrasilState::default();
        self.offline = OfflineState::default();
        self.login = LoginTaskState::default();
        self.browser_flow_on_screen = false;
        self.flow = 0;
    }

    /// Leaving the step: nothing keeps running behind it.
    pub fn close(&mut self) {
        self.cancel_flows();
        self.yggdrasil.pending = None;
        self.browser_flow_on_screen = false;

        // Cancelling the running login leaves no flow to deliver its Aborted
        // event, so a Microsoft screen that was mid-flow returns to the browser
        // screen on the next visit instead of hanging on a dead code.
        if self.microsoft.view == "processing" || self.microsoft.view == "device-code" {
            self.microsoft.view = "auth-code";
            self.microsoft.device_flow = false;
            self.microsoft.progress = "";
            self.microsoft.user_code.clear();
            self.microsoft.verification_uri.clear();
            self.microsoft.expires_in = 0;
            self.microsoft.tick_pending = false;
        }
    }

    fn cancel_flows(&mut self) {
        self.flow = self.flow.wrapping_add(1);
        self.login.cancel();
        self.release_auth_code();
    }

    fn next_flow(&mut self) -> u64 {
        self.flow = self.flow.wrapping_add(1);
        self.flow
    }

    fn direction_for_service(
        shown: &str,
        wanted: &str,
    ) -> crate::graphics::widgets::containers::slide_transition::Direction {
        match shown {
            "microsoft" => crate::graphics::widgets::containers::slide_transition::Direction::Left,
            "offline" => crate::graphics::widgets::containers::slide_transition::Direction::Right,
            _ if wanted == "microsoft" => {
                crate::graphics::widgets::containers::slide_transition::Direction::Right
            }
            _ => crate::graphics::widgets::containers::slide_transition::Direction::Left,
        }
    }

    /// The wizard's projection of the flow.
    pub fn data(&self, accounts: &crate::services::accounts::Accounts) -> AccountAddData {
        let current = accounts.current.as_ref();
        AccountAddData {
            service: self.service.clone(),
            swap: self.swap.clone(),
            microsoft: MicrosoftData {
                view: self.microsoft.view.to_owned(),
                progress: self.microsoft.progress.to_owned(),
                error: self.microsoft.error.clone(),
                user_code: self.microsoft.user_code.clone(),
                verification_uri: self.microsoft.verification_uri.clone(),
                expires_in: self.microsoft.expires_in,
                copied: self.microsoft.copied,
                copied_code: self.microsoft.copied_code,
                auth_code_login_url: self.microsoft.auth_code_login_url.clone(),
                swap: self.microsoft.swap.clone(),
            },
            yggdrasil: YggdrasilData {
                view: self.yggdrasil.view.to_owned(),
                api_root: self.yggdrasil.api_root.clone(),
                username: self.yggdrasil.username.clone(),
                password: self.yggdrasil.password.clone(),
                error: self.yggdrasil.error.clone(),
                server_name: self.yggdrasil.server_name.clone(),
                can_submit: self.yggdrasil.can_submit,
                has_selection: self.yggdrasil.has_selection,
                profiles: self.yggdrasil.profiles.clone(),
            },
            offline: OfflineData {
                username: self.offline.username.clone(),
                uuid: self.offline.uuid.clone(),
                advanced: self.offline.advanced,
                uuid_invalid: self.offline.uuid_invalid,
                can_submit: self.offline.can_submit,
            },
            has_account: accounts.has_account(),
            account_name: current
                .map(|account| account.name.clone())
                .unwrap_or_default(),
            account_kind: current
                .map(|account| account.kind.to_owned())
                .unwrap_or_default(),
            account_avatar: current.and_then(|account| account.heads.chip.clone()),
        }
    }

    /// The add-account step was mounted: prepare the browser listener when the
    /// Microsoft screen is the one showing, and arm the countdown if a device
    /// code is already on screen.
    pub fn mounted(&mut self, shared: &crate::shared::Shared) -> Task<Message> {
        match self.swap.shown() {
            "yggdrasil" => self.reset_yggdrasil(),
            "offline" => self.reset_offline(),
            _ => {}
        }

        Task::batch([self.sync_browser_flow(shared), self.ensure_tick()])
    }

    /// Applies one message.
    pub fn update(&mut self, message: Message, shared: &crate::shared::Shared) -> Task<Message> {
        let before_service = self.service.clone();
        let before_view = self.microsoft.view;

        let task = self.update_inner(message, shared);

        let mut tasks = vec![task];

        if self.service != before_service {
            let direction = Self::direction_for_service(self.swap.shown(), &self.service);
            if let Some(duration) = self.swap.go(&self.service, direction) {
                tasks.push(Task::perform(sleep(duration), move |()| {
                    Message::ServiceBeat(Beat::Leave)
                }));
            }
        }

        if self.microsoft.view != before_view {
            let direction = setup_account_add_microsoft::direction_for(self.microsoft.view);
            if let Some(duration) = self.microsoft.swap.go(self.microsoft.view, direction) {
                tasks.push(Task::perform(sleep(duration), move |()| {
                    Message::MicrosoftBeat(Beat::Leave)
                }));
            }
        }

        tasks.push(self.sync_browser_flow(shared));
        tasks.push(self.ensure_tick());

        Task::batch(tasks)
    }

    fn update_inner(&mut self, message: Message, shared: &crate::shared::Shared) -> Task<Message> {
        match message {
            Message::Component(message) => self.component(message, shared),
            Message::ServiceBeat(Beat::Leave) => {
                if let Some(duration) = self.swap.leave_elapsed(&self.service) {
                    self.on_service_shown();
                    return Task::batch([
                        Task::perform(sleep(duration), move |()| Message::ServiceBeat(Beat::Enter)),
                        self.sync_browser_flow(shared),
                    ]);
                }

                Task::none()
            }
            Message::ServiceBeat(Beat::Enter) => {
                self.swap.enter_elapsed();

                Task::none()
            }
            Message::MicrosoftBeat(Beat::Leave) => {
                if let Some(duration) = self.microsoft.swap.leave_elapsed(self.microsoft.view) {
                    return Task::batch([
                        Task::perform(sleep(duration), move |()| {
                            Message::MicrosoftBeat(Beat::Enter)
                        }),
                        self.sync_browser_flow(shared),
                    ]);
                }

                Task::none()
            }
            Message::MicrosoftBeat(Beat::Enter) => {
                self.microsoft.swap.enter_elapsed();

                Task::none()
            }
            Message::Mounted => self.mounted(shared),
            Message::Close => {
                self.close();

                Task::none()
            }
            Message::AuthCodeFinished {
                generation,
                redirect_uri,
                outcome,
            } => {
                if generation != self.callback_generation || !self.browser_on_screen() {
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
                        self.microsoft.view = "auth-code";

                        Task::none()
                    }
                    AuthCodeOutcome::NoRedirect => {
                        log::info!(
                            "no browser came back to the sign-in callback in {AUTH_CODE_TIMEOUT:?}"
                        );
                        self.microsoft.view = "auth-code";

                        Task::none()
                    }
                }
            }
            Message::MicrosoftEvent { flow, event } => {
                if flow != self.flow || self.service != "microsoft" {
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
                    self.microsoft.view = "device-code";

                    return Task::none();
                }

                if let Some(kind) = progress_kind(&event) {
                    self.microsoft.progress = kind;
                    self.microsoft.view = "processing";
                }

                Task::none()
            }
            Message::MicrosoftFinished { flow, result } => {
                if flow != self.flow || self.service != "microsoft" {
                    return Task::none();
                }

                match result {
                    MicrosoftResult::Ok(account) => {
                        ::account::store().select(account);

                        Task::done(Message::Added)
                    }
                    MicrosoftResult::Aborted => {
                        self.microsoft.view = if self.microsoft.device_flow {
                            "device-code"
                        } else {
                            "auth-code"
                        };

                        Task::none()
                    }
                    MicrosoftResult::DeviceCodeExpired if self.microsoft.device_flow => {
                        self.start_microsoft_login(LoginRequest::DeviceCode, true)
                    }
                    MicrosoftResult::DeviceCodeExpired => {
                        self.microsoft.error = Error::DeviceCodeExpired.to_string();
                        self.microsoft.view = "error";

                        Task::none()
                    }
                    MicrosoftResult::Error(error) => {
                        self.microsoft.error = error;
                        self.microsoft.view = "error";

                        Task::none()
                    }
                }
            }
            Message::DeviceCodeTick { flow } => {
                if flow != self.flow
                    || self.service != "microsoft"
                    || self.microsoft.swap.shown() != "device-code"
                {
                    return Task::none();
                }
                self.microsoft.tick_pending = false;
                if self.microsoft.expires_in > 0 {
                    self.microsoft.expires_in -= 1;

                    return self.ensure_tick();
                }

                Task::none()
            }
            Message::ServerLookup { generation, name } => {
                if generation != self.yggdrasil.server_generation {
                    return Task::none();
                }
                if let Some(name) = name {
                    self.yggdrasil.server_name = name;
                }

                Task::none()
            }
            Message::YggdrasilAuthenticated { flow, result } => {
                if flow != self.flow || self.service != "yggdrasil" {
                    return Task::none();
                }

                match result {
                    Ok(auth) => self.yggdrasil_authenticated(auth),
                    Err(error) => {
                        self.yggdrasil.error = error;
                        self.yggdrasil.view = "error";

                        Task::none()
                    }
                }
            }
            Message::YggdrasilAdded { flow, result } => {
                if flow != self.flow || self.service != "yggdrasil" {
                    return Task::none();
                }

                match result {
                    Ok(account) => {
                        ::account::store().select(account);

                        Task::done(Message::Added)
                    }
                    Err(error) => {
                        self.yggdrasil.error = yggdrasil_failure_message(&error);
                        self.yggdrasil.view = "error";

                        Task::none()
                    }
                }
            }
            Message::OfflineAdded { flow, result } => {
                if flow != self.flow || self.service != "offline" {
                    return Task::none();
                }

                match result {
                    Ok(account) => {
                        ::account::store().select(account);

                        Task::done(Message::Added)
                    }
                    Err(error) => {
                        log::error!("failed to add the offline account: {error}");

                        Task::none()
                    }
                }
            }
            Message::Added | Message::Ignore => Task::none(),
        }
    }

    fn component(
        &mut self,
        message: setup_account_add::Message,
        shared: &crate::shared::Shared,
    ) -> Task<Message> {
        match message {
            setup_account_add::Message::Select(service) => {
                if self.service == service || self.microsoft.view == "processing" {
                    return Task::none();
                }
                self.cancel_flows();
                self.yggdrasil.pending = None;
                self.service = service.to_owned();
                self.microsoft = MicrosoftState::default();
                self.yggdrasil = YggdrasilState::default();
                self.offline = OfflineState::default();

                Task::none()
            }
            setup_account_add::Message::Microsoft(message) => self.microsoft_ui(message, shared),
            setup_account_add::Message::Yggdrasil(message) => self.yggdrasil_ui(message),
            setup_account_add::Message::Offline(message) => self.offline_ui(message),
        }
    }

    fn on_service_shown(&mut self) {
        match self.swap.shown() {
            "yggdrasil" => self.reset_yggdrasil(),
            "offline" => self.reset_offline(),
            _ => {}
        }
    }

    fn reset_yggdrasil(&mut self) {
        self.yggdrasil = YggdrasilState::default();
        self.flow = self.flow.wrapping_add(1);
    }

    fn reset_offline(&mut self) {
        self.offline = OfflineState::default();
        self.flow = self.flow.wrapping_add(1);
    }

    fn browser_on_screen(&self) -> bool {
        self.service == "microsoft"
            && self.swap.shown() == "microsoft"
            && self.microsoft.swap.shown() == "auth-code"
    }

    /// Binds the loopback listener while the browser screen is mounted, and
    /// releases it when the screen leaves. The URL is filled in; the browser is
    /// only opened when the user presses "Log in".
    fn sync_browser_flow(&mut self, shared: &crate::shared::Shared) -> Task<Message> {
        let on = self.browser_on_screen();
        let was = self.browser_flow_on_screen;
        self.browser_flow_on_screen = on;

        if on && !was {
            self.prepare_auth_code(shared)
        } else {
            if !on && was {
                self.release_auth_code();
            }

            Task::none()
        }
    }

    fn prepare_auth_code(&mut self, shared: &crate::shared::Shared) -> Task<Message> {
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

                return Task::none();
            }
        };

        let redirect_uri = callback.redirect_uri();
        self.callback_generation = self.callback_generation.wrapping_add(1);
        let generation = self.callback_generation;
        self.microsoft.auth_code_login_url = authorize_url(&redirect_uri, callback.state());

        let for_the_token_request = redirect_uri;
        let (task, abort) = Task::perform(
            async move { callback.wait(AUTH_CODE_TIMEOUT).await },
            move |outcome| Message::AuthCodeFinished {
                generation,
                redirect_uri: for_the_token_request,
                outcome: outcome.into(),
            },
        )
        .abortable();
        self.callback = Some(abort);

        task
    }

    fn release_auth_code(&mut self) {
        self.callback_generation = self.callback_generation.wrapping_add(1);
        if let Some(handle) = self.callback.take() {
            handle.abort();
        }
        self.microsoft.auth_code_login_url.clear();
    }

    fn ensure_tick(&mut self) -> Task<Message> {
        if self.service != "microsoft"
            || self.microsoft.swap.shown() != "device-code"
            || self.microsoft.expires_in <= 0
            || self.microsoft.tick_pending
        {
            return Task::none();
        }
        self.microsoft.tick_pending = true;
        let flow = self.flow;

        Task::perform(sleep(Duration::from_secs(1)), move |()| {
            Message::DeviceCodeTick { flow }
        })
    }

    fn start_microsoft_login(&mut self, request: LoginRequest, device_flow: bool) -> Task<Message> {
        self.microsoft.device_flow = device_flow;
        self.microsoft.view = "processing";
        self.microsoft.progress = "prepare";
        self.microsoft.error.clear();
        self.microsoft.tick_pending = false;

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

    fn microsoft_ui(
        &mut self,
        message: setup_account_add_microsoft::Message,
        shared: &crate::shared::Shared,
    ) -> Task<Message> {
        match message {
            setup_account_add_microsoft::Message::Link(link) => match link {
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
                    self.microsoft.view = "auth-code";
                    // The view swap runs in `update`; a fresh listener binds
                    // once the swap has mounted the browser screen.
                    let _ = shared;

                    Task::none()
                }
                Link::Copy => {
                    copy_text(&self.microsoft.auth_code_login_url);
                    self.microsoft.copied = true;

                    Task::none()
                }
                Link::UseDeviceCode => {
                    if self.login.is_running() {
                        self.microsoft.view = "device-code";
                    } else {
                        self.microsoft.user_code.clear();
                        self.microsoft.verification_uri.clear();
                        self.microsoft.expires_in = 0;
                        self.microsoft.copied_code = false;
                        return self.start_microsoft_login(LoginRequest::DeviceCode, true);
                    }

                    Task::none()
                }
            },
            setup_account_add_microsoft::Message::CopyCode => {
                copy_text(&self.microsoft.user_code);
                self.microsoft.copied_code = true;

                Task::none()
            }
            setup_account_add_microsoft::Message::OpenLoginUrl => {
                open_url(&self.microsoft.auth_code_login_url);

                Task::none()
            }
            setup_account_add_microsoft::Message::Countdown => {
                self.microsoft.tick_pending = false;

                self.ensure_tick()
            }
        }
    }

    fn yggdrasil_ui(&mut self, message: setup_account_add_yggdrasil::Message) -> Task<Message> {
        match message {
            setup_account_add_yggdrasil::Message::ApiRoot(value) => {
                self.yggdrasil.api_root = value;
                self.sync_yggdrasil_submit();
                self.yggdrasil.server_generation = self.yggdrasil.server_generation.wrapping_add(1);
                let generation = self.yggdrasil.server_generation;
                let api_root = self.yggdrasil.api_root.trim().to_string();
                if api_root.is_empty() {
                    self.yggdrasil.server_name.clear();

                    return Task::none();
                }

                Task::perform(
                    async move {
                        tokio::time::sleep(SERVER_LOOKUP_DELAY).await;
                        let info =
                            ::account::yggdrasil::yggdrasil_server::get_server_info(&api_root)
                                .await
                                .ok()?;
                        info.meta
                            .get("serverName")
                            .and_then(|name| name.as_str())
                            .map(str::to_owned)
                    },
                    move |name| Message::ServerLookup { generation, name },
                )
            }
            setup_account_add_yggdrasil::Message::Username(value) => {
                self.yggdrasil.username = value;
                self.sync_yggdrasil_submit();

                Task::none()
            }
            setup_account_add_yggdrasil::Message::Password(value) => {
                self.yggdrasil.password = value;
                self.sync_yggdrasil_submit();

                Task::none()
            }
            setup_account_add_yggdrasil::Message::Submit => {
                self.sync_yggdrasil_submit();
                if !self.yggdrasil.can_submit {
                    return Task::none();
                }
                let api_root = self.yggdrasil.api_root.trim().to_string();
                let username = self.yggdrasil.username.trim().to_string();
                let password = self.yggdrasil.password.clone();

                let flow = self.next_flow();
                self.yggdrasil.view = "processing";
                self.yggdrasil.error.clear();

                Task::perform(
                    async move {
                        match yggdrasil_user_api::authenticate(&api_root, username, password).await
                        {
                            Ok(response) => Ok(YggAuthData {
                                access_token: response.access_token,
                                client_token: response.client_token,
                                available_profiles: response.available_profiles,
                                selected_profile: response.selected_profile,
                            }),
                            Err(error) => Err(error.to_string()),
                        }
                    },
                    move |result| Message::YggdrasilAuthenticated { flow, result },
                )
            }
            setup_account_add_yggdrasil::Message::Back => {
                self.yggdrasil.view = "form";

                Task::none()
            }
            setup_account_add_yggdrasil::Message::AddProfiles => {
                let Some(credentials) = self.yggdrasil.pending.clone() else {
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
            setup_account_add_yggdrasil::Message::ToggleProfile(index) => {
                if let Some(row) = self.yggdrasil.profiles.get_mut(index)
                    && !row.added
                {
                    row.selected = !row.selected;
                }
                self.yggdrasil.has_selection = self
                    .yggdrasil
                    .profiles
                    .iter()
                    .any(|row| row.selected && !row.added);

                Task::none()
            }
        }
    }

    fn sync_yggdrasil_submit(&mut self) {
        let input_invalid = self.yggdrasil.api_root.trim().is_empty()
            || self.yggdrasil.username.trim().is_empty()
            || self.yggdrasil.password.trim().is_empty();
        self.yggdrasil.can_submit = !input_invalid;
    }

    fn yggdrasil_authenticated(&mut self, auth: YggAuthData) -> Task<Message> {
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
            self.yggdrasil.has_selection = false;
            self.yggdrasil.view = "profiles";
            self.yggdrasil.pending = Some(credentials);

            return Task::none();
        }

        let profile = auth
            .selected_profile
            .or_else(|| credentials.profiles.first().cloned());
        let Some(profile) = profile else {
            self.yggdrasil.error =
                crate::i18n::account::account_add_yggdrasil::this_account_has_no_game_profile()
                    .to_owned();
            self.yggdrasil.view = "error";

            return Task::none();
        };

        self.add_yggdrasil_accounts(credentials, vec![profile])
    }

    fn profile_items(&self, credentials: &PendingYggdrasil) -> Vec<ProfileRow> {
        let stored: Vec<::account::yggdrasil::YggdrasilAccount> = ::account::store()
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
                    ::account::yggdrasil::same_api_root(&account.api_root, &credentials.api_root)
                        && account.profile.id == profile.id
                });

                ProfileRow {
                    name: profile.name.clone(),
                    added,
                    selected: false,
                    avatar: crate::services::accounts::yggdrasil_profile_head(
                        profile,
                        PROFILE_HEAD_SIZE,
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
        self.yggdrasil.view = "processing";
        self.yggdrasil.error.clear();

        Task::perform(
            async move {
                let mut selected = None;

                for (index, profile) in profiles.into_iter().enumerate() {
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

                    let mut account = ::account::yggdrasil::YggdrasilAccount {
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

                    match ::account::yggdrasil::add_account(account).await {
                        Ok(id) => selected = Some(id),
                        Err(error) => return Err(classify_yggdrasil_error(&error)),
                    }
                }

                selected.ok_or_else(|| YggdrasilFailure::Server("no profiles to add".to_owned()))
            },
            move |result| Message::YggdrasilAdded { flow, result },
        )
    }

    fn offline_ui(&mut self, message: setup_account_add_offline::Message) -> Task<Message> {
        use setup_account_add_offline::Message as Offline;
        match message {
            Offline::Username(value) => {
                self.offline.username = value;
                self.sync_offline();

                Task::none()
            }
            Offline::Uuid(value) => {
                self.offline.uuid = value;
                self.sync_offline();

                Task::none()
            }
            Offline::Advanced(advanced) => {
                self.offline.advanced = advanced;
                self.offline.uuid_invalid = false;
                if advanced {
                    self.offline.uuid.clear();
                } else {
                    self.offline.uuid = get_uuid_from_username(&self.offline.username).to_string();
                }
                self.sync_offline();

                Task::none()
            }
            Offline::Submit => {
                self.sync_offline();
                if !self.offline.can_submit {
                    return Task::none();
                }
                let username = self.offline.username.trim().to_string();
                let uuid = self.offline.uuid.trim().to_string();
                let Ok(uuid) = Uuid::parse_str(&uuid) else {
                    return Task::none();
                };

                let flow = self.next_flow();
                Task::perform(
                    async move {
                        ::account::offline::add_account(username, uuid)
                            .await
                            .map_err(|error| error.to_string())
                    },
                    move |result| Message::OfflineAdded { flow, result },
                )
            }
        }
    }

    fn sync_offline(&mut self) {
        if self.offline.advanced {
            let uuid = self.offline.uuid.trim().to_string();
            self.offline.uuid_invalid = !uuid.is_empty() && Uuid::parse_str(&uuid).is_err();
        } else {
            self.offline.uuid_invalid = false;
            self.offline.uuid = get_uuid_from_username(&self.offline.username).to_string();
        }
        self.offline.can_submit =
            !self.offline.username.trim().is_empty() && !self.offline.uuid_invalid;
    }
}

impl Default for SetupAccountFlow {
    fn default() -> Self {
        Self::new()
    }
}

async fn sleep(duration: Duration) {
    tokio::time::sleep(duration).await;
}
