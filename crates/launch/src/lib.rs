// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch pipeline: turning an installed instance into a running Minecraft
//! process.
//!
//! [`launch`] runs the whole pipeline — file completion, version resolution, Java
//! selection, authlib-injector setup, the argument list and the launch script —
//! and reports progress through the [`LaunchSink`] the caller hands in.
//!
//! The process outlives the call: [`launch`] returns once the game is up and the
//! process is registered in [`running`]. Cancelling a launch in progress means
//! aborting the task that awaits [`launch`]; stopping a running game goes through
//! [`running::terminate`], which takes the session's whole process tree.

use std::{
    process::{Command, Stdio},
    str::FromStr,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use log::{debug, error, info};
use serde::Serialize;
use uuid::Uuid;

use complete::complete_files;
use options::MemorySizes;
use script::generate_launch_script;

use account::Account;
use download::progress::{DownloadSnapshot, DownloadState};
use instance::Instance;
use java_discovery::ResolveJavaOptions;
use platform::{OsFamily, PLATFORM_INFO};
use shared::{ChangeReporter, Sink};
use statistics::{StatisticsProfile, record_launch};
use storage::LOCATIONS;
use version::{ResolveOptions, Version, resolve_version_with_options};

mod complete;
pub mod crash;
pub mod error;
mod options;
pub mod running;
mod script;
mod target;

pub use error::*;
pub use options::{LaunchOptions, MemoryAllocation};
pub use target::{LaunchTarget, ServerTarget};

/// What a launch reports, in the order it reports it.
#[derive(Debug, Clone, PartialEq)]
pub enum LaunchProgress {
    Prepare,
    InstallAuthlibInjector(DownloadSnapshot),
    CompleteFiles(DownloadSnapshot),
    GenerateScriptlet,
    WaitForLaunch,
    LogSettingUser,
    LogLwjglVersion,
    LogOpenALLoaded,
    LogTextureLoaded,
}

/// The output port [`launch`] reports through.
pub type LaunchSink = Sink<LaunchProgress>;

#[derive(Clone, Serialize)]
pub struct Log {
    #[serde(rename = "instanceName")]
    pub instance_id: Uuid,

    pub content: String,
}

/// Launches a Minecraft instance, returning the spawned process's PID.
///
/// The caller aborts the task to cancel a launch in progress.
pub async fn launch(options: LaunchOptions, instance: Instance, sink: LaunchSink) -> Result<u32> {
    let reporter = Arc::new(ChangeReporter::new(sink));
    reporter.report(LaunchProgress::Prepare);
    info!(
        "Starting Minecraft client, instance: {}",
        instance.config.name
    );
    print_instance_info(&instance);
    let minecraft_location = LOCATIONS.minecraft.clone();

    if options.skip_check_files {
        info!("File checking disabled by user")
    } else {
        let progress = DownloadState::default();
        reporter.report(LaunchProgress::CompleteFiles(progress.snapshot()));
        download::progress::watch(
            &progress,
            |snapshot| reporter.report(LaunchProgress::CompleteFiles(snapshot)),
            complete_files(
                &instance,
                &minecraft_location,
                progress.clone(),
                options.prefer_mojang_java,
                options.disable_auto_lwjgl_patch,
                &options.download,
            ),
        )
        .await?;
    }

    info!("Generating startup parameters");
    // The id becomes the resolved one here, after the whole `inheritsFrom`
    // chain has been walked, so log that rather than only the requested id.
    let requested_version_id = instance.get_version_id()?;
    info!(
        "Resolving {requested_version_id} from {}",
        minecraft_location.root.display()
    );
    if !options.disable_auto_lwjgl_patch {
        install::natives::refresh_manifest().await;
    }
    let version_json_path = minecraft_location.get_version_json(&requested_version_id);
    let raw_version_json = tokio::fs::read_to_string(&version_json_path).await?;
    let resolved_version = resolve_version_with_options(
        &Version::from_str(&raw_version_json)?,
        &minecraft_location,
        &[],
        ResolveOptions {
            disable_auto_lwjgl_patch: options.disable_auto_lwjgl_patch,
        },
    )?;
    info!(
        "Resolved {} to {} (main class {:?})",
        requested_version_id, resolved_version.id, resolved_version.main_class
    );
    info!(
        "The game wants Java {} (component {})",
        resolved_version.java_version.major_version, resolved_version.java_version.component
    );
    let resolved_java = java_discovery::resolve_java_executable(&ResolveJavaOptions {
        instance_java_path: instance.config.launch_config.java_path.clone(),
        prefer_mojang_java: options.prefer_mojang_java,
        disabled_java_runtimes: options.disabled_java_runtimes.clone(),
        required_major_version: resolved_version.java_version.major_version as u32,
        mojang_component: resolved_version.java_version.component.clone(),
    })
    .await?;
    reporter.report(LaunchProgress::GenerateScriptlet);
    let game_assets = install::vanilla::materialize_legacy_assets(
        &minecraft_location,
        &LOCATIONS.instances.get_instance_root(&instance.id),
        resolved_version.assets.as_deref(),
    )
    .await;
    let memory = options.memory.resolve(&instance, resolved_java.arch);
    info!(
        "Quick join: {:?} with target {:?}",
        resolved_version.quick_join, options.quick_join
    );
    if let Account::Yggdrasil(account) = &options.account {
        // The module this calls logs nothing, so a failed injector install would
        // otherwise be silent.
        log::info!(
            "Ensuring the authlib-injector is current for the Yggdrasil account {}",
            account.identifier
        );
        let progress = DownloadState::default();
        reporter.report(LaunchProgress::InstallAuthlibInjector(progress.snapshot()));
        download::progress::watch(
            &progress,
            |snapshot| reporter.report(LaunchProgress::InstallAuthlibInjector(snapshot)),
            install::authlib_injector::ensure_latest(&progress),
        )
        .await?;
    }
    let launch_script = generate_launch_script(
        &minecraft_location,
        &instance,
        &options,
        memory,
        &resolved_java,
        &resolved_version,
        &game_assets,
    )
    .await?;

    let result = spawn_minecraft_process(
        launch_script,
        options,
        memory,
        instance,
        resolved_java.version,
        reporter,
    )
    .await;
    if let Err(e) = &result {
        error!("Failed to spawn Minecraft process: {e}");
    }
    result
}

fn print_instance_info(instance: &Instance) {
    info!("------------- Instance runtime config -------------");
    info!("-> Minecraft: {}", instance.config.runtime.minecraft);
    match &instance.config.runtime.mod_loader_type {
        Some(x) => info!("-> Mod loader: {x}"),
        None => info!("-> Mod loader: none"),
    };
    match &instance.config.runtime.mod_loader_version {
        Some(x) => info!("-> Mod loader version: {x}"),
        None => info!("-> Mod loader version: none"),
    };
}

/// Writes and runs the platform-specific launch script, streaming the game's
/// stdout to latch the start markers reported through `reporter`.
async fn spawn_minecraft_process(
    launch_script: String,
    launch_options: LaunchOptions,
    memory: MemorySizes,
    instance: Instance,
    java_version: Option<String>,
    reporter: Arc<ChangeReporter<LaunchProgress>>,
) -> Result<u32> {
    let instance_root = LOCATIONS.instances.get_instance_root(&instance.id);
    let script_path = match PLATFORM_INFO.os_family {
        OsFamily::Windows => instance_root.join(".cache").join("conic-launch.bat"),
        _ => instance_root.join(".cache").join("conic-launch.sh"),
    };
    if let Some(script_path_parent) = script_path.parent() {
        std::fs::create_dir_all(script_path_parent)?;
    }
    std::fs::write(&script_path, launch_script)?;
    info!("The startup script is written to {}", script_path.display());

    #[cfg(target_os = "windows")]
    let minecraft_process = {
        let mut command = std::process::Command::new(script_path);
        command.creation_flags(0x08000000);
        command
    }
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;
    #[cfg(not(target_os = "windows"))]
    let minecraft_process = {
        info!("Running chmod +x {}", script_path.display());
        let mut chmod = Command::new("chmod");
        chmod.args(["+x", script_path.to_string_lossy().to_string().as_ref()]);
        // A failed `chmod` (read-only mount, filesystem without the bit) leaves
        // a non-executable script whose only symptom is the shell spawn failing.
        let chmod_status = chmod.status()?;
        if !chmod_status.success() {
            log::warn!(
                "chmod +x {} failed with {chmod_status}; the script may not be executable",
                script_path.display()
            );
        }
        // Run via POSIX `sh` rather than `bash`: the script only uses POSIX
        // syntax and FreeBSD (as well as minimal Linux images) does not ship
        // `bash` in base.
        let mut command = std::process::Command::new("sh");
        command.arg(script_path);
        command
    }
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;
    reporter.report(LaunchProgress::WaitForLaunch);
    info!("Spawning minecraft process");
    let pid = minecraft_process.id();
    // Latched by the stdout watcher on any of the three markers the wait below
    // breaks on, so the launch task does not read the reporter's own last value.
    let game_up = Arc::new(AtomicBool::new(false));
    let watcher_reporter = Arc::clone(&reporter);
    let watcher_game_up = Arc::clone(&game_up);
    // The process outlives this call. `running::register` owns it from here:
    // it takes the stdout and stderr pipes, watches them to EOF, and reaps and
    // forgets the session on exit.
    let exit_watch = running::register(
        instance.clone(),
        crash::LaunchInfo {
            max_memory_mb: memory.max_memory,
            java_version: java_version.unwrap_or_default(),
        },
        minecraft_process,
        move |line| {
            debug!("[{pid}] {line}");
            if line.contains("Setting user:") {
                info!("The game reported {line}");
                watcher_reporter.report(LaunchProgress::LogSettingUser);
            }
            if line.to_lowercase().contains("lwjgl version") {
                info!("Found LWJGL version, the game seems to have started successfully.");
                watcher_reporter.report(LaunchProgress::LogLwjglVersion);
                watcher_game_up.store(true, Ordering::SeqCst);
            }
            if line.contains("OpenAL initialized") {
                // Logged at `info` like the LWJGL marker: it latches `game_up` and
                // ends the 20-second wait, so it is a launch milestone.
                info!("The game reported {line}");
                watcher_reporter.report(LaunchProgress::LogOpenALLoaded);
                watcher_game_up.store(true, Ordering::SeqCst);
            }
            if (line.contains("Created") && line.contains("textures") && line.contains("-atlas"))
                || line.contains("Found animation info")
            {
                info!("The game reported {line}");
                watcher_reporter.report(LaunchProgress::LogTextureLoaded);
                watcher_game_up.store(true, Ordering::SeqCst);
            }
        },
    );
    info!("Waiting up to 20 seconds for the game to report that it started");
    let start = Instant::now();
    // `game_up` is checked first on purpose: a game that reported a marker and then
    // died did start, and the crash is reported by the session watcher. Only an exit
    // with no marker at all means this was never a launch.
    while start.elapsed().as_secs() < 20 {
        if game_up.load(Ordering::SeqCst) {
            info!(
                "The game reported a successful start after {} second(s)",
                start.elapsed().as_secs()
            );
            break;
        }
        if exit_watch.has_exited() {
            log::warn!(
                "The game (pid {pid}) exited {} second(s) after the process was spawned, \
                 before reporting a start",
                start.elapsed().as_secs()
            );
            return Err(Error::FailedBeforeStart);
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    if !game_up.load(Ordering::SeqCst) {
        log::warn!(
            "The game (pid {pid}) did not report a successful start within 20 seconds; \
             whatever it printed is above and its exit, if any, is below"
        );
    }
    // Run the hook only when set: the default empty value would otherwise spawn
    // an empty `cmd /C ` / `sh -c ` on every launch.
    if launch_options.execute_after_launch.trim().is_empty() {
        log::debug!("No after-launch command is configured");
    } else {
        log::info!(
            "Running the after-launch command: {}",
            launch_options.execute_after_launch
        );
        #[cfg(target_os = "windows")]
        let hook = {
            let mut command = Command::new("cmd");
            command
                .args(["/C", &launch_options.execute_after_launch])
                .creation_flags(0x08000000);
            command.spawn()
        };
        #[cfg(not(target_os = "windows"))]
        let hook = Command::new("sh")
            .args(["-c", &launch_options.execute_after_launch])
            .spawn();
        if let Err(error) = &hook {
            log::warn!("The after-launch command could not be started: {error}; it will not run");
        }
    }

    let statistics_profile = match launch_options.account {
        Account::Microsoft(account) => StatisticsProfile::Microsoft(account.profile.uuid),
        Account::Offline(account) => StatisticsProfile::Offline(account.uuid),
        Account::Yggdrasil(account) => StatisticsProfile::Yggdrasil(account.identifier),
    };
    let _ = record_launch(statistics_profile, instance.id).await;
    Ok(pid)
}
