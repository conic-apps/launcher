// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Which launch targets a version accepts.
//!
//! The game grew two mechanisms for this: `--server`/`--port` from 13w16a to
//! 23w13a, and `--quickPlay*` from 23w14a on. The second also adds worlds and
//! Realms, which the first never had. The boundary is a property of the version
//! chain, so it is computed once while resolving rather than guessed from a
//! version string at the call site.

use serde::Serialize;
use serde_json::Value;

use crate::model::{MinecraftVersion, Version};

/// The first snapshot whose client parses `--server`/`--port` (13w16a). The
/// release after it is 1.6.1.
const SERVER_ARGUMENTS_SINCE: &str = "2013-04-21";

/// The first snapshot with the `--quickPlay*` arguments (23w14a), released as
/// 1.20.
const QUICK_PLAY_SINCE: &str = "2023-04-05";

/// How far a version can take a launch target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum QuickJoinSupport {
    /// Neither a world nor a server can be entered on launch.
    #[default]
    Unsupported,
    /// `--server`/`--port`: a server only.
    ServersOnly,
    /// `--quickPlayMultiplayer`/`--quickPlaySingleplayer`: either one.
    WorldsAndServers,
}

/// Reads the capability out of the resolution chain, which is ordered leaf to
/// root.
pub(crate) fn from_chain(chain: &[Version]) -> QuickJoinSupport {
    // The root is the vanilla version even for a loader profile, so its id and
    // release date are the ones the boundaries describe.
    let Some(root) = chain.last() else {
        return QuickJoinSupport::Unsupported;
    };
    // Alpha and Beta predate `--server`; their release dates are old enough that
    // the date checks already reject them, but a hand-edited JSON need not be.
    if matches!(root.r#type.as_deref(), Some("old_alpha" | "old_beta")) {
        return QuickJoinSupport::Unsupported;
    }

    let released = release_date(root);
    if chain.iter().any(has_quick_play_argument)
        || released.is_some_and(|date| date >= QUICK_PLAY_SINCE)
    {
        return QuickJoinSupport::WorldsAndServers;
    }

    // 1.5.2 was released after 13w16a but has no `--server`, so its date alone
    // would put it on the wrong side of the boundary.
    if released.is_some_and(|date| date >= SERVER_ARGUMENTS_SINCE)
        && !is_release_before_1_6_1(&root.id)
    {
        return QuickJoinSupport::ServersOnly;
    }

    QuickJoinSupport::Unsupported
}

/// The `releaseTime` date, in the `YYYY-MM-DD` form all Mojang version JSONs
/// use, so the boundaries above can be compared as strings.
fn release_date(version: &Version) -> Option<&str> {
    version
        .release_time
        .as_deref()
        .and_then(|time| time.get(..10))
}

fn is_release_before_1_6_1(id: &str) -> bool {
    match id.parse::<MinecraftVersion>() {
        Ok(MinecraftVersion::Release(major, minor, patch)) => {
            (major, minor, patch.unwrap_or(0)) < (1, 6, 1)
        }
        // A modded or hand-written id does not name a release, so the date is
        // the only evidence left.
        _ => false,
    }
}

/// A version JSON carries the argument as either a plain string or an object
/// whose `value` the rules gate.
fn has_quick_play_argument(version: &Version) -> bool {
    version
        .arguments
        .as_ref()
        .and_then(|arguments| arguments.game.as_ref())
        .is_some_and(|arguments| arguments.iter().any(argument_names_quick_play))
}

fn argument_names_quick_play(argument: &Value) -> bool {
    match argument {
        Value::String(value) => value.starts_with("--quickPlay"),
        Value::Object(fields) => fields.get("value").is_some_and(value_names_quick_play),
        _ => false,
    }
}

