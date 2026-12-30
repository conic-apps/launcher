// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The wizard's add-account step flows: the Microsoft browser and device-code
//! flows, the Yggdrasil lookup and profile chooser, and the offline profile form.
//!
//! Unlike the add-account overlay, the step opens directly on a service and its
//! Microsoft flow binds the loopback listener without opening the browser until
//! the user presses "Log in".

use std::time::Duration;

use ::account::microsoft::LoginEvent;
use ::account::yggdrasil::yggdrasil_user_api::Profile;
use ::account::{Error, LoginRequest, LoginTaskState, get_uuid_from_username};
use iced::Task;
use uuid::Uuid;

use crate::overlays::account_add::{LoginProgress, MicrosoftView, Service, YggdrasilView};
use crate::services::account_add::{
    self, AUTH_CODE_TIMEOUT, AuthCodeOutcome, BoundAuthCode, MicrosoftResult, PendingYggdrasil,
    YggAuth, YggdrasilFailure, YggdrasilProfileChoice,
};
use crate::support::process::open_url;

use super::setup_account_add;
use super::setup_account_add_microsoft::{self, Link};
use super::setup_account_add_offline;
use super::setup_account_add_yggdrasil::{self, Profile as ProfileRow};
use super::step_swap::StepSwap;
use super::{AccountAddData, Beat, MicrosoftData, OfflineData, YggdrasilData};

/// The wizard's add-account messages.
#[derive(Debug, Clone)]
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
        result: Result<YggAuth, YggdrasilFailure>,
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

#[derive(Clone)]
struct MicrosoftState {
    view: MicrosoftView,
    progress: Option<LoginProgress>,
    error: String,
    user_code: String,
    verification_uri: String,
    expires_in: i32,
    copied: bool,
    copied_code: bool,
    auth_code_login_url: String,
    device_flow: bool,
    swap: StepSwap<MicrosoftView>,
    tick_pending: bool,
}

impl Default for MicrosoftState {
    fn default() -> Self {
        Self {
            view: MicrosoftView::AuthCode,
            progress: None,
            error: String::new(),
            user_code: String::new(),
            verification_uri: String::new(),
            expires_in: 0,
            copied: false,
            copied_code: false,
            auth_code_login_url: String::new(),
            device_flow: false,
            swap: StepSwap::new(MicrosoftView::AuthCode),
            tick_pending: false,
        }
    }
}

