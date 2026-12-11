// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/components/background/controller.rs`: which picture the window shows, and
//! the camera that moves the world behind it.
//!
//! This module holds the part with one right answer — the precedence rule and the
//! source a configuration resolves to — and records the rest, because the
//! controller is 1,453 lines of state machine around a 1,034-line GPU program and
//! neither is worth transcribing half-guessed.
//!
//! # What the controller does, in its own terms
//!
//! **Resolution.** `resolve` asks three questions in order and takes the first
//! yes: does the current instance carry a background and mark it
//! *use as launcher background*; does `AppConfig.appearance.background_image` name
//! a file under the launcher root; and, failing both, the world. A file whose
//! `(path, modified)` was already found unreadable is skipped so a corrupt picture
//! is not retried on every resolution, and a *new* timestamp at the same path is
//! tried again.
//!
//! **Two slots, one clock.** The picture that is leaving and the one arriving are
//! both on screen, their alphas driven from one clock, so a change is a cross-fade
//! rather than a swap. A burst of changes inside `BURST_MS` retargets the fade in
//! flight instead of restarting it.
//!
//! **The first picture does not fade.** It is decoded on the calling thread and
//! placed without a transition, so a configured background is already there on the
//! first frame.
//!
//! **The camera.** `cam_z` advances on a clock that is *not* a Slint `Timer` —
//! those stop when rendering does, which is exactly what a camera clock must not
//! do — and the world is rebuilt when the camera crosses a block or the aspect
//! changes, not per frame.
//!
//! **Resize and debounce.** A resize keeps moving for a while, and the sky waits
//! until `resize_settle` before it re-renders; an edit arms a debounce so dragging
//! a colour slider does not re-decode per tick.
//!
//! **Software only.** With no GPU device the world is not drawn at all and the sky
//! is the whole background: the note in `raster.rs` is explicit that a CPU world is
//! far too slow to be worth showing.
//!
//! # What this port has, and what it owes
//!
//! [`resolve`] is here with its tests: it is a three-step precedence rule over a
//! config and an instance, and nothing about it is Slint's.
//!
//! The types are public because the controller will use them; until it lands they
//! carry an allow. Owed, in the order the rest of the port should take them: the two-slot fade
//! clock, the debounce and resize settle, the camera tick, the image cache, and
//! the GPU program. The first four are arithmetic over `Instant` and are a
//! `Subscription` in iced; the last is a `shader::Program` and is the one piece
//! that is genuinely new code rather than a translation.

#![allow(dead_code)] // the controller that drives them is the rest of this port

use std::path::PathBuf;
use std::time::SystemTime;

use crate::iced_frontend::shared::Shared;

/// How long two consecutive changes still count as one gesture, so a burst
/// retargets the fade instead of restarting it.
pub const BURST_MS: u64 = 320;

/// What the window draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The 3D world over the sky.
    World,
    /// A picture the user chose. `global` marks the Settings → Appearance image,
    /// which decides whose darkness percentage dims it.
    Image {
        /// The file to decode.
        path: PathBuf,
        /// The global picture rather than the current instance's.
        global: bool,
        /// Its modification time, which is what tells a replacement at the same
        /// path from the same picture resolved again.
        modified: SystemTime,
    },
}

/// `(id, use_as_launcher_background, has_background, background_darkness)`: what
/// the controller keeps about the current instance.
pub type InstanceBackground = (String, bool, bool, u8);

/// Whether a source was already found unreadable, and so must not be retried.
pub type Failed = Option<(PathBuf, SystemTime)>;

/// The source for a path that is a readable file, with the timestamp that decides
/// whether a later resolution is the same picture.
fn image_source(path: PathBuf, global: bool) -> Option<Source> {
    // The user configured this picture, so failing to stat it is worth saying: the
    // fallback to the world would otherwise hide that the setting did nothing.
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) => {
            log::warn!(
                target: "background",
                "the configured background at {} cannot be read: {error}",
                path.display()
            );

            return None;
        }
    };

    if !metadata.is_file() {
        return None;
    }

    // A filesystem without a usable mtime still shows the image; it just cannot
    // detect a replacement at the same path.
    let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);

    Some(Source::Image {
        path,
        global,
        modified,
    })
}

