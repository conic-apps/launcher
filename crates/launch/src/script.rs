// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    collections::HashMap,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use log::{debug, info};
use regex::Regex;
use zip::ZipArchive;

use account::Account;
use install::vanilla::LOF4J2_CONFIGURATION;
use instance::{GC, Instance};
use java_discovery::ResolvedJava;
use platform::PLATFORM_INFO;
use platform::{DELIMITER, OsFamily, strip_unc_prefix};
use shared::app_version;
use storage::LOCATIONS;
use storage::MinecraftLocation;
use version::{QuickJoinSupport, ResolvedLibrary, ResolvedVersion};

use super::error::*;
use super::options::{LaunchOptions, MemorySizes};
use super::target::LaunchTarget;

const DEFAULT_GAME_ICON: &[u8] = include_bytes!("./minecraft.icns");

/// Generates the platform-specific launch script for Minecraft.
///
/// `java` is the runtime the game will run on; its major version decides the JVM
/// flags that only exist on newer runtimes. A missing version leaves those out.
pub async fn generate_launch_script(
    minecraft_location: &MinecraftLocation,
    instance: &Instance,
    launch_options: &LaunchOptions,
    memory: MemorySizes,
    java: &ResolvedJava,
    version: &ResolvedVersion,
    game_assets: &Path,
) -> Result<String> {
    let mut command_arguments = Vec::new();

    command_arguments.push(format!(
        "-Dminecraft.client.jar={version_jar}",
        version_jar = minecraft_location
            .get_version_jar(&instance.config.runtime.minecraft, None)
            .to_string_lossy()
    ));
    let game_icon = minecraft_location
        .assets
        .join("minecraft.icns")
        .to_string_lossy()
        .to_string();
    tokio::fs::write(&game_icon, DEFAULT_GAME_ICON).await?;
    if PLATFORM_INFO.os_family == OsFamily::Macos {
        command_arguments.push("-Xdock:name=Minecraft".to_string());
        // Raw, unquoted: `spawn_minecraft_process` quotes every argument for
        // the shell, and quoting here too would double the quotes and split a
        // path with spaces.
        command_arguments.push(format!("-Xdock:icon={game_icon}"));
    }
    if memory.xmn_memory > 0 {
        command_arguments.push(format!("-Xmn{}M", memory.xmn_memory));
    }
    if memory.max_memory > 0 {
        command_arguments.push(format!("-Xmx{}M", memory.max_memory));
    }
    if launch_options.ignore_invalid_minecraft_certificates {
        command_arguments.push("-Dfml.ignoreInvalidMinecraftCertificates=true".to_string());
    }
    if launch_options.ignore_patch_discrepancies {
        command_arguments.push("-Dfml.ignorePatchDiscrepancies=true".to_string());
    }
    match launch_options.gc {
        GC::G1 => {
            command_arguments.extend([
                "-XX:+UseG1GC".to_string(),
                "-XX:+UnlockExperimentalVMOptions".to_string(),
                "-XX:G1NewSizePercent=20".to_string(),
                "-XX:G1ReservePercent=20".to_string(),
                "-XX:MaxGCPauseMillis=50".to_string(),
                "-XX:G1HeapRegionSize=16M".to_string(),
            ]);
        }
        GC::Parallel => {
            command_arguments.extend([
                "-XX:+UseParallelGC".to_string(),
                format!(
                    "-XX:ParallelGCThreads={num}",
                    num = num_cpus::get_physical()
                ),
            ]);
        }
        GC::Serial => {
            command_arguments.push("-XX:+UseSerialGC".to_string());
        }
        GC::Z => {
            command_arguments.push("-XX:+UseZGC".to_string());
        }
    }
    if let Account::Yggdrasil(yggdrasil_account) = &launch_options.account {
        let authlib_injector_path = LOCATIONS.launcher.authlib_injector.clone();
        command_arguments.push(format!(
            "-javaagent:{jar}={server}",
            jar = authlib_injector_path.to_string_lossy(),
            server = yggdrasil_account.api_root
        ));
        command_arguments.push("-Dauthlibinjector.side=client".to_string());
        if let Ok(prefetched_yggdrasil_server_metadata) =
            account::yggdrasil::yggdrasil_server::get_server_info_base64(
                &yggdrasil_account.api_root,
            )
            .await
        {
            command_arguments.push(format!(
                "-Dauthlibinjector.yggdrasil.prefetched={prefetched_yggdrasil_server_metadata}"
            ));
        }
    }
    let mut jvm_options: HashMap<&str, String> = HashMap::new();
    jvm_options.insert(
        "natives_directory",
        minecraft_location
            .get_natives_root(&version.id)
            .to_string_lossy()
            .to_string(),
    );
    jvm_options.insert("launcher_name", launch_options.launcher_name.clone());
    jvm_options.insert("launcher_version", app_version().to_string());
    jvm_options.insert(
        "classpath",
        resolve_classpath(
            version,
            minecraft_location,
            launch_options.extra_class_paths.clone(),
        ),
    );
    jvm_options.insert("version_name", version.id.clone());
    jvm_options.insert(
        "library_directory",
        LOCATIONS.minecraft.libraries.display().to_string(),
    );
    let mut jvm_arguments = Vec::with_capacity(version.jvm_arguments.len() + 1);
    let log_config_path = minecraft_location.get_log_config(&version.id);
    if tokio::fs::metadata(&log_config_path).await.is_err() {
        if let Some(parent) = log_config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&log_config_path, LOF4J2_CONFIGURATION).await?;
    }
    let log_argument = match version.logging.get("client") {
        Some(client) => {
            let argument = &client.argument;
            argument.replace("${path}", log_config_path.to_string_lossy().as_ref())
        }
        None => format!(
            "-Dlog4j.configurationFile={}",
            log_config_path.to_string_lossy()
        ),
    };
    jvm_arguments.push(log_argument);
    jvm_arguments.extend(version.jvm_arguments.clone());
    command_arguments.push(launch_options.extra_jvm_args.clone());
    // CVE-2026-114938: the AVX-512 Base64 decoder intrinsic writes out of bounds on
    // malformed input. Java 8 refuses to start with the switch and has no such
    // intrinsic, so only 9 and up get it. It comes after the custom arguments, so it
    // also wins over a user's `-XX:+UseBASE64Intrinsics`.
    if java
        .major_version
        .is_some_and(|major_version| major_version >= 9)
    {
        command_arguments.push("-XX:-UseBASE64Intrinsics".to_string());
    }
    command_arguments.extend(
        jvm_arguments
            .iter()
            .map(|arg| format(arg, jvm_options.clone())),
    );
    apply_native_library_overrides(
        &mut command_arguments,
        launch_options.use_system_glfw,
        launch_options.use_system_openal,
        &launch_options.custom_native_library_dir,
    );
    command_arguments.push(
        version
            .main_class
            .clone()
            .unwrap_or("net.minecraft.client.main.Main".to_string()),
    );
    let mut game_options: HashMap<&str, String> = HashMap::with_capacity(13);
    game_options.insert("version_name", version.id.clone());
    game_options.insert(
        "version_type",
        version
            .version_type
            .clone()
            .unwrap_or("unknown".to_string()),
    );
    // Both names are the same directory because an index that needs a flat
    // layout needs it under either one: old versions pass `${game_assets}`,
    // later ones that still predate the hashed store pass `${assets_root}`.
    let game_assets = game_assets.to_string_lossy().to_string();
    game_options.insert("assets_root", game_assets.clone());
    game_options.insert("game_assets", game_assets);
    game_options.insert(
        "asset_index",
        version
            .asset_index
            .clone()
            .map(|asset_index| asset_index.id)
            .or(version.assets.clone())
            .ok_or(Error::InvalidVersionJson("assetIndex".to_string()))?,
    );
    game_options.insert(
        "assets_index_name",
        version
            .assets
            .clone()
            .ok_or(Error::InvalidVersionJson("assets".to_string()))?,
    );
    game_options.insert(
        "game_directory",
        LOCATIONS
            .instances
            .get_instance_root(&instance.id)
            .to_string_lossy()
            .to_string(),
    );
    game_options.insert(
        "auth_player_name",
        launch_options.account.get_profile_name(),
    );
    game_options.insert("auth_uuid", launch_options.account.get_profile_uuid());
    game_options.insert(
        "auth_access_token",
        launch_options.account.get_access_token(),
    );
    game_options.insert("auth_session", launch_options.account.get_access_token());
    game_options.insert("user_properties", "{}".to_string());
    game_options.insert("user_type", launch_options.account.get_user_type());
    game_options.insert("resolution_width", launch_options.width.to_string());
    game_options.insert("resolution_height", launch_options.height.to_string());
    command_arguments.extend(
        version
            .game_arguments
            .iter()
            .map(|arg| format(arg, game_options.clone())),
    );
    command_arguments.push(launch_options.extra_mc_args.clone());
    command_arguments.extend(quick_join_arguments(
        version.quick_join,
        launch_options.quick_join.as_ref(),
    )?);
    if launch_options.fullscreen {
        command_arguments.push("--fullscreen".to_string());
    }
    let no_width_arguments = !command_arguments
        .iter()
        .any(|v| v == &"--width".to_string());
    if no_width_arguments && !launch_options.fullscreen {
        command_arguments.extend(vec![
            "--width".to_string(),
            launch_options.width.to_string(),
            "--height".to_string(),
            launch_options.height.to_string(),
        ]);
    }
    if launch_options.is_demo {
        command_arguments.push("--demo".to_string());
    };

    // TODO: ask Java to use the high-performance GPU.
    let instance_root = LOCATIONS.instances.get_instance_root(&instance.id);
    let mut commands = String::new();
    if PLATFORM_INFO.os_family != OsFamily::Windows {
        commands.push_str("#!/bin/sh\n\n");
    }
    let comment_prefix = if PLATFORM_INFO.os_family == OsFamily::Windows {
        "::"
    } else {
        "#"
    };
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Internal error")
        .as_millis();
    commands.push_str(&format!(
        "{comment_prefix} This file is automatically generated by Conic Launcher.\n"
    ));
    commands.push_str(&format!(
        "{comment_prefix} Conic Launcher has created this file at {timestamp}.\n"
    ));
    commands.push_str(&format!(
        "{comment_prefix} NOTE: Don't use this file to launch game.\n\n"
    ));
    commands.push_str(&format!(
        "cd {}\n",
        quote_shell_arg(&instance_root.to_string_lossy())
    ));
    commands.push_str(&format!("{}\n", launch_options.execute_before_launch));
    if !launch_options.wrap_command.trim().is_empty() {
        commands.push_str(&format!("{} ", launch_options.wrap_command));
    }
    // todo(after java exec): add -Dfile.encoding=encoding.name() and other
    // The access token rides in `command_arguments`, so the whole line is never
    // logged — only the executable and the argument count.
    let launch_command = build_launch_command(&java.path, &command_arguments);
    info!(
        "Launching {} with {} argument(s){}",
        java.path.display(),
        command_arguments.len(),
        format_args!(" (before: {:?})", launch_options.execute_before_launch),
    );
    for argument in &command_arguments {
        if argument.starts_with("-D") && !argument.contains("auth_access_token") {
            debug!("  {argument}");
        }
    }
    commands.push_str(&launch_command);
    Ok(commands)
}

