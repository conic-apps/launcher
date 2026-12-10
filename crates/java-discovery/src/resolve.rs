// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Selection of the Java executable used to launch the game or run mod loader
//! installers.
//!
//! The resolution order follows what players expect from a launcher:
//!
//! 1. An instance-specific `java_path`, when configured by the user;
//! 2. When `prefer_mojang_java` is enabled, the Mojang-provided runtime
//!    installed under the launcher runtime directory;
//! 3. A system-installed Java runtime matching the required major version,
//!    excluding launcher-managed and user-disabled runtimes.

use std::path::PathBuf;

use log::info;

use crate::error::*;
use crate::models::JavaArch;
use crate::mojang;
use crate::scan_java_runtimes;

#[derive(Debug, Clone)]
pub struct ResolvedJava {
    pub path: PathBuf,
    /// Bitness the runtime reports; [`JavaArch::Unknown`] only when it could not
    /// describe itself.
    pub arch: JavaArch,
    /// Java major version: `8` for `1.8.x`, `17` for `17.x`, ...
    pub major_version: Option<u32>,
    /// Full version string, e.g. `17.0.9+9`.
    pub version: Option<String>,
}

/// Inputs for [`resolve_java_executable`].
///
/// Plain values are taken instead of the launcher `Config`/`Instance` types so
/// this crate stays independent of them.
#[derive(Debug, Clone, Default)]
pub struct ResolveJavaOptions {
    pub instance_java_path: Option<String>,
    pub prefer_mojang_java: bool,
    pub disabled_java_runtimes: Vec<String>,
    pub required_major_version: u32,
    /// Mojang runtime component of the game version (e.g. `java-runtime-gamma`).
    pub mojang_component: String,
}

/// Resolves the Java executable used to run the game or a mod loader installer.
///
/// The result describes the runtime, not just locates it: `arch`, `major_version`
/// and `version` come from the inventory when the runtime was found there and
/// from the runtime itself in the other branches, so a caller deciding on
/// version-dependent JVM flags or on a 32-bit heap can read them directly.
/// `major_version` and `version` are `None` only for a runtime that could not
/// describe itself at all, which the launch still attempts.
///
/// Returns [`Error::NoSuitableJavaRuntime`] when no usable runtime is found.
pub async fn resolve_java_executable(options: &ResolveJavaOptions) -> Result<ResolvedJava> {
    if let Some(java_path) = &options.instance_java_path {
        info!("Using instance-specific Java: {java_path}");
        return Ok(describe(PathBuf::from(java_path), JavaArch::Unknown).await);
    }

    if options.prefer_mojang_java
        && let Ok(mojang_path) = mojang::get_executable_path(&options.mojang_component)
    {
        if mojang_path.is_file() {
            info!("Using Mojang-provided Java: {}", mojang_path.display());
            return Ok(describe(mojang_path, mojang::host_java_arch()).await);
        }
        info!(
            "Mojang-provided Java not found at {}, falling back to system Java",
            mojang_path.display()
        );
    }

    let required_major_version = options.required_major_version;
    let disabled_java_runtimes = &options.disabled_java_runtimes;
    let runtimes = tokio::task::spawn_blocking(scan_java_runtimes)
        .await
        .map_err(|error| Error::Scan(error.to_string()))??;
    // Taken before the `into_iter()` below moves the list.
    let scanned = runtimes.len();
    let majors: Vec<u32> = runtimes
        .iter()
        .map(|runtime| runtime.major_version)
        .collect();
    let managed = runtimes.iter().filter(|runtime| runtime.is_managed).count();
    let invalid = runtimes.iter().filter(|runtime| !runtime.is_valid).count();
    let system_java = runtimes.into_iter().find(|runtime| {
        runtime.major_version == required_major_version
            && runtime.is_valid
            && !runtime.is_managed
            && !disabled_java_runtimes
                .iter()
                .any(|disabled| runtime.path == std::path::Path::new(disabled))
    });
    if let Some(runtime) = system_java {
        info!("Using system Java: {}", runtime.path.display());
        return Ok(ResolvedJava {
            path: runtime.path,
            arch: runtime.arch,
            major_version: Some(runtime.major_version),
            version: Some(runtime.version),
        });
    }
    // The inventory distinguishes "nothing is installed" from "Java 21 is
    // installed, the game wants 8, and 8 is on the disabled list", which are very
    // different problems for the user.
    log::warn!(
        "No Java runtime matches major version {required_major_version}: scanned {scanned} \
         candidate(s) with majors {majors:?} ({invalid} invalid, {managed} launcher-managed)"
    );
    Err(Error::NoSuitableJavaRuntime)
}

/// [`crate::inspect_java_runtime`] off the async runtime, since the fallback
/// path of that probe starts a JVM. `fallback_arch` answers for a runtime that
/// does not describe itself.
async fn describe(path: PathBuf, fallback_arch: JavaArch) -> ResolvedJava {
    let probe_path = path.clone();
    let probed = tokio::task::spawn_blocking(move || crate::inspect_java_runtime(&probe_path))
        .await
        .ok()
        .flatten();
    ResolvedJava {
        path,
        arch: probed
            .as_ref()
            .map(|runtime| runtime.arch)
            .unwrap_or(fallback_arch),
        major_version: probed.as_ref().map(|runtime| runtime.major_version),
        version: probed.map(|runtime| runtime.version),
    }
}