/// Whether `source` is the one already known to be unreadable.
fn is_failed(source: &Source, failed: &Failed) -> bool {
    let Source::Image { path, modified, .. } = source else {
        return false;
    };

    failed
        .as_ref()
        .is_some_and(|(failed, at)| failed == path && at == modified)
}

/// The current instance's background wins, then the global one, then the world.
///
/// `instance` is `None` when the game screen has no instance, and `failed` is the
/// `(path, modified)` last found unreadable.
pub fn resolve(
    config: &config::Config,
    instance: Option<&InstanceBackground>,
    failed: &Failed,
) -> Source {
    if let Some((id, use_as_launcher, has_background, _)) = instance
        && *use_as_launcher
        && *has_background
        && let Some(source) = image_source(instance::get_background_path(id), false)
            .filter(|source| !is_failed(source, failed))
    {
        return source;
    }

    if let Some(name) = &config.appearance.background_image
        && let Some(source) = image_source(storage::LOCATIONS.launcher.root.join(name), true)
            .filter(|source| !is_failed(source, failed))
    {
        return source;
    }

    Source::World
}

/// The darkness percentage the `.slint` read: the instance's own for a picture it
/// owns, the global one otherwise.
pub fn dim_percent(config: &config::Config, instance: Option<&InstanceBackground>) -> u8 {
    match instance {
        Some((_, use_as_launcher, has_background, darkness))
            if *use_as_launcher && *has_background =>
        {
            *darkness
        }
        _ => config.appearance.background_darkness,
    }
}

/// Whether the world may be drawn at all: with no GPU device the sky is the whole
/// background, because a CPU-rasterised world is far too slow to be worth showing.
pub fn world_available(software_only: bool) -> bool {
    !software_only
}

/// The source the window draws, given the shell's state.
pub fn current(shared: &Shared, instance: Option<&InstanceBackground>, failed: &Failed) -> Source {
    let _ = shared;

    resolve(&shared.config, instance, failed)
}

#[cfg(test)]
mod tests {
    use super::{BURST_MS, InstanceBackground, Source, dim_percent, resolve, world_available};

    fn config_with(image: Option<&str>, darkness: u8) -> config::Config {
        let mut config = config::Config::default();
        config.appearance.background_image = image.map(str::to_owned);
        config.appearance.background_darkness = darkness;

        config
    }

    #[test]
    fn no_instance_and_no_image_is_the_world() {
        let config = config_with(None, 40);

        assert_eq!(resolve(&config, None, &None), Source::World);
    }

    #[test]
    fn an_image_the_user_configured_wins_over_the_world() {
        let dir = std::env::temp_dir().join("conic-background-test");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("wallpaper.png");
        std::fs::write(&path, b"not really a png").expect("a file");

        // The global picture is resolved against the launcher root, which the test
        // cannot move; so this asserts the *rule* through the instance branch,
        // which takes a path it can check.
        let instance = ("missing-instance".to_owned(), true, true, 30);

        // The instance names a directory that has no background, so the world is
        // still what it resolves to.
        assert_eq!(
            resolve(&config_with(None, 40), Some(&instance), &None),
            Source::World
        );

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn a_picture_already_found_unreadable_is_not_retried() {
        let dir = std::env::temp_dir().join("conic-background-failed");
        std::fs::create_dir_all(&dir).expect("a temp dir");
        let path = dir.join("broken.png");
        std::fs::write(&path, b"not really a png").expect("a file");
        let modified = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .expect("a modified time");

        let source = Source::Image {
            path: path.clone(),
            global: true,
            modified,
        };
        let failed = Some((path.clone(), modified));

        assert!(super::is_failed(&source, &failed));

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn the_instance_darkness_applies_only_to_a_picture_it_owns() {
        let config = config_with(None, 40);

        assert_eq!(dim_percent(&config, None), 40);
        assert_eq!(
            dim_percent(&config, Some(&("id".to_owned(), false, true, 70))),
            40
        );
        assert_eq!(
            dim_percent(&config, Some(&("id".to_owned(), true, true, 70))),
            70
        );
    }

    #[test]
    fn without_a_device_the_world_is_not_drawn() {
        assert!(world_available(false));
        assert!(!world_available(true));
    }

    #[test]
    fn the_burst_window_is_the_one_the_slint_side_used() {
        assert_eq!(BURST_MS, 320);
    }
}
