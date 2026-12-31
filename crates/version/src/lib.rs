// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Parsing and resolution of the Minecraft `version.json` format.
//!
//! The resolver follows `inheritsFrom` up to the root version and merges each
//! level's libraries, arguments and metadata into a single [`ResolvedVersion`].

use once_cell::sync::Lazy;
use serde::Serialize;
use serde_json::Value;
use std::{collections::HashMap, fs::read_to_string, path::PathBuf};

use storage::MinecraftLocation;

pub mod argument;
mod checks;
mod error;
mod library;
mod model;
pub mod natives;
mod quick_join;

pub use crate::model::*;
use argument::*;
pub use error::*;
pub use library::*;
pub use natives::NativesManifest;
pub use quick_join::QuickJoinSupport;

/// Options controlling how [`resolve_version_with_options`] handles platform
/// native library patching.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResolveOptions {
    /// When `true`, skips automatic LWJGL / native library patching and uses
    /// the raw entries from `version.json`.
    pub disable_auto_lwjgl_patch: bool,
}

static DEFAULT_GAME_ARGS: Lazy<Vec<String>> = Lazy::new(|| {
    vec![
        "--username".to_string(),
        "${auth_player_name}".to_string(),
        "--version".to_string(),
        "${version_name}".to_string(),
        "--gameDir".to_string(),
        "${game_directory}".to_string(),
        "--assetsDir".to_string(),
        "${assets_root}".to_string(),
        "--assetIndex".to_string(),
        "${asset_index}".to_string(),
        "--uuid".to_string(),
        "${auth_uuid}".to_string(),
        "--accessToken".to_string(),
        "${auth_access_token}".to_string(),
        "--clientId".to_string(),
        "${clientid}".to_string(),
        "--xuid".to_string(),
        "${auth_xuid}".to_string(),
        "--userType".to_string(),
        "${user_type}".to_string(),
        "--versionType".to_string(),
        "${version_type}".to_string(),
        "--width".to_string(),
        "${resolution_width}".to_string(),
        "--height".to_string(),
        "${resolution_height}".to_string(),
    ]
});

// Every entry is one raw argv word: the launch script quotes them for its
// shell, so quoting here too would leave the quotes in the word and turn
// `-Djava.library.path=…` into something `java` reads as the main class.
static DEFAULT_JVM_ARGS: Lazy<Vec<String>> = Lazy::new(|| {
    vec![
        "-Djava.library.path=${natives_directory}".to_string(),
        "-Djna.tmpdir=${natives_directory}".to_string(),
        "-Dorg.lwjgl.system.SharedLibraryExtractPath=${natives_directory}".to_string(),
        "-Dio.netty.native.workdir=${natives_directory}".to_string(),
        "-Dminecraft.launcher.brand=${launcher_name}".to_string(),
        "-Dminecraft.launcher.version=${launcher_version}".to_string(),
        "-Dfile.encoding=UTF-8".to_string(),
        "-Dsun.stdout.encoding=UTF-8".to_string(),
        "-Dsun.stderr.encoding=UTF-8".to_string(),
        "-Djava.rmi.server.useCodebaseOnly=true".to_string(),
        "-XX:MaxInlineSize=420".to_string(),
        "-XX:-UseAdaptiveSizePolicy".to_string(),
        "-XX:-OmitStackTraceInFastThrow".to_string(),
        "-XX:-DontCompileHugeMethods".to_string(),
        "-Dcom.sun.jndi.rmi.object.trustURLCodebase=false".to_string(),
        "-Dcom.sun.jndi.cosnaming.object.trustURLCodebase=false".to_string(),
        "-Dlog4j2.formatMsgNoLookups=true".to_string(),
        "-cp".to_string(),
        "${classpath}".to_string(),
    ]
});

