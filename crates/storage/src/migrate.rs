// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Directory relocation helpers for storage root changes.

use std::path::Path;

/// Moves every entry of `from` into `to`, leaving `skip_entries` behind.
///
/// A same-filesystem move uses `rename`; a cross-device move falls back to a
/// recursive copy followed by removal. Any entry that already exists in `to` is
/// preserved rather than overwritten, and nested source/destination paths are
/// treated as a warned no-op.
pub fn migrate_directory(from: &Path, to: &Path, skip_entries: &[&str]) -> std::io::Result<()> {
    if from == to {
        return Ok(());
    }
    if to.starts_with(from) || from.starts_with(to) {
        log::warn!(
            "not moving nested locations ({} and {})",
            from.display(),
            to.display()
        );
        return Ok(());
    }

    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skip_entries
            .iter()
            .any(|skipped| name.to_string_lossy() == *skipped)
        {
            continue;
        }
        let destination = to.join(&name);
        if destination.exists() {
            continue;
        }
        let source = entry.path();
        if std::fs::rename(&source, &destination).is_ok() {
            continue;
        }
        copy_recursively(&source, &destination)?;
        if source.is_dir() {
            std::fs::remove_dir_all(&source)?;
        } else {
            std::fs::remove_file(&source)?;
        }
    }

    Ok(())
}

fn copy_recursively(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy_recursively(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from, to)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::migrate_directory;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "conic-storage-migrate-{label}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn skips_named_entries_and_preserves_existing_destination_files() {
        let root = temp_dir("skip-preserve");
        let from = root.join("from");
        let to = root.join("to");
        std::fs::create_dir_all(from.join("logs")).expect("logs dir");
        std::fs::create_dir_all(&to).expect("to dir");
        std::fs::write(from.join("logs/latest.log"), "log").expect("log file");
        std::fs::write(from.join("config.toml"), "old").expect("old config");
        std::fs::write(from.join("accounts.json"), "accounts").expect("accounts");
        std::fs::write(to.join("config.toml"), "new").expect("new config");

        migrate_directory(&from, &to, &["logs"]).expect("migrate");

        assert!(from.join("logs/latest.log").exists());
        assert!(!to.join("logs").exists());
        assert_eq!(
            std::fs::read_to_string(to.join("config.toml")).expect("read config"),
            "new"
        );
        assert_eq!(
            std::fs::read_to_string(to.join("accounts.json")).expect("read accounts"),
            "accounts"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_same_or_nested_paths() {
        let root = temp_dir("nested");
        let from = root.join("data");
        std::fs::create_dir_all(&from).expect("from dir");
        std::fs::write(from.join("file.txt"), "ok").expect("file");

        migrate_directory(&from, &from, &[]).expect("same");
        migrate_directory(&from, &from.join("child"), &[]).expect("nested");

        assert!(from.join("file.txt").exists());
        assert!(!from.join("child").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
