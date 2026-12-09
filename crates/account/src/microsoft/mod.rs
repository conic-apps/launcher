// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::time::{SystemTime, UNIX_EPOCH};

use log::info;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{Account, error::*, microsoft::account_profile_step::Profile, store::store};

mod account_profile_step;
pub mod device_code;
mod login_task;
mod microsoft_auth_step;
mod minecraft_auth_step;
mod minecraft_profile_step;
mod xbox_auth_step;
mod xsts_auth_step;

pub use login_task::{LoginEvent, LoginReporter};
pub(crate) use login_task::{login_with_auth_code, login_with_device_code};
pub use microsoft_auth_step::redeem_access_token;

/// Decodes one Microsoft endpoint's answer, naming the endpoint when it refuses.
/// The status is checked before the body is parsed, since a `401` is perfectly good
/// JSON; the body is truncated before it is reported.
pub(super) async fn decode(response: reqwest::Response, endpoint: &str) -> Result<Value> {
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        let body: String = body.chars().take(512).collect();
        log::warn!("{endpoint} answered {status}: {body}");
        return Err(Error::HttpResponse {
            status: status.as_u16(),
            body,
        });
    }
    Ok(response.json().await?)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct MicrosoftAccount {
    /// The record this account is stored under; a refresh keeps it.
    #[serde(default = "crate::fresh_id")]
    pub id: Uuid,
    pub refresh_token: String,
    pub minecraft_access_token: String,
    pub expires_at: u64,
    pub profile: Profile,
}

/// Refreshes the access token of `account` when it is close to expiry, and
/// stores whatever the flow rotated.
///
/// The rotation is stored as soon as it is obtained: the token it replaces is
/// already dead on the server, so losing it would cost the user a sign-in.
pub async fn refresh_account(
    account: &MicrosoftAccount,
    force_refresh: bool,
) -> Result<MicrosoftAccount> {
    let uuid = account.profile.uuid;
    if !force_refresh {
        info!("Checking account: {uuid}");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Incorrect System Time")
            .as_secs();
        const AHEAD: u64 = 3600 * 4;
        if now <= account.expires_at - AHEAD {
            info!(
                "The access token will expire in {} seconds, no need to refresh.",
                account.expires_at - now
            );
            return Ok(account.clone());
        }
    }
    info!("Start refreshing the account: {uuid}");
    let (access_token, refresh_token) = {
        let tokens =
            microsoft_auth_step::get_access_token_from_refresh_token(&account.refresh_token)
                .await
                .inspect_err(|error| {
                    // Named on its own: `invalid_grant` here means the user revoked
                    // the app, and it is the only place that says so.
                    log::error!("Could not exchange the refresh token for {uuid}: {error}");
                })?;
        (tokens.access_token, tokens.refresh_token)
    };
    let mut saved_account = account.clone();
    saved_account.refresh_token = refresh_token.clone();
    store().upsert(Account::Microsoft(saved_account));
    log::debug!("The rotated refresh token for {uuid} is stored");
    let refreshed_account = access_token_auth_flow(&access_token, &refresh_token, account.id)
        .await
        .inspect_err(|error| {
            log::error!("The Xbox / XSTS / Minecraft chain failed for {uuid}: {error}");
        })?;
    store().upsert(Account::Microsoft(refreshed_account.clone()));
    log::info!("Refreshed the account {uuid}");
    Ok(refreshed_account)
}

/// Re-reads and stores the profile so its `capes[].state` reflects the change.
pub async fn set_active_cape(
    account: &MicrosoftAccount,
    cape_id: &str,
) -> Result<MicrosoftAccount> {
    let account = refresh_account(account, false).await?;
    minecraft_profile_step::set_active_cape(&account.minecraft_access_token, cape_id).await?;
    reload_profile(&account).await
}

/// The account keeps owning every cape.
pub async fn clear_active_cape(account: &MicrosoftAccount) -> Result<MicrosoftAccount> {
    let account = refresh_account(account, false).await?;
    minecraft_profile_step::clear_active_cape(&account.minecraft_access_token).await?;
    reload_profile(&account).await
}

/// Stores the re-read profile so a cape change's new `state` values reach the
/// account file.
async fn reload_profile(account: &MicrosoftAccount) -> Result<MicrosoftAccount> {
    let response =
        minecraft_profile_step::get_game_profile(&account.minecraft_access_token).await?;
    let mut updated = account.clone();
    updated.profile = account_profile_step::generate_account_profile(response).await?;
    store().upsert(Account::Microsoft(updated.clone()));
    Ok(updated)
}

/// Runs the chain for `access_token` and returns the account it describes,
/// recorded under `id`.
pub async fn access_token_auth_flow(
    access_token: &str,
    refresh_token: &str,
    id: Uuid,
) -> Result<MicrosoftAccount> {
    access_token_auth_flow_with_reporter(access_token, refresh_token, id, None).await
}

/// Like [`access_token_auth_flow`], but reports each stage of the chain
/// through the given [`LoginReporter`].
pub(crate) async fn access_token_auth_flow_with_reporter(
    access_token: &str,
    refresh_token: &str,
    id: Uuid,
    reporter: Option<&LoginReporter>,
) -> Result<MicrosoftAccount> {
    fn report(reporter: Option<&LoginReporter>, event: LoginEvent) {
        if let Some(reporter) = reporter {
            reporter.report(event);
        }
    }

    info!("Starting access token auth flow");
    report(reporter, LoginEvent::XboxAuthenticate);
    let xbox_auth_response = xbox_auth_step::xbox_authenticate(access_token).await?;
    info!("Successfully login Xbox");

    report(reporter, LoginEvent::XstsAuthenticate);
    let xsts_token = xsts_auth_step::xsts_authenticate(&xbox_auth_response.xbl_token).await?;
    info!("Successfully verify XSTS");

    report(reporter, LoginEvent::MinecraftAuthenticate);
    let (minecraft_access_token, expires_in_secs) =
        minecraft_auth_step::minecraft_authenticate(&xbox_auth_response.xbl_uhs, &xsts_token)
            .await?;
    info!("Successfully get Minecraft access token");

    report(reporter, LoginEvent::GetProfile);
    let minecraft_profile_response =
        minecraft_profile_step::get_game_profile(&minecraft_access_token).await?;
    info!("Successfully get game profile");

    Ok(MicrosoftAccount {
        id,
        refresh_token: refresh_token.to_string(),
        minecraft_access_token,
        expires_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Incorrect System Time")
            .as_secs()
            + expires_in_secs,
        profile: account_profile_step::generate_account_profile(minecraft_profile_response).await?,
    })
}
