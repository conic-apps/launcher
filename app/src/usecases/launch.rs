// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch use case: the checks, the account refresh and the launch itself.
//! An uninstalled instance is refused here rather than installed — installing is
//! the `GameInstall` task's job.
//!
//! UI-neutral: it reports through a [`LaunchSink`] of [`LaunchUpdate`]s.

use std::sync::Arc;

use account::Account;
use config::Config;
use instance::Instance;
use shared::Sink;

/// The output port [`run`] reports through.
pub type LaunchSink = Sink<LaunchUpdate>;

/// A refusal or failure the frontend shows as a dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchDialog {
    NoAccount,
    NoMicrosoftAccount,
    AccountRefreshFailed,
    NoSuitableJava,
}

/// What one launch run reports, in the order it reports it.
pub enum LaunchUpdate {
    /// The `launch` crate's progress, passed straight through.
    Launch(launch::LaunchProgress),
    /// The account is being refreshed, before a stage bar is set.
    RefreshAccount,
    Dialog(LaunchDialog),
    /// A failure shown as a message on the screen rather than a dialog.
    Error(String),
    /// The account the run refreshed, which the store already holds; the
    /// screen shows it.
    Account(Box<Account>),
    /// The run is over. `quit_app` closes the launcher; `pause_music` is the
    /// user's "pause on launch" setting.
    Finished {
        quit_app: bool,
        pause_music: bool,
    },
}

/// Runs the flow and reports every step through `out`.
///
/// `quick_join` is the world or server the launch should enter; `None` starts at
/// the title screen and keeps the instance's configured server, if any.
pub async fn run(
    config: Config,
    instance: Option<Instance>,
    quick_join: Option<launch::LaunchTarget>,
    out: LaunchSink,
) {
    log::info!(target: "launch", "launch flow started");
    // A stored Microsoft account is required to launch, whichever account is
    // currently selected and whatever language the launcher is in.
    let has_microsoft = account::store()
        .list()
        .iter()
        .any(|account| matches!(account, Account::Microsoft(_)));
    if !has_microsoft {
        log::info!(target: "launch", "refused: no Microsoft account");
        out(LaunchUpdate::Dialog(LaunchDialog::NoMicrosoftAccount));
        return;
    }
    let Some(mut account) = account::store().selected() else {
        log::info!(target: "launch", "refused: no current account");
        out(LaunchUpdate::Dialog(LaunchDialog::NoAccount));
        return;
    };
    let Some(instance) = instance else {
        log::info!(target: "launch", "refused: no current instance");
        out(LaunchUpdate::Error("currentInstance is null".to_string()));
        return;
    };

    if !config.launch.skip_refresh_account {
        log::info!(
            target: "launch",
            "waiting for the {} account refresh",
            account.kind()
        );
        out(LaunchUpdate::RefreshAccount);
        match account::wait_for_refresh(&account).await {
            Ok(Some(refreshed)) => {
                account = refreshed.clone();
                out(LaunchUpdate::Account(Box::new(refreshed)));
            }
            Ok(None) => {}
            Err(error) => {
                log::error!(target: "launch", "failed to refresh the account: {error}");
                out(LaunchUpdate::Dialog(LaunchDialog::AccountRefreshFailed));
                return;
            }
        }
    }

    if !instance.installed {
        log::error!(
            target: "launch",
            "refused: instance '{}' is not installed",
            instance.config.name
        );
        out(LaunchUpdate::Error(
            "the instance is not installed".to_string(),
        ));
        return;
    }

    log::info!(target: "launch", "launching instance '{}'", instance.config.name);
    let sink: launch::LaunchSink = {
        let out = out.clone();
        Arc::new(move |progress| out(LaunchUpdate::Launch(progress)))
    };
    let options = resolve_options(&config, &instance, account, quick_join);
    match launch::launch(options, instance.clone(), sink).await {
        Ok(pid) => {
            // The process id is the one handle a bug report can be correlated
            // with, against `running.rs`'s own lines about the same process.
            log::info!(target: "launch", "the game is up (pid {pid})");
            let quit_app = instance
                .config
                .launch_config
                .quit_app_after_launch
                .unwrap_or(config.launch.quit_app_after_launch);
            log::info!(
                target: "launch",
                "the launch finished; the app will {} and the music is {}",
                if quit_app { "quit" } else { "stay open" },
                if config.music.pause_on_launch { "paused" } else { "left alone" }
            );
            out(LaunchUpdate::Finished {
                quit_app,
                pause_music: config.music.pause_on_launch,
            });
        }
        Err(error) => {
            log::error!(target: "launch", "launch failed: {error}");
            match error {
                launch::Error::NoSuitableJavaRuntime => {
                    out(LaunchUpdate::Dialog(LaunchDialog::NoSuitableJava));
                }
                // The game is gone, the player is not: go back to the instance
                // list rather than leaving the launch screen up, and do not quit the
                // app even when this instance is set to. The crash itself is
                // reported by the session watcher, and its report is what to read.
                launch::Error::FailedBeforeStart => {
                    out(LaunchUpdate::Finished {
                        quit_app: false,
                        pause_music: false,
                    });
                }
                other => out(LaunchUpdate::Error(other.to_string())),
            }
        }
    }
}

