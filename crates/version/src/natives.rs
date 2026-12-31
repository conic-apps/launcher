// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Platform native library patching for architectures and operating systems
//! that Mojang's official `version.json` does not target (Linux ARM64/ARM32,
//! FreeBSD x86_64/ARM64).
//!
//! The manifest is fetched from `api.conicmc.app/meta/v1/natives` by `install`
//! and cached under the launcher's cache directory; a build-time snapshot is
//! embedded as an offline fallback so resolution stays synchronous and
//! deterministic.

use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use platform::{OsArch, OsFamily};
use serde::{Deserialize, Serialize};
use storage::LOCATIONS;

use crate::library::{LibraryDownloadInfo, ResolvedLibrary};

/// Embedded fallback snapshot used when no cached manifest is on disk yet or
/// when the cached copy is unreadable.
const EMBEDDED_MANIFEST_JSON: &str = include_str!("./natives_fallback.json");

/// Default cache lifetime before `install` tries to refresh the manifest from
/// `api.conicmc.app`.
pub const MANIFEST_CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Root schema returned by `GET /meta/v1/natives`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativesManifest {
    pub schema_version: u32,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub platforms: HashMap<String, PlatformNativesPatch>,
}

/// Patch rules for one `(os, arch)` platform key such as `linux-arm64` or
/// `freebsd-x64`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformNativesPatch {
    pub lwjgl3: Option<Lwjgl3Patch>,
    pub lwjgl2: Option<Lwjgl2Patch>,
    #[serde(default)]
    pub overrides: HashMap<String, LibraryOverride>,
}

/// Rules for rewriting and upgrading LWJGL 3 (`org.lwjgl:*`) libraries.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lwjgl3Patch {
    /// Target Maven classifier, e.g. `natives-linux-arm64` or `natives-freebsd`.
    pub classifier: String,
    /// Lowest LWJGL 3 version that ships binaries for this platform. Anything
    /// older is upgraded to [`Self::upgrade_version`].
    pub min_supported_version: String,
    /// Target version used when upgrading an older LWJGL 3 version.
    pub upgrade_version: String,
    /// Maven root for common (pure-Java) LWJGL 3 JARs.
    #[serde(default = "default_maven_central")]
    pub common_maven_base_url: String,
    /// Maven root for native LWJGL 3 JARs.
    #[serde(default = "default_maven_central")]
    pub native_maven_base_url: String,
    /// Optional per-coordinate exact download metadata (url, sha1, size).
    #[serde(default)]
    pub artifacts: HashMap<String, ArtifactMetadata>,
}

/// Replacement artifacts for LWJGL 2 (`org.lwjgl.lwjgl:*`).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lwjgl2Patch {
    #[serde(default)]
    pub natives: Vec<PatchedArtifact>,
    #[serde(default)]
    pub common: Vec<PatchedArtifact>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactMetadata {
    pub url: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchedArtifact {
    pub name: String,
    pub url: String,
    pub path: String,
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
    /// `true` to extract into `${natives_directory}`, `false` to place on the
    /// classpath.
    #[serde(default)]
    pub extract: bool,
}

impl PatchedArtifact {
    pub(crate) fn into_resolved(self) -> ResolvedLibrary {
        let info = LibraryDownloadInfo {
            sha1: self.sha1,
            size: self.size,
            url: self.url,
            path: self.path,
        };
        if self.extract {
            ResolvedLibrary::Native(info)
        } else {
            ResolvedLibrary::Common(info)
        }
    }
}

/// Per-library override keyed by `"<group>:<artifact>"`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum LibraryOverride {
    /// Remove the library entirely (both common and native entries).
    Drop,
    /// Drop only the native artifact while keeping the pure-Java common JAR.
    DropNative,
    /// Replace with explicit artifacts.
    Replace {
        #[serde(default)]
        artifacts: Vec<PatchedArtifact>,
    },
}

fn default_maven_central() -> String {
    "https://repo1.maven.org/maven2/".to_string()
}

/// Maps `(os_family, arch)` to the platform key used in [`NativesManifest`].
/// Returns `None` on mainstream platforms where Mojang's `version.json` already
/// ships native libraries directly.
pub fn platform_key(os_family: OsFamily, arch: OsArch) -> Option<&'static str> {
    match (os_family, arch) {
        (OsFamily::Linux, OsArch::Aarch64) => Some("linux-arm64"),
        (OsFamily::Linux, OsArch::Arm) => Some("linux-arm32"),
        (OsFamily::FreeBsd, OsArch::X64) => Some("freebsd-x64"),
        (OsFamily::FreeBsd, OsArch::Aarch64) => Some("freebsd-arm64"),
        _ => None,
    }
}

