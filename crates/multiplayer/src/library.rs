// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use crate::{
    error::*,
    metadata::{self, LIBRARY},
};
use download::{
    DownloadTask,
    progress::{DownloadSnapshot, DownloadState},
};
use libloading::Library;
use sha2::Digest;
use shared::ChangeReporter;
use std::{ffi::OsStr, path::Path};
use storage::LOCATIONS;

pub type LibrarySink = shared::Sink<DownloadSnapshot>;

pub fn library_dir() -> std::path::PathBuf {
    LOCATIONS.launcher.native.join("conic-nexus")
}

pub fn is_supported() -> bool {
    LIBRARY.is_some()
}

pub async fn check_library_valid() -> Result<()> {
    let library = LIBRARY.ok_or(Error::UnsupportedPlatform)?;
    let mut sha256_hasher = sha2::Sha256::new();
    let path = LOCATIONS
        .launcher
        .native
        .join("conic-nexus")
        .join(library.filename);
    let file_content = tokio::fs::read(&path).await?;
    sha256_hasher.update(file_content);
    let sha256 = format!("{:02x}", sha256_hasher.finalize());
    // Log expected and actual so a tampered dylib is distinguishable from a
    // missing one.
    if library.sha256 != sha256 {
        log::error!(
            "The Conic Nexus library at {} has sha256 {sha256}, but {} was expected",
            path.display(),
            library.sha256
        );
        return Err(Error::ChecksumMismatch);
    }
    Ok(())
}

pub async fn download_library(sink: LibrarySink) -> Result<()> {
    let library = LIBRARY.ok_or(Error::UnsupportedPlatform)?;
    let reporter = ChangeReporter::new(sink);
    let library_path = LOCATIONS
        .launcher
        .native
        .join("conic-nexus")
        .join(library.filename);
    for source in library.sources {
        let download_task = DownloadTask {
            url: source.to_string(),
            file: library_path.clone(),
            size_bytes: Some(library.size),
            checksum: download::Checksum::Sha256(library.sha256.to_string()),
            task_type: download::DownloadTaskType::ConicNexus,
        };
        // Each source gets its own counters, so a failed source does not leave
        // its progress behind for the next one.
        let progress = DownloadState::default();
        let result = download::progress::watch(
            &progress,
            |snapshot| reporter.report(snapshot),
            download::download(&download_task, &progress),
        )
        .await;
        match result {
            Ok(()) => return Ok(()),
            // Name the failing source so "the library never downloads" is
            // attributable, not just an aggregate `AllSourceFailed`.
            Err(error) => log::warn!("The Conic Nexus library source {} failed: {error}", source),
        };
    }
    Err(crate::error::Error::AllSourceFailed)
}

/// # Safety
///
/// When a library is loaded, initialisation routines contained within it are
/// executed. For the purposes of safety, the execution of these routines is
/// conceptually the same calling an unknown foreign function and may impose
/// arbitrary requirements on the caller for the call to be sound.
pub async unsafe fn load_library_from_file<P: AsRef<OsStr> + AsRef<Path>>(
    path: P,
) -> Result<Library> {
    let library = metadata::LIBRARY.ok_or(Error::UnsupportedPlatform)?;
    let mut sha256_hasher = sha2::Sha256::new();
    let file_content = tokio::fs::read(&path).await?;
    sha256_hasher.update(file_content);
    let sha256 = format!("{:02x}", sha256_hasher.finalize());
    let checksum_matched = library.sha256 == sha256;
    if !checksum_matched {
        return Err(crate::error::Error::ChecksumMismatch);
    }
    unsafe { Ok(Library::new(path)?) }
}
