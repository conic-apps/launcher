// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Java runtime installation: Mojang's official runtimes on mainstream
//! platforms, plus the `api.conicmc.app/meta/v1/java` multi-source manifest on
//! Linux ARM (`aarch64` / `arm32`), where Mojang publishes no builds.

use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

#[cfg(not(windows))]
use std::os::unix::fs::PermissionsExt;

use log::{info, warn};
use serde::{Deserialize, Serialize};

use download::{Checksum, DownloadConfig, progress::DownloadState};
use instance::Instance;
use platform::{OsArch, OsFamily, PLATFORM_INFO};
use shared::HTTP_CLIENT;
use storage::LOCATIONS;
use version::resolve_version;

use download::{DownloadTask, DownloadTaskType};

use crate::error::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Availability {
    group: usize,
    progress: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ManifestDownloadInfo {
    sha1: String,
    size: u64,
    url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Version {
    name: String,
    released: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MojangJavaVersionList {
    gamecore: HashMap<String, Vec<JavaRuntimeInfo>>,
    linux: HashMap<String, Vec<JavaRuntimeInfo>>,
    #[serde(rename = "linux-i386")]
    linux_i386: HashMap<String, Vec<JavaRuntimeInfo>>,
    #[serde(rename = "mac-os")]
    mac_os: HashMap<String, Vec<JavaRuntimeInfo>>,
    #[serde(rename = "mac-os-arm64")]
    mac_os_arm64: HashMap<String, Vec<JavaRuntimeInfo>>,
    #[serde(rename = "windows-arm64")]
    windows_arm64: HashMap<String, Vec<JavaRuntimeInfo>>,
    #[serde(rename = "windows-x64")]
    windows_x64: HashMap<String, Vec<JavaRuntimeInfo>>,
    #[serde(rename = "windows-x86")]
    windows_x86: HashMap<String, Vec<JavaRuntimeInfo>>,
}

impl MojangJavaVersionList {
    pub async fn new() -> Result<Self> {
        Ok(HTTP_CLIENT.get("https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json").send().await?.json().await?)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JavaFileRaw {
    sha1: String,
    size: u64,
    url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JavaFileLZMA {
    sha1: String,
    size: u64,
    url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JavaFileDownloads {
    lzma: Option<JavaFileLZMA>,
    raw: JavaFileRaw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
enum JavaFileInfo {
    #[serde(rename = "file")]
    File {
        downloads: JavaFileDownloads,
        executable: bool,
    },
    #[serde(rename = "directory")]
    Directory,
    #[serde(rename = "link")]
    Link { target: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    files: HashMap<String, JavaFileInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaRuntimeInfo {
    availability: Availability,
    manifest: ManifestDownloadInfo,
    version: Version,
}

pub async fn install(
    runtime: &JavaRuntimeInfo,
    install_directory: &Path,
    progress: &DownloadState,
    config: DownloadConfig,
) -> Result<()> {
    let manifest = HTTP_CLIENT
        .get(&runtime.manifest.url)
        .send()
        .await?
        .json::<Manifest>()
        .await?;
    let downloads = generate_downloads(install_directory, &manifest.files);
    download::download_concurrent(downloads, progress, config).await?;
    info!("Creating links and setting permissions");
    #[cfg(not(windows))]
    for (path, file_info) in manifest.files {
        if let JavaFileInfo::Link { target } = file_info {
            let path = install_directory.join(path);
            if let Some(parent) = path.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            let _ = tokio::fs::remove_file(&path).await;
            #[cfg(unix)]
            tokio::fs::symlink(target, path).await?;
            #[cfg(windows)]
            tokio::fs::windows::symlink_file(target, path).await?;
            continue;
        }
        if let JavaFileInfo::File {
            executable: true, ..
        } = &file_info
        {
            let path = install_directory.join(path);
            let mut perm = tokio::fs::metadata(&path).await?.permissions();
            perm.set_mode(0o755);
            tokio::fs::set_permissions(path, perm).await?;
            continue;
        }
    }
    Ok(())
}

pub async fn group_install(
    install_directory: &Path,
    java_runtimes: HashMap<String, Vec<JavaRuntimeInfo>>,
    progress: &DownloadState,
    config: DownloadConfig,
) -> Result<()> {
    for (name, runtime_info) in java_runtimes {
        info!("Installing Java: {name}");
        if let Some(runtime_info) = runtime_info.first() {
            install(
                runtime_info,
                &install_directory.join(name),
                progress,
                config.clone(),
            )
            .await?;
        }
    }
    Ok(())
}

/// Warns with the platform and architecture: the bare
/// `NoSupportedJavaRuntime` variant names nothing on its own.
fn no_runtime_for() -> Error {
    log::warn!(
        "Mojang publishes no Java runtime for {:?}/{:?}",
        PLATFORM_INFO.os_family,
        PLATFORM_INFO.arch
    );
    Error::NoSupportedJavaRuntime
}

pub async fn install_for_instance(
    instance: &Instance,
    progress: &DownloadState,
    config: DownloadConfig,
) -> Result<()> {
    let minecraft_location = LOCATIONS.minecraft.clone();
    let version_json_path = minecraft_location.get_version_json(&instance.config.runtime.minecraft);
    let unresolved_version = serde_json::from_str::<version::Version>(
        &tokio::fs::read_to_string(version_json_path).await?,
    )?;
    let resolved_version = resolve_version(&unresolved_version, &minecraft_location, &[])?;
    let java_version_list = MojangJavaVersionList::new().await?;

    // Record the component and platform group: the arm64 -> x64 fallback below
    // can pick a different runtime, so which one was installed is not implied.
    log::info!(
        "Installing Mojang's Java runtime for component {} on {:?}/{:?}",
        resolved_version.java_version.component,
        PLATFORM_INFO.os_family,
        PLATFORM_INFO.arch
    );
    let java_runtime_info = match PLATFORM_INFO.os_family {
        OsFamily::Windows => match PLATFORM_INFO.arch {
            OsArch::X64 => java_version_list
                .windows_x64
                .get(&resolved_version.java_version.component)
                .ok_or(Error::NoSupportedJavaRuntime)?
                .first()
                .ok_or(Error::NoSupportedJavaRuntime)?,
            OsArch::X86 => java_version_list
                .windows_x86
                .get(&resolved_version.java_version.component)
                .ok_or(Error::NoSupportedJavaRuntime)?
                .first()
                .ok_or(Error::NoSupportedJavaRuntime)?,
            OsArch::Aarch64 => java_version_list
                .windows_arm64
                .get(&resolved_version.java_version.component)
                .ok_or(Error::NoSupportedJavaRuntime)?
                .first()
                .unwrap_or(
                    java_version_list
                        .windows_x64
                        .get(&resolved_version.java_version.component)
                        .ok_or(Error::NoSupportedJavaRuntime)?
                        .first()
                        .ok_or(Error::NoSupportedJavaRuntime)?,
                ),
            _ => return Err(no_runtime_for()),
        },
        OsFamily::Linux => match PLATFORM_INFO.arch {
            OsArch::X64 => java_version_list
                .linux
                .get(&resolved_version.java_version.component)
                .ok_or(Error::NoSupportedJavaRuntime)?
                .first()
                .ok_or(Error::NoSupportedJavaRuntime)?,
            OsArch::X86 => java_version_list
                .linux_i386
                .get(&resolved_version.java_version.component)
                .ok_or(Error::NoSupportedJavaRuntime)?
                .first()
                .ok_or(Error::NoSupportedJavaRuntime)?,
            OsArch::Aarch64 | OsArch::Arm => {
                return install_from_meta_manifest(
                    resolved_version.java_version.major_version as u32,
                    &resolved_version.java_version.component,
                    PLATFORM_INFO.arch,
                    progress,
                )
                .await;
            }
            _ => return Err(no_runtime_for()),
        },
        OsFamily::FreeBsd => return Err(no_runtime_for()),
        OsFamily::Macos => match PLATFORM_INFO.arch {
            OsArch::X64 => java_version_list
                .mac_os
                .get(&resolved_version.java_version.component)
                .ok_or(Error::NoSupportedJavaRuntime)?
                .first()
                .ok_or(Error::NoSupportedJavaRuntime)?,
            OsArch::Aarch64 => {
                let arm64 = java_version_list
                    .mac_os_arm64
                    .get(&resolved_version.java_version.component)
                    .and_then(|runtimes| runtimes.first());
                match arm64 {
                    Some(runtime) => runtime,
                    None => {
                        // No arm64 build: fall back to the x64 one, which runs
                        // under Rosetta.
                        log::warn!(
                            "Mojang has no arm64 build of {}; using the x64 build, which \
                             needs Rosetta",
                            resolved_version.java_version.component
                        );
                        java_version_list
                            .mac_os
                            .get(&resolved_version.java_version.component)
                            .ok_or(Error::NoSupportedJavaRuntime)?
                            .first()
                            .ok_or(Error::NoSupportedJavaRuntime)?
                    }
                }
            }
            _ => return Err(no_runtime_for()),
        },
    };
    install(
        java_runtime_info,
        &java_discovery::mojang::get_installation_directory(
            &resolved_version.java_version.component,
        )?,
        progress,
        config,
    )
    .await
}

fn generate_downloads(
    install_directory: &Path,
    files: &HashMap<String, JavaFileInfo>,
) -> Vec<DownloadTask> {
    let mut result = vec![];
    files.iter().for_each(|(path, file_info)| {
        if let JavaFileInfo::File { downloads, .. } = file_info {
            result.push(DownloadTask {
                url: downloads.raw.url.clone(),
                file: install_directory.join(path),
                checksum: Checksum::Sha1(downloads.raw.sha1.clone()),
                size_bytes: Some(downloads.raw.size),
                task_type: DownloadTaskType::Unknown,
            });
        }
    });
    result
}

/// Root schema returned by `GET /meta/v1/java`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaMetaManifest {
    pub schema_version: u32,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub platforms: HashMap<String, PlatformJavaManifest>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformJavaManifest {
    #[serde(default)]
    pub versions: HashMap<String, JavaArchiveEntry>,
    /// Explicit fallback map for non-LTS majors (e.g. `"16": 17`).
    #[serde(default)]
    pub fallback_major: HashMap<String, u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaArchiveEntry {
    pub version: String,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    /// Ordered download URLs (domestic mirror / CDN first, upstream fallback last).
    pub sources: Vec<String>,
}

impl PlatformJavaManifest {
    /// Picks the archive entry for `required_major`, honouring explicit
    /// `fallback_major` mappings and otherwise picking the lowest available
    /// major version `>= required_major`.
    pub fn pick_major(&self, required_major: u32) -> Option<(u32, &JavaArchiveEntry)> {
        if let Some(entry) = self.versions.get(&required_major.to_string()) {
            return Some((required_major, entry));
        }
        if let Some(&mapped) = self.fallback_major.get(&required_major.to_string())
            && let Some(entry) = self.versions.get(&mapped.to_string())
        {
            return Some((mapped, entry));
        }
        self.versions
            .iter()
            .filter_map(|(k, entry)| {
                let major = k.parse::<u32>().ok()?;
                (major >= required_major).then_some((major, entry))
            })
            .min_by_key(|(major, _)| *major)
    }
}

async fn install_from_meta_manifest(
    required_major: u32,
    component: &str,
    arch: OsArch,
    progress: &DownloadState,
) -> Result<()> {
    let platform_key = match arch {
        OsArch::Aarch64 => "linux-arm64",
        OsArch::Arm => "linux-arm32",
        _ => return Err(no_runtime_for()),
    };
    let url = format!("{}/java", crate::natives::meta_base_url());
    info!("Fetching Java runtime manifest from {url} for {platform_key} (Java {required_major})");
    let manifest: JavaMetaManifest = HTTP_CLIENT
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let platform = manifest
        .platforms
        .get(platform_key)
        .ok_or_else(no_runtime_for)?;
    let (resolved_major, entry) = platform
        .pick_major(required_major)
        .ok_or_else(no_runtime_for)?;
    if resolved_major != required_major {
        info!(
            "No exact Java {required_major} runtime for {platform_key}; using Java {resolved_major} ({})",
            entry.version
        );
    }

    let install_dir = java_discovery::mojang::get_installation_directory(component)?;
    let archive_path = LOCATIONS
        .launcher
        .temp
        .join(format!("java-{platform_key}-{resolved_major}.tar.gz"));

    let mut downloaded = false;
    for source in &entry.sources {
        let task = DownloadTask {
            url: source.clone(),
            file: archive_path.clone(),
            size_bytes: entry.size,
            checksum: match &entry.sha256 {
                Some(sha256) if !sha256.is_empty() => Checksum::Sha256(sha256.clone()),
                _ => Checksum::None,
            },
            task_type: DownloadTaskType::Unknown,
        };
        match download::download(&task, progress).await {
            Ok(()) => {
                downloaded = true;
                break;
            }
            Err(error) => {
                warn!("Java runtime mirror {source} failed: {error}");
            }
        }
    }
    if !downloaded {
        let _ = tokio::fs::remove_file(&archive_path).await;
        return Err(Error::NoSupportedJavaRuntime);
    }

    let archive_for_extract = archive_path.clone();
    let dest_for_extract = install_dir.clone();
    tokio::task::spawn_blocking(move || {
        extract_tar_gz_stripped(&archive_for_extract, &dest_for_extract)
    })
    .await
    .map_err(|error| std::io::Error::other(error.to_string()))??;
    let _ = tokio::fs::remove_file(&archive_path).await;
    Ok(())
}

/// Extracts a `.tar.gz` Java distribution into `dest`, stripping a single common
/// leading directory (e.g. `jdk-21.0.5+11-jre/`) so `dest/bin/java` sits at the
/// expected path. Rejects path-traversal entries.
fn extract_tar_gz_stripped(archive_path: &Path, dest: &Path) -> std::io::Result<()> {
    if dest.exists() {
        std::fs::remove_dir_all(dest)?;
    }
    std::fs::create_dir_all(dest)?;

    let file = std::fs::File::open(archive_path)?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);

    for entry in archive.entries()? {
        let mut entry = entry?;
        let raw_path = entry.path()?.into_owned();
        let stripped = strip_leading_component(&raw_path);
        let Some(rel_path) = stripped else {
            continue;
        };
        if rel_path.as_os_str().is_empty() {
            continue;
        }
        let target = dest.join(&rel_path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        entry.unpack(&target)?;
    }
    Ok(())
}

fn strip_leading_component(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    let mut skipped_root = false;
    for component in path.components() {
        match component {
            Component::CurDir => continue,
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
            Component::Normal(part) => {
                if !skipped_root {
                    skipped_root = true;
                    continue;
                }
                out.push(part);
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_manifest_picks_exact_explicit_fallback_or_nearest_newer_major() {
        let manifest: PlatformJavaManifest = serde_json::from_value(serde_json::json!({
            "versions": {
                "8": { "version": "8u432", "sources": ["https://mirror.example/8.tar.gz"] },
                "17": { "version": "17.0.13", "sources": ["https://mirror.example/17.tar.gz"] },
                "21": { "version": "21.0.5", "sources": ["https://mirror.example/21.tar.gz"] }
            },
            "fallbackMajor": {
                "16": 17
            }
        }))
        .expect("valid manifest");

        assert_eq!(manifest.pick_major(21).map(|(m, _)| m), Some(21));
        assert_eq!(manifest.pick_major(16).map(|(m, _)| m), Some(17));
        assert_eq!(manifest.pick_major(11).map(|(m, _)| m), Some(17));
        assert!(manifest.pick_major(25).is_none());
    }

    #[test]
    fn strip_leading_component_drops_archive_root_and_rejects_traversal() {
        assert_eq!(
            strip_leading_component(Path::new("jdk-21+11-jre/bin/java")),
            Some(PathBuf::from("bin/java"))
        );
        assert_eq!(
            strip_leading_component(Path::new("./jdk-21+11-jre/lib/modules")),
            Some(PathBuf::from("lib/modules"))
        );
        assert_eq!(strip_leading_component(Path::new("../escape")), None);
        assert_eq!(strip_leading_component(Path::new("/etc/passwd")), None);
    }
}
