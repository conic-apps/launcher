// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Fetching, normalizing, filtering and comparing remote project versions from
//! Modrinth and CurseForge.

use std::collections::HashSet;

use content::remote::InstalledFile;
use serde_json::{Value, json};

use crate::overlays::content::model::{LoaderKind, Platform, RemoteKind};

/// The release stability channel of a remote project version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReleaseChannel {
    Release,
    Beta,
    Alpha,
}

impl ReleaseChannel {
    fn from_modrinth(kind: &str) -> Self {
        match kind.to_ascii_lowercase().as_str() {
            "beta" => Self::Beta,
            "alpha" => Self::Alpha,
            _ => Self::Release,
        }
    }

    fn from_curseforge(kind: i64) -> Self {
        match kind {
            2 => Self::Beta,
            3 => Self::Alpha,
            _ => Self::Release,
        }
    }

    /// Whether `self` is at least as stable as `baseline`.
    fn at_least_as_stable_as(self, baseline: Self) -> bool {
        self <= baseline
    }
}

/// The current instance's Minecraft version and mod loader, used to tag
/// compatible versions and detect upgrades.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuntimeConstraint {
    pub instance_name: String,
    pub minecraft: Option<String>,
    pub loader: Option<String>,
}

impl RuntimeConstraint {
    /// Whether this constraint specifies any Minecraft version or loader filter.
    pub fn has_filter(&self, kind: RemoteKind) -> bool {
        if kind == RemoteKind::Packs {
            return false;
        }
        self.minecraft.is_some() || (kind.has_loaders() && self.loader.is_some())
    }
}

/// One downloadable version of a remote project, normalized across Modrinth and
/// CurseForge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteVersion {
    /// Platform-native version or file id.
    pub id: String,
    /// Human-readable release title.
    pub name: String,
    /// Short version number (or display name on CurseForge).
    pub version_number: String,
    pub channel: ReleaseChannel,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    /// Direct download URL; may be `None` on CurseForge until resolved.
    pub download_url: Option<String>,
    pub file_name: String,
    pub file_size: Option<u64>,
    pub checksum: Option<String>,
    /// Raw ISO-8601 timestamp for deterministic newest-first ordering.
    pub published_at: String,
    /// Short `YYYY-MM-DD` date for display.
    pub published_date: String,
    pub downloads: Option<u64>,
    /// Whether this version matches the current instance's runtime constraints.
    pub compatible: bool,
}

impl RemoteVersion {
    /// Whether this version matches the given instance runtime for `kind`.
    pub fn matches_runtime(&self, kind: RemoteKind, runtime: &RuntimeConstraint) -> bool {
        if kind == RemoteKind::Packs {
            return true;
        }
        let mc_ok = match runtime.minecraft.as_deref() {
            Some(mc) if !self.game_versions.is_empty() => {
                self.game_versions.iter().any(|v| v == mc)
            }
            _ => true,
        };
        let loader_ok = if kind.has_loaders() {
            match runtime.loader.as_deref() {
                Some(loader) if !self.loaders.is_empty() => {
                    let mc = runtime.minecraft.as_deref();
                    match LoaderKind::from_key(&loader.to_ascii_lowercase()) {
                        Some(loader_kind) => {
                            loader_kind.compatible_loaders(mc).iter().any(|compat| {
                                self.loaders
                                    .iter()
                                    .any(|l| l.eq_ignore_ascii_case(compat.key()))
                            })
                        }
                        None => self.loaders.iter().any(|l| l.eq_ignore_ascii_case(loader)),
                    }
                }
                _ => true,
            }
        } else {
            true
        };
        mc_ok && loader_ok
    }

    /// Returns the display title, preferring the version name unless it is
    /// empty.
    pub fn display_title(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.version_number
        } else {
            &self.name
        }
    }

    /// Returns a compact version badge label (`version_number`, or `name` if
    /// empty).
    pub fn short_version(&self) -> &str {
        if self.version_number.trim().is_empty() {
            &self.name
        } else {
            &self.version_number
        }
    }
}