/// Applies the instance's launch overrides over the launcher's and carries the
/// global Java and download preferences along.
fn resolve_options(
    config: &Config,
    instance: &Instance,
    account: Account,
    quick_join: Option<launch::LaunchTarget>,
) -> launch::LaunchOptions {
    let global = &config.launch;
    let local = &instance.config.launch_config;
    launch::LaunchOptions {
        account,
        memory: if local.auto_memory.unwrap_or(global.auto_memory) {
            launch::MemoryAllocation::Auto
        } else {
            launch::MemoryAllocation::Manual(local.max_memory.unwrap_or(global.max_memory))
        },
        quick_join: quick_join.or_else(|| {
            local
                .server
                .clone()
                .or_else(|| global.server.clone())
                .map(|server| {
                    launch::LaunchTarget::Server(launch::ServerTarget::from_host_port(
                        server.ip,
                        server.port,
                    ))
                })
        }),
        width: local.width.unwrap_or(global.width),
        height: local.height.unwrap_or(global.height),
        fullscreen: local.fullscreen.unwrap_or(global.fullscreen),
        extra_jvm_args: local
            .extra_jvm_args
            .clone()
            .unwrap_or(global.extra_jvm_args.clone()),
        extra_mc_args: local
            .extra_mc_args
            .clone()
            .unwrap_or(global.extra_mc_args.clone()),
        is_demo: local.is_demo.unwrap_or(global.is_demo),
        ignore_invalid_minecraft_certificates: local
            .ignore_invalid_minecraft_certificates
            .unwrap_or(global.ignore_invalid_minecraft_certificates),
        ignore_patch_discrepancies: local
            .ignore_patch_discrepancies
            .unwrap_or(global.ignore_patch_discrepancies),
        extra_class_paths: local
            .extra_class_paths
            .clone()
            .unwrap_or(global.extra_class_paths.clone()),
        gc: local.gc.unwrap_or(global.gc),
        launcher_name: local
            .launcher_name
            .clone()
            .unwrap_or(global.launcher_name.clone()),
        wrap_command: local
            .wrap_command
            .clone()
            .unwrap_or(global.wrap_command.clone()),
        execute_before_launch: local
            .execute_before_launch
            .clone()
            .unwrap_or(global.execute_before_launch.clone()),
        execute_after_launch: local
            .execute_after_launch
            .clone()
            .unwrap_or(global.execute_after_launch.clone()),
        skip_check_files: local.skip_check_files.unwrap_or(global.skip_check_files),
        prefer_mojang_java: config.prefer_mojang_java,
        disabled_java_runtimes: config.disabled_java_runtime.clone(),
        download: config.download.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use account::offline::OfflineAccount;
    use config::launch::{GC, Server};
    use instance::{InstanceConfig, InstanceLaunchConfig};
    use uuid::Uuid;

    fn instance() -> Instance {
        Instance {
            config: InstanceConfig::new("Test", "1.21"),
            installed: true,
            ..Instance::default()
        }
    }

    fn account() -> Account {
        Account::Offline(OfflineAccount {
            id: Uuid::new_v4(),
            name: "Test".to_string(),
            uuid: Uuid::new_v4(),
            skin: None,
        })
    }

    #[test]
    fn instance_launch_options_override_the_global_ones() {
        let mut config = Config::default();
        config.launch.auto_memory = true;
        config.launch.max_memory = 2048;
        config.launch.width = 854;
        config.launch.extra_jvm_args = "-Xglobal".to_string();
        config.launch.gc = GC::G1;
        config.launch.skip_check_files = false;

        let mut instance = instance();
        instance.config.launch_config = InstanceLaunchConfig {
            auto_memory: Some(false),
            max_memory: Some(4096),
            width: Some(1280),
            extra_jvm_args: Some("-Xinstance".to_string()),
            gc: Some(GC::Z),
            skip_check_files: Some(true),
            ..InstanceLaunchConfig::default()
        };

        let options = resolve_options(&config, &instance, account(), None);

        assert_eq!(options.memory, launch::MemoryAllocation::Manual(4096));
        assert_eq!(options.width, 1280);
        assert_eq!(options.height, 480);
        assert_eq!(options.extra_jvm_args, "-Xinstance");
        assert_eq!(options.gc, GC::Z);
        assert!(options.skip_check_files);
    }

    #[test]
    fn a_target_wins_over_the_configured_server() {
        let mut config = Config::default();
        config.launch.server = Some(Server {
            ip: "global.example".to_string(),
            port: None,
        });

        let mut instance = instance();
        instance.config.launch_config.server = Some(Server {
            ip: "instance.example".to_string(),
            port: Some(25566),
        });

        let options = resolve_options(&config, &instance, account(), None);
        match options.quick_join {
            Some(launch::LaunchTarget::Server(server)) => {
                assert_eq!(server.host, "instance.example");
                assert_eq!(server.port, 25566);
            }
            other => panic!("expected the instance server, got {other:?}"),
        }

        let target = launch::LaunchTarget::World {
            folder: "world".to_string(),
        };
        let options = resolve_options(&config, &instance, account(), Some(target.clone()));
        assert_eq!(options.quick_join, Some(target));
    }

    #[test]
    fn the_global_server_is_the_fallback() {
        let mut config = Config::default();
        config.launch.server = Some(Server {
            ip: "global.example".to_string(),
            port: None,
        });

        let options = resolve_options(&config, &instance(), account(), None);
        match options.quick_join {
            Some(launch::LaunchTarget::Server(server)) => {
                assert_eq!(server.host, "global.example");
                assert_eq!(server.port, 25565);
            }
            other => panic!("expected the global server, got {other:?}"),
        }
    }

    #[test]
    fn java_and_download_preferences_come_from_the_launcher_config() {
        let config = Config {
            prefer_mojang_java: false,
            disabled_java_runtime: vec!["runtime".to_string()],
            download: download::DownloadConfig {
                max_download_speed: 1234,
                ..Default::default()
            },
            ..Config::default()
        };

        let options = resolve_options(&config, &instance(), account(), None);

        assert!(!options.prefer_mojang_java);
        assert_eq!(options.disabled_java_runtimes, vec!["runtime"]);
        assert_eq!(options.download.max_download_speed, 1234);
    }
}
