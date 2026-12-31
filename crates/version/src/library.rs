// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{HashMap, HashSet};

use platform::{OsArch, OsFamily, PLATFORM_INFO};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::checks::{check_allowed_for, normalized_os_name};
use crate::error::*;
use crate::natives::{LibraryOverride, MavenCoord, NativesManifest, PlatformNativesPatch};

pub fn resolve_libraries(libraries: Vec<Value>) -> Result<Vec<ResolvedLibrary>> {
    let manifest = NativesManifest::load_cached_or_embedded();
    resolve_libraries_with_options(libraries, Some(&manifest))
}

pub fn resolve_libraries_with_options(
    libraries: Vec<Value>,
    manifest: Option<&NativesManifest>,
) -> Result<Vec<ResolvedLibrary>> {
    let patch = manifest.and_then(|m| m.for_platform(PLATFORM_INFO.os_family, PLATFORM_INFO.arch));
    resolve_libraries_for(
        libraries,
        PLATFORM_INFO.os_family,
        PLATFORM_INFO.arch,
        &PLATFORM_INFO.os_version.to_string(),
        patch,
    )
}

pub(crate) fn resolve_libraries_for(
    libraries: Vec<Value>,
    os_family: OsFamily,
    arch: OsArch,
    os_version: &str,
    patch: Option<&PlatformNativesPatch>,
) -> Result<Vec<ResolvedLibrary>> {
    let mut result = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut push_unique = |lib: ResolvedLibrary| {
        let path = match &lib {
            ResolvedLibrary::Native(info) | ResolvedLibrary::Common(info) => info.path.clone(),
        };
        if seen_paths.insert(path) {
            result.push(lib);
        }
    };

    // Every entry here can be dropped without failing, and a library missing from
    // the classpath surfaces at launch as a `ClassNotFoundException` or an
    // `UnsatisfiedLinkError` with nothing in the launcher log to explain it. So
    // the reasons are counted and reported once, rather than being silent skips.
    let (declared, mut not_required) = (libraries.len(), 0);
    let mut disallowed = 0;
    let mut patched_count = 0;
    let mut lwjgl2_injected = false;

    for library in libraries {
        if library["clientreq"].as_bool() == Some(false) {
            not_required += 1;
            continue;
        }
        let rules = library["rules"].as_array().cloned().unwrap_or_default();
        let allowed_direct = check_allowed_for(&rules, &[], os_family, arch, os_version);
        // Mojang's version.json has no `"freebsd"` OS rule: Linux-gated LWJGL
        // and native entries serve as the template the patch layer rewrites.
        let allowed_as_linux_template = patch.is_some()
            && os_family == OsFamily::FreeBsd
            && check_allowed_for(&rules, &[], OsFamily::Linux, OsArch::X64, "");

        let coord = library["name"].as_str().and_then(MavenCoord::parse);

        if let (Some(patch), Some(coord)) = (patch, coord.as_ref()) {
            let ga = coord.group_artifact();
            if let Some(override_rule) = patch.overrides.get(&ga) {
                if !allowed_direct && !allowed_as_linux_template {
                    disallowed += 1;
                    continue;
                }
                patched_count += 1;
                match override_rule {
                    LibraryOverride::Drop => continue,
                    LibraryOverride::DropNative => {
                        let is_classified_native =
                            coord.classifier.is_some_and(|c| c.starts_with("natives-"));
                        if !is_classified_native
                            && let Some(common_library) = resolve_common_libraries(&library)?
                        {
                            push_unique(common_library);
                        }
                        continue;
                    }
                    LibraryOverride::Replace { artifacts } => {
                        for artifact in artifacts {
                            push_unique(artifact.clone().into_resolved());
                        }
                        continue;
                    }
                }
            }

            // LWJGL 3 (`org.lwjgl:*`) patching and version upgrading.
            if coord.group == "org.lwjgl"
                && let Some(lwjgl3) = &patch.lwjgl3
            {
                if !allowed_direct && !allowed_as_linux_template {
                    disallowed += 1;
                    continue;
                }
                patched_count += 1;
                let target_ver = lwjgl3.target_version(coord.version);
                let is_upgraded = target_ver != coord.version;
                let has_native_classifier =
                    coord.classifier.is_some_and(|c| c.starts_with("natives-"));
                let has_legacy_linux_native = library["natives"]
                    .as_object()
                    .and_then(|map| map.get("linux").or_else(|| map.get("freebsd")))
                    .is_some();

                if has_native_classifier {
                    // LWJGL 3.2.3+ native JARs store `.so` files in nested
                    // `<os>/<arch>/org/lwjgl/...` paths and are loaded off the
                    // classpath by LWJGL's SharedLibraryLoader.
                    push_unique(ResolvedLibrary::Common(
                        lwjgl3.resolve_native(coord.artifact, target_ver),
                    ));
                } else {
                    if is_upgraded {
                        push_unique(ResolvedLibrary::Common(
                            lwjgl3.resolve_common(coord.artifact, target_ver),
                        ));
                    } else if let Some(common) = resolve_common_libraries(&library)? {
                        push_unique(common);
                    } else {
                        push_unique(ResolvedLibrary::Common(
                            lwjgl3.resolve_common(coord.artifact, target_ver),
                        ));
                    }
                    if has_legacy_linux_native {
                        push_unique(ResolvedLibrary::Common(
                            lwjgl3.resolve_native(coord.artifact, target_ver),
                        ));
                    }
                }
                continue;
            }

            // LWJGL 2 (`org.lwjgl.lwjgl:lwjgl-platform:*`) native replacement.
            if coord.group == "org.lwjgl.lwjgl"
                && coord.artifact == "lwjgl-platform"
                && let Some(lwjgl2) = &patch.lwjgl2
            {
                if !allowed_direct && !allowed_as_linux_template {
                    disallowed += 1;
                    continue;
                }
                patched_count += 1;
                if !lwjgl2_injected {
                    lwjgl2_injected = true;
                    for artifact in &lwjgl2.natives {
                        push_unique(artifact.clone().into_resolved());
                    }
                    for artifact in &lwjgl2.common {
                        push_unique(artifact.clone().into_resolved());
                    }
                }
                continue;
            }
        }

        if !allowed_direct {
            disallowed += 1;
            continue;
        }

        let native_library = resolve_native_libraries_for(&library, os_family, arch);
        let common_library = resolve_common_libraries(&library)?;
        if native_library.is_some() || common_library.is_some() {
            if let Some(common) = common_library {
                push_unique(common);
            }
            if let Some(native) = native_library {
                push_unique(native);
            }
        } else {
            push_unique(resolve_modloader_libraries(&library)?);
        }
    }
    let resolved = result.len();
    if resolved == 0 && declared > 0 {
        log::warn!("no library at all could be resolved out of {declared} declared");
    } else {
        log::debug!(
            "resolved {resolved} of {declared} librar{} ({not_required} not required on this \
             platform, {disallowed} disallowed by their rules, {patched_count} patched)",
            if declared == 1 { "y" } else { "ies" }
        );
    }
    Ok(result)
}