/// Fetches all available versions for a project, tagged with compatibility
/// against `runtime` and sorted newest-first.
pub async fn fetch_versions(
    platform: Platform,
    kind: RemoteKind,
    project_id: &str,
    runtime: &RuntimeConstraint,
) -> Result<Vec<RemoteVersion>, String> {
    let mut versions = match platform {
        Platform::Modrinth => fetch_modrinth_versions(project_id, kind, runtime).await?,
        Platform::CurseForge => fetch_curseforge_versions(project_id, kind, runtime).await?,
    };
    versions.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    Ok(versions)
}

async fn fetch_modrinth_versions(
    project_id: &str,
    kind: RemoteKind,
    runtime: &RuntimeConstraint,
) -> Result<Vec<RemoteVersion>, String> {
    let params = modrinth::ListProjectVersionsParams {
        loaders: None,
        game_versions: None,
        featured: None,
        include_changelog: Some("false".to_owned()),
    };
    let response = modrinth::list_project_versions(project_id, &params)
        .await
        .map_err(|error| error.to_string())?;
    let items = response.as_array().cloned().unwrap_or_default();
    Ok(parse_modrinth_versions(&items, kind, runtime))
}

async fn fetch_curseforge_versions(
    project_id: &str,
    kind: RemoteKind,
    runtime: &RuntimeConstraint,
) -> Result<Vec<RemoteVersion>, String> {
    let mod_id: i64 = project_id
        .parse()
        .map_err(|_| "not a CurseForge mod id".to_owned())?;

    let all_response = curseforge::get_mod_files(mod_id, &json!({ "pageSize": 50 }))
        .await
        .map_err(|error| error.to_string())?;
    let mut raw_files = all_response
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // CurseForge returns at most 50 files per page; when the project has more
    // files and the instance has a runtime filter, also fetch the filtered page
    // so compatible versions for older Minecraft releases are not missed.
    let total_count = all_response
        .pointer("/pagination/totalCount")
        .and_then(Value::as_u64)
        .unwrap_or(raw_files.len() as u64);
    if runtime.has_filter(kind) && total_count > raw_files.len() as u64 {
        let loader_types: Vec<Option<i64>> = if kind.has_loaders() {
            match runtime
                .loader
                .as_deref()
                .map(str::to_ascii_lowercase)
                .as_deref()
                .and_then(LoaderKind::from_key)
            {
                Some(loader_kind) => {
                    let types: Vec<i64> = loader_kind
                        .compatible_loaders(runtime.minecraft.as_deref())
                        .iter()
                        .filter_map(|compat| compat.curseforge_type())
                        .collect();
                    if types.is_empty() {
                        vec![None]
                    } else {
                        types.into_iter().map(Some).collect()
                    }
                }
                None => vec![None],
            }
        } else {
            vec![None]
        };

        let mut seen: HashSet<i64> = raw_files
            .iter()
            .filter_map(|item| item.get("id").and_then(Value::as_i64))
            .collect();

        for loader_type in loader_types {
            let mut params = json!({ "pageSize": 50 });
            if let Some(object) = params.as_object_mut() {
                if let Some(mc) = &runtime.minecraft {
                    object.insert("gameVersion".into(), json!(mc));
                }
                if let Some(loader) = loader_type {
                    object.insert("modLoaderType".into(), json!(loader));
                }
            }
            if let Ok(filtered) = curseforge::get_mod_files(mod_id, &params).await
                && let Some(extra) = filtered.get("data").and_then(Value::as_array)
            {
                for item in extra {
                    if let Some(id) = item.get("id").and_then(Value::as_i64)
                        && seen.insert(id)
                    {
                        raw_files.push(item.clone());
                    }
                }
            }
        }
    }

    Ok(parse_curseforge_files(&raw_files, kind, runtime))
}

