// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shared account-add types, helpers, and asynchronous flows used by both the
//! add-account overlay and the first-run wizard's add-account step.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use account::authcode::{self, BoundAuthCallback, BrowserRedirectOutcome};
use account::microsoft::{LoginEvent, LoginReporter};
use account::yggdrasil::yggdrasil_user_api::{self, AuthResponse, Profile};
use account::{Error, LoginRequest, LoginTaskState};
use futures::StreamExt;
use futures::channel::mpsc;
use iced::Task;
use iced::widget::image;
use uuid::Uuid;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::display::player_skin;
use crate::services::accounts;
use crate::shared::Shared;

/// The login step a Microsoft progress event reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LoginProgress {
    Prepare,
    RequestDeviceCode,
    RedeemAccessToken,
    XboxAuthenticate,
    XstsAuthenticate,
    MinecraftAuthenticate,
    GetProfile,
    SaveAccount,
}

/// The authorization code's lifetime; the listener is released early when the
/// code arrives, the user switches to the device code, or the surface closes.
pub(crate) const AUTH_CODE_TIMEOUT: Duration = Duration::from_secs(600);

/// The Yggdrasil server-name lookup waits this long after the API root's last
/// keystroke.
const SERVER_LOOKUP_DELAY: Duration = Duration::from_millis(500);

/// The callback page's font stack, leading with the launcher's embedded body face.
const CALLBACK_FONT_FAMILY: &str = "'Comfortaa Nunito', system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif, 'Yu Gothic UI', 'Microsoft YaHei UI'";

/// What the Microsoft callbacks carry back, kept cloneable for UI message enums.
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

/// Classified Yggdrasil errors for localized UI reporting.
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
    pub access_token: String,
    pub client_token: String,
    pub available_profiles: Vec<Profile>,
    pub selected_profile: Option<Profile>,
}

impl fmt::Debug for YggAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let selected = self
            .selected_profile
            .as_ref()
            .map(|profile| (&profile.id, &profile.name));
        f.debug_struct("YggAuth")
            .field("available_profiles", &self.available_profiles.len())
            .field("selected_profile", &selected)
            .finish_non_exhaustive()
    }
}

impl From<AuthResponse> for YggAuth {
    fn from(response: AuthResponse) -> Self {
        Self {
            access_token: response.access_token,
            client_token: response.client_token,
            available_profiles: response.available_profiles,
            selected_profile: response.selected_profile,
        }
    }
}

/// The credentials and profiles of a successful Yggdrasil sign-in, held between
/// the credentials form and the profile chooser.
#[derive(Clone)]
pub(crate) struct PendingYggdrasil {
    pub(crate) api_root: String,
    pub(crate) username: String,
    pub(crate) password: String,
    pub(crate) access_token: String,
    pub(crate) client_token: String,
    /// The profile the token is already bound to, when the server returned one.
    pub(crate) bound_profile: Option<Uuid>,
    pub(crate) profiles: Vec<Profile>,
}

/// Next step after a Yggdrasil credentials sign-in succeeds.
pub(crate) enum YggdrasilProfileChoice {
    /// Multiple unbound profiles; the user must choose which to add.
    Choose(PendingYggdrasil),
    /// One profile (or a server-bound profile) ready to store immediately.
    Single(PendingYggdrasil, Profile),
    /// The account has no game profiles at all.
    Empty,
}

/// What the Microsoft login task and its reporter emit, in one ordered stream.
#[derive(Debug, Clone)]
pub(crate) enum MicrosoftProgress {
    Event(LoginEvent),
    Finished(MicrosoftResult),
}

/// A bound loopback auth-code listener, its browser authorize URL, and the
/// abortable task waiting for the redirect.
pub(crate) struct BoundAuthCode<M> {
    pub(crate) login_url: String,
    pub(crate) task: Task<M>,
    pub(crate) handle: iced::task::Handle,
}

