// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use log::info;

use account::Account;
use download::DownloadConfig;
use instance::{GC, Instance};
use java_discovery::JavaArch;
use storage::LOCATIONS;
use sysinfo::System;

use crate::target::LaunchTarget;

/// The launch options a launch runs with, after the instance's overrides have
/// been applied over the launcher's own.
pub struct LaunchOptions {
    pub account: Account,

    pub memory: MemoryAllocation,

    /// The world or server the game enters after it starts; `None` leaves it at
    /// the title screen.
    pub quick_join: Option<LaunchTarget>,

    pub width: usize,

    pub height: usize,

    pub fullscreen: bool,

    pub extra_jvm_args: String,

    pub extra_mc_args: String,

    pub is_demo: bool,

    pub ignore_invalid_minecraft_certificates: bool,

    pub ignore_patch_discrepancies: bool,

    pub extra_class_paths: String,

    pub gc: GC,

    pub launcher_name: String,

    pub wrap_command: String,

    pub execute_before_launch: String,

    pub execute_after_launch: String,

    pub skip_check_files: bool,

    pub prefer_mojang_java: bool,

    pub disabled_java_runtimes: Vec<String>,

    pub download: DownloadConfig,
}

/// How the game's heap is allocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryAllocation {
    /// Allocate from the available memory and the instance's mod count.
    Auto,
    /// Use the given maximum heap in MB.
    Manual(usize),
}

/// The heap sizes the game runs with.
#[derive(Clone, Copy)]
pub struct MemorySizes {
    /// Maximum heap, added as the `-Xmx` JVM flag.
    pub max_memory: usize,

    /// Young generation size in MB, added as the `-Xmn` JVM flag. Only set when
    /// auto memory allocation is used.
    pub xmn_memory: usize,
}

impl MemoryAllocation {
    /// Resolves the heap sizes for a launch.
    ///
    /// A 32-bit `java_arch` caps the auto-allocated heap at 1 GiB.
    pub fn resolve(self, instance: &Instance, java_arch: JavaArch) -> MemorySizes {
        let (max_memory, xmn_memory) = match self {
            Self::Auto => {
                let is_32_bit = is_32_bit_java(java_arch);
                let available = get_available_memory_bytes();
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
            }
            Self::Manual(max_memory) => {
                info!("Manual memory allocation: -Xmx{max_memory}M");
                (max_memory, 0)
            }
        };
        MemorySizes {
            max_memory,
            xmn_memory,
        }
    }
}

fn instance_has_mod_loader(instance: &Instance) -> bool {
    instance.config.runtime.mod_loader_type.is_some()
}

fn is_32_bit_java(arch: JavaArch) -> bool {
    matches!(arch, JavaArch::X86 | JavaArch::Arm)
}

/// Returns the currently available physical memory in bytes.
///
/// This is the memory that can be immediately handed over to the game without
/// swapping, similar to the `ullAvailPhys` field of `GlobalMemoryStatusEx`.
fn get_available_memory_bytes() -> u64 {
    let mut system = System::new();
    system.refresh_memory();
    let available = system.available_memory();
    // Zero means `sysinfo` could not read the host at all, and the automatic
    // heap calculation then computes an `-Xmx` of zero — the game starts and
    // immediately fails, with nothing in the log to connect the two.
    if available == 0 {
        log::warn!("the available system memory could not be read (reported as 0 bytes)");
    }
    available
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
    fn a_manual_allocation_keeps_its_heap_and_has_no_young_generation() {
        let sizes = MemoryAllocation::Manual(3072).resolve(&Instance::default(), JavaArch::X64);
        assert_eq!(sizes.max_memory, 3072);
        assert_eq!(sizes.xmn_memory, 0);
    }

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
