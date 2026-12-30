// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Resolving and downloading a project into an instance.

use std::path::{Path, PathBuf};

use serde_json::Value;

use download::progress::{DownloadSnapshot, DownloadState};
use shared::task::{TaskProgress, TaskStage};

#[cfg(test)]
use crate::overlays::content::model::LoaderKind;
use crate::overlays::content::model::{OpenDetail, Platform};
use crate::overlays::content::versions::RemoteVersion;
use crate::services::tasks::center::TaskHandle;

/// Downloads a specific user-chosen [`RemoteVersion`] into the instance.
///
/// When `replace_files` is non-empty (version switch or upgrade), the previous
/// files are removed only after the new file has finished downloading so an
/// aborted or failed transfer never leaves the user without their existing
/// installation.
pub(crate) async fn install_version(
    instance_id: &str,
    detail: &OpenDetail,
    version: &RemoteVersion,
    replace_files: Vec<PathBuf>,
    task: TaskHandle,
) -> Result<(), String> {
    task.update(TaskStage::Preparing, TaskProgress::Indeterminate);

    let folder = detail
        .kind
        .folder()
        .ok_or_else(|| "modpacks must be imported as instances".to_owned())?;
    let target_dir = storage::LOCATIONS
        .instances
        .get_instance_root(instance_id)
        .join(folder);

    let url = resolve_download_url(detail.platform, &detail.id, version).await?;
    let target_file = target_dir.join(&version.file_name);
    let task_type = match detail.platform {
        Platform::Modrinth => download::DownloadTaskType::ModrinthMod,
        Platform::CurseForge => download::DownloadTaskType::CurseforgeMod,
    };
    let download_task = make_task(
        &url,
        &target_file,
        version.file_size,
        version.checksum.clone(),
        task_type,
    );

    std::fs::create_dir_all(&target_dir).map_err(|error| error.to_string())?;
    let progress = DownloadState::default();
    let reporter = shared::ChangeReporter::new({
        let task = task.clone();
        let sink: shared::Sink<DownloadSnapshot> = std::sync::Arc::new(move |snapshot| {
            let (stage, progress) = crate::services::tasks::progress::download(&snapshot);
            task.update(stage, progress);
        });
        sink
    });
    download::progress::watch(
        &progress,
        |snapshot| reporter.report(snapshot),
        download::download(&download_task, &progress),
    )
    .await
    .map_err(|error| error.to_string())?;

    task.update(TaskStage::Finalizing, TaskProgress::Indeterminate);

    if !replace_files.is_empty() {
        let new_canonical = target_file
            .canonicalize()
            .unwrap_or_else(|_| target_file.clone());
        let stale: Vec<String> = replace_files
            .into_iter()
            .filter(|old| {
                let old_canonical = old.canonicalize().unwrap_or_else(|_| old.clone());
                old_canonical != new_canonical
            })
            .map(|old| old.to_string_lossy().to_string())
            .collect();
        if !stale.is_empty()
            && let Err(error) = content::remote::remove_content_files(instance_id, stale)
        {
            log::warn!("failed to remove replaced content files: {error}");
        }
    }

    if let Some(kind) = detail.kind.content_kind() {
        let scope = content::remote::ContentScope::new(instance_id, kind);
        content::remote::record_installed(
            &scope,
            detail.platform.api(),
            &detail.id,
            Some(version.id.as_str()),
            Some(version.short_version()),
            &download_task.file,
        )
        .await;
    }

    Ok(())
}

