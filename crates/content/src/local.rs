// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Writing a file the user already has into one of an instance's content
//! folders, which is what a dropped archive becomes.

use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::kind::{ContentKind, ContentScope};

/// Copies `source` into the instance's `kind` folder and returns where it landed.
pub fn install_file(instance_id: &str, kind: ContentKind, source: &Path) -> Result<PathBuf> {
    let folder = ContentScope::new(instance_id, kind).folder();
    std::fs::create_dir_all(&folder)?;
    let destination = free_destination(&folder, source);
    std::fs::copy(source, &destination)?;
    Ok(destination)
}

/// Where `source`'s file name is still free inside `folder`.
///
/// A name already taken is numbered rather than replaced: the file on disk may be
/// a version the user chose on a project page, and a drop must not overwrite it
/// without saying so.
pub fn free_destination(folder: &Path, source: &Path) -> PathBuf {
    let name = file_name(source);
    let mut candidate = folder.join(&name);
    let mut suffix = 1;
    while candidate.exists() {
        let numbered = match source
            .extension()
            .map(|extension| extension.to_string_lossy())
        {
            Some(extension) => format!("{} ({suffix}).{extension}", file_stem(source)),
            None => format!("{} ({suffix})", file_stem(source)),
        };
        candidate = folder.join(numbered);
        suffix += 1;
    }
    candidate
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| file_name(path))
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!(
            "conic-local-content-{name}-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create the test folder");
        dir
    }

    #[test]
    fn a_free_name_is_the_file_name() {
        let dir = test_dir("free");
        let destination = free_destination(&dir, Path::new("/elsewhere/sodium-0.6.jar"));
        assert_eq!(destination, dir.join("sodium-0.6.jar"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_taken_name_is_numbered_instead() {
        let dir = test_dir("taken");
        std::fs::write(dir.join("sodium-0.6.jar"), b"").expect("write the first file");
        let destination = free_destination(&dir, Path::new("/elsewhere/sodium-0.6.jar"));
        assert_eq!(destination, dir.join("sodium-0.6 (1).jar"));

        std::fs::write(&destination, b"").expect("write the second file");
        let destination = free_destination(&dir, Path::new("/elsewhere/sodium-0.6.jar"));
        assert_eq!(destination, dir.join("sodium-0.6 (2).jar"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_name_without_an_extension_keeps_the_suffix_inside_the_brackets() {
        let dir = test_dir("extensionless");
        std::fs::write(dir.join("pack"), b"").expect("write the file");
        let destination = free_destination(&dir, Path::new("/elsewhere/pack"));
        assert_eq!(destination, dir.join("pack (1)"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