#[derive(Clone)]
struct YggdrasilState {
    view: YggdrasilView,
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
            view: YggdrasilView::Form,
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
    service: Service,
    swap: StepSwap<Service>,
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
            service: Service::Microsoft,
            swap: StepSwap::new(Service::Microsoft),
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
        self.service = Service::Microsoft;
        self.swap = StepSwap::new(Service::Microsoft);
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
        if self.microsoft.view == MicrosoftView::Processing
            || self.microsoft.view == MicrosoftView::DeviceCode
        {
            self.microsoft.view = MicrosoftView::AuthCode;
            self.microsoft.device_flow = false;
            self.microsoft.progress = None;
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

    /// The wizard's projection of the flow.
    pub fn data(&self, accounts: &crate::services::accounts::Accounts) -> AccountAddData {
        let current = accounts.current.as_ref();
        AccountAddData {
            service: self.service,
            swap: self.swap.clone(),
            microsoft: MicrosoftData {
                view: self.microsoft.view,
                progress: self.microsoft.progress,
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
                view: self.yggdrasil.view,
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
            account_kind: current.map(|account| account.kind).unwrap_or_default(),
            account_avatar: current.and_then(|account| account.heads.chip.clone()),
        }
    }

    /// The add-account step was mounted: prepare the browser listener when the
    /// Microsoft screen is the one showing, and arm the countdown if a device
    /// code is already on screen.
    pub fn mounted(&mut self, shared: &crate::shared::Shared) -> Task<Message> {
        match self.swap.shown() {
            Service::Yggdrasil => self.reset_yggdrasil(),
            Service::Offline => self.reset_offline(),
            Service::Microsoft => {}
        }

        Task::batch([self.sync_browser_flow(shared), self.ensure_tick()])
    }

    /// Applies one message.
    pub fn update(&mut self, message: Message, shared: &crate::shared::Shared) -> Task<Message> {
        let before_service = self.service;
        let before_view = self.microsoft.view;

        let task = self.update_inner(message, shared);

        let mut tasks = vec![task];

        if self.service != before_service {
            let direction = setup_account_add::direction_for(self.swap.shown(), self.service);
            if let Some(duration) = self.swap.go(self.service, direction) {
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
                if let Some(duration) = self.swap.leave_elapsed(self.service) {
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
                        self.microsoft.view = MicrosoftView::AuthCode;

                        Task::none()
                    }
                    AuthCodeOutcome::NoRedirect => {
                        log::info!(
                            "no browser came back to the sign-in callback in {AUTH_CODE_TIMEOUT:?}"
                        );
                        self.microsoft.view = MicrosoftView::AuthCode;

                        Task::none()
                    }
                }
            }
            Message::MicrosoftEvent { flow, event } => {
                if flow != self.flow || self.service != Service::Microsoft {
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

                    return Task::none();
                }

                if let Some(kind) = account_add::progress_kind(&event) {
                    self.microsoft.progress = Some(kind);
                    self.microsoft.view = MicrosoftView::Processing;
                }

                Task::none()
            }
            Message::MicrosoftFinished { flow, result } => {
                if flow != self.flow || self.service != Service::Microsoft {
                    return Task::none();
                }

                match result {
                    MicrosoftResult::Ok(account) => {
                        ::account::store().select(account);

                        Task::done(Message::Added)
                    }
                    MicrosoftResult::Aborted => {
                        self.microsoft.view = if self.microsoft.device_flow {
                            MicrosoftView::DeviceCode
                        } else {
                            MicrosoftView::AuthCode
                        };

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
                    || self.service != Service::Microsoft
                    || self.microsoft.swap.shown() != MicrosoftView::DeviceCode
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
                if flow != self.flow || self.service != Service::Yggdrasil {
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
                if flow != self.flow || self.service != Service::Yggdrasil {
                    return Task::none();
                }

                match result {
                    Ok(account) => {
                        ::account::store().select(account);

                        Task::done(Message::Added)
                    }
                    Err(error) => {
                        self.yggdrasil.error = account_add::yggdrasil_failure_message(&error);
                        self.yggdrasil.view = YggdrasilView::Error;

                        Task::none()
                    }
                }
            }
            Message::OfflineAdded { flow, result } => {
                if flow != self.flow || self.service != Service::Offline {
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
                if self.service == service || self.microsoft.view == MicrosoftView::Processing {
                    return Task::none();
                }
                self.cancel_flows();
                self.yggdrasil.pending = None;
                self.service = service;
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
            Service::Yggdrasil => self.reset_yggdrasil(),
            Service::Offline => self.reset_offline(),
            Service::Microsoft => {}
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
        self.service == Service::Microsoft
            && self.swap.shown() == Service::Microsoft
            && self.microsoft.swap.shown() == MicrosoftView::AuthCode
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

        self.callback_generation = self.callback_generation.wrapping_add(1);
        let generation = self.callback_generation;
        let BoundAuthCode {
            login_url,
            task,
            handle,
        } = match account_add::bind_auth_code(shared, move |redirect_uri, outcome| {
            Message::AuthCodeFinished {
                generation,
                redirect_uri,
                outcome,
            }
        }) {
            Ok(bound) => bound,
            Err(error) => {
                log::error!("cannot listen for the Microsoft sign-in callback: {error}");

                return Task::none();
            }
        };

        self.microsoft.auth_code_login_url = login_url;
        self.callback = Some(handle);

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
        if self.service != Service::Microsoft
            || self.microsoft.swap.shown() != MicrosoftView::DeviceCode
            || self.microsoft.expires_in <= 0
            || self.microsoft.tick_pending
        {
            return Task::none();
        }
        self.microsoft.tick_pending = true;
        let flow = self.flow;

        account_add::device_code_tick(move || Message::DeviceCodeTick { flow })
    }

    fn start_microsoft_login(&mut self, request: LoginRequest, device_flow: bool) -> Task<Message> {
        self.microsoft.device_flow = device_flow;
        self.microsoft.view = MicrosoftView::Processing;
        self.microsoft.progress = Some(LoginProgress::Prepare);
        self.microsoft.error.clear();
        self.microsoft.tick_pending = false;

        let flow = self.next_flow();
        account_add::spawn_microsoft_login(
            self.login.clone(),
            request,
            move |event| Message::MicrosoftEvent { flow, event },
            move |result| Message::MicrosoftFinished { flow, result },
            Message::Ignore,
        )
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
                    self.microsoft.view = MicrosoftView::AuthCode;
                    // The view swap runs in `update`; a fresh listener binds
                    // once the swap has mounted the browser screen.
                    let _ = shared;

                    Task::none()
                }
                Link::Copy => {
                    account_add::copy_text(&self.microsoft.auth_code_login_url);
                    self.microsoft.copied = true;

                    Task::none()
                }
                Link::UseDeviceCode => {
                    if self.login.is_running() {
                        self.microsoft.view = MicrosoftView::DeviceCode;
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
                account_add::copy_text(&self.microsoft.user_code);
                self.microsoft.copied_code = true;

                Task::none()
            }
            setup_account_add_microsoft::Message::OpenLoginUrl => {
                open_url(&self.microsoft.auth_code_login_url);

                Task::none()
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

                account_add::lookup_yggdrasil_server_name(api_root, move |name| {
                    Message::ServerLookup { generation, name }
                })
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
                self.yggdrasil.view = YggdrasilView::Processing;
                self.yggdrasil.error.clear();

                account_add::authenticate_yggdrasil(api_root, username, password, move |result| {
                    Message::YggdrasilAuthenticated { flow, result }
                })
            }
            setup_account_add_yggdrasil::Message::Back => {
                self.yggdrasil.view = YggdrasilView::Form;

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
                        ProfileRow {
                            name: profile.name.clone(),
                            added,
                            selected: false,
                            avatar,
                        }
                    });
                self.yggdrasil.has_selection = false;
                self.yggdrasil.view = YggdrasilView::Profiles;
                self.yggdrasil.pending = Some(credentials);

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
                account_add::add_offline_account(username, uuid, move |result| {
                    Message::OfflineAdded { flow, result }
                })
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

#[cfg(test)]
mod tests {
    use ::account::get_uuid_from_username;
    use ::account::microsoft::LoginEvent;
    use ::account::yggdrasil::yggdrasil_user_api::Profile;
    use uuid::Uuid;

    use super::{
        Beat, LoginProgress, Message, MicrosoftResult, MicrosoftView, Service, SetupAccountFlow,
        YggAuth, YggdrasilFailure, YggdrasilView, setup_account_add, setup_account_add_offline,
        setup_account_add_yggdrasil,
    };
    use crate::shared::Shared;

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    fn switch_service(flow: &mut SetupAccountFlow, service: Service, shared: &Shared) {
        let _ = flow.update(
            Message::Component(setup_account_add::Message::Select(service)),
            shared,
        );
        let _ = flow.update(Message::ServiceBeat(Beat::Leave), shared);
        let _ = flow.update(Message::ServiceBeat(Beat::Enter), shared);
    }

    #[test]
    fn offline_form_validates_username_and_advanced_uuid() {
        let shared = shared();
        let mut flow = SetupAccountFlow::new();
        switch_service(&mut flow, Service::Offline, &shared);

        assert!(!flow.offline.can_submit);
        assert!(!flow.offline.advanced);
        assert!(!flow.offline.uuid_invalid);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Offline(
                setup_account_add_offline::Message::Username("   ".to_owned()),
            )),
            &shared,
        );
        assert!(!flow.offline.can_submit);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Offline(
                setup_account_add_offline::Message::Username("Steve".to_owned()),
            )),
            &shared,
        );
        assert!(flow.offline.can_submit);
        assert_eq!(
            flow.offline.uuid,
            get_uuid_from_username("Steve").to_string()
        );

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Offline(
                setup_account_add_offline::Message::Advanced(true),
            )),
            &shared,
        );
        assert!(flow.offline.advanced);
        assert!(flow.offline.uuid.is_empty());
        assert!(!flow.offline.uuid_invalid);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Offline(
                setup_account_add_offline::Message::Uuid("not-a-uuid".to_owned()),
            )),
            &shared,
        );
        assert!(flow.offline.uuid_invalid);
        assert!(!flow.offline.can_submit);

        let custom_uuid = Uuid::new_v4().to_string();
        let _ = flow.update(
            Message::Component(setup_account_add::Message::Offline(
                setup_account_add_offline::Message::Uuid(custom_uuid.clone()),
            )),
            &shared,
        );
        assert!(!flow.offline.uuid_invalid);
        assert!(flow.offline.can_submit);
        assert_eq!(flow.offline.uuid, custom_uuid);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Offline(
                setup_account_add_offline::Message::Advanced(false),
            )),
            &shared,
        );
        assert!(!flow.offline.advanced);
        assert!(!flow.offline.uuid_invalid);
        assert!(flow.offline.can_submit);
        assert_eq!(
            flow.offline.uuid,
            get_uuid_from_username("Steve").to_string()
        );
    }

    #[test]
    fn yggdrasil_server_lookup_credentials_and_profile_selection() {
        let shared = shared();
        let mut flow = SetupAccountFlow::new();
        switch_service(&mut flow, Service::Yggdrasil, &shared);

        assert_eq!(flow.service, Service::Yggdrasil);
        assert_eq!(flow.yggdrasil.view, YggdrasilView::Form);
        assert!(!flow.yggdrasil.can_submit);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::ApiRoot(
                    "https://auth.example.invalid/api".to_owned(),
                ),
            )),
            &shared,
        );
        let generation = flow.yggdrasil.server_generation;
        assert!(!flow.yggdrasil.can_submit);

        // Stale lookup generation is ignored.
        let _ = flow.update(
            Message::ServerLookup {
                generation: generation.wrapping_sub(1),
                name: Some("Stale Server".to_owned()),
            },
            &shared,
        );
        assert!(flow.yggdrasil.server_name.is_empty());

        let _ = flow.update(
            Message::ServerLookup {
                generation,
                name: Some("Example Auth".to_owned()),
            },
            &shared,
        );
        assert_eq!(flow.yggdrasil.server_name, "Example Auth");

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::Username("player@example.invalid".to_owned()),
            )),
            &shared,
        );
        assert!(!flow.yggdrasil.can_submit);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::Password("secret".to_owned()),
            )),
            &shared,
        );
        assert!(flow.yggdrasil.can_submit);

        // Failed authentication moves to the error view and Back returns to the form.
        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::Submit,
            )),
            &shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::Processing);
        let flow_id = flow.flow;

        let _ = flow.update(
            Message::YggdrasilAuthenticated {
                flow: flow_id,
                result: Err(YggdrasilFailure::Server("bad password".to_owned())),
            },
            &shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::Error);
        assert!(flow.yggdrasil.error.contains("bad password"));

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::Back,
            )),
            &shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::Form);

        // Multiple unbound profiles open the chooser.
        let profiles = vec![
            Profile {
                id: Uuid::new_v4(),
                name: "First".to_owned(),
                properties: None,
            },
            Profile {
                id: Uuid::new_v4(),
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
            &shared,
        );
        assert_eq!(flow.yggdrasil.view, YggdrasilView::Profiles);
        assert_eq!(flow.yggdrasil.profiles.len(), 2);
        assert!(!flow.yggdrasil.has_selection);
        assert!(flow.yggdrasil.pending.is_some());

        // Mark second profile as already added to verify it cannot be toggled.
        flow.yggdrasil.profiles[1].added = true;
        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::ToggleProfile(1),
            )),
            &shared,
        );
        assert!(!flow.yggdrasil.profiles[1].selected);
        assert!(!flow.yggdrasil.has_selection);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::ToggleProfile(0),
            )),
            &shared,
        );
        assert!(flow.yggdrasil.profiles[0].selected);
        assert!(flow.yggdrasil.has_selection);

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Yggdrasil(
                setup_account_add_yggdrasil::Message::ToggleProfile(0),
            )),
            &shared,
        );
        assert!(!flow.yggdrasil.profiles[0].selected);
        assert!(!flow.yggdrasil.has_selection);
    }

    #[test]
    fn microsoft_service_switching_cancellation_and_reset() {
        let shared = shared();
        let mut flow = SetupAccountFlow::new();
        assert_eq!(flow.service, Service::Microsoft);
        assert_eq!(flow.microsoft.view, MicrosoftView::AuthCode);

        // Progress event moves Microsoft into Processing, freezing service switches.
        let flow_id = flow.flow;
        let _ = flow.update(
            Message::MicrosoftEvent {
                flow: flow_id,
                event: LoginEvent::XboxAuthenticate,
            },
            &shared,
        );
        assert_eq!(flow.microsoft.view, MicrosoftView::Processing);
        assert_eq!(
            flow.microsoft.progress,
            Some(LoginProgress::XboxAuthenticate)
        );

        let _ = flow.update(
            Message::Component(setup_account_add::Message::Select(Service::Offline)),
            &shared,
        );
        assert_eq!(
            flow.service,
            Service::Microsoft,
            "service selector stays frozen while Microsoft login is processing"
        );

        // Closing mid-flow cancels it, returns Microsoft to AuthCode, and ignores stale replies.
        flow.close();
        assert_eq!(flow.microsoft.view, MicrosoftView::AuthCode);
        assert_eq!(flow.microsoft.progress, None);

        let _ = flow.update(
            Message::MicrosoftFinished {
                flow: flow_id,
                result: MicrosoftResult::Error("stale error".to_owned()),
            },
            &shared,
        );
        assert_eq!(flow.microsoft.view, MicrosoftView::AuthCode);
        assert!(flow.microsoft.error.is_empty());

        // Switching service when idle updates service and cancels any prior flow.
        let before_switch = flow.flow;
        let _ = flow.update(
            Message::Component(setup_account_add::Message::Select(Service::Offline)),
            &shared,
        );
        assert_eq!(flow.service, Service::Offline);
        assert_ne!(flow.flow, before_switch);

        // Reset restores initial service and clears subpage state.
        flow.reset();
        assert_eq!(flow.service, Service::Microsoft);
        assert_eq!(flow.microsoft.view, MicrosoftView::AuthCode);
        assert!(flow.offline.username.is_empty());
        assert!(flow.yggdrasil.api_root.is_empty());
    }

    #[test]
    fn message_debug_prints_variant_and_redacts_tokens() {
        let auth = YggAuth {
            access_token: "super-secret-access-token".to_owned(),
            client_token: "super-secret-client-token".to_owned(),
            available_profiles: Vec::new(),
            selected_profile: None,
        };
        let message = Message::YggdrasilAuthenticated {
            flow: 42,
            result: Ok(auth),
        };
        let formatted = format!("{message:?}");

        assert!(formatted.contains("YggdrasilAuthenticated"), "{formatted}");
        assert!(formatted.contains("42"), "{formatted}");
        assert!(
            !formatted.contains("super-secret-access-token"),
            "{formatted}"
        );
        assert!(
            !formatted.contains("super-secret-client-token"),
            "{formatted}"
        );
    }
}