/// Downloads a modpack archive into a temporary directory and imports it as a
/// new instance named `pack_name` (falling back to the manifest name when
/// empty). The temporary archive is removed on completion, failure, or task
/// cancellation.
pub(crate) async fn import_modpack_version(
    detail: &OpenDetail,
    version: &RemoteVersion,
    pack_name: &str,
    config: config::Config,
    task: TaskHandle,
) -> Result<(), String> {
    task.update(TaskStage::Preparing, TaskProgress::Indeterminate);

    let url = resolve_download_url(detail.platform, &detail.id, version).await?;
    let temp_dir = storage::LOCATIONS
        .launcher
        .temp
        .join(format!("modpack-import-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&temp_dir).map_err(|error| error.to_string())?;
    let _cleanup = TempDirGuard(temp_dir.clone());

    let archive_path = temp_dir.join(sanitized_archive_name(&version.file_name, detail.platform));
    let task_type = match detail.platform {
        Platform::Modrinth => download::DownloadTaskType::ModrinthMod,
        Platform::CurseForge => download::DownloadTaskType::CurseforgeMod,
    };
    let download_task = make_task(
        &url,
        &archive_path,
        version.file_size,
        version.checksum.clone(),
        task_type,
    );

    let progress = DownloadState::default();
    let reporter = shared::ChangeReporter::new({
        let task = task.clone();
        let sink: shared::Sink<DownloadSnapshot> = std::sync::Arc::new(move |snapshot| {
            let (stage, progress) = crate::services::tasks::progress::download(&snapshot);
            task.update(stage, progress);
        });
        sink
    });
    download::progress::watch(
        &progress,
        |snapshot| reporter.report(snapshot),
        download::download_concurrent(vec![download_task], &progress, config.download.clone()),
    )
    .await
    .map_err(|error| error.to_string())?;

    task.update(TaskStage::Preparing, TaskProgress::Indeterminate);
    let inspect_path = archive_path.clone();
    let source =
        crate::support::runtime::spawn_blocking(move || instance_import::inspect(&inspect_path))
            .await
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;

    let plan = instance_import::resolve(source)
        .await
        .map_err(|error| error.to_string())?;

    let on_created: shared::Sink<String> = std::sync::Arc::new(|id| {
        log::info!("created instance '{id}' from modpack");
    });
    crate::services::instance_import::import(plan, pack_name, config, task.clone(), on_created)
        .await
        .map_err(|error| error.to_string())?;

    task.update(TaskStage::Finalizing, TaskProgress::Indeterminate);
    Ok(())
}

/// Removes a temporary modpack download directory when dropped, including on
/// task cancellation or early error return.
struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            log::warn!(
                "failed to remove temporary modpack directory {}: {error}",
                self.0.display()
            );
        }
    }
}

fn sanitized_archive_name(raw: &str, platform: Platform) -> String {
    let candidate = raw
        .rsplit(['/', '\\'])
        .next()
        .map(str::trim)
        .filter(|name| !name.is_empty() && *name != "." && *name != "..");
    match candidate {
        Some(name) => name.to_owned(),
        None => match platform {
            Platform::Modrinth => "modpack.mrpack".to_owned(),
            Platform::CurseForge => "modpack.zip".to_owned(),
        },
    }
}

async fn resolve_download_url(
    platform: Platform,
    project_id: &str,
    version: &RemoteVersion,
) -> Result<String, String> {
    if let Some(url) = version.download_url.as_deref()
        && !url.is_empty()
    {
        return Ok(url.to_owned());
    }
    match platform {
        Platform::Modrinth => Err("no download url".to_owned()),
        Platform::CurseForge => {
            let mod_id: i64 = project_id
                .parse()
                .map_err(|_| "not a CurseForge mod id".to_owned())?;
            let file_id: i64 = version
                .id
                .parse()
                .map_err(|_| "not a CurseForge file id".to_owned())?;
            curseforge::get_mod_file_download_url(mod_id, file_id)
                .await
                .map_err(|error| error.to_string())?
                .get("data")
                .and_then(Value::as_str)
                .filter(|url| !url.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| "no download url".to_owned())
        }
    }
}

pub(crate) fn make_task(
    url: &str,
    file: &Path,
    size_bytes: Option<u64>,
    sha: Option<String>,
    task_type: download::DownloadTaskType,
) -> download::DownloadTask {
    download::DownloadTask {
        url: url.to_string(),
        file: file.to_path_buf(),
        size_bytes,
        // A Modrinth file carries a SHA-512 and a CurseForge one a SHA-1; the
        // two lengths tell them apart.
        checksum: match sha {
            Some(sha) if sha.len() == 40 => download::Checksum::Sha1(sha),
            Some(sha) => download::Checksum::Sha512(sha),
            None => download::Checksum::None,
        },
        task_type,
    }
}

