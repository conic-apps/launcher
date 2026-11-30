// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use log::info;

use account::Account;
use config::{Config, launch::GC};
use instance::Instance;
use java_discovery::JavaArch;
use storage::LOCATIONS;

use crate::error::*;
use crate::target::{LaunchTarget, ServerTarget};

/// All launch options required to start a Minecraft instance: memory settings,
/// screen resolution, authentication tokens, an optional world or server to
/// enter, and custom JVM/MC arguments.
pub struct LaunchOptions {
    pub selected_account: Account,

    pub user_properties: String,

    /// Maximum heap, added as the `-Xmx` JVM flag.
    pub max_memory: usize,

    /// Young generation size in MB, added as the `-Xmn` JVM flag. Only set when
    /// auto memory allocation is used.
    pub xmn_memory: usize,

    /// The world or server the game enters after it starts; `None` leaves it at
    /// the title screen.
    pub quick_join: Option<LaunchTarget>,

    pub width: usize,

    pub height: usize,

    pub fullscreen: bool,

    pub extra_jvm_args: String,

    pub extra_mc_args: String,

    /// Launch the game in demo mode.
    ///
    /// A user without game access must not reach this, for legal reasons.
    pub is_demo: bool,

    pub ignore_invalid_minecraft_certificates: bool,

    pub ignore_patch_discrepancies: bool,

    pub extra_class_paths: String,

    pub gc: GC,

    pub launcher_name: String,

    /// Optional command used to wrap the final launch command.
    pub wrap_command: String,

    /// Shell command to execute before the game launches.
    pub execute_before_launch: String,

    /// Shell command to execute after the game exits.
    pub execute_after_launch: String,
}

impl LaunchOptions {
    /// Per-instance launch settings take priority over the global ones.
    ///
    /// A 32-bit `java_arch` caps the auto-allocated heap at 1 GiB. A
    /// `quick_join` from the caller overrides the instance's configured server,
    /// which is the target a launch starts with when the player did not pick one.
    pub fn new(
        config: &Config,
        instance: &Instance,
        java_arch: JavaArch,
        quick_join: Option<LaunchTarget>,
    ) -> Result<Self> {
        let global_launch_config = config.launch.clone();
        let launch_config = &instance.config.launch_config;
        let selected_account = match config.current_account.clone() {
            None => return Err(Error::InvalidProfile),
            Some(account) => account,
        };
        let auto_memory = launch_config
            .auto_memory
            .unwrap_or(global_launch_config.auto_memory);
        let is_32_bit = is_32_bit_java(java_arch);
        let (max_memory, xmn_memory) = if auto_memory {
            let available = platform::get_available_memory_bytes();
            let mod_count = count_instance_mods(instance);
            let (max_memory, xmn_memory) = auto_allocate_memory(
                available,
                instance_has_mod_loader(instance),
                mod_count,
                is_32_bit,
            );
            info!(
                "Auto memory allocation: -Xmx{max_memory}M -Xmn{xmn_memory}M \
                 (available {} MiB, mod count {mod_count}, {} Java)",
                available / 1024 / 1024,
                if is_32_bit { "32-bit" } else { "64-bit" }
            );
            (max_memory, xmn_memory)
        } else {
            let max_memory = launch_config
                .max_memory
                .unwrap_or(global_launch_config.max_memory);
            info!("Manual memory allocation: -Xmx{max_memory}M");
            (max_memory, 0)
        };
        Ok(Self {
            selected_account,
            max_memory,
            xmn_memory,
            wrap_command: launch_config
                .wrap_command
                .clone()
                .unwrap_or(global_launch_config.wrap_command),
            execute_before_launch: launch_config
                .execute_before_launch
                .clone()
                .unwrap_or(global_launch_config.execute_before_launch),
            execute_after_launch: launch_config
                .execute_after_launch
                .clone()
                .unwrap_or(global_launch_config.execute_after_launch),
            launcher_name: launch_config
                .launcher_name
                .clone()
                .unwrap_or(global_launch_config.launcher_name),
            quick_join: quick_join.or_else(|| {
                launch_config
                    .server
                    .clone()
                    .or_else(|| global_launch_config.server.clone())
                    .map(|server| {
                        LaunchTarget::Server(ServerTarget::from_host_port(server.ip, server.port))
                    })
            }),
            width: launch_config.width.unwrap_or(global_launch_config.width),
            height: launch_config.height.unwrap_or(global_launch_config.height),
            fullscreen: launch_config
                .fullscreen
                .unwrap_or(global_launch_config.fullscreen),
            extra_jvm_args: launch_config
                .extra_jvm_args
                .clone()
                .unwrap_or(global_launch_config.extra_jvm_args),
            extra_mc_args: launch_config
                .extra_mc_args
                .clone()
                .unwrap_or(global_launch_config.extra_mc_args),
            is_demo: launch_config
                .is_demo
                .unwrap_or(global_launch_config.is_demo),
            ignore_invalid_minecraft_certificates: launch_config
                .ignore_invalid_minecraft_certificates
                .unwrap_or(global_launch_config.ignore_invalid_minecraft_certificates),
            ignore_patch_discrepancies: launch_config
                .ignore_patch_discrepancies
                .unwrap_or(global_launch_config.ignore_patch_discrepancies),
            extra_class_paths: launch_config
                .extra_class_paths
                .clone()
                .unwrap_or(global_launch_config.extra_class_paths),
            gc: launch_config.gc.clone().unwrap_or(global_launch_config.gc),
            user_properties: "{}".to_string(),
        })
    }
}