/// Path to the on-disk cached copy of `natives.json`.
pub fn cache_path() -> PathBuf {
    LOCATIONS.launcher.cache.join("meta").join("natives.json")
}

impl NativesManifest {
    /// Parses the embedded build-time fallback snapshot.
    pub fn embedded() -> Self {
        serde_json::from_str(EMBEDDED_MANIFEST_JSON)
            .expect("embedded natives_fallback.json must be valid")
    }

    /// Loads the cached manifest if present and valid, otherwise falls back to
    /// [`Self::embedded`].
    pub fn load_cached_or_embedded() -> Self {
        let path = cache_path();
        match std::fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(manifest) if manifest.schema_version == 1 => return manifest,
                Ok(manifest) => {
                    log::warn!(
                        "cached natives manifest {} has unsupported schemaVersion {}; using embedded fallback",
                        path.display(),
                        manifest.schema_version
                    );
                }
                Err(error) => {
                    log::warn!(
                        "cached natives manifest {} could not be parsed ({error}); using embedded fallback",
                        path.display()
                    );
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                log::debug!(
                    "could not read cached natives manifest {}: {error}",
                    path.display()
                );
            }
        }
        Self::embedded()
    }

    /// Whether the cached manifest exists and was modified within `ttl`.
    pub fn is_cache_fresh(ttl: Duration) -> bool {
        let path = cache_path();
        let Ok(metadata) = std::fs::metadata(&path) else {
            return false;
        };
        let Ok(modified) = metadata.modified() else {
            return false;
        };
        SystemTime::now()
            .duration_since(modified)
            .is_ok_and(|age| age < ttl)
    }

    /// Validates `raw_json` and writes it to the cache file atomically.
    pub fn save_cache(raw_json: &str) -> std::io::Result<Self> {
        let manifest: Self = serde_json::from_str(raw_json)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        if manifest.schema_version != 1 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("unsupported schemaVersion {}", manifest.schema_version),
            ));
        }
        let path = cache_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, raw_json)?;
        std::fs::rename(&tmp, &path)?;
        Ok(manifest)
    }

    pub fn for_platform(&self, os_family: OsFamily, arch: OsArch) -> Option<&PlatformNativesPatch> {
        let key = platform_key(os_family, arch)?;
        self.platforms.get(key)
    }
}

/// Parsed Maven coordinate `group:artifact:version[:classifier]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MavenCoord<'a> {
    pub group: &'a str,
    pub artifact: &'a str,
    pub version: &'a str,
    pub classifier: Option<&'a str>,
}

impl<'a> MavenCoord<'a> {
    pub(crate) fn parse(raw: &'a str) -> Option<Self> {
        let mut parts = raw.split(':');
        let group = parts.next()?;
        let artifact = parts.next()?;
        let version = parts.next()?;
        let classifier = parts.next().map(|c| c.split('@').next().unwrap_or(c));
        if group.is_empty() || artifact.is_empty() || version.is_empty() {
            return None;
        }
        Some(Self {
            group,
            artifact,
            version,
            classifier,
        })
    }

    pub(crate) fn group_artifact(&self) -> String {
        format!("{}:{}", self.group, self.artifact)
    }

    pub(crate) fn maven_path(
        group: &str,
        artifact: &str,
        version: &str,
        classifier: Option<&str>,
    ) -> String {
        let package = group.replace('.', "/");
        match classifier {
            Some(classifier) => {
                format!("{package}/{artifact}/{version}/{artifact}-{version}-{classifier}.jar")
            }
            None => format!("{package}/{artifact}/{version}/{artifact}-{version}.jar"),
        }
    }
}

/// Compares dot-separated numeric version prefixes such as `"3.2.2"` and
/// `"3.3.2"`. Non-numeric suffixes (`-snapshot`, `-nightly`) are ignored after
/// extracting the leading numeric components.
pub(crate) fn version_lt(lhs: &str, rhs: &str) -> bool {
    let parse = |value: &str| -> Vec<u32> {
        value
            .split(['.', '-'])
            .take_while(|segment| {
                !segment.is_empty() && segment.chars().all(|c| c.is_ascii_digit())
            })
            .filter_map(|segment| segment.parse::<u32>().ok())
            .collect()
    };
    let a = parse(lhs);
    let b = parse(rhs);
    let len = a.len().max(b.len());
    for i in 0..len {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        if av != bv {
            return av < bv;
        }
    }
    false
}