fn arch_bits(arch: OsArch) -> &'static str {
    match arch {
        OsArch::X86 | OsArch::Arm | OsArch::Mips | OsArch::PowerPC => "32",
        _ => "64",
    }
}

fn resolve_native_libraries_for(
    library: &Value,
    os_family: OsFamily,
    arch: OsArch,
) -> Option<ResolvedLibrary> {
    let os_family_normalized = normalized_os_name(os_family);
    let classifier_key = library["natives"]
        .as_object()?
        .get(os_family_normalized)?
        .as_str()?
        .replace("${arch}", arch_bits(arch));
    if let Some(classifier) = library["downloads"]["classifiers"]
        .get(&classifier_key)
        .and_then(|v| v.as_object())
        && let Some(url) = classifier.get("url").and_then(|v| v.as_str())
        && let Some(path) = classifier.get("path").and_then(|v| v.as_str())
    {
        return Some(ResolvedLibrary::Native(LibraryDownloadInfo {
            sha1: classifier
                .get("sha1")
                .and_then(|sha1| sha1.as_str())
                .map(|sha1| sha1.to_string()),
            size: classifier.get("size").and_then(|v| v.as_u64()),
            url: url.to_string(),
            path: path.to_string(),
        }));
    }
    // Legacy loader jsons carry no `downloads` metadata; the native artifact
    // follows the plain maven layout with the selected classifier appended.
    let coordinate = library["name"].as_str()?;
    let coordinate: Vec<&str> = coordinate.split(":").collect();
    if coordinate.len() != 3 {
        return None;
    }
    #[allow(clippy::get_first)]
    let package = coordinate.first()?.replace(".", "/");
    let name = *coordinate.get(1)?;
    let version = *coordinate.get(2)?;
    // A loader library with no `url` of its own is silently pointed at Mojang's
    // maven root, which for Fabric / Quilt / NeoForge is the wrong repository
    // entirely: the download then 404s against a host nobody would think to blame.
    let base_url = match library["url"].as_str() {
        Some(url) => url,
        None => {
            log::warn!(
                "the native library {coordinate:?} declares no maven root; falling back to \
                 the Mojang root, which is likely the wrong repository for it"
            );
            "https://libraries.minecraft.net/"
        }
    };
    let file_name = format!("{name}-{version}-{classifier_key}");
    Some(ResolvedLibrary::Native(LibraryDownloadInfo {
        sha1: None,
        size: None,
        url: format!("{base_url}{package}/{name}/{version}/{file_name}.jar"),
        path: format!("{package}/{name}/{version}/{file_name}.jar"),
    }))
}
fn resolve_common_libraries(library: &Value) -> Result<Option<ResolvedLibrary>> {
    if library["downloads"]["artifact"].is_object() {
        Ok(Some(ResolvedLibrary::Common(serde_json::from_value(
            library["downloads"]["artifact"].clone(),
        )?)))
    } else {
        Ok(None)
    }
}

