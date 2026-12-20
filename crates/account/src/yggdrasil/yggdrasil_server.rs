// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

use base64::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::error::*;
use shared::HTTP_CLIENT;

const API_LOCATION_HEADER: &str = "x-authlib-injector-api-location";
const MAX_ALI_HOPS: usize = 5;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YggdrasilServerInfo {
    /// The `meta` object, per the [authlib-injector server spec](https://github.com/yushijinhun/authlib-injector/wiki/Yggdrasil-%E6%9C%8D%E5%8A%A1%E7%AB%AF%E6%8A%80%E6%9C%AF%E8%A7%84%E8%8C%83#meta-%E4%B8%AD%E7%9A%84%E5%85%83%E6%95%B0%E6%8D%AE).
    pub meta: HashMap<String, Value>,
    pub skin_domains: Vec<String>,
    pub signature_publickey: String,
}

/// A verified server info lookup: the effective API root after ALI and the
/// server info it answered with.
pub struct ResolvedServerInfo {
    pub api_root: String,
    pub info: YggdrasilServerInfo,
}

pub async fn resolve_server(api_root: &str) -> Result<ResolvedServerInfo> {
    let (api_root, response) = fetch_api_root(api_root).await?;
    let info = response.json().await?;

    Ok(ResolvedServerInfo { api_root, info })
}

pub async fn get_server_info(api_root: &str) -> Result<YggdrasilServerInfo> {
    Ok(resolve_server(api_root).await?.info)
}

pub async fn get_server_info_base64(api_root: &str) -> Result<String> {
    let (_, response) = fetch_api_root(api_root).await?;
    let api_response = response.bytes().await?;

    Ok(BASE64_STANDARD.encode(api_response))
}

async fn fetch_api_root(input: &str) -> Result<(String, reqwest::Response)> {
    let mut candidate = normalize_api_root(input)?;
    let mut visited = Vec::new();

    for _ in 0..=MAX_ALI_HOPS {
        if visited.contains(&candidate) {
            return Err(Error::InvalidALIResponse);
        }

        visited.push(candidate.clone());
        let response = HTTP_CLIENT.get(candidate.clone()).send().await?;
        let response_url = response.url().clone();

        let Some(location) = response.headers().get(API_LOCATION_HEADER) else {
            return Ok((response_url.to_string(), response));
        };

        let location = location.to_str()?.trim();
        if location.is_empty() {
            return Err(Error::InvalidALIResponse);
        }

        let target = response_url
            .join(location)
            .map_err(|_| Error::InvalidALIResponse)?;
        if !matches!(target.scheme(), "http" | "https") {
            return Err(Error::InvalidALIResponse);
        }

        if target == response_url || target == candidate {
            return Ok((response_url.to_string(), response));
        }

        candidate = target;
    }

    Err(Error::InvalidALIResponse)
}

fn normalize_api_root(input: &str) -> Result<Url> {
    let input = input.trim();
    let candidate = if input.contains("://") {
        input.to_owned()
    } else {
        format!("https://{input}")
    };
    let url = Url::parse(&candidate)?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err(Error::InvalidBaseUrl(shared::UrlExtError::InvalidBaseUrl));
    }

    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::normalize_api_root;

    #[test]
    fn a_bare_host_gets_https_and_a_trailing_slash() {
        assert_eq!(
            normalize_api_root("littleskin.cn").expect("valid").as_str(),
            "https://littleskin.cn/"
        );
        assert_eq!(
            normalize_api_root("littleskin.cn/api/yggdrasil")
                .expect("valid")
                .as_str(),
            "https://littleskin.cn/api/yggdrasil"
        );
    }

    #[test]
    fn an_existing_scheme_is_kept_and_other_schemes_are_refused() {
        assert_eq!(
            normalize_api_root(" http://localhost:8080/api ")
                .expect("valid")
                .as_str(),
            "http://localhost:8080/api"
        );
        assert!(normalize_api_root("file:///tmp/api").is_err());
    }
}