fn value_names_quick_play(value: &Value) -> bool {
    match value {
        Value::String(value) => value.starts_with("--quickPlay"),
        Value::Array(values) => values.iter().any(value_names_quick_play),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(id: &str, release_time: &str, version_type: &str) -> Version {
        serde_json::from_str(&format!(
            r#"{{"id":"{id}","releaseTime":"{release_time}","type":"{version_type}"}}"#
        ))
        .expect("version json")
    }

    fn support(chain: &[Version]) -> QuickJoinSupport {
        from_chain(chain)
    }

    #[test]
    fn five_twenty_two_predates_the_server_arguments() {
        // Its release date is later than 13w16a, so the id is what rejects it.
        assert_eq!(
            support(&[version("1.5.2", "2013-04-25T15:45:00+00:00", "release")]),
            QuickJoinSupport::Unsupported
        );
    }

    #[test]
    fn one_six_one_is_the_first_release_with_server_arguments() {
        assert_eq!(
            support(&[version("1.6.1", "2013-06-24T00:00:00+00:00", "release")]),
            QuickJoinSupport::ServersOnly
        );
        assert_eq!(
            support(&[version("13w16a", "2013-04-21T12:49:30+00:00", "snapshot")]),
            QuickJoinSupport::ServersOnly
        );
    }

    #[test]
    fn the_last_versions_before_quick_play_only_serve_servers() {
        assert_eq!(
            support(&[version("1.19.4", "2023-03-14T12:56:18+00:00", "release")]),
            QuickJoinSupport::ServersOnly
        );
        assert_eq!(
            support(&[version("23w13a", "2023-03-29T13:54:16+00:00", "snapshot")]),
            QuickJoinSupport::ServersOnly
        );
    }

    #[test]
    fn quick_play_starts_at_23w14a_and_covers_later_releases() {
        for (id, released) in [
            ("23w14a", "2023-04-05T12:05:17+00:00"),
            ("1.20", "2023-06-02T08:36:17+00:00"),
            ("1.21.8", "2025-07-17T12:04:02+00:00"),
            ("26.3", "2026-09-15T11:23:02+00:00"),
        ] {
            assert_eq!(
                support(&[version(id, released, "release")]),
                QuickJoinSupport::WorldsAndServers,
                "{id}"
            );
        }
    }

    #[test]
    fn a_loader_profile_inherits_the_root_version_evidence() {
        // The leaf's id is not a Minecraft version and it has no release date.
        let leaf: Version = serde_json::from_str(r#"{"id":"1.20.1-fabric"}"#).expect("leaf");
        let root = version("1.20.1", "2023-06-12T13:25:51+00:00", "release");
        assert_eq!(support(&[leaf, root]), QuickJoinSupport::WorldsAndServers);
    }

    #[test]
    fn quick_play_arguments_are_evidence_even_without_a_release_date() {
        let json = r#"{
            "id": "custom",
            "arguments": { "game": [
                { "rules": [{ "action": "allow", "features": { "has_quick_plays_support": true } }],
                  "value": ["--quickPlayMultiplayer", "${quickPlayMultiplayer}"] }
            ] }
        }"#;
        let custom: Version = serde_json::from_str(json).expect("custom version");
        assert_eq!(support(&[custom]), QuickJoinSupport::WorldsAndServers);
    }

    #[test]
    fn a_plain_quick_play_argument_is_evidence_too() {
        let json = r#"{"id":"custom","arguments":{"game":["--quickPlaySingleplayer","x"]}}"#;
        let custom: Version = serde_json::from_str(json).expect("custom version");
        assert_eq!(support(&[custom]), QuickJoinSupport::WorldsAndServers);
    }

    #[test]
    fn old_alpha_and_beta_are_never_supported() {
        assert_eq!(
            support(&[version("a1.2.6", "2010-12-03T00:00:00+00:00", "old_alpha")]),
            QuickJoinSupport::Unsupported
        );
        assert_eq!(
            support(&[version("b1.7.3", "2011-07-08T00:00:00+00:00", "old_beta")]),
            QuickJoinSupport::Unsupported
        );
    }

    #[test]
    fn a_version_without_evidence_is_unsupported() {
        let custom: Version = serde_json::from_str(r#"{"id":"custom"}"#).expect("custom version");
        assert_eq!(support(&[custom]), QuickJoinSupport::Unsupported);
        assert_eq!(support(&[]), QuickJoinSupport::Unsupported);
    }
}