/// A mod loader `version.json` `url` is the maven root, not the artifact path.
/// For example:
///
/// ```text
/// "libraries": [
///     {
///       "name": "net.fabricmc:tiny-mappings-parser:0.3.0+build.17",
///       "url": "https://maven.fabricmc.net/"
///     },
///   ]
/// ```
fn resolve_modloader_libraries(library: &Value) -> Result<ResolvedLibrary> {
    let name = library["name"].as_str().ok_or(Error::InvalidVersionJson)?;
    let name: Vec<&str> = name.split(":").collect();
    if name.len() != 3 {
        return Err(Error::InvalidVersionJson);
    }
    #[allow(clippy::get_first)]
    let package = name
        .get(0)
        .ok_or(Error::InvalidVersionJson)?
        .replace(".", "/");
    let version = name.get(2).ok_or(Error::InvalidVersionJson)?;
    let name = name.get(1).ok_or(Error::InvalidVersionJson)?;

    let base_url = match library["url"].as_str() {
        Some(url) => url,
        None => {
            log::warn!(
                "the library {} declares no maven root; falling back to the Mojang root, \
                 which is likely the wrong repository for it",
                library["name"]
            );
            "https://libraries.minecraft.net/"
        }
    };
    let artifact = format!("{name}-{version}");
    let path = format!("{package}/{name}/{version}/{artifact}.jar");
    Ok(ResolvedLibrary::Common(LibraryDownloadInfo {
        sha1: None,
        size: None,
        url: format!("{base_url}{path}"),
        path,
    }))
}

#[derive(Clone, Deserialize, Serialize)]
pub struct NormalLibrary {
    pub name: String,
    pub downloads: HashMap<String, LibraryDownloadInfo>,
}

#[derive(Clone, Serialize)]
pub enum ResolvedLibrary {
    Native(LibraryDownloadInfo),
    Common(LibraryDownloadInfo),
}