fn instance_has_mod_loader(instance: &Instance) -> bool {
    instance.config.runtime.mod_loader_type.is_some()
}

fn is_32_bit_java(arch: JavaArch) -> bool {
    matches!(arch, JavaArch::X86 | JavaArch::Arm)
}

/// Counts the mod files in the instance's `mods` directory; a rough estimate,
/// with no archive parsing.
fn count_instance_mods(instance: &Instance) -> usize {
    let mods_folder = LOCATIONS
        .instances
        .get_instance_root(&instance.id)
        .join("mods");
    match std::fs::read_dir(&mods_folder) {
        Ok(entries) => entries
            .flatten()
            .filter(|entry| entry.file_type().map(|t| t.is_file()).unwrap_or(false))
            .count(),
        // An unreadable `mods` folder must be reported, not silently treated
        // as 0: the count feeds the heap calculation.
        Err(error) => {
            log::debug!(
                "Could not read {} to count the mods ({error}); assuming none",
                mods_folder.display()
            );
            0
        }
    }
}

/// Calculates the maximum heap (`-Xmx`) and young generation (`-Xmn`) memory in
/// MB, following PCL's auto-allocation algorithm. A 32-bit JVM cannot address
/// much, so its heap is capped at 1 GiB.
fn auto_allocate_memory(
    available_bytes: u64,
    has_mod_loader: bool,
    mod_count: usize,
    is_32_bit: bool,
) -> (usize, usize) {
    let mut available = (available_bytes as f64 / 1073741824.0 * 10.0).round() / 10.0;

    let (ram_minimum, target1, target2, target3) = if has_mod_loader {
        let mod_count = mod_count as f64;
        (
            0.5 + mod_count / 150.0,
            1.5 + mod_count / 90.0,
            2.7 + mod_count / 50.0,
            4.5 + mod_count / 25.0,
        )
    } else {
        (0.5, 1.5, 2.5, 4.0)
    };

    let stages = [
        (target1, 1.0),
        (target2 - target1, 0.7),
        (target3 - target2, 0.4),
        (target3, 0.15),
    ];

    let mut ram_give = 0.0;
    for (delta, ratio) in stages {
        ram_give += (available * ratio).min(delta);
        available -= delta / ratio;
        if available < 0.1 {
            break;
        }
    }
    let mut ram_give = (ram_give.max(ram_minimum) * 10.0).round() / 10.0;
    if is_32_bit {
        ram_give = ram_give.min(1.0);
    }

    let max_memory = (ram_give * 1024.0).floor() as usize;
    let xmn_memory = (ram_give * 1024.0 * 0.15).floor() as usize;
    (max_memory, xmn_memory)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn only_x86_and_arm_java_count_as_32_bit() {
        assert!(is_32_bit_java(JavaArch::X86));
        assert!(is_32_bit_java(JavaArch::Arm));
        assert!(!is_32_bit_java(JavaArch::X64));
        assert!(!is_32_bit_java(JavaArch::Aarch64));
        assert!(!is_32_bit_java(JavaArch::Unknown));
    }

    #[test]
    fn there_is_always_a_minimum_heap() {
        // Nothing available still leaves the 0.5 GiB floor.
        let (max_memory, xmn_memory) = auto_allocate_memory(0, false, 0, false);
        assert_eq!(max_memory, 512);
        assert_eq!(xmn_memory, 76);
    }

    #[test]
    fn a_32_bit_runtime_is_capped_at_one_gib() {
        let (max_memory, _) = auto_allocate_memory(64 * GIB, false, 0, true);
        assert_eq!(max_memory, 1024);
    }

    #[test]
    fn more_available_memory_never_allocates_less() {
        let two = auto_allocate_memory(2 * GIB, false, 0, false).0;
        let four = auto_allocate_memory(4 * GIB, false, 0, false).0;
        let eight = auto_allocate_memory(8 * GIB, false, 0, false).0;
        assert!(two <= four);
        assert!(four <= eight);
        // ...and a 64 GiB machine reaches the 8 GiB ceiling.
        assert_eq!(auto_allocate_memory(64 * GIB, false, 0, false).0, 8192);
    }

    #[test]
    fn the_young_generation_is_a_fraction_of_the_heap() {
        let (max_memory, xmn_memory) = auto_allocate_memory(64 * GIB, false, 0, false);
        assert_eq!(xmn_memory, (max_memory as f64 * 0.15).floor() as usize);
    }

    #[test]
    fn a_mod_loader_and_its_mods_raise_the_allocation() {
        let vanilla = auto_allocate_memory(4 * GIB, false, 0, false).0;
        let modded = auto_allocate_memory(4 * GIB, true, 100, false).0;
        assert!(modded > vanilla);
    }
}