pub(crate) fn parse_modrinth_versions(
    items: &[Value],
    kind: RemoteKind,
    runtime: &RuntimeConstraint,
) -> Vec<RemoteVersion> {
    let mut versions = Vec::with_capacity(items.len());
    for item in items {
        let Some(id) = item.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(file) = item
            .get("files")
            .and_then(Value::as_array)
            .and_then(|files| {
                files
                    .iter()
                    .find(|file| file.get("primary").and_then(Value::as_bool) == Some(true))
                    .or_else(|| files.first())
            })
        else {
            continue;
        };
        let Some(file_name) = file.get("filename").and_then(Value::as_str) else {
            continue;
        };
        let download_url = file
            .get("url")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .map(str::to_owned);
        let version_number = item
            .get("version_number")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(&version_number)
            .to_owned();
        let channel = ReleaseChannel::from_modrinth(
            item.get("version_type")
                .and_then(Value::as_str)
                .unwrap_or("release"),
        );
        let game_versions = string_array(item.get("game_versions"));
        let loaders = string_array(item.get("loaders"))
            .into_iter()
            .map(|loader| loader.to_ascii_lowercase())
            .collect();
        let published_at = item
            .get("date_published")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let published_date = short_iso_date(&published_at);

        let mut version = RemoteVersion {
            id: id.to_owned(),
            name,
            version_number,
            channel,
            game_versions,
            loaders,
            download_url,
            file_name: file_name.to_owned(),
            file_size: file.get("size").and_then(Value::as_u64),
            checksum: file
                .pointer("/hashes/sha512")
                .and_then(Value::as_str)
                .map(str::to_owned),
            published_at,
            published_date,
            downloads: item.get("downloads").and_then(Value::as_u64),
            compatible: true,
        };
        version.compatible = version.matches_runtime(kind, runtime);
        versions.push(version);
    }
    versions
}

pub(crate) fn parse_curseforge_files(
    items: &[Value],
    kind: RemoteKind,
    runtime: &RuntimeConstraint,
) -> Vec<RemoteVersion> {
    let mut versions = Vec::with_capacity(items.len());
    for item in items {
        if item.get("isAvailable").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let Some(id) = item.get("id").and_then(Value::as_i64) else {
            continue;
        };
        let Some(file_name) = item.get("fileName").and_then(Value::as_str) else {
            continue;
        };
        let display_name = item
            .get("displayName")
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(file_name)
            .to_owned();
        let channel = ReleaseChannel::from_curseforge(
            item.get("releaseType").and_then(Value::as_i64).unwrap_or(1),
        );
        let (game_versions, loaders) =
            split_curseforge_tags(&string_array(item.get("gameVersions")));
        let download_url = item
            .get("downloadUrl")
            .and_then(Value::as_str)
            .filter(|url| !url.is_empty())
            .map(str::to_owned);
        let checksum = item
            .get("hashes")
            .and_then(Value::as_array)
            .and_then(|hashes| {
                hashes
                    .iter()
                    .find(|hash| hash.get("algo").and_then(Value::as_i64) == Some(1))
            })
            .and_then(|hash| hash.get("value").and_then(Value::as_str))
            .map(str::to_owned);
        let published_at = item
            .get("fileDate")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let published_date = short_iso_date(&published_at);

        let mut version = RemoteVersion {
            id: id.to_string(),
            name: display_name.clone(),
            version_number: display_name,
            channel,
            game_versions,
            loaders,
            download_url,
            file_name: file_name.to_owned(),
            file_size: item.get("fileLength").and_then(Value::as_u64),
            checksum,
            published_at,
            published_date,
            downloads: item.get("downloadCount").and_then(Value::as_u64),
            compatible: true,
        };
        version.compatible = version.matches_runtime(kind, runtime);
        versions.push(version);
    }
    versions
}

/// Identifies which version in `versions` corresponds to one of the locally
/// installed files, preferring exact platform version id matches.
pub fn match_installed_version<'a>(
    versions: &'a [RemoteVersion],
    installed_files: &[InstalledFile],
) -> Option<&'a RemoteVersion> {
    for installed in installed_files {
        if let Some(version_id) = installed.version_id.as_deref()
            && let Some(found) = versions.iter().find(|v| v.id == version_id)
        {
            return Some(found);
        }
    }
    for installed in installed_files {
        if let Some(version_number) = installed.version.as_deref()
            && let Some(found) = versions.iter().find(|v| v.version_number == version_number)
        {
            return Some(found);
        }
    }
    for installed in installed_files {
        let base_name = installed
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| {
                name.strip_suffix(".disabled")
                    .or_else(|| name.strip_suffix(".disable"))
                    .unwrap_or(name)
            });
        if let Some(base_name) = base_name
            && let Some(found) = versions.iter().find(|v| v.file_name == base_name)
        {
            return Some(found);
        }
    }
    None
}

