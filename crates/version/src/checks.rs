// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use platform::{OsArch, OsFamily, PLATFORM_INFO};
use regex::Regex;
use serde_json::Value;

/// Checks whether the rules allow the entry on the current OS platform and
/// enabled features. Matching rules are applied in order, so the last match
/// wins; an empty rule list is allowed, a non-empty one defaults to disallowed.
pub(crate) fn check_allowed(rules: Vec<Value>, enabled_features: &[String]) -> bool {
    check_allowed_for(
        &rules,
        enabled_features,
        PLATFORM_INFO.os_family,
        PLATFORM_INFO.arch,
        &PLATFORM_INFO.os_version.to_string(),
    )
}

pub(crate) fn check_allowed_for(
    rules: &[Value],
    enabled_features: &[String],
    os_family: OsFamily,
    arch: OsArch,
    os_version: &str,
) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut allow = false;
    for rule in rules {
        let action = if let Some(action) = rule["action"].as_str() {
            action == "allow"
        } else {
            continue;
        };
        let os_passed = check_os_for(rule, os_family, arch, os_version);
        let features_passed = check_features(rule, enabled_features);
        if os_passed && features_passed {
            allow = action
        }
    }
    allow
}

pub(crate) fn normalized_os_name(os_family: OsFamily) -> &'static str {
    match os_family {
        OsFamily::Windows => "windows",
        OsFamily::Linux => "linux",
        OsFamily::Macos => "osx",
        OsFamily::FreeBsd => "freebsd",
    }
}

pub(crate) fn arch_matches(host: OsArch, rule_arch: &str) -> bool {
    match host {
        OsArch::X64 => matches!(rule_arch, "x64" | "x86_64" | "amd64"),
        OsArch::X86 => matches!(rule_arch, "x86" | "i386" | "i686"),
        OsArch::Mips => rule_arch == "mips",
        OsArch::PowerPC => rule_arch == "powerpc",
        OsArch::PowerPC64 => rule_arch == "powerpc64",
        OsArch::Arm => matches!(rule_arch, "arm" | "arm32" | "armv7" | "armv7l" | "armhf"),
        OsArch::Aarch64 => matches!(rule_arch, "aarch64" | "arm64"),
        OsArch::Unknown => rule_arch == "unknown",
    }
}

#[cfg(test)]
pub(crate) fn check_os(rule: &Value) -> bool {
    check_os_for(
        rule,
        PLATFORM_INFO.os_family,
        PLATFORM_INFO.arch,
        &PLATFORM_INFO.os_version.to_string(),
    )
}

pub(crate) fn check_os_for(
    rule: &Value,
    os_family: OsFamily,
    arch: OsArch,
    os_version: &str,
) -> bool {
    let normalized_os_family = normalized_os_name(os_family);
    if let Some(os) = rule["os"].as_object() {
        let name_check_passed = if let Some(name) = os.get("name") {
            if let Some(name) = name.as_str() {
                normalized_os_family == name
            } else {
                true
            }
        } else {
            true
        };
        let version_check_passed = if let Some(version) = os.get("version") {
            if let Some(version) = version.as_str() {
                let regex = match Regex::new(version) {
                    Ok(regex) => regex,
                    // The rule is `disallow` when the pattern does not match, so an
                    // uncompilable pattern *excludes* the library. That is the same
                    // outcome as "this library is for another OS", which is how a
                    // typo in a loader's `os.version` ends up as a missing library
                    // at launch rather than as anything on screen.
                    Err(error) => {
                        log::warn!(
                            "a rule's os.version pattern {version:?} is not a valid regex \
                             ({error}); the library it guards will be excluded"
                        );
                        return false;
                    }
                };
                regex.is_match(os_version)
            } else {
                true
            }
        } else {
            true
        };
        let arch_check_passed = if let Some(rule_arch) = os.get("arch") {
            if let Some(rule_arch) = rule_arch.as_str() {
                arch_matches(arch, rule_arch)
            } else {
                true
            }
        } else {
            true
        };
        name_check_passed && version_check_passed && arch_check_passed
    } else {
        true
    }
}

pub(crate) fn check_features(rule: &Value, enabled_features: &[String]) -> bool {
    if let Some(features) = rule["features"].as_object() {
        let mut enabled_features_iter = enabled_features.iter();
        features
            .iter()
            .filter(|x| enabled_features_iter.any(|y| x.0 == y) && x.1.as_bool().unwrap_or(false))
            .collect::<Vec<_>>()
            .len()
            == features.len()
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn allowed(rules: Vec<Value>) -> bool {
        check_allowed(rules, &[])
    }

    #[test]
    fn no_rules_means_allowed() {
        assert!(allowed(Vec::new()));
    }

    #[test]
    fn an_unmatched_non_empty_rule_list_is_disallowed() {
        // A rule with no action is skipped, but the non-empty list still
        // defaults to disallowed.
        assert!(!allowed(vec![json!({ "os": { "name": "windows" } })]));
    }

    #[test]
    fn the_last_matching_rule_wins() {
        assert!(allowed(vec![
            json!({ "action": "disallow" }),
            json!({ "action": "allow" }),
        ]));
        assert!(!allowed(vec![
            json!({ "action": "allow" }),
            json!({ "action": "disallow" }),
        ]));
    }

    #[test]
    fn a_feature_rule_needs_the_feature_enabled() {
        let rules = || vec![json!({ "action": "allow", "features": { "demo": true } })];
        assert!(!check_allowed(rules(), &[]));
        assert!(check_allowed(rules(), &["demo".to_string()]));
    }

    #[test]
    fn a_feature_disabled_by_the_rule_never_matches() {
        let rule = json!({ "features": { "demo": false } });
        assert!(!check_features(&rule, &["demo".to_string()]));
        // An empty feature map is vacuously satisfied.
        assert!(check_features(&json!({ "features": {} }), &[]));
        // No features key at all is always satisfied.
        assert!(check_features(&json!({ "action": "allow" }), &[]));
    }

    #[test]
    fn the_os_rule_is_checked_against_this_machine() {
        let current = normalized_os_name(PLATFORM_INFO.os_family);
        assert!(check_os(&json!({ "os": { "name": current } })));
        assert!(!check_os(
            &json!({ "os": { "name": "definitely-not-this-os" } })
        ));
    }

    #[test]
    fn freebsd_and_arm_arch_aliases_are_evaluated_accurately() {
        assert!(check_os_for(
            &json!({ "os": { "name": "freebsd" } }),
            OsFamily::FreeBsd,
            OsArch::X64,
            "14.2"
        ));
        assert!(!check_os_for(
            &json!({ "os": { "name": "linux" } }),
            OsFamily::FreeBsd,
            OsArch::X64,
            "14.2"
        ));
        assert!(check_os_for(
            &json!({ "os": { "name": "linux", "arch": "arm64" } }),
            OsFamily::Linux,
            OsArch::Aarch64,
            "6.6"
        ));
        assert!(check_os_for(
            &json!({ "os": { "name": "linux", "arch": "arm32" } }),
            OsFamily::Linux,
            OsArch::Arm,
            "6.6"
        ));
    }

    #[test]
    fn a_rule_without_an_os_key_matches_everywhere() {
        assert!(check_os(&json!({ "action": "allow" })));
    }
}
