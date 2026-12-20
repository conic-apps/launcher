// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Yggdrasil (authlib-injector) accounts: the servers they belong to and the
//! text the API answers with.

use base64::{Engine, engine::general_purpose};
use serde_json::Value;
use url::Url;

use crate::{Account, error::*, store::store};

pub mod yggdrasil_server;
pub mod yggdrasil_user_api;

pub use yggdrasil_user_api::YggdrasilAccount;

use yggdrasil_user_api::Profile;

/// Adds `account`, replacing the record for the same profile on the same server,
/// and returns the record id the store filed it under.
pub async fn add_account(account: YggdrasilAccount) -> Result<uuid::Uuid> {
    Ok(store().upsert(Account::Yggdrasil(account)))
}

/// Drops `account` locally, telling its server to end the session first.
///
/// The account is removed either way — a swallowed failure here would leave a
/// live access token on the server with nothing on record that logout was ever
/// attempted, and the warning is what says so.
pub async fn delete_account(account: YggdrasilAccount) -> Result<()> {
    if let Err(error) = yggdrasil_user_api::invalidate(
        &account.api_root,
        account.access_token,
        account.client_token,
    )
    .await
    {
        log::warn!(
            "could not invalidate the session for {} at {}: {error}; it is removed locally \
             regardless",
            account.identifier,
            account.api_root
        );
    }
    store().remove(account.id);
    log::info!(
        "Removed the Yggdrasil account {} from {}",
        account.identifier,
        account.api_root
    );
    Ok(())
}

/// Whether two API roots name the same server: the same host and port, and the
/// same path with any trailing slashes ignored. A server is part of a profile's
/// identity, since the same profile id exists on every server that knows it.
pub fn same_api_root(a: &str, b: &str) -> bool {
    let (Ok(a), Ok(b)) = (Url::parse(a), Url::parse(b)) else {
        return false;
    };
    a.host_str() == b.host_str()
        && a.port() == b.port()
        && a.path().trim_end_matches('/') == b.path().trim_end_matches('/')
}

/// The skin URL a profile's `textures` property carries.
///
/// The property is the base64 of a JSON document whose `textures.SKIN.url` is
/// the texture. Anything malformed reads as "no skin".
pub fn get_skin_url(profile: &Profile) -> Option<String> {
    texture_url(profile, "SKIN")
}

/// The cape URL a profile's `textures` property carries.
pub fn get_cape_url(profile: &Profile) -> Option<String> {
    texture_url(profile, "CAPE")
}

fn texture_url(profile: &Profile, model: &str) -> Option<String> {
    let property = profile
        .properties
        .as_ref()?
        .iter()
        .find(|property| property.name == "textures")?;
    // Servers may leave off the padding or wrap the value with line breaks,
    // so whitespace is stripped and both padded and unpadded decoding are
    // tried.
    let compact: String = property
        .value
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect();
    let decoded = general_purpose::STANDARD
        .decode(&compact)
        .or_else(|_| general_purpose::STANDARD_NO_PAD.decode(&compact))
        .ok()?;
    let document: Value = serde_json::from_slice(&decoded).ok()?;
    document["textures"][model]["url"]
        .as_str()
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::same_api_root;

    #[test]
    fn api_roots_match_ignoring_a_trailing_slash() {
        assert!(same_api_root(
            "https://a.example/api",
            "https://a.example/api/"
        ));
        assert!(!same_api_root(
            "https://a.example/api",
            "https://b.example/api"
        ));
        assert!(!same_api_root(
            "https://a.example:8080/api",
            "https://a.example/api"
        ));
        assert!(!same_api_root("not a url", "https://a.example/api"));
    }
}