/// A merged inheritance chain with its libraries, arguments and asset index
/// ready to launch.
#[derive(Clone, Serialize, Default)]
pub struct ResolvedVersion {
    pub id: String,
    pub game_arguments: Vec<String>,
    pub jvm_arguments: Vec<String>,
    pub main_class: Option<String>,
    pub asset_index: Option<AssetIndex>,
    pub assets: Option<String>,
    pub downloads: HashMap<String, Download>,
    pub libraries: Vec<ResolvedLibrary>,
    pub minimum_launcher_version: i32,
    pub release_time: Option<String>,
    pub time: Option<String>,
    pub version_type: Option<String>,
    pub logging: HashMap<String, Logging>,
    pub java_version: JavaVersion,

    /// The world and server targets the game accepts on launch, which differs
    /// by version.
    pub quick_join: QuickJoinSupport,

    /// The first element is this version's direct parent and the last is the
    /// root Minecraft version.
    pub inheritances: Vec<String>,

    /// The matching chain of json paths, in the same order as [`Self::inheritances`].
    pub path_chain: Vec<PathBuf>,
}

impl ResolvedVersion {
    fn join_jvm_arguments(
        &mut self,
        arguments: &Option<Arguments>,
        enabled_features: &[String],
    ) -> &mut Self {
        if self.minimum_launcher_version < 21 {
            self.jvm_arguments = DEFAULT_JVM_ARGS.clone();
            return self;
        }
        if let Some(arguments) = arguments
            && let Some(raw_jvm_arguments) = &arguments.jvm
        {
            let resolved_arguments = resolve_arguments(raw_jvm_arguments, enabled_features);
            self.jvm_arguments.extend(resolved_arguments);
        }
        self
    }
    fn join_game_arguments(
        &mut self,
        arguments: Option<Arguments>,
        enabled_features: &[String],
    ) -> &mut Self {
        if let Some(arguments) = arguments
            && let Some(raw_game_arguments) = arguments.game
        {
            let resolved_arguments = resolve_arguments(&raw_game_arguments, enabled_features);
            self.game_arguments.extend(resolved_arguments);
        }
        self
    }

    // A version that names no game arguments of its own — neither
    // `arguments.game` nor the legacy `minecraftArguments` — has nothing to
    // start the game with, so the defaults are a fallback rather than an
    // addition to them. Prepended to a legacy line, `--username` lands in the
    // argv slot where those versions read the player name.
    fn join_default_game_arguments(&mut self) -> &mut Self {
        if self.game_arguments.is_empty() {
            self.game_arguments = DEFAULT_GAME_ARGS.clone();
        }
        self
    }
    fn join_id(&mut self, id: String) -> &mut Self {
        if !id.is_empty() {
            self.id = id
        }
        self
    }
    fn join_minimum_launcher_version(&mut self, version: Option<i32>) -> &mut Self {
        self.minimum_launcher_version =
            std::cmp::max(version.unwrap_or(0), self.minimum_launcher_version);
        self
    }
    fn join_release_time(&mut self, release_time: Option<String>) -> &mut Self {
        if release_time.is_some() {
            self.time = release_time
        }
        self
    }
    fn join_time(&mut self, time: Option<String>) -> &mut Self {
        if time.is_some() {
            self.time = time
        }
        self
    }
    fn join_logging(&mut self, logging: Option<HashMap<String, Logging>>) -> &mut Self {
        if let Some(logging) = logging
            && !logging.is_empty()
        {
            self.logging = logging
        };
        self
    }
    fn join_assets(&mut self, assets: Option<String>) -> &mut Self {
        if assets.is_some() {
            self.assets = assets
        }
        self
    }
    fn join_version_type(&mut self, version_type: Option<String>) -> &mut Self {
        if version_type.is_some() {
            self.version_type = version_type
        }
        self
    }
    fn join_main_class(&mut self, main_class: Option<String>) -> &mut Self {
        if main_class.is_some() {
            self.main_class = main_class
        }
        self
    }