/// Finds the newest compatible upgrade target for an installed project, if a
/// newer version than the currently installed one exists.
///
/// Assumes `versions` is sorted newest-first by `published_at`.
pub fn find_upgrade<'a>(
    versions: &'a [RemoteVersion],
    installed_files: &[InstalledFile],
) -> Option<&'a RemoteVersion> {
    if installed_files.is_empty() {
        return None;
    }

    let current = match_installed_version(versions, installed_files);
    let baseline_channel = current.map_or(ReleaseChannel::Release, |v| v.channel);

    // Prefer a compatible version at least as stable as the installed channel;
    // if none exist at that stability level, fall back to any compatible build.
    let candidate = versions
        .iter()
        .find(|v| v.compatible && v.channel.at_least_as_stable_as(baseline_channel))
        .or_else(|| versions.iter().find(|v| v.compatible))?;

    if let Some(current) = current {
        if candidate.id == current.id {
            return None;
        }
        if !candidate.published_at.is_empty()
            && !current.published_at.is_empty()
            && candidate.published_at <= current.published_at
        {
            return None;
        }
    } else if installed_files.iter().any(|file| {
        file.version_id.as_deref() == Some(candidate.id.as_str())
            || file.version.as_deref() == Some(candidate.version_number.as_str())
    }) {
        return None;
    }

    Some(candidate)
}

/// Finds the recommended version to pre-select in the picker when nothing is
/// installed yet: newest compatible Release, then newest compatible build, then
/// newest overall.
pub fn recommended_version(versions: &[RemoteVersion]) -> Option<&RemoteVersion> {
    versions
        .iter()
        .find(|v| v.compatible && v.channel == ReleaseChannel::Release)
        .or_else(|| versions.iter().find(|v| v.compatible))
        .or_else(|| versions.first())
}

/// Formats a compact download count (e.g. `1.2M`, `45.3K`, `820`).
pub fn compact_downloads(count: u64) -> String {
    if count >= 1_000_000 {
        format!("{:.1}M", count as f64 / 1_000_000.0)
    } else if count >= 1_000 {
        format!("{:.1}K", count as f64 / 1_000.0)
    } else {
        count.to_string()
    }
}

fn string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn short_iso_date(timestamp: &str) -> String {
    timestamp.get(..10).unwrap_or(timestamp).to_owned()
}