impl Lwjgl3Patch {
    /// Resolves the LWJGL 3 version to use given the version declared in
    /// `version.json`.
    pub(crate) fn target_version<'a>(&'a self, declared: &'a str) -> &'a str {
        // Mojang occasionally publishes repackaged LWJGL artifacts with a
        // `-mojang-...` suffix (e.g. `3.4.3-mojang-2.15.0`) that only exist on
        // libraries.minecraft.net for mainstream platforms. Strip the suffix so
        // Maven Central and custom native repos resolve the upstream release.
        let normalized = declared.split("-mojang").next().unwrap_or(declared);
        if version_lt(normalized, &self.min_supported_version) {
            &self.upgrade_version
        } else {
            normalized
        }
    }

    pub(crate) fn resolve_common(&self, artifact: &str, version: &str) -> LibraryDownloadInfo {
        let coord_key = format!("org.lwjgl:{artifact}:{version}");
        let path = MavenCoord::maven_path("org.lwjgl", artifact, version, None);
        if let Some(meta) = self.artifacts.get(&coord_key) {
            return LibraryDownloadInfo {
                sha1: meta.sha1.clone(),
                size: meta.size,
                url: meta.url.clone(),
                path,
            };
        }
        let base = ensure_trailing_slash(&self.common_maven_base_url);
        LibraryDownloadInfo {
            sha1: None,
            size: None,
            url: format!("{base}{path}"),
            path,
        }
    }

    pub(crate) fn resolve_native(&self, artifact: &str, version: &str) -> LibraryDownloadInfo {
        let coord_key = format!("org.lwjgl:{artifact}:{version}:{}", self.classifier);
        let path = MavenCoord::maven_path("org.lwjgl", artifact, version, Some(&self.classifier));
        if let Some(meta) = self.artifacts.get(&coord_key) {
            return LibraryDownloadInfo {
                sha1: meta.sha1.clone(),
                size: meta.size,
                url: meta.url.clone(),
                path,
            };
        }
        let base = ensure_trailing_slash(&self.native_maven_base_url);
        LibraryDownloadInfo {
            sha1: None,
            size: None,
            url: format!("{base}{path}"),
            path,
        }
    }
}

fn ensure_trailing_slash(url: &str) -> String {
    if url.ends_with('/') {
        url.to_string()
    } else {
        format!("{url}/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_manifest_covers_all_four_target_platforms() {
        let manifest = NativesManifest::embedded();
        assert_eq!(manifest.schema_version, 1);
        for (os, arch) in [
            (OsFamily::Linux, OsArch::Aarch64),
            (OsFamily::Linux, OsArch::Arm),
            (OsFamily::FreeBsd, OsArch::X64),
            (OsFamily::FreeBsd, OsArch::Aarch64),
        ] {
            let patch = manifest
                .for_platform(os, arch)
                .expect("platform patch must exist");
            assert!(patch.lwjgl3.is_some());
            assert!(patch.lwjgl2.is_some());
        }
        assert!(
            manifest
                .for_platform(OsFamily::Linux, OsArch::X64)
                .is_none()
        );
        assert!(
            manifest
                .for_platform(OsFamily::Windows, OsArch::X64)
                .is_none()
        );
    }

    #[test]
    fn version_comparison_orders_lwjgl_versions_properly() {
        assert!(version_lt("3.2.2", "3.2.3"));
        assert!(version_lt("3.3.1", "3.3.2"));
        assert!(!version_lt("3.3.2", "3.3.2"));
        assert!(!version_lt("3.3.3", "3.3.2"));
        assert!(!version_lt("3.4.0", "3.3.3"));
        assert!(version_lt("3.1.6-build-1", "3.2.3"));
    }

    #[test]
    fn maven_coordinate_parses_common_and_classified_names() {
        let common = MavenCoord::parse("org.lwjgl:lwjgl-glfw:3.3.3").expect("common coord");
        assert_eq!(common.group, "org.lwjgl");
        assert_eq!(common.artifact, "lwjgl-glfw");
        assert_eq!(common.version, "3.3.3");
        assert_eq!(common.classifier, None);

        let native =
            MavenCoord::parse("org.lwjgl:lwjgl-glfw:3.3.3:natives-linux").expect("native coord");
        assert_eq!(native.classifier, Some("natives-linux"));
    }

    #[test]
    fn target_version_strips_mojang_repackaging_suffix() {
        let manifest = NativesManifest::embedded();
        let lwjgl3 = manifest
            .for_platform(OsFamily::Linux, OsArch::Aarch64)
            .and_then(|p| p.lwjgl3.as_ref())
            .expect("linux-arm64 lwjgl3 patch");
        assert_eq!(lwjgl3.target_version("3.4.3-mojang-2.15.0"), "3.4.3");
        assert_eq!(lwjgl3.target_version("3.4.3-mojang-2026.5-rc1"), "3.4.3");
        assert_eq!(lwjgl3.target_version("3.2.2"), "3.3.3");
    }
}
