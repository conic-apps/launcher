// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::fmt;

use serde::{Deserialize, Serialize};

/// A server the game enters automatically at launch.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Server {
    pub ip: String,
    /// Optional port number of the server, default is 25565.
    pub port: Option<u16>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Default, Debug, PartialEq, Eq)]
pub enum GC {
    Serial,
    Parallel,
    #[default]
    G1,
    Z,
}

#[derive(Clone, Deserialize, Serialize)]
pub enum ModLoaderType {
    Fabric,
    Quilt,
    Forge,
    Neoforge,
}

impl fmt::Display for ModLoaderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fabric => write!(f, "Fabric"),
            Self::Quilt => write!(f, "Quilt"),
            Self::Forge => write!(f, "Forge"),
            Self::Neoforge => write!(f, "Neoforge"),
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Default)]
pub struct InstanceRuntime {
    pub minecraft: String,

    pub mod_loader_type: Option<ModLoaderType>,

    pub mod_loader_version: Option<String>,
}

/// How this instance launches; its fields override the global launch config.
#[derive(Clone, Deserialize, Serialize, Default)]
pub struct InstanceLaunchConfig {
    pub enable_instance_specific_settings: bool,

    /// Overrides the built-in Java environment.
    pub java_path: Option<String>,

    pub auto_memory: Option<bool>,

    /// Maximum heap in MB; emitted to the JVM as `-Xmx`.
    pub max_memory: Option<usize>,

    pub server: Option<Server>,

    pub width: Option<usize>,

    pub height: Option<usize>,

    pub fullscreen: Option<bool>,

    pub extra_jvm_args: Option<String>,

    pub extra_mc_args: Option<String>,

    pub is_demo: Option<bool>,

    /// Adds `-Dfml.ignoreInvalidMinecraftCertificates=true` to the JVM args.
    pub ignore_invalid_minecraft_certificates: Option<bool>,

    /// Adds `-Dfml.ignorePatchDiscrepancies=true` to the JVM args.
    pub ignore_patch_discrepancies: Option<bool>,

    pub extra_class_paths: Option<String>,

    pub gc: Option<GC>,

    pub launcher_name: Option<String>,

    pub wrap_command: Option<String>,

    pub execute_before_launch: Option<String>,

    pub execute_after_launch: Option<String>,

    pub skip_check_files: Option<bool>,

    pub quit_app_after_launch: Option<bool>,

    pub disable_auto_lwjgl_patch: Option<bool>,

    pub use_system_glfw: Option<bool>,

    pub use_system_openal: Option<bool>,

    pub custom_native_library_dir: Option<String>,
}

#[derive(Clone, Deserialize, Serialize, Default)]
pub struct InstanceConfig {
    pub name: String,

    pub icon: Option<String>,

    pub runtime: InstanceRuntime,

    #[serde(default)]
    pub group: Option<Vec<String>>,

    #[serde(default)]
    pub launch_config: InstanceLaunchConfig,

    #[serde(default)]
    pub use_as_launcher_background: bool,

    /// How much this instance's background is darkened, as a percentage, when
    /// used as the launcher background. Not shared with the global
    /// `appearance.background_darkness`.
    #[serde(default)]
    pub background_darkness: u8,
}

impl InstanceConfig {
    pub fn new(instance_name: &str, minecraft_version: &str) -> Self {
        Self {
            name: instance_name.to_string(),
            icon: None,
            runtime: InstanceRuntime {
                minecraft: minecraft_version.to_string(),
                mod_loader_type: None,
                mod_loader_version: None,
            },
            group: None,
            launch_config: InstanceLaunchConfig::default(),
            use_as_launcher_background: false,
            background_darkness: 0,
        }
    }
}