#[derive(Clone, Deserialize, Serialize)]
pub struct LibraryDownloadInfo {
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub url: String,
    pub path: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct NativeLibrary {
    pub name: String,
    pub downloads: HashMap<String, LibraryDownloadInfo>,
    pub classifiers: HashMap<String, LibraryDownloadInfo>,
    pub rules: Vec<Value>,
    pub extract: Value,
    pub natives: HashMap<String, String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct PlatformSpecificLibrary {
    pub name: String,
    pub downloads: HashMap<String, LibraryDownloadInfo>,
    pub rules: Vec<Value>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct LegacyLibrary {
    pub name: String,
    pub url: Option<String>,
    pub clientreq: Option<bool>,
    pub serverreq: Option<bool>,
    pub checksums: Option<Vec<String>>,
}

#[derive(Clone, Deserialize, Serialize)]
pub enum Library {
    Normal(NormalLibrary),
    Native(NativeLibrary),
    PlatformSpecific(PlatformSpecificLibrary),
    Legacy(LegacyLibrary),
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn common(info: &ResolvedLibrary) -> &LibraryDownloadInfo {
        match info {
            ResolvedLibrary::Common(info) => info,
            ResolvedLibrary::Native(_) => panic!("expected a common library"),
        }
    }

    #[test]
    fn a_mod_loader_url_is_the_maven_root() {
        let library = json!({
            "name": "net.fabricmc:tiny-mappings-parser:0.3.0+build.17",
            "url": "https://maven.fabricmc.net/",
        });
        let resolved = resolve_modloader_libraries(&library).expect("should resolve");
        let info = common(&resolved);
        assert_eq!(
            info.url,
            "https://maven.fabricmc.net/net/fabricmc/tiny-mappings-parser/0.3.0+build.17/tiny-mappings-parser-0.3.0+build.17.jar"
        );
        assert_eq!(
            info.path,
            "net/fabricmc/tiny-mappings-parser/0.3.0+build.17/tiny-mappings-parser-0.3.0+build.17.jar"
        );
    }

    #[test]
    fn a_mod_loader_without_a_url_uses_the_mojang_root() {
        let library = json!({ "name": "example:demo:1.0" });
        let resolved = resolve_modloader_libraries(&library).expect("should resolve");
        assert_eq!(
            common(&resolved).url,
            "https://libraries.minecraft.net/example/demo/1.0/demo-1.0.jar"
        );
    }

    #[test]
    fn a_malformed_coordinate_is_rejected() {
        assert!(resolve_modloader_libraries(&json!({ "name": "example:demo" })).is_err());
        assert!(resolve_modloader_libraries(&json!({})).is_err());
    }

    #[test]
    fn a_common_library_uses_its_artifact_download() {
        let library = json!({
            "downloads": {
                "artifact": {
                    "sha1": "abc",
                    "size": 12,
                    "url": "https://example.com/demo.jar",
                    "path": "example/demo/1.0/demo-1.0.jar",
                }
            }
        });
        let resolved = resolve_common_libraries(&library)
            .expect("should not error")
            .expect("should resolve");
        let info = common(&resolved);
        assert_eq!(info.url, "https://example.com/demo.jar");
        assert_eq!(info.path, "example/demo/1.0/demo-1.0.jar");
        assert_eq!(info.sha1.as_deref(), Some("abc"));
    }

    #[test]
    fn a_library_without_an_artifact_is_not_common() {
        assert!(resolve_common_libraries(&json!({ "downloads": {} })).is_ok());
        assert!(
            resolve_common_libraries(&json!({ "downloads": {} }))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn a_library_the_rules_disallow_is_dropped() {
        let libraries = vec![json!({
            "name": "example:demo:1.0",
            "rules": [{ "action": "disallow" }],
        })];
        assert!(resolve_libraries(libraries).unwrap().is_empty());
    }

    #[test]
    fn a_library_the_client_does_not_need_is_dropped() {
        let libraries = vec![json!({
            "name": "example:demo:1.0",
            "clientreq": false,
        })];
        assert!(resolve_libraries(libraries).unwrap().is_empty());
    }

    #[test]
    fn a_legacy_library_without_downloads_still_resolves() {
        let libraries = vec![json!({ "name": "example:demo:1.0" })];
        let resolved = resolve_libraries(libraries).unwrap();
        assert_eq!(resolved.len(), 1);
        assert_eq!(common(&resolved[0]).path, "example/demo/1.0/demo-1.0.jar");
    }

    #[test]
    fn linux_arm64_rewrites_lwjgl3_natives_and_upgrades_older_versions() {
        let manifest = NativesManifest::embedded();
        let patch = manifest.for_platform(OsFamily::Linux, OsArch::Aarch64);
        let libraries = vec![
            json!({
                "name": "org.lwjgl:lwjgl-glfw:3.2.2",
                "downloads": {
                    "artifact": {
                        "path": "org/lwjgl/lwjgl-glfw/3.2.2/lwjgl-glfw-3.2.2.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl-glfw/3.2.2/lwjgl-glfw-3.2.2.jar"
                    },
                    "classifiers": {
                        "natives-linux": {
                            "path": "org/lwjgl/lwjgl-glfw/3.2.2/lwjgl-glfw-3.2.2-natives-linux.jar",
                            "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl-glfw/3.2.2/lwjgl-glfw-3.2.2-natives-linux.jar"
                        }
                    }
                },
                "natives": { "linux": "natives-linux" }
            }),
            json!({
                "name": "org.lwjgl:lwjgl-glfw:3.2.1",
                "rules": [{ "action": "allow", "os": { "name": "osx" } }],
                "downloads": {
                    "artifact": {
                        "path": "org/lwjgl/lwjgl-glfw/3.2.1/lwjgl-glfw-3.2.1.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl-glfw/3.2.1/lwjgl-glfw-3.2.1.jar"
                    }
                }
            }),
        ];
        let resolved =
            resolve_libraries_for(libraries, OsFamily::Linux, OsArch::Aarch64, "6.6", patch)
                .unwrap();
        let paths: Vec<&str> = resolved
            .iter()
            .map(|lib| match lib {
                ResolvedLibrary::Common(i) | ResolvedLibrary::Native(i) => i.path.as_str(),
            })
            .collect();
        assert_eq!(
            paths,
            vec![
                "org/lwjgl/lwjgl-glfw/3.3.3/lwjgl-glfw-3.3.3.jar",
                "org/lwjgl/lwjgl-glfw/3.3.3/lwjgl-glfw-3.3.3-natives-linux-arm64.jar",
            ]
        );
    }

    #[test]
    fn freebsd_x64_upgrades_lwjgl_3_3_1_and_captures_linux_native_template() {
        let manifest = NativesManifest::embedded();
        let patch = manifest.for_platform(OsFamily::FreeBsd, OsArch::X64);
        let libraries = vec![
            json!({
                "name": "org.lwjgl:lwjgl-openal:3.3.1",
                "downloads": {
                    "artifact": {
                        "path": "org/lwjgl/lwjgl-openal/3.3.1/lwjgl-openal-3.3.1.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl-openal/3.3.1/lwjgl-openal-3.3.1.jar"
                    }
                }
            }),
            json!({
                "name": "org.lwjgl:lwjgl-openal:3.3.1:natives-linux",
                "rules": [{ "action": "allow", "os": { "name": "linux" } }],
                "downloads": {
                    "artifact": {
                        "path": "org/lwjgl/lwjgl-openal/3.3.1/lwjgl-openal-3.3.1-natives-linux.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl-openal/3.3.1/lwjgl-openal-3.3.1-natives-linux.jar"
                    }
                }
            }),
            json!({
                "name": "com.mojang:text2speech:1.16.7",
                "downloads": {
                    "artifact": {
                        "path": "com/mojang/text2speech/1.16.7/text2speech-1.16.7.jar",
                        "url": "https://libraries.minecraft.net/com/mojang/text2speech/1.16.7/text2speech-1.16.7.jar"
                    }
                },
                "natives": { "linux": "natives-linux" }
            }),
        ];
        let resolved =
            resolve_libraries_for(libraries, OsFamily::FreeBsd, OsArch::X64, "14.2", patch)
                .unwrap();
        let paths: Vec<&str> = resolved
            .iter()
            .map(|lib| match lib {
                ResolvedLibrary::Common(i) | ResolvedLibrary::Native(i) => i.path.as_str(),
            })
            .collect();
        assert_eq!(
            paths,
            vec![
                "org/lwjgl/lwjgl-openal/3.3.6/lwjgl-openal-3.3.6.jar",
                "org/lwjgl/lwjgl-openal/3.3.6/lwjgl-openal-3.3.6-natives-freebsd.jar",
                "com/mojang/text2speech/1.16.7/text2speech-1.16.7.jar",
            ]
        );
    }

    #[test]
    fn freebsd_arm64_uses_custom_repo_for_natives_and_maven_central_for_common() {
        let manifest = NativesManifest::embedded();
        let patch = manifest.for_platform(OsFamily::FreeBsd, OsArch::Aarch64);
        let libraries = vec![
            json!({
                "name": "org.lwjgl:lwjgl:3.3.3",
                "downloads": {
                    "artifact": {
                        "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"
                    }
                }
            }),
            json!({
                "name": "org.lwjgl:lwjgl:3.3.3:natives-linux",
                "rules": [{ "action": "allow", "os": { "name": "linux" } }],
                "downloads": {
                    "artifact": {
                        "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-linux.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-linux.jar"
                    }
                }
            }),
        ];
        let resolved =
            resolve_libraries_for(libraries, OsFamily::FreeBsd, OsArch::Aarch64, "14.2", patch)
                .unwrap();
        assert_eq!(resolved.len(), 2);
        assert_eq!(
            common(&resolved[0]).url,
            "https://repo1.maven.org/maven2/org/lwjgl/lwjgl/3.3.6/lwjgl-3.3.6.jar"
        );
        assert_eq!(
            common(&resolved[1]).url,
            "https://maven.conicmc.app/org/lwjgl/lwjgl/3.3.6/lwjgl-3.3.6-natives-freebsd-arm64.jar"
        );
    }

    #[test]
    fn lwjgl2_platform_is_replaced_with_extracted_native_jar_and_can_be_disabled() {
        let manifest = NativesManifest::embedded();
        let patch = manifest.for_platform(OsFamily::Linux, OsArch::Arm);
        let libraries = vec![json!({
            "name": "org.lwjgl.lwjgl:lwjgl-platform:2.9.4-nightly-20150209",
            "natives": { "linux": "natives-linux" },
            "downloads": {
                "classifiers": {
                    "natives-linux": {
                        "path": "org/lwjgl/lwjgl/lwjgl-platform/2.9.4-nightly-20150209/lwjgl-platform-2.9.4-nightly-20150209-natives-linux.jar",
                        "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/lwjgl-platform/2.9.4-nightly-20150209/lwjgl-platform-2.9.4-nightly-20150209-natives-linux.jar"
                    }
                }
            }
        })];

        let patched = resolve_libraries_for(
            libraries.clone(),
            OsFamily::Linux,
            OsArch::Arm,
            "6.6",
            patch,
        )
        .unwrap();
        assert_eq!(patched.len(), 1);
        match &patched[0] {
            ResolvedLibrary::Native(info) => {
                assert!(info.path.ends_with("natives-linux-arm32.jar"));
                assert!(info.url.starts_with("https://maven.conicmc.app/"));
            }
            ResolvedLibrary::Common(_) => panic!("LWJGL 2 native must be extracted"),
        }

        // Disabling automatic patching leaves the raw Mojang classifier intact.
        let raw =
            resolve_libraries_for(libraries, OsFamily::Linux, OsArch::Arm, "6.6", None).unwrap();
        assert_eq!(raw.len(), 1);
        match &raw[0] {
            ResolvedLibrary::Native(info) => assert!(info.path.ends_with("natives-linux.jar")),
            ResolvedLibrary::Common(_) => panic!("expected native library"),
        }
    }
}
