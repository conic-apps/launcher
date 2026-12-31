// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use once_cell::sync::Lazy;
use os_info::{Type, Version};
use serde::{Deserialize, Serialize};

pub static PLATFORM_INFO: Lazy<PlatformInfo> = Lazy::new(PlatformInfo::new);

#[cfg(windows)]
pub const DELIMITER: &str = ";";
#[cfg(not(windows))]
pub const DELIMITER: &str = ":";

/// Strips the Windows `\\?\` UNC prefix added by [`std::fs::canonicalize`].
///
/// Some programs (e.g. Java) do not understand extended-length paths,
/// so this helper reverts the prefix while keeping the resolved absolute path.
#[cfg(windows)]
pub fn strip_unc_prefix(path: std::path::PathBuf) -> std::path::PathBuf {
    let s = path.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(stripped) => std::path::PathBuf::from(stripped),
        None => path,
    }
}

#[cfg(not(windows))]
pub fn strip_unc_prefix(path: std::path::PathBuf) -> std::path::PathBuf {
    path
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum OsArch {
    X64,
    X86,
    Mips,
    PowerPC,
    PowerPC64,
    Arm,
    Aarch64,
    Unknown,
}

/// Groups the detailed `os_info` types (Ubuntu, Windows 10, …) into the
/// families the rest of the app branches on.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum OsFamily {
    Windows,
    Linux,
    Macos,
    FreeBsd,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct PlatformInfo {
    /// The real hardware CPU architecture, detected at runtime via `os_info`.
    pub arch: OsArch,
    pub os_type: Type,
    pub os_family: OsFamily,
    pub os_version: Version,
    pub edition: Option<String>,
}

impl PlatformInfo {
    /// # Panics
    /// Panics if the OS is not supported by the program.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let os_family = if cfg!(target_os = "windows") {
            OsFamily::Windows
        } else if cfg!(target_os = "linux") {
            OsFamily::Linux
        } else if cfg!(target_os = "macos") {
            OsFamily::Macos
        } else if cfg!(target_os = "freebsd") {
            OsFamily::FreeBsd
        } else {
            panic!("Sorry, but this program does not support your system!")
        };
        let os_info = os_info::get();
        let arch = match parse_arch(os_info.architecture()) {
            OsArch::Unknown => parse_arch(Some(std::env::consts::ARCH)),
            known => known,
        };
        let info = Self {
            arch,
            os_family,
            os_version: os_info.version().to_owned(),
            os_type: os_info.os_type(),
            edition: os_info.edition().map(|x| x.to_owned()),
        };
        // The one line that answers "what did the launcher think it was running
        // on". The app logs the family separately, but not the version, edition
        // or arch — and `main` writes no log before this is first touched.
        log::info!(
            "Platform: {} {} ({:?}, edition {:?}, arch {:?})",
            info.os_type,
            info.os_version,
            info.os_family,
            info.edition,
            info.arch
        );
        info
    }
}

impl std::fmt::Display for OsFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OsFamily::Windows => f.write_str("windows"),
            OsFamily::Linux => f.write_str("linux"),
            OsFamily::Macos => f.write_str("macos"),
            OsFamily::FreeBsd => f.write_str("freebsd"),
        }
    }
}

/// Best-effort mapping from the system locale to a bundled launcher language.
pub fn get_system_language() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_else(|| {
        log::debug!("the system locale could not be read; falling back to en-US");
        "en-US".to_string()
    });
    language_from_locale(&locale)
}

/// [`get_system_language`] for a locale tag, e.g. `zh-Hant-TW`.
fn language_from_locale(locale: &str) -> &'static str {
    let locale = locale.replace('_', "-");
    let parts: Vec<&str> = locale.split('-').collect();

    let language = parts
        .first()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    // The language code is the first part, so every subtag is looked for after it:
    // matching the whole list finds the language code itself, which is also two
    // letters long, and every region would then read as "the language".
    let script = parts
        .iter()
        .skip(1)
        .find(|p| p.len() == 4)
        .map(|s| s.to_ascii_lowercase());
    let region = parts
        .iter()
        .skip(1)
        .find(|p| p.len() == 2 || p.len() == 3)
        .map(|s| s.to_ascii_lowercase());

    match language.as_str() {
        "zh" => match script.as_deref() {
            Some("hant") => "zh_tw",
            Some("hans") => "zh_cn",
            _ => match region.as_deref() {
                Some("tw") | Some("hk") | Some("mo") => "zh_tw",
                _ => "zh_cn",
            },
        },
        "en" => "en_us",
        "ja" => "ja_jp",
        "ko" => "ko_kr",
        "de" => "de_de",
        "fr" => "fr_fr",
        "es" => "es_es",
        "pt" => "pt_br",
        "ru" => "ru_ru",
        "tr" => "tr_tr",
        "pl" => "pl_pl",
        _ => "en_us",
    }
}

