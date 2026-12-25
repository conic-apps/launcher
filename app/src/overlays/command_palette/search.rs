// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Remote searches for the command palette and their icon pass.

use futures::{StreamExt, stream};
use serde_json::Value;

use crate::overlays::content::controller::{LOADER_SLUGS, decode_icon, fetch_icon_bytes};
use crate::overlays::content::model::PendingImage;
use crate::support::json;

use super::controller::{ICON_TIMEOUT, RemoteResult, SEARCH_LIMIT, Source};
use crate::overlays::command_palette::SubtitleKind;

/// Searches Modrinth with no facets, so the hits are mods, resource packs,
/// modpacks and shaders alike — which is what the row's category subtitle is
/// for.
pub(crate) async fn search_modrinth(keyword: &str) -> Result<Vec<RemoteResult>, String> {
    let params = modrinth::SearchParameters {
        query: Some(keyword.to_string()),
        facets: None,
        index: None,
        offset: Some(0),
        limit: Some(SEARCH_LIMIT),
    };
    let response = modrinth::search_projects(&params)
        .await
        .map_err(|error| error.to_string())?;
    let hits = response
        .get("hits")
        .and_then(Value::as_array)
        .ok_or("the search response carried no hits")?;
    Ok(hits
        .iter()
        .map(|hit| {
            let project_id = json::string(hit, "project_id");
            RemoteResult {
                key: format!("modrinth-{project_id}"),
                title: first_present(hit, &["title", "slug", "project_id"]),
                author: json::string(hit, "author"),
                icon_url: json::string(hit, "icon_url"),
                loaders: strings(hit.get("display_categories")),
                subtitle_kind: modrinth_type(&json::string(hit, "project_type")),
                platform: Source::Modrinth,
                id: project_id,
            }
        })
        .collect())
}

pub(crate) async fn search_curseforge(keyword: &str) -> Result<Vec<RemoteResult>, String> {
    let params = serde_json::json!({
        "searchFilter": keyword,
        "index": 0,
        "pageSize": SEARCH_LIMIT,
    });
    let response = curseforge::search_mods(&params)
        .await
        .map_err(|error| error.to_string())?;
    let mods = response
        .get("data")
        .and_then(Value::as_array)
        .ok_or("the search response carried no data")?;
    Ok(mods
        .iter()
        .map(|entry| {
            let id = entry.get("id").and_then(Value::as_i64).unwrap_or_default();
            RemoteResult {
                key: format!("curseforge-{id}"),
                title: json::string(entry, "name"),
                author: entry
                    .get("authors")
                    .and_then(Value::as_array)
                    .and_then(|authors| authors.first())
                    .map(|author| json::string(author, "name"))
                    .unwrap_or_default(),
                icon_url: entry
                    .pointer("/logo/thumbnailUrl")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                loaders: entry
                    .get("categories")
                    .and_then(Value::as_array)
                    .map(|categories| {
                        categories
                            .iter()
                            .filter_map(|category| category.get("slug").and_then(Value::as_str))
                            .filter(|slug| LOADER_SLUGS.iter().any(|loader| loader.key() == *slug))
                            .map(ToString::to_string)
                            .collect()
                    })
                    .unwrap_or_default(),
                subtitle_kind: curseforge_type(entry.get("classId").and_then(Value::as_i64)),
                platform: Source::CurseForge,
                id: id.to_string(),
            }
        })
        .collect())
}

/// CurseForge's class ids for the project types the subtitle knows.
pub(crate) fn curseforge_type(class_id: Option<i64>) -> SubtitleKind {
    match class_id {
        Some(6) => SubtitleKind::Mod,
        Some(12) => SubtitleKind::Resourcepack,
        Some(4471) => SubtitleKind::Modpack,
        _ => SubtitleKind::None,
    }
}

/// Maps Modrinth's `project_type` string to the subtitle kind.
pub(crate) fn modrinth_type(project_type: &str) -> SubtitleKind {
    match project_type {
        "mod" => SubtitleKind::Mod,
        "modpack" => SubtitleKind::Modpack,
        "resourcepack" => SubtitleKind::Resourcepack,
        "shader" => SubtitleKind::Shader,
        _ => SubtitleKind::None,
    }
}

/// The loader slugs of a Modrinth hit's `display_categories`, the ones the
/// command palette has a tag for.
pub(crate) fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .filter(|slug| LOADER_SLUGS.iter().any(|loader| loader.key() == *slug))
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn first_present(value: &Value, names: &[&str]) -> String {
    names
        .iter()
        .filter_map(|name| value.get(name).and_then(Value::as_str))
        .find(|found| !found.is_empty())
        .unwrap_or_default()
        .to_string()
}

/// Fetches and decodes the results' icons, detached from the results themselves.
///
/// Each fetch runs with its own timeout so one dead host cannot hold the rest,
/// and only the decode moves to the blocking pool.
pub(crate) async fn fetch_icons(
    wanted: Vec<(usize, String)>,
) -> Vec<(usize, Option<PendingImage>)> {
    if wanted.is_empty() {
        return Vec::new();
    }

    let fetched = stream::iter(wanted)
        .map(|(index, url)| async move {
            let bytes = match tokio::time::timeout(ICON_TIMEOUT, fetch_icon_bytes(&url)).await {
                Ok(bytes) => bytes,
                Err(_) => {
                    log::warn!("command palette icon timed out: {url}");
                    None
                }
            };
            (index, url, bytes)
        })
        .buffer_unordered(wanted_concurrency())
        .collect::<Vec<_>>()
        .await;

    crate::support::runtime::spawn_blocking(move || {
        fetched
            .into_iter()
            .map(|(index, url, bytes)| (index, bytes.and_then(|bytes| decode_icon(&url, bytes))))
            .collect()
    })
    .await
    .unwrap_or_default()
}

fn wanted_concurrency() -> usize {
    crate::overlays::content::controller::ICON_FETCH_CONCURRENCY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curseforge_classes_follow_the_map() {
        assert_eq!(curseforge_type(Some(6)), SubtitleKind::Mod);
        assert_eq!(curseforge_type(Some(12)), SubtitleKind::Resourcepack);
        assert_eq!(curseforge_type(Some(4471)), SubtitleKind::Modpack);
        assert_eq!(curseforge_type(Some(6552)), SubtitleKind::None);
        assert_eq!(curseforge_type(None), SubtitleKind::None);
    }

    #[test]
    fn modrinth_project_types_map_to_a_subtitle() {
        assert_eq!(modrinth_type("mod"), SubtitleKind::Mod);
        assert_eq!(modrinth_type("modpack"), SubtitleKind::Modpack);
        assert_eq!(modrinth_type("shader"), SubtitleKind::Shader);
        assert_eq!(modrinth_type("plugin"), SubtitleKind::None);
    }

    #[test]
    fn loader_slugs_are_the_only_tags() {
        let categories = serde_json::json!(["fabric", "game-mechanic", "forge", "nope"]);
        assert_eq!(strings(Some(&categories)), vec!["fabric", "forge"]);
        assert!(strings(None).is_empty());
    }

    #[test]
    fn the_first_non_empty_named_field_wins() {
        let value = serde_json::json!({ "title": "", "slug": "lithium", "project_id": "abc" });
        assert_eq!(
            first_present(&value, &["title", "slug", "project_id"]),
            "lithium"
        );
        assert_eq!(first_present(&value, &["missing"]), "");
    }
}