/// Binds the loopback listener for the Microsoft browser flow and returns the
/// authorize URL alongside the abortable wait task.
pub(crate) fn bind_auth_code<M: Send + 'static>(
    shared: &Shared,
    on_finish: impl FnOnce(String, AuthCodeOutcome) -> M + Send + 'static,
) -> authcode::Result<BoundAuthCode<M>> {
    let callback =
        BoundAuthCallback::start(callback_palette(shared.tokens), callback_messages(shared))?;
    let redirect_uri = callback.redirect_uri();
    let login_url = authorize_url(&redirect_uri, callback.state());
    let (task, handle) = Task::perform(
        async move { callback.wait(AUTH_CODE_TIMEOUT).await },
        move |outcome| on_finish(redirect_uri, outcome.into()),
    )
    .abortable();

    Ok(BoundAuthCode {
        login_url,
        task,
        handle,
    })
}

/// Spawns a Microsoft login task and streams its reporter events and terminal
/// result into UI messages.
pub(crate) fn spawn_microsoft_login<M: Send + 'static>(
    login: LoginTaskState,
    request: LoginRequest,
    on_event: impl Fn(LoginEvent) -> M + Send + 'static,
    on_finish: impl Fn(MicrosoftResult) -> M + Send + 'static,
    ignore: M,
) -> Task<M> {
    let (sender, receiver) = mpsc::unbounded::<MicrosoftProgress>();
    let sender = Arc::new(Mutex::new(sender));
    let finish_sender = Arc::clone(&sender);
    let reporter = LoginReporter::new(move |event| {
        if let Ok(sender) = sender.lock() {
            let _ = sender.unbounded_send(MicrosoftProgress::Event(event));
        }
    });

    let progress = Task::stream(receiver.map(move |message| match message {
        MicrosoftProgress::Event(event) => on_event(event),
        MicrosoftProgress::Finished(result) => on_finish(result),
    }));
    let run = Task::perform(
        async move {
            let result = login.spawn(request, reporter).await;
            let result = MicrosoftResult::from(result);
            if let Ok(sender) = finish_sender.lock() {
                let _ = sender.unbounded_send(MicrosoftProgress::Finished(result));
            }
        },
        move |()| ignore,
    );

    Task::batch([run, progress])
}

/// Schedules a one-second device-code countdown tick.
pub(crate) fn device_code_tick<M: Send + 'static>(
    on_tick: impl FnOnce() -> M + Send + 'static,
) -> Task<M> {
    Task::perform(
        async {
            tokio::time::sleep(Duration::from_secs(1)).await;
        },
        move |()| on_tick(),
    )
}

/// Resolves a Yggdrasil server API root (including ALI) and extracts its
/// display metadata.
pub(crate) fn resolve_yggdrasil_server<M: Send + 'static>(
    api_root: String,
    on_finish: impl FnOnce(Result<YggdrasilServerMetadata, YggdrasilFailure>) -> M + Send + 'static,
) -> Task<M> {
    Task::perform(
        async move {
            match account::yggdrasil::yggdrasil_server::resolve_server(&api_root).await {
                Ok(resolved) => {
                    let (name, homepage) = server_details(&resolved.api_root, &resolved.info);
                    Ok(YggdrasilServerMetadata {
                        api_root: resolved.api_root,
                        name,
                        homepage,
                    })
                }
                Err(error) => Err(classify_yggdrasil_error(&error)),
            }
        },
        on_finish,
    )
}

/// Debounces a Yggdrasil server-name lookup for live form feedback.
pub(crate) fn lookup_yggdrasil_server_name<M: Send + 'static>(
    api_root: String,
    on_finish: impl FnOnce(Option<String>) -> M + Send + 'static,
) -> Task<M> {
    Task::perform(
        async move {
            tokio::time::sleep(SERVER_LOOKUP_DELAY).await;
            let info = account::yggdrasil::yggdrasil_server::get_server_info(&api_root)
                .await
                .ok()?;
            info.meta
                .get("serverName")
                .and_then(|name| name.as_str())
                .map(str::to_owned)
        },
        on_finish,
    )
}

/// Authenticates credentials against a Yggdrasil server.
pub(crate) fn authenticate_yggdrasil<M: Send + 'static>(
    api_root: String,
    username: String,
    password: String,
    on_finish: impl FnOnce(Result<YggAuth, YggdrasilFailure>) -> M + Send + 'static,
) -> Task<M> {
    Task::perform(
        async move {
            match yggdrasil_user_api::authenticate(&api_root, username, password).await {
                Ok(response) => Ok(YggAuth::from(response)),
                Err(error) => Err(classify_yggdrasil_error(&error)),
            }
        },
        on_finish,
    )
}