#[cfg(test)]
fn compatible_loader_keys<'a>(loader: Option<&'a str>, minecraft: Option<&str>) -> Vec<&'a str> {
    let Some(loader) = loader else {
        return Vec::new();
    };
    match LoaderKind::from_key(&loader.to_ascii_lowercase()) {
        Some(kind) => kind
            .compatible_loaders(minecraft)
            .iter()
            .map(|compat| compat.key())
            .collect(),
        None => vec![loader],
    }
}

/// The first version that has a file and matches the instance's loader (or a
/// compatible fallback loader) and Minecraft version, falling back to the first
/// that has a file at all. An empty loader/version list on the version means
/// "no constraint".
#[cfg(test)]
pub(crate) fn pick_modrinth_version<'a>(
    versions: &'a [Value],
    minecraft: Option<&str>,
    loader: Option<&str>,
) -> Option<&'a Value> {
    let has_file = |version: &Value| {
        version
            .get("files")
            .and_then(Value::as_array)
            .is_some_and(|files| !files.is_empty())
    };
    let list_ok = |version: &Value, key: &str, wanted: Option<&str>| match wanted {
        None => true,
        Some(wanted) => match version.get(key).and_then(Value::as_array) {
            Some(list) if !list.is_empty() => list.iter().any(|item| {
                item.as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(wanted))
            }),
            _ => true,
        },
    };
    let compatible = compatible_loader_keys(loader, minecraft);
    if compatible.is_empty() {
        return versions
            .iter()
            .find(|version| has_file(version) && list_ok(version, "game_versions", minecraft))
            .or_else(|| versions.iter().find(|version| has_file(version)));
    }
    for wanted_loader in compatible {
        if let Some(found) = versions.iter().find(|version| {
            has_file(version)
                && list_ok(version, "game_versions", minecraft)
                && list_ok(version, "loaders", Some(wanted_loader))
        }) {
            return Some(found);
        }
    }
    versions.iter().find(|version| has_file(version))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{TempDirGuard, pick_modrinth_version, sanitized_archive_name};
    use crate::overlays::content::model::Platform;

    #[test]
    fn sanitized_archive_name_strips_paths_and_falls_back() {
        assert_eq!(
            sanitized_archive_name("pack-1.0.mrpack", Platform::Modrinth),
            "pack-1.0.mrpack"
        );
        assert_eq!(
            sanitized_archive_name("../../evil/pack.zip", Platform::CurseForge),
            "pack.zip"
        );
        assert_eq!(
            sanitized_archive_name("a\\b\\pack.mrpack", Platform::Modrinth),
            "pack.mrpack"
        );
        assert_eq!(
            sanitized_archive_name("..", Platform::CurseForge),
            "modpack.zip"
        );
        assert_eq!(
            sanitized_archive_name("", Platform::Modrinth),
            "modpack.mrpack"
        );
    }

    #[test]
    fn temp_dir_guard_removes_scratch_directory_on_drop() {
        let dir =
            std::env::temp_dir().join(format!("conic-modpack-guard-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        std::fs::write(dir.join("pack.mrpack"), b"data").expect("write dummy archive");

        {
            let _guard = TempDirGuard(dir.clone());
            assert!(dir.exists());
        }

        assert!(!dir.exists());
    }

    #[test]
    fn pick_modrinth_version_falls_back_to_compatible_loader_and_prefers_native() {
        let fabric_only = json!({
            "id": "fabric-v1",
            "game_versions": ["1.21.1"],
            "loaders": ["fabric"],
            "files": [{ "url": "https://example.invalid/f.jar", "filename": "f.jar" }]
        });
        let quilt_native = json!({
            "id": "quilt-v1",
            "game_versions": ["1.21.1"],
            "loaders": ["quilt"],
            "files": [{ "url": "https://example.invalid/q.jar", "filename": "q.jar" }]
        });

        let picked_fallback = pick_modrinth_version(
            std::slice::from_ref(&fabric_only),
            Some("1.21.1"),
            Some("quilt"),
        );
        assert_eq!(
            picked_fallback
                .and_then(|v| v.get("id"))
                .and_then(|v| v.as_str()),
            Some("fabric-v1")
        );

        let versions = [fabric_only, quilt_native];
        let picked_native = pick_modrinth_version(&versions, Some("1.21.1"), Some("quilt"));
        assert_eq!(
            picked_native
                .and_then(|v| v.get("id"))
                .and_then(|v| v.as_str()),
            Some("quilt-v1")
        );
    }
}