    /// Version jsons before `minimumLauncherVersion 21` carry their game
    /// arguments as one whitespace-separated string, and loader options like
    /// Forge's `--tweakClass` would otherwise be dropped. Repeated options
    /// collapse to their last occurrence because joptsimple single-value specs
    /// reject them.
    fn join_minecraft_arguments(&mut self, minecraft_arguments: &Option<String>) -> &mut Self {
        if let Some(minecraft_arguments) = minecraft_arguments {
            let mut combined = std::mem::take(&mut self.game_arguments);
            combined.extend(
                minecraft_arguments
                    .split_whitespace()
                    .map(std::string::ToString::to_string),
            );
            self.game_arguments = collapse_duplicate_options(combined);
        }
        self
    }
    fn join_java_version(&mut self, java_version: Option<JavaVersion>) -> &mut Self {
        if let Some(java_version) = java_version {
            self.java_version = java_version
        }
        self
    }
    fn join_asset_index(&mut self, asset_index: Option<AssetIndex>) -> &mut Self {
        if asset_index.is_some() {
            self.asset_index = asset_index
        }
        self
    }
    fn join_downloads(&mut self, downloads: Option<HashMap<String, Download>>) -> &mut Self {
        if let Some(downloads) = downloads {
            self.downloads.extend(downloads)
        }
        self
    }
    fn join_libraries(
        &mut self,
        libraries: Option<Vec<Value>>,
        manifest: Option<&NativesManifest>,
    ) -> Result<&mut Self> {
        if let Some(libraries) = libraries {
            let resolved = resolve_libraries_with_options(libraries, manifest)?;
            self.libraries.splice(0..0, resolved);
        }
        Ok(self)
    }
}

/// Resolves a Minecraft version JSON, walking its `inheritsFrom` chain and
/// merging each version into the result.
///
/// Pass an empty `enabled_features` when the result is not used to launch the
/// game.
pub fn resolve_version(
    version: &Version,
    minecraft: &MinecraftLocation,
    enabled_features: &[String],
) -> Result<ResolvedVersion> {
    resolve_version_with_options(
        version,
        minecraft,
        enabled_features,
        ResolveOptions::default(),
    )
}