/// Classifies a successful Yggdrasil sign-in into profile selection, direct
/// single-profile storage, or an empty-profile error.
pub(crate) fn classify_yggdrasil_auth(
    api_root: &str,
    username: &str,
    password: &str,
    auth: YggAuth,
) -> YggdrasilProfileChoice {
    let bound_profile = auth.selected_profile.as_ref().map(|profile| profile.id);
    let credentials = PendingYggdrasil {
        api_root: api_root.trim().to_string(),
        username: username.trim().to_string(),
        password: password.to_owned(),
        access_token: auth.access_token,
        client_token: auth.client_token,
        bound_profile,
        profiles: auth.available_profiles,
    };

    if credentials.profiles.len() > 1 && auth.selected_profile.is_none() {
        return YggdrasilProfileChoice::Choose(credentials);
    }

    match auth
        .selected_profile
        .or_else(|| credentials.profiles.first().cloned())
    {
        Some(profile) => YggdrasilProfileChoice::Single(credentials, profile),
        None => YggdrasilProfileChoice::Empty,
    }
}

/// Builds profile-chooser rows, marking profiles already present in the account
/// store and decoding their skin heads.
pub(crate) fn yggdrasil_profile_rows<T>(
    credentials: &PendingYggdrasil,
    mut build: impl FnMut(&Profile, bool, Option<image::Handle>) -> T,
) -> Vec<T> {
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
            let avatar = accounts::yggdrasil_profile_head(profile, player_skin::PROFILE_HEAD_SIZE);

            build(profile, added, avatar)
        })
        .collect()
}

/// Stores one or more chosen Yggdrasil profiles, binding a fresh token per
/// additional profile.
pub(crate) fn add_yggdrasil_accounts<M: Send + 'static>(
    credentials: PendingYggdrasil,
    profiles: Vec<Profile>,
    on_finish: impl FnOnce(Result<Uuid, YggdrasilFailure>) -> M + Send + 'static,
) -> Task<M> {
    let added_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default();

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
        on_finish,
    )
}

/// Inserts an offline account into the account store.
pub(crate) fn add_offline_account<M: Send + 'static>(
    username: String,
    uuid: Uuid,
    on_finish: impl FnOnce(Result<Uuid, String>) -> M + Send + 'static,
) -> Task<M> {
    Task::perform(
        async move {
            account::offline::add_account(username, uuid)
                .await
                .map_err(|error| error.to_string())
        },
        on_finish,
    )
}

/// Maps an `account::Error` into a UI-facing [`YggdrasilFailure`].
pub(crate) fn classify_yggdrasil_error(error: &Error) -> YggdrasilFailure {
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

/// Localizes a [`YggdrasilFailure`] for display in the add-account flows.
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

/// Extracts a Yggdrasil server's display name and validated HTTP(S) homepage.
pub(crate) fn server_details(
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

/// Maps a Microsoft [`LoginEvent`] onto a UI [`LoginProgress`] step.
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

/// Writes `text` to the system clipboard, logging any failure.
pub(crate) fn copy_text(text: &str) {
    if let Err(error) = crate::services::config::copy_to_clipboard(text) {
        log::warn!("failed to write to the clipboard: {error}");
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

fn rgba(color: iced::Color) -> authcode::Rgba {
    authcode::Rgba::new(
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8,
        color.a,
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{authorize_url, callback_palette, rgba};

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
    fn callback_palette_keeps_the_card_distinct_in_every_flavor() {
        use crate::graphics::theme::{Flavor, Tokens};

        for flavor in [
            Flavor::Latte,
            Flavor::Frappe,
            Flavor::Macchiato,
            Flavor::Mocha,
        ] {
            let tokens = Tokens::new(flavor, false);
            let palette = callback_palette(tokens);

            assert_eq!(palette.dark, flavor.is_dark(), "{flavor:?}");
            assert_ne!(palette.window, palette.card, "{flavor:?}");
            assert_ne!(palette.card, palette.card_border, "{flavor:?}");
            assert_eq!(palette.brand, rgba(tokens.lavender), "{flavor:?}");
            assert_eq!(palette.surface, rgba(tokens.surface_0), "{flavor:?}");
            assert_eq!(
                palette.font.map(|font| font.family),
                Some(crate::graphics::fonts::BODY_FAMILY),
                "{flavor:?}"
            );
        }
    }
}
