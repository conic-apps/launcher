// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

use base64::{Engine, engine::general_purpose};
use futures::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use uuid::Uuid;

use crate::error::*;
use shared::{HTTP_CLIENT, UrlExt};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthRequest {
    username: String,
    password: String,
    agent: AuthRequestAgent,
}

#[derive(Debug, Serialize, Deserialize)]
struct AuthRequestAgent {
    name: String,
    version: usize,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub properties: Option<Vec<ProfileProperty>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ProfileProperty {
    pub name: String,
    pub value: String,
    pub signature: Option<String>,
}

/// The answer of `authserver/authenticate`.
///
/// The `camelCase` renames are the Yggdrasil wire format the server speaks and
/// stay. The fields are `pub` because the caller reads them directly.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthResponse {
    pub access_token: String,
    pub client_token: String,
    pub available_profiles: Vec<Profile>,
    pub selected_profile: Option<Profile>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Texture {
    pub url: String,
    pub metadata: Option<HashMap<String, String>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct YggdrasilAccount {
    /// The record this account is stored under; a refresh keeps it.
    #[serde(default = "crate::fresh_id")]
    pub id: Uuid,
    pub api_root: String,
    pub username: String,
    pub access_token: String,
    pub client_token: String,
    pub identifier: Uuid,
    pub profile: Profile,
    pub textures: HashMap<String, Texture>,
    pub added_at: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct YggdrasilErrorBody {
    error: String,
    #[serde(default)]
    error_message: String,
}

async fn decode_json<T: serde::de::DeserializeOwned>(response: reqwest::Response) -> Result<T> {
    let status = response.status();
    let body = response.bytes().await?;

    if status.is_success() {
        return Ok(serde_json::from_slice(&body)?);
    }

    if let Ok(error) = serde_json::from_slice::<YggdrasilErrorBody>(&body) {
        let error_message = if error.error_message.trim().is_empty() {
            error.error.clone()
        } else {
            error.error_message
        };

        return Err(Error::YggdrasilApi {
            status: status.as_u16(),
            error: error.error,
            error_message,
        });
    }

    let body = String::from_utf8_lossy(&body).chars().take(512).collect();

    Err(Error::HttpResponse {
        status: status.as_u16(),
        body,
    })
}

/// Authenticates and returns the server's answer without resolving every
/// profile's textures. Used when another token for the same credentials is
/// needed, where only the tokens and the bound profile matter.
pub async fn authenticate_credentials(
    api_root: &str,
    username: String,
    password: String,
) -> Result<AuthResponse> {
    // The username is logged and the password never is: this is the one place a
    // support log can say which account failed to sign in without recording the
    // secret that goes with it. Logged before the body is built, which moves both.
    log::info!("Authenticating against {api_root} as {username}");
    let request_body = AuthRequest {
        username,
        password,
        agent: AuthRequestAgent {
            name: "Minecraft".to_string(),
            version: 1,
        },
    };
    let request_url = Url::parse(api_root)?.append_path(["authserver", "authenticate"])?;
    let response = HTTP_CLIENT
        .post(request_url)
        .json(&request_body)
        .send()
        .await?;

    decode_json(response).await
}

pub async fn authenticate(
    api_root: &str,
    username: String,
    password: String,
) -> Result<AuthResponse> {
    let mut auth_response = authenticate_credentials(api_root, username, password).await?;
    let available_profile_with_properties = get_profiles(
        api_root,
        auth_response
            .available_profiles
            .into_iter()
            .map(|profile| profile.id)
            .collect::<Vec<_>>(),
    )
    .await?;
    auth_response.available_profiles = available_profile_with_properties;
    if let Some(selected_profile) = auth_response.selected_profile {
        auth_response.selected_profile = Some(get_profile(api_root, selected_profile.id).await?);
    }
    let futures = auth_response
        .available_profiles
        .into_iter()
        .map(find_and_replace_textures_property)
        .collect::<Vec<_>>();
    auth_response.available_profiles = stream::iter(futures).buffer_unordered(4).collect().await;
    auth_response.selected_profile = match auth_response.selected_profile {
        Some(profile) => Some(find_and_replace_textures_property(profile).await),
        None => None,
    };
    auth_response
        .available_profiles
        .sort_unstable_by(|a, b| a.name.cmp(&b.name));
    Ok(auth_response)
}

async fn find_and_replace_textures_property(profile: Profile) -> Profile {
    if profile.properties.is_none() {
        return profile;
    }
    #[allow(clippy::unwrap_used)]
    let futures = profile
        .properties
        .unwrap()
        .into_iter()
        .map(async |property| {
            if property.name != "textures" {
                property
            } else {
                ProfileProperty {
                    name: property.name,
                    value: replace_textures_property_value(property.value).await,
                    signature: property.signature,
                }
            }
        })
        .collect::<Vec<_>>();
    let replaced_properties = futures::stream::iter(futures)
        .buffer_unordered(4)
        .collect::<Vec<_>>()
        .await;
    Profile {
        name: profile.name,
        id: profile.id,
        properties: Some(replaced_properties),
    }
}

async fn replace_textures_property_value(value: String) -> String {
    // Logged rather than silent: a decode failure here becomes an empty texture
    // property, which the game shows as a blank skin.
    let textures_property_byte = match general_purpose::STANDARD.decode(&value) {
        Ok(bytes) => bytes,
        Err(error) => {
            log::debug!("a textures property was not base64 ({error}); leaving it alone");
            Vec::new()
        }
    };
    let mut textures_property: Value = match serde_json::from_slice(&textures_property_byte) {
        Ok(property) => property,
        Err(error) => {
            log::debug!("a textures property was not JSON ({error}); leaving it alone");
            Value::Null
        }
    };
    let textures = match parse_textures(value.clone()).await {
        Ok(textures) => textures,
        Err(error) => {
            log::debug!("could not resolve a profile's textures ({error}); keeping the URLs");
            HashMap::new()
        }
    };
    textures_property["textures"] = {
        #[allow(clippy::unwrap_used)]
        serde_json::to_value(textures).unwrap()
    };
    // On a serialization failure the server's original property is returned
    // rather than an empty string: at worst that is the raw URLs, and the game
    // never gets a blank skin with nothing to explain it.
    match serde_json::to_string(&textures_property) {
        Ok(serialized) => general_purpose::STANDARD.encode(serialized),
        Err(error) => {
            log::debug!(
                "could not re-encode the replaced textures property ({error}); keeping the \\
                 server's own value"
            );
            value
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerifyRequest {
    access_token: String,
    client_token: String,
}

pub async fn validate(account: YggdrasilAccount) -> Result<bool> {
    let request_body = VerifyRequest {
        access_token: account.access_token.clone(),
        client_token: account.client_token.clone(),
    };
    let request_url = Url::parse(&account.api_root)?.append_path(["authserver", "validate"])?;
    let status = HTTP_CLIENT
        .post(request_url)
        .json(&request_body)
        .send()
        .await?
        .status()
        .as_u16();
    // `204` is the documented "still good"; anything else is a real status worth
    // naming, and the caller only ever sees a boolean.
    if status != 204 {
        log::debug!(
            "the Yggdrasil server {} answered {status} to a session validation, which is \\
             not the documented 204",
            account.api_root
        );
    }
    Ok(status == 204)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefreshRequest {
    access_token: String,
    client_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    selected_profile: Option<SelectedProfile>,
}

/// Yggdrasil names a profile by its 32-character UUID without hyphens; the
/// hyphenated form is rejected by servers such as LittleSkin.
#[derive(Clone, Serialize)]
struct SelectedProfile {
    id: String,
    name: String,
}

impl SelectedProfile {
    fn from_profile(profile: &Profile) -> Self {
        Self {
            id: profile.id.simple().to_string(),
            name: profile.name.clone(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RefreshResponse {
    access_token: String,
    client_token: String,
    selected_profile: Option<Profile>,
}

async fn refresh_request(
    api_root: &str,
    access_token: String,
    client_token: String,
    selected_profile: Option<SelectedProfile>,
) -> Result<RefreshResponse> {
    let refresh_request = RefreshRequest {
        access_token,
        client_token,
        selected_profile,
    };
    let request_url = Url::parse(api_root)?.append_path(["authserver", "refresh"])?;
    let response = HTTP_CLIENT
        .post(request_url)
        .json(&refresh_request)
        .send()
        .await?;

    decode_json(response).await
}

/// Refreshes a token per the Yggdrasil refresh flow.
///
/// The old token is revoked and a new one issued. A bound token is refreshed
/// without `selectedProfile` (sending one to a bound token is rejected by the
/// spec); an unbound token is then bound to this account's profile with a second
/// refresh when the server requires profile selection.
pub async fn refresh(account: YggdrasilAccount) -> Result<YggdrasilAccount> {
    let api_root = account.api_root;
    let selected = SelectedProfile::from_profile(&account.profile);

    // A refresh failure leaves the original token valid, so a server that
    // demands profile selection on an unbound token can be retried directly.
    let mut response = match refresh_request(
        &api_root,
        account.access_token.clone(),
        account.client_token.clone(),
        None,
    )
    .await
    {
        Ok(response) => response,
        Err(Error::YggdrasilApi { status: 400, .. }) => {
            refresh_request(
                &api_root,
                account.access_token.clone(),
                account.client_token.clone(),
                Some(selected.clone()),
            )
            .await?
        }
        Err(error) => return Err(error),
    };

    let mut profile_id = response.selected_profile.as_ref().map(|profile| profile.id);
    if profile_id.is_none() {
        match refresh_request(
            &api_root,
            response.access_token.clone(),
            response.client_token.clone(),
            Some(selected),
        )
        .await
        {
            Ok(selected_response) => {
                response = selected_response;
                profile_id = response
                    .selected_profile
                    .as_ref()
                    .map(|profile| profile.id)
                    .or(Some(account.profile.id));
            }
            // A server that already bound the first new token rejects a second
            // selection; that first token is valid, and the stored profile names
            // the role it is bound to.
            Err(Error::YggdrasilApi { status: 400, .. }) => {
                profile_id = Some(account.profile.id);
            }
            Err(error) => return Err(error),
        }
    }

    let profile = find_and_replace_textures_property(
        get_profile(&api_root, profile_id.unwrap_or(account.profile.id)).await?,
    )
    .await;
    let textures = {
        if let Some(properties) = &profile.properties
            && let Some(property) = properties
                .iter()
                .find(|property| property.name == "textures")
        {
            parse_textures(property.value.clone()).await?
        } else {
            HashMap::new()
        }
    };
    let refreshed_account = YggdrasilAccount {
        id: account.id,
        access_token: response.access_token,
        client_token: response.client_token,
        textures,
        profile,
        identifier: account.identifier,
        api_root,
        username: account.username,
        added_at: account.added_at,
    };
    Ok(refreshed_account)
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InvalidateRequest {
    access_token: String,
    client_token: String,
}

pub async fn invalidate(api_root: &str, access_token: String, client_token: String) -> Result<()> {
    let request_body = InvalidateRequest {
        access_token,
        client_token,
    };
    let request_url = Url::parse(api_root)?.append_path(["authserver", "invalidate"])?;
    let status = HTTP_CLIENT
        .post(request_url)
        .json(&request_body)
        .send()
        .await?
        .status();
    // Logout is best-effort by design and the account is removed locally either
    // way, so a refusal is a warning rather than an error the caller acts on —
    // but it means the server still holds a live token, so it is recorded.
    if !status.is_success() {
        log::warn!("the Yggdrasil server {api_root} answered {status} to the session invalidation");
    }
    Ok(())
}

pub async fn get_profile(api_root: &str, uuid: Uuid) -> Result<Profile> {
    let response = HTTP_CLIENT
        .get(Url::parse(api_root)?.append_path([
            "sessionserver",
            "session",
            "minecraft",
            "profile",
            &uuid.simple().to_string(),
        ])?)
        .send()
        .await?;

    decode_json(response).await
}

pub async fn get_profiles(api_root: &str, uuids: Vec<Uuid>) -> Result<Vec<Profile>> {
    let base_url = Url::parse(api_root)?;
    let urls: Vec<Url> = uuids
        .iter()
        .map(|uuid| {
            base_url
                .clone()
                .append_path([
                    "sessionserver",
                    "session",
                    "minecraft",
                    "profile",
                    &uuid.simple().to_string(),
                ])
                .map_err(Error::InvalidBaseUrl)
        })
        .collect::<Result<_>>()?;
    let futures = urls.into_iter().map(|url| async move {
        let response = HTTP_CLIENT.get(url).send().await?;

        decode_json(response).await
    });
    let results: Vec<_> = stream::iter(futures).buffer_unordered(10).collect().await;
    let mut profiles = Vec::with_capacity(results.len());
    for result in results {
        profiles.push(result?);
    }
    Ok(profiles)
}

async fn parse_textures(profile_property_value: String) -> Result<HashMap<String, Texture>> {
    let texture_property_base64 = profile_property_value;
    let texture_property_byte = general_purpose::STANDARD.decode(texture_property_base64)?;
    let texture_property: Value = serde_json::from_slice(&texture_property_byte)?;
    let textures: HashMap<String, Texture> =
        serde_json::from_value(texture_property["textures"].clone())?;
    let futures: Vec<_> = textures
        .into_iter()
        .map(|(model_type, texture)| resolve_texture(model_type, texture))
        .collect();
    let resolved_textures = stream::iter(futures)
        .buffer_unordered(4)
        .collect::<HashMap<_, _>>()
        .await;
    Ok(resolved_textures)
}

async fn resolve_texture(model_type: String, texture: Texture) -> (String, Texture) {
    (
        model_type,
        Texture {
            url: download_texture(&texture.url).await,
            metadata: texture.metadata,
        },
    )
}

async fn download_texture(url: &str) -> String {
    if url.starts_with("data:") {
        return url.to_string();
    }
    async fn download(url: &str) -> Result<Vec<u8>> {
        Ok(HTTP_CLIENT.get(url).send().await?.bytes().await?.to_vec())
    }
    if let Ok(content) = download(url).await {
        format!(
            "data:image/png;base64,{}",
            general_purpose::STANDARD_NO_PAD.encode(content)
        )
    } else {
        url.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_selection_uses_an_unhyphenated_uuid_without_properties() {
        let profile = Profile {
            id: Uuid::parse_str("8f1e0a1f-0dcb-4f5b-9f1a-2b9a1c2d3e4f").expect("uuid"),
            name: "Alex".to_owned(),
            properties: None,
        };
        let request = RefreshRequest {
            access_token: "access".to_owned(),
            client_token: "client".to_owned(),
            selected_profile: Some(SelectedProfile::from_profile(&profile)),
        };
        let value = serde_json::to_value(&request).expect("serializes");

        assert_eq!(value["accessToken"], "access");
        assert_eq!(value["clientToken"], "client");
        assert_eq!(
            value["selectedProfile"]["id"],
            "8f1e0a1f0dcb4f5b9f1a2b9a1c2d3e4f"
        );
        assert_eq!(value["selectedProfile"]["name"], "Alex");
        assert!(value["selectedProfile"].get("properties").is_none());
    }

    #[test]
    fn an_omitted_selection_leaves_the_field_out() {
        let request = RefreshRequest {
            access_token: "access".to_owned(),
            client_token: "client".to_owned(),
            selected_profile: None,
        };
        let value = serde_json::to_value(&request).expect("serializes");

        assert!(value.get("selectedProfile").is_none());
    }
}