/// CurseForge mixes loader names (`"Fabric"`, `"NeoForge"`, ...) and
/// environment labels (`"Client"`, `"Server"`) into `gameVersions`.
fn split_curseforge_tags(tags: &[String]) -> (Vec<String>, Vec<String>) {
    let mut game_versions = Vec::new();
    let mut loaders = Vec::new();
    for tag in tags {
        let lower = tag.to_ascii_lowercase();
        match lower.as_str() {
            "fabric" | "forge" | "neoforge" | "quilt" | "liteloader" => {
                if !loaders.iter().any(|existing| existing == &lower) {
                    loaders.push(lower);
                }
            }
            "client" | "server" => {}
            _ => game_versions.push(tag.clone()),
        }
    }
    (game_versions, loaders)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use content::remote::InstalledFile;
    use serde_json::json;

    use super::*;

    fn runtime(mc: Option<&str>, loader: Option<&str>) -> RuntimeConstraint {
        RuntimeConstraint {
            instance_name: "Test".into(),
            minecraft: mc.map(str::to_owned),
            loader: loader.map(str::to_owned),
        }
    }

    #[test]
    fn modrinth_versions_parse_and_tag_compatibility() {
        let items = vec![
            json!({
                "id": "v2",
                "name": "Sodium 0.6.5",
                "version_number": "mc1.21.1-0.6.5-fabric",
                "version_type": "release",
                "date_published": "2025-02-14T10:00:00Z",
                "downloads": 54000,
                "game_versions": ["1.21.1"],
                "loaders": ["fabric"],
                "files": [{
                    "url": "https://example.invalid/sodium-0.6.5.jar",
                    "filename": "sodium-fabric-0.6.5.jar",
                    "primary": true,
                    "size": 1024000,
                    "hashes": { "sha512": "abc" }
                }]
            }),
            json!({
                "id": "v1",
                "name": "Sodium 0.6.4 Forge",
                "version_number": "mc1.20.1-0.6.4-forge",
                "version_type": "beta",
                "date_published": "2025-01-01T10:00:00Z",
                "downloads": 1200,
                "game_versions": ["1.20.1"],
                "loaders": ["forge"],
                "files": [{
                    "url": "https://example.invalid/sodium-0.6.4.jar",
                    "filename": "sodium-forge-0.6.4.jar",
                    "primary": true,
                    "size": 900000
                }]
            }),
        ];

        let parsed = parse_modrinth_versions(
            &items,
            RemoteKind::Mods,
            &runtime(Some("1.21.1"), Some("fabric")),
        );
        assert_eq!(parsed.len(), 2);
        assert!(parsed[0].compatible);
        assert_eq!(parsed[0].channel, ReleaseChannel::Release);
        assert_eq!(parsed[0].published_date, "2025-02-14");
        assert!(!parsed[1].compatible);
        assert_eq!(parsed[1].channel, ReleaseChannel::Beta);
    }

    #[test]
    fn curseforge_splits_loaders_and_ignores_environment_tags() {
        let items = vec![json!({
            "id": 999,
            "displayName": "Mod 2.0",
            "fileName": "mod-2.0.jar",
            "releaseType": 2,
            "fileDate": "2025-03-01T00:00:00Z",
            "fileLength": 2048,
            "downloadCount": 420,
            "isAvailable": true,
            "downloadUrl": "https://example.invalid/mod-2.0.jar",
            "gameVersions": ["1.21.1", "NeoForge", "Client"],
            "hashes": [{ "algo": 1, "value": "deadbeef" }]
        })];

        let parsed = parse_curseforge_files(
            &items,
            RemoteKind::Mods,
            &runtime(Some("1.21.1"), Some("neoforge")),
        );
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].game_versions, vec!["1.21.1"]);
        assert_eq!(parsed[0].loaders, vec!["neoforge"]);
        assert!(parsed[0].compatible);
        assert_eq!(parsed[0].checksum.as_deref(), Some("deadbeef"));
    }

    #[test]
    fn upgrade_detection_picks_newer_compatible_release_and_skips_current() {
        let versions = vec![
            RemoteVersion {
                id: "v3-beta".into(),
                name: "0.7.0-beta".into(),
                version_number: "0.7.0-beta".into(),
                channel: ReleaseChannel::Beta,
                game_versions: vec!["1.21.1".into()],
                loaders: vec!["fabric".into()],
                download_url: None,
                file_name: "mod-0.7.0-beta.jar".into(),
                file_size: None,
                checksum: None,
                published_at: "2025-03-01T00:00:00Z".into(),
                published_date: "2025-03-01".into(),
                downloads: None,
                compatible: true,
            },
            RemoteVersion {
                id: "v2".into(),
                name: "0.6.5".into(),
                version_number: "0.6.5".into(),
                channel: ReleaseChannel::Release,
                game_versions: vec!["1.21.1".into()],
                loaders: vec!["fabric".into()],
                download_url: None,
                file_name: "mod-0.6.5.jar".into(),
                file_size: None,
                checksum: None,
                published_at: "2025-02-01T00:00:00Z".into(),
                published_date: "2025-02-01".into(),
                downloads: None,
                compatible: true,
            },
            RemoteVersion {
                id: "v1".into(),
                name: "0.6.0".into(),
                version_number: "0.6.0".into(),
                channel: ReleaseChannel::Release,
                game_versions: vec!["1.21.1".into()],
                loaders: vec!["fabric".into()],
                download_url: None,
                file_name: "mod-0.6.0.jar".into(),
                file_size: None,
                checksum: None,
                published_at: "2025-01-01T00:00:00Z".into(),
                published_date: "2025-01-01".into(),
                downloads: None,
                compatible: true,
            },
        ];

        // On stable v1: upgrades to stable v2 (not beta v3).
        let on_v1 = vec![InstalledFile {
            path: PathBuf::from("/mods/mod-0.6.0.jar"),
            version: Some("0.6.0".into()),
            version_id: Some("v1".into()),
            disabled: false,
        }];
        assert_eq!(
            find_upgrade(&versions, &on_v1).map(|v| v.id.as_str()),
            Some("v2")
        );

        // Already on stable v2: no stable upgrade needed.
        let on_v2 = vec![InstalledFile {
            path: PathBuf::from("/mods/mod-0.6.5.jar"),
            version: Some("0.6.5".into()),
            version_id: Some("v2".into()),
            disabled: false,
        }];
        assert!(find_upgrade(&versions, &on_v2).is_none());
    }

    #[test]
    fn quilt_is_compatible_with_fabric_mods_but_not_vice_versa() {
        let fabric_mod = RemoteVersion {
            id: "v1".into(),
            name: "1.0.0".into(),
            version_number: "1.0.0".into(),
            channel: ReleaseChannel::Release,
            game_versions: vec!["1.21.1".into()],
            loaders: vec!["fabric".into()],
            download_url: None,
            file_name: "mod-fabric.jar".into(),
            file_size: None,
            checksum: None,
            published_at: "2025-01-01T00:00:00Z".into(),
            published_date: "2025-01-01".into(),
            downloads: None,
            compatible: true,
        };
        let quilt_mod = RemoteVersion {
            id: "v2".into(),
            loaders: vec!["quilt".into()],
            file_name: "mod-quilt.jar".into(),
            ..fabric_mod.clone()
        };

        let quilt_runtime = runtime(Some("1.21.1"), Some("quilt"));
        assert!(fabric_mod.matches_runtime(RemoteKind::Mods, &quilt_runtime));
        assert!(quilt_mod.matches_runtime(RemoteKind::Mods, &quilt_runtime));

        let fabric_runtime = runtime(Some("1.21.1"), Some("fabric"));
        assert!(fabric_mod.matches_runtime(RemoteKind::Mods, &fabric_runtime));
        assert!(!quilt_mod.matches_runtime(RemoteKind::Mods, &fabric_runtime));
    }

    #[test]
    fn neoforge_is_compatible_with_forge_only_on_1_20_1() {
        let forge_1201 = RemoteVersion {
            id: "v1".into(),
            name: "1.0.0".into(),
            version_number: "1.0.0".into(),
            channel: ReleaseChannel::Release,
            game_versions: vec!["1.20.1".into()],
            loaders: vec!["forge".into()],
            download_url: None,
            file_name: "mod-forge-1.20.1.jar".into(),
            file_size: None,
            checksum: None,
            published_at: "2025-01-01T00:00:00Z".into(),
            published_date: "2025-01-01".into(),
            downloads: None,
            compatible: true,
        };
        let forge_1211 = RemoteVersion {
            game_versions: vec!["1.21.1".into()],
            ..forge_1201.clone()
        };
        let neoforge_1201 = RemoteVersion {
            loaders: vec!["neoforge".into()],
            ..forge_1201.clone()
        };

        assert!(
            forge_1201
                .matches_runtime(RemoteKind::Mods, &runtime(Some("1.20.1"), Some("neoforge")))
        );
        assert!(
            !forge_1211
                .matches_runtime(RemoteKind::Mods, &runtime(Some("1.21.1"), Some("neoforge")))
        );
        assert!(
            !neoforge_1201
                .matches_runtime(RemoteKind::Mods, &runtime(Some("1.20.1"), Some("forge")))
        );
    }
}
