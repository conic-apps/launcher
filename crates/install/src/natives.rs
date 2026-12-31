// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Best-effort refresh of the native library patch manifest from
//! `api.conicmc.app/meta/v1/natives`.

use std::time::Duration;

use shared::HTTP_CLIENT;
use version::natives::{MANIFEST_CACHE_TTL, NativesManifest};

/// Default metadata API base URL on `api.conicmc.app`.
pub const META_BASE_URL: &str = "https://api.conicmc.app/meta/v1";

const REFRESH_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) fn meta_base_url() -> String {
    std::env::var("CONIC_META_BASE_URL")
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| META_BASE_URL.to_string())
}

/// Refreshes the cached `natives.json` manifest when missing or stale.
///
/// Failures are logged and swallowed so offline launches and installs continue
/// seamlessly with the cached copy or the embedded build-time snapshot.
pub async fn refresh_manifest() {
    if NativesManifest::is_cache_fresh(MANIFEST_CACHE_TTL) {
        log::debug!("cached natives manifest is still fresh; skipping remote refresh");
        return;
    }

    let url = format!("{}/natives", meta_base_url());
    log::debug!("refreshing natives manifest from {url}");
    let response = match HTTP_CLIENT.get(&url).timeout(REFRESH_TIMEOUT).send().await {
        Ok(response) => response,
        Err(error) => {
            log::debug!("could not reach natives manifest endpoint {url}: {error}");
            return;
        }
    };
    let response = match response.error_for_status() {
        Ok(response) => response,
        Err(error) => {
            log::warn!("natives manifest endpoint {url} returned an error: {error}");
            return;
        }
    };
    let body = match response.text().await {
        Ok(body) => body,
        Err(error) => {
            log::warn!("could not read natives manifest response from {url}: {error}");
            return;
        }
    };
    match NativesManifest::save_cache(&body) {
        Ok(manifest) => {
            log::info!(
                "refreshed natives manifest (updatedAt={}, {} platforms)",
                manifest.updated_at,
                manifest.platforms.len()
            );
        }
        Err(error) => {
            log::warn!("remote natives manifest from {url} was rejected: {error}");
        }
    }
}