/// Like [`resolve_version`], but honours [`ResolveOptions`] such as disabling
/// automatic LWJGL/native library patching.
pub fn resolve_version_with_options(
    version: &Version,
    minecraft: &MinecraftLocation,
    enabled_features: &[String],
    options: ResolveOptions,
) -> Result<ResolvedVersion> {
    let manifest =
        (!options.disable_auto_lwjgl_patch).then(NativesManifest::load_cached_or_embedded);
    let mut inherits_from = version.inherits_from.clone();
    let versions_folder = &minecraft.versions;
    let mut versions = Vec::new();
    let mut resolved_version = ResolvedVersion::default();
    versions.push(version.clone());
    // The chain is walked from the leaf up to the root, and every level is a
    // separate file that can independently be missing, truncated or shaped
    // differently. `debug!` records which chain was walked, because a resolution
    // failure names neither the file nor the level.
    log::debug!(
        "resolving {} from {}",
        version.id,
        versions_folder.display()
    );
    while let Some(inherits_from_unwrap) = inherits_from {
        resolved_version
            .inheritances
            .push(inherits_from_unwrap.clone());

        let path = versions_folder
            .join(inherits_from_unwrap.clone())
            .join(format!("{}.json", inherits_from_unwrap.clone()));
        resolved_version.path_chain.push(path.clone());
        log::debug!("  inherits from {}", path.display());
        // The path travels with the error: without it a three-deep chain reports
        // the same message whichever of the three files is at fault.
        let version_json = read_to_string(&path).map_err(|error| {
            log::error!("could not read {}: {error}", path.display());
            error
        })?;
        let version_json: Version = serde_json::from_str(&version_json).map_err(|error| {
            log::error!("{} is not a version json: {error}", path.display());
            error
        })?;

        versions.push(version_json.clone());
        inherits_from = version_json.inherits_from;
    }

    // Computed from the raw chain: the resolved argument list has already been
    // filtered by `enabled_features`, which drops the gated `--quickPlay*`
    // entries and would make the check depend on the caller's feature flags.
    let quick_join = quick_join::from_chain(&versions);

    while let Some(version) = versions.pop() {
        resolved_version
            .join_id(version.id)
            .join_minimum_launcher_version(version.minimum_launcher_version)
            .join_release_time(version.release_time)
            .join_time(version.time)
            .join_logging(version.logging)
            .join_assets(version.assets)
            .join_version_type(version.r#type)
            .join_main_class(version.main_class)
            .join_java_version(version.java_version)
            .join_asset_index(version.asset_index)
            .join_downloads(version.downloads)
            .join_jvm_arguments(&version.arguments, enabled_features)
            .join_game_arguments(version.arguments, enabled_features)
            .join_minecraft_arguments(&version.minecraft_arguments)
            .join_libraries(version.libraries, manifest.as_ref())?;
    }
    resolved_version.quick_join = quick_join;
    resolved_version.join_default_game_arguments();
    // Self contained legacy loader jsons (no `inheritsFrom`) carry every
    // library inline and reference assets only by index name. Hydrate the
    // asset index metadata from the sibling vanilla json so asset completion
    // keeps working; missing it is not fatal because completion skips absent
    // indexes.
    if resolved_version.inheritances.is_empty()
        && resolved_version.asset_index.is_none()
        && let Some(assets) = resolved_version.assets.clone()
    {
        let path = versions_folder.join(&assets).join(format!("{assets}.json"));
        // Best-effort by design, but not silent: this path exists *because* the
        // loader json is self-contained, and a failure here means asset completion
        // quietly stops resolving resources with nothing but a missing file to
        // show for it.
        match read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|raw| {
                serde_json::from_str::<Version>(&raw).map_err(|error| format!("{raw}: {error}"))
            }) {
            Ok(vanilla_json) => {
                if let Some(asset_index) = vanilla_json.asset_index {
                    resolved_version.asset_index = Some(asset_index);
                } else {
                    log::debug!(
                        "{} carries no asset index of its own to borrow",
                        path.display()
                    );
                }
            }
            Err(error) => log::debug!(
                "could not take the asset index from {}: {error}",
                path.display()
            ),
        }
    }
    let standalone = resolved_version.inheritances.is_empty();
    // The validation says *that* a version json is unusable but never *why*, and
    // there are four separate reasons here. A hand-edited or exotic loader json
    // would otherwise report a bare "Bad Version JSON".
    let missing: &[&str] = if resolved_version.main_class.is_none() {
        &["mainClass"]
    } else if resolved_version.libraries.is_empty() {
        &["libraries"]
    } else if !standalone && resolved_version.asset_index.is_none() {
        &["assetIndex"]
    } else if !standalone && resolved_version.downloads.is_empty() {
        &["downloads"]
    } else {
        &[]
    };
    if !missing.is_empty() {
        log::error!(
            "{} resolved without {} (resolved from {} via {:#?})",
            version.id,
            missing.join(" or "),
            versions_folder.display(),
            resolved_version.inheritances
        );
        return Err(Error::InvalidVersionJson);
    }
    log::debug!(
        "{} resolved: {} librar{}, assets from {:?}",
        version.id,
        resolved_version.libraries.len(),
        if resolved_version.libraries.len() == 1 {
            "y"
        } else {
            "ies"
        },
        resolved_version.asset_index.as_ref().map(|index| &index.id)
    );
    Ok(resolved_version)
}