/// Quotes one argument for the shell the generated launch script runs under:
/// POSIX single-quoting on Unix, `"…"` in a Windows batch file, and bare when
/// there is nothing to protect.
fn quote_shell_arg(argument: &str) -> String {
    #[cfg(target_os = "windows")]
    {
        if argument.contains(' ') || argument.contains('\t') {
            format!("\"{argument}\"")
        } else {
            argument.to_string()
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        format!("'{}'", argument.replace('\'', "'\\''"))
    }
}

/// Builds the `java …` command line for the launch script. Every argument is
/// shell-quoted, and an empty one is dropped so `java` cannot read it as the
/// main class.
fn build_launch_command(java_path: &Path, command_arguments: &[String]) -> String {
    let mut command = match PLATFORM_INFO.os_family {
        OsFamily::Windows => String::new(),
        _ => "exec ".to_string(),
    };
    command.push_str(&quote_shell_arg(
        &strip_unc_prefix(java_path.to_path_buf()).to_string_lossy(),
    ));
    for argument in command_arguments {
        if argument.is_empty() {
            continue;
        }
        command.push(' ');
        command.push_str(&quote_shell_arg(argument));
    }
    command
}

/// The arguments that make the game enter a world or server, which differ by
/// what the version accepts and by what the target is.
fn quick_join_arguments(
    support: QuickJoinSupport,
    target: Option<&LaunchTarget>,
) -> Result<Vec<String>> {
    let Some(target) = target else {
        return Ok(Vec::new());
    };
    match (support, target) {
        (QuickJoinSupport::Unsupported, _) => Err(Error::QuickJoinUnsupported),
        (QuickJoinSupport::ServersOnly, LaunchTarget::World { .. }) => {
            Err(Error::QuickJoinWorldUnsupported)
        }
        (QuickJoinSupport::ServersOnly, LaunchTarget::Server(server)) => {
            if server.host.trim().is_empty() {
                return Err(Error::InvalidQuickJoinTarget(
                    "the server address has no host".to_string(),
                ));
            }
            Ok(vec![
                "--server".to_string(),
                server.host.clone(),
                "--port".to_string(),
                server.port.to_string(),
            ])
        }
        (QuickJoinSupport::WorldsAndServers, LaunchTarget::Server(server)) => {
            if server.host.trim().is_empty() {
                return Err(Error::InvalidQuickJoinTarget(
                    "the server address has no host".to_string(),
                ));
            }
            Ok(vec![
                "--quickPlayMultiplayer".to_string(),
                server.raw.clone(),
            ])
        }
        (QuickJoinSupport::WorldsAndServers, LaunchTarget::World { folder }) => {
            if folder.trim().is_empty() {
                return Err(Error::InvalidQuickJoinTarget(
                    "the world folder is empty".to_string(),
                ));
            }
            Ok(vec!["--quickPlaySingleplayer".to_string(), folder.clone()])
        }
    }
}

/// Builds the classpath: common libraries (unzipping natives as it goes), the
/// extra paths, then the version jar.
fn resolve_classpath(
    version: &ResolvedVersion,
    minecraft: &MinecraftLocation,
    extra_class_paths: String,
) -> String {
    let mut classpath = version
        .libraries
        .iter()
        .filter_map(|lib| match lib {
            ResolvedLibrary::Native(native_library) => {
                let path = minecraft.get_library_by_path(&native_library.path);
                let native_folder = minecraft.get_natives_root(&version.id);
                info!("Unzip native library {path:#?} to {native_folder:#?}");
                // Each failure is warned: the game would otherwise die with an
                // `UnsatisfiedLinkError` far from here.
                match std::fs::File::open(&path) {
                    Ok(file) => match ZipArchive::new(file) {
                        Ok(mut zip_archive) => {
                            if let Err(error) =
                                zip_archive.par_extract_from_path(&path, &native_folder)
                            {
                                log::warn!(
                                    "Could not extract the native library {path:#?} into \
                                     {native_folder:#?}: {error}"
                                );
                            }
                        }
                        Err(error) => log::warn!(
                            "{path:#?} is not a readable archive: {error}; the game will miss \
                             this native library"
                        ),
                    },
                    Err(error) => log::warn!(
                        "Could not open the native library {path:#?}: {error}; the game will \
                         miss it"
                    ),
                }
                None
            }
            ResolvedLibrary::Common(common_library) => Some(
                minecraft
                    .get_library_by_path(common_library.path.clone())
                    .to_string_lossy()
                    .to_string(),
            ),
        })
        .collect::<Vec<String>>();

    if !extra_class_paths.is_empty() {
        classpath.push(extra_class_paths);
    }

    if let Some(inheritance) = version.inheritances.last() {
        classpath.push(
            minecraft
                .get_version_jar(inheritance, None)
                .to_string_lossy()
                .to_string(),
        );
    } else {
        classpath.push(
            minecraft
                .get_version_jar(&version.id, None)
                .to_string_lossy()
                .to_string(),
        );
    }

    classpath.join(DELIMITER)
}

fn format(template: &str, args: HashMap<&str, String>) -> String {
    let regex = Regex::new(r"\$\{(.*?)}").expect("Internal Error");
    regex
        .replace_all(template, |caps: &regex::Captures| {
            let key = String::from(&caps[1]);
            args.get(&caps[1]).unwrap_or(&key).clone()
        })
        .to_string()
}

/// Applies fine-grained system/custom native library overrides onto the JVM
/// argument list before the main class is appended.
fn apply_native_library_overrides(
    command_arguments: &mut Vec<String>,
    use_system_glfw: bool,
    use_system_openal: bool,
    custom_native_library_dir: &str,
) {
    let custom_dir = custom_native_library_dir.trim();
    if !custom_dir.is_empty() {
        let mut updated_java_library_path = false;
        for arg in command_arguments.iter_mut() {
            if let Some(existing) = arg.strip_prefix("-Djava.library.path=") {
                *arg = format!("-Djava.library.path={custom_dir}{DELIMITER}{existing}");
                updated_java_library_path = true;
            }
        }
        if !updated_java_library_path {
            command_arguments.push(format!("-Djava.library.path={custom_dir}"));
        }
        command_arguments.push(format!("-Dorg.lwjgl.librarypath={custom_dir}"));
    }

    if use_system_glfw {
        let glfw = probe_system_glfw().unwrap_or_else(|| "glfw".to_string());
        info!("Using system GLFW library: {glfw}");
        command_arguments.push(format!("-Dorg.lwjgl.glfw.libname={glfw}"));
    }

    if use_system_openal {
        let openal = probe_system_openal().unwrap_or_else(|| "openal".to_string());
        info!("Using system OpenAL library: {openal}");
        command_arguments.push(format!("-Dorg.lwjgl.openal.libname={openal}"));
    }
}

fn probe_system_glfw() -> Option<String> {
    const CANDIDATES: &[&str] = &[
        "/usr/local/lib/libglfw.so",
        "/usr/local/lib/libglfw.so.3",
        "/usr/lib/aarch64-linux-gnu/libglfw.so.3",
        "/usr/lib/arm-linux-gnueabihf/libglfw.so.3",
        "/usr/lib/x86_64-linux-gnu/libglfw.so.3",
        "/usr/lib64/libglfw.so.3",
        "/usr/lib/libglfw.so.3",
        "/usr/lib/libglfw.so",
    ];
    probe_first_existing(CANDIDATES)
}

fn probe_system_openal() -> Option<String> {
    const CANDIDATES: &[&str] = &[
        "/usr/local/lib/libopenal.so",
        "/usr/local/lib/libopenal.so.1",
        "/usr/lib/aarch64-linux-gnu/libopenal.so.1",
        "/usr/lib/arm-linux-gnueabihf/libopenal.so.1",
        "/usr/lib/x86_64-linux-gnu/libopenal.so.1",
        "/usr/lib64/libopenal.so.1",
        "/usr/lib/libopenal.so.1",
        "/usr/lib/libopenal.so",
    ];
    probe_first_existing(CANDIDATES)
}

fn probe_first_existing(candidates: &[&str]) -> Option<String> {
    candidates
        .iter()
        .find(|path| Path::new(path).exists())
        .map(|path| (*path).to_string())
}

#[cfg(all(test, not(target_os = "windows")))]
mod tests {
    use super::{build_launch_command, quote_shell_arg};
    use std::path::PathBuf;

    #[test]
    fn an_empty_argument_is_dropped_from_the_launch_command() {
        // An empty `extra_jvm_args` must not become an explicit empty word, or
        // `java` reads it as the (missing) main class.
        let command = build_launch_command(
            &PathBuf::from("/usr/bin/java"),
            &["-Xmx2G".to_string(), String::new(), "-jar".to_string()],
        );
        assert_eq!(command, "exec '/usr/bin/java' '-Xmx2G' '-jar'");
    }

    #[test]
    fn an_argument_with_spaces_survives_shell_quoting() {
        assert_eq!(
            quote_shell_arg("-Xdock:icon=/a b/minecraft.icns"),
            "'-Xdock:icon=/a b/minecraft.icns'"
        );
    }

    #[test]
    fn a_single_quote_is_closed_and_reopened() {
        assert_eq!(quote_shell_arg("a'b"), "'a'\\''b'");
    }

    #[test]
    fn native_library_overrides_prepend_custom_dir_and_inject_lwjgl_flags() {
        let mut args = vec!["-Djava.library.path=/mc/natives".to_string()];
        super::apply_native_library_overrides(&mut args, true, true, "/usr/local/lib/lwjgl3");
        assert_eq!(
            args[0],
            "-Djava.library.path=/usr/local/lib/lwjgl3:/mc/natives"
        );
        assert!(args.contains(&"-Dorg.lwjgl.librarypath=/usr/local/lib/lwjgl3".to_string()));
        assert!(
            args.iter()
                .any(|a| a.starts_with("-Dorg.lwjgl.glfw.libname="))
        );
        assert!(
            args.iter()
                .any(|a| a.starts_with("-Dorg.lwjgl.openal.libname="))
        );
    }
}

#[cfg(test)]
mod quick_join_tests {
    use super::*;
    use crate::target::ServerTarget;

    fn server(raw: &str) -> LaunchTarget {
        LaunchTarget::Server(ServerTarget::parse(raw))
    }

    fn world(folder: &str) -> LaunchTarget {
        LaunchTarget::World {
            folder: folder.to_string(),
        }
    }

    fn arguments(support: QuickJoinSupport, target: &LaunchTarget) -> Result<Vec<String>> {
        quick_join_arguments(support, Some(target))
    }

    #[test]
    fn no_target_is_no_argument() {
        assert!(
            quick_join_arguments(QuickJoinSupport::WorldsAndServers, None)
                .expect("no target")
                .is_empty()
        );
        assert!(
            quick_join_arguments(QuickJoinSupport::Unsupported, None)
                .expect("no target")
                .is_empty()
        );
    }

    #[test]
    fn a_server_only_version_gets_the_legacy_pair() {
        assert_eq!(
            arguments(QuickJoinSupport::ServersOnly, &server("example.com:25566")).expect("server"),
            ["--server", "example.com", "--port", "25566"]
        );
    }

    #[test]
    fn a_server_only_version_cannot_enter_a_world() {
        assert!(matches!(
            arguments(QuickJoinSupport::ServersOnly, &world("New World")),
            Err(Error::QuickJoinWorldUnsupported)
        ));
    }

    #[test]
    fn quick_play_keeps_the_stored_address_verbatim() {
        assert_eq!(
            arguments(
                QuickJoinSupport::WorldsAndServers,
                &server("example.com:25566")
            )
            .expect("server"),
            ["--quickPlayMultiplayer", "example.com:25566"]
        );
    }

    #[test]
    fn quick_play_uses_the_world_folder_not_its_name() {
        assert_eq!(
            arguments(QuickJoinSupport::WorldsAndServers, &world("New World")).expect("world"),
            ["--quickPlaySingleplayer", "New World"]
        );
    }

    #[test]
    fn an_unsupported_version_rejects_any_target() {
        assert!(matches!(
            arguments(QuickJoinSupport::Unsupported, &server("example.com")),
            Err(Error::QuickJoinUnsupported)
        ));
        assert!(matches!(
            arguments(QuickJoinSupport::Unsupported, &world("world")),
            Err(Error::QuickJoinUnsupported)
        ));
    }

    #[test]
    fn an_empty_target_is_rejected() {
        assert!(matches!(
            arguments(QuickJoinSupport::WorldsAndServers, &server("")),
            Err(Error::InvalidQuickJoinTarget(_))
        ));
        assert!(matches!(
            arguments(QuickJoinSupport::WorldsAndServers, &server(":25565")),
            Err(Error::InvalidQuickJoinTarget(_))
        ));
        assert!(matches!(
            arguments(QuickJoinSupport::WorldsAndServers, &world("  ")),
            Err(Error::InvalidQuickJoinTarget(_))
        ));
        assert!(matches!(
            arguments(QuickJoinSupport::ServersOnly, &server(":25565")),
            Err(Error::InvalidQuickJoinTarget(_))
        ));
    }
}