fn parse_arch(arch_str: Option<&str>) -> OsArch {
    // An unrecognised architecture silently becomes `Unknown`, and that changes
    // three separate decisions: the memory heuristics, the `arch` segment of the
    // update artifact name, and which native libraries a game gets. So the raw
    // string is recorded — nothing else would explain the outcome.
    if let Some(raw) = arch_str
        && !matches!(
            raw,
            "x86_64"
                | "amd64"
                | "i386"
                | "i686"
                | "x86"
                | "mips"
                | "powerpc"
                | "powerpc64"
                | "arm"
                | "armv7l"
                | "armv7"
                | "armhf"
                | "aarch64"
                | "arm64"
                | "riscv64"
                | "s390x"
                | "loongarch64"
        )
    {
        log::warn!("the architecture was reported as {raw:?}, which is not recognised");
    }
    match arch_str {
        Some("x86_64") | Some("amd64") => OsArch::X64,
        Some("i386") | Some("i686") | Some("x86") => OsArch::X86,
        Some("mips") => OsArch::Mips,
        Some("powerpc") => OsArch::PowerPC,
        Some("powerpc64") => OsArch::PowerPC64,
        Some("arm") | Some("armv7l") | Some("armv7") | Some("armhf") => OsArch::Arm,
        Some("aarch64") | Some("arm64") => OsArch::Aarch64,
        _ => OsArch::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_known_architecture_names_map_to_their_variant() {
        assert_eq!(parse_arch(Some("x86_64")), OsArch::X64);
        assert_eq!(parse_arch(Some("amd64")), OsArch::X64);
        assert_eq!(parse_arch(Some("i386")), OsArch::X86);
        assert_eq!(parse_arch(Some("i686")), OsArch::X86);
        assert_eq!(parse_arch(Some("aarch64")), OsArch::Aarch64);
        assert_eq!(parse_arch(Some("arm64")), OsArch::Aarch64);
        assert_eq!(parse_arch(Some("armv7l")), OsArch::Arm);
        assert_eq!(parse_arch(Some("armhf")), OsArch::Arm);
    }

    #[test]
    fn an_unknown_or_missing_name_is_unknown() {
        assert_eq!(parse_arch(Some("riscv64")), OsArch::Unknown);
        assert_eq!(parse_arch(None), OsArch::Unknown);
    }

    #[test]
    fn a_system_locale_maps_to_a_bundled_language() {
        for (tag, expected) in [
            // A region is all a POSIX locale keeps, so `zh` has to be decided on it.
            ("zh-TW", "zh_tw"),
            ("zh-HK", "zh_tw"),
            ("zh-MO", "zh_tw"),
            ("zh-CN", "zh_cn"),
            ("zh-SG", "zh_cn"),
            ("zh", "zh_cn"),
            // A script subtag settles it on its own.
            ("zh-Hant-TW", "zh_tw"),
            ("zh-Hant", "zh_tw"),
            ("zh-Hans-CN", "zh_cn"),
            ("en-US", "en_us"),
            ("en", "en_us"),
            ("ja-JP", "ja_jp"),
            ("ko-KR", "ko_kr"),
            ("de-DE", "de_de"),
            ("fr-FR", "fr_fr"),
            ("es-ES", "es_es"),
            ("pt-BR", "pt_br"),
            ("ru-RU", "ru_ru"),
            ("tr-TR", "tr_tr"),
            ("pl-PL", "pl_pl"),
            // Anything else is English rather than a guess.
            ("nl-NL", "en_us"),
        ] {
            assert_eq!(language_from_locale(tag), expected, "for {tag}");
        }
    }
}