/// Collapses repeated command line options into their last occurrence while
/// keeping the position of their first appearance. Options that the game
/// legitimately accepts multiple times, such as `--tweakClass`, accumulate
/// all of their values instead.
fn collapse_duplicate_options(arguments: Vec<String>) -> Vec<String> {
    const REPEATABLE_OPTIONS: [&str; 1] = ["--tweakClass"];
    let mut option_order: Vec<String> = Vec::new();
    let mut option_values: HashMap<String, Vec<String>> = HashMap::new();
    let mut leading_values: Vec<String> = Vec::new();
    let mut current_option: Option<String> = None;
    for argument in arguments {
        if argument.starts_with("--") {
            if !option_order.contains(&argument) {
                option_order.push(argument.clone());
            } else if !REPEATABLE_OPTIONS.contains(&argument.as_str())
                && let Some(existing) = option_values.get_mut(&argument)
            {
                existing.clear();
            }
            option_values.entry(argument.clone()).or_default();
            current_option = Some(argument);
        } else if let Some(option) = &current_option {
            option_values
                .entry(option.clone())
                .or_default()
                .push(argument);
        } else {
            leading_values.push(argument);
        }
    }
    let mut collapsed = leading_values;
    for option in option_order {
        collapsed.push(option.clone());
        if let Some(values) = option_values.get(&option) {
            collapsed.extend(values.iter().cloned());
        }
    }
    collapsed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collapse(arguments: &[&str]) -> Vec<String> {
        collapse_duplicate_options(arguments.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn distinct_options_are_left_alone() {
        assert_eq!(
            collapse(&["--a", "1", "--b", "2"]),
            ["--a", "1", "--b", "2"]
        );
    }

    #[test]
    fn a_repeated_option_keeps_its_first_position_and_last_value() {
        // launchwrapper's single-value specs reject the option twice, so only
        // the last value survives, where the option first appeared.
        assert_eq!(collapse(&["--a", "1", "--a", "2"]), ["--a", "2"]);
        assert_eq!(
            collapse(&["--a", "1", "--b", "2", "--a", "3"]),
            ["--a", "3", "--b", "2"]
        );
    }

    #[test]
    fn tweak_class_accumulates_every_value() {
        assert_eq!(
            collapse(&["--tweakClass", "a", "--tweakClass", "b"]),
            ["--tweakClass", "a", "b"]
        );
    }

    #[test]
    fn bare_values_before_the_first_option_stay_at_the_front() {
        assert_eq!(collapse(&["foo", "--a", "1"]), ["foo", "--a", "1"]);
    }

    #[test]
    fn joining_minecraft_arguments_collapses_duplicates() {
        let mut resolved = ResolvedVersion::default();
        resolved.join_minecraft_arguments(&Some("--a 1 --a 2 --b 3".to_string()));
        assert_eq!(resolved.game_arguments, ["--a", "2", "--b", "3"]);
    }

    #[test]
    fn a_default_jvm_argument_is_never_pre_quoted() {
        // Versions below `minimumLauncherVersion 21` get their JVM arguments
        // from here, and the launch script adds the shell quoting. A quote that
        // is part of the word itself survives that and stops the JVM from
        // recognising the option, so the game never starts.
        for argument in DEFAULT_JVM_ARGS.iter() {
            assert!(!argument.contains('"'), "{argument} is pre-quoted");
        }
    }

    #[test]
    fn defaults_only_fill_a_version_that_names_no_game_arguments() {
        let mut legacy = ResolvedVersion::default();
        legacy.join_minecraft_arguments(&Some(
            "${auth_player_name} ${auth_session} --gameDir ${game_directory}".to_string(),
        ));
        legacy.join_default_game_arguments();
        assert_eq!(
            legacy.game_arguments,
            [
                "${auth_player_name}",
                "${auth_session}",
                "--gameDir",
                "${game_directory}"
            ]
        );

        let mut silent = ResolvedVersion::default();
        silent.join_default_game_arguments();
        assert_eq!(silent.game_arguments, DEFAULT_GAME_ARGS.clone());
    }

    #[test]
    fn joining_minimum_launcher_version_keeps_the_highest() {
        let mut resolved = ResolvedVersion::default();
        resolved
            .join_minimum_launcher_version(Some(21))
            .join_minimum_launcher_version(Some(5));
        assert_eq!(resolved.minimum_launcher_version, 21);
    }
}
