// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/screens/game/install.rs` and `install_progress.rs`, as a projection: the
//! install crate's stages become the strip beside the launch button, and the task
//! centre's view of the instance becomes that button's three states.
//!
//! The `.slint` files split this in two: `install_progress.rs` turned an
//! [`InstallProgress`] and the instance's loader name into eight `GameState`
//! properties, and `instance-summary.slint`'s `GameInstallText.description`
//! turned those into the strip's sentence in the catalogue's language. Here the
//! two join: [`InstallView`] is the stage, [`InstallView::description`] is the
//! sentence, and [`InstallPhase`] is the button.
//!
//! What the controller still owes, recorded so the port does not rediscover it:
//!
//! * **The work runs in the task centre.** `install.rs` hooks two registries —
//!   `service.observe` for task events and `sessions.observe` for launches — and
//!   re-projects the button on every event of either. `services/tasks.rs` owns the
//!   first; the second is the screen's subscription.
//! * **The install is a `TaskSpec`, not a future.** `enqueue` builds
//!   `TaskSpec { kind: GameInstall, subject, context, target }` and the work
//!   closure hands the runtime a `TaskHandle`; the byte sink calls
//!   `task.update(stage, snapshot)` before reporting to the UI, so the card and
//!   the strip cannot disagree.
//! * **A cancel is `abort`.** `attach_cancel` takes the abort handle of the
//!   installer's `Task`; iced cannot cancel a `Task`, so this is the one place the
//!   runtime's own handle is needed rather than a generation `Token`.
//! * **The install ends in a reload.** `.install.lock` is what the listing reads
//!   as installed, so the button can only flip from Download to Launch after
//!   `GameController::reload`. `repair` is the same path with the lock dropped
//!   first.
//! * The screen's data has no install fields yet: `screens/game/instance_summary.rs`
//!   already draws an `InstallStrip`, but `screens/game/mod.rs`'s builder does not pass
//!   one and `GameData` carries neither the eight stage fields nor the strip's
//!   text, so nothing here has a caller until that screen asks for it.

#![allow(dead_code)]

use std::sync::Arc;

use crate::i18n::Lang;
use crate::support::formatting::bytes;
use crate::usecases::tasks::{TaskCenter, TaskWork};
use download::progress::{DownloadPhase, DownloadSnapshot};
use install::{InstallProgress, ModLoaderProgress};
use shared::task::{
    TaskKind, TaskProgress, TaskSnapshot, TaskSpec, TaskStage, TaskState, TaskTarget,
};

/// The launch button's state, from the task centre's view of the instance.
///
/// A launch is not a task and has already left the centre by the time its process
/// is up, so "a game is running" is the session registry's and is not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum InstallPhase {
    /// Nothing is queued or running for this instance.
    #[default]
    Idle,
    /// An install is waiting for the exclusive lane.
    Queued,
    /// An install holds the lane.
    Running,
}

impl InstallPhase {
    /// The phase an active install's state names; `None` is an instance with no
    /// install at all.
    pub(crate) fn of_state(state: Option<TaskState>) -> Self {
        match state {
            Some(TaskState::Queued) => Self::Queued,
            Some(TaskState::Running) => Self::Running,
            None => Self::Idle,
        }
    }

    /// `task-active`, which opens the strip and turns the button into a cancel.
    pub(crate) fn task_active(self) -> bool {
        self != Self::Idle
    }

    /// `queued`, which makes the strip's bar sweep while it waits.
    pub(crate) fn queued(self) -> bool {
        self == Self::Queued
    }

    /// The label the button shows. A live install wins over a running game: it
    /// holds the exclusive lane, so the two cannot belong to the same instance,
    /// and the task's cancel is what the player can act on.
    pub(crate) fn button_label(
        self,
        catalog: Lang,
        installed: bool,
        running: bool,
    ) -> &'static str {
        if self.task_active() {
            crate::i18n::game::instance_summary::cancel_in(catalog)
        } else if running {
            crate::i18n::game::instance_summary::stop_in(catalog)
        } else if installed {
            crate::i18n::game::instance_summary::launch_in(catalog)
        } else {
            crate::i18n::game::instance_summary::download_in(catalog)
        }
    }
}

/// One write to the strip, computed off the UI thread: the stage's key, its
/// parts, and the measure the bar fills by.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct InstallView {
    /// `install-kind`.
    pub kind: &'static str,
    /// `install-name`: the mod loader's display name on its stages.
    pub name: String,
    /// `install-current`: the bytes already fetched, formatted.
    pub current: String,
    /// `install-total`.
    pub total: String,
    /// `install-message`: what the loader's installer printed last.
    pub message: String,
    /// `install-loading`: the bar sweeps instead of filling.
    pub loading: bool,
    /// `install-value`.
    pub value: f32,
    /// `install-max`.
    pub max: f32,
}

impl InstallView {
    /// A stage with no measure of its own.
    fn stage(kind: &'static str, name: &str) -> Self {
        Self {
            kind,
            name: name.to_string(),
            loading: true,
            ..Self::default()
        }
    }

    /// A download: a determinate bar when there is a total to count against, and
    /// the plain stage text otherwise.
    fn download(
        kind: &'static str,
        plain_kind: &'static str,
        name: String,
        snapshot: &DownloadSnapshot,
    ) -> Self {
        if snapshot.phase == DownloadPhase::VerifyExistingFiles || snapshot.total_bytes == 0 {
            return Self::stage(plain_kind, &name);
        }
        Self {
            kind,
            name,
            current: bytes(snapshot.completed_bytes),
            total: bytes(snapshot.total_bytes),
            loading: false,
            value: snapshot.completed_bytes as f32,
            max: snapshot.total_bytes as f32,
            ..Self::default()
        }
    }

    /// The strip's sentence, in the catalogue's language.
    ///
    /// Two of the stages are the launch screen's own file check, so they keep the
    /// `LaunchView` context and one catalogue entry serves both screens.
    pub(crate) fn description(&self, catalog: Lang) -> String {
        match self.kind {
            "prepare-download" => {
                crate::i18n::game::game_install_text::preparing_download_in(catalog).to_string()
            }
            "verify-files" => {
                crate::i18n::launch::launch_view::verifying_game_files_in(catalog).to_string()
            }
            "download-files" => crate::i18n::fill(
                crate::i18n::launch::launch_view::downloading_game_files_in(catalog),
                &[&self.current, &self.total],
            ),
            "check-java" => {
                crate::i18n::game::game_install_text::checking_java_runtime_in(catalog).to_string()
            }
            "download-java" => crate::i18n::fill(
                crate::i18n::game::game_install_text::downloading_java_in(catalog),
                &[&self.current, &self.total],
            ),
            "install-mod-loader" => crate::i18n::fill(
                crate::i18n::game::game_install_text::installing_in(catalog),
                &[&self.name],
            ),
            "download-installer" => crate::i18n::fill(
                crate::i18n::game::game_install_text::downloading_installer_in(catalog),
                &[&self.name],
            ),
            // The `.slint` sentence is the plain one with the counts appended,
            // which is why the two are one entry rather than two.
            "download-installer-progress" => format!(
                "{} {} / {}",
                crate::i18n::fill(
                    crate::i18n::game::game_install_text::downloading_installer_in(catalog),
                    &[&self.name]
                ),
                self.current,
                self.total
            ),
            "download-deps" => {
                crate::i18n::game::game_install_text::downloading_dependencies_in(catalog)
                    .to_string()
            }
            "download-deps-progress" => format!(
                "{} {} / {}",
                crate::i18n::game::game_install_text::downloading_dependencies_in(catalog),
                self.current,
                self.total
            ),
            "run-installer" => crate::i18n::fill(
                crate::i18n::game::game_install_text::running_installer_in(catalog),
                &[&self.name, &self.message],
            ),
            // The `.slint` file's fallthrough, kept so an unmapped stage reads
            // "Preparing" rather than blank.
            _ => crate::i18n::launch::launch_view::preparing_in(catalog).to_string(),
        }
    }
}

/// The view for an install event. `loader` is the instance's mod loader name,
/// which the loader stages show.
pub(crate) fn install_view(progress: &InstallProgress, loader: &str) -> InstallView {
    match progress {
        InstallProgress::Prepare => InstallView::stage("prepare-download", ""),
        InstallProgress::InstallGame(snapshot) => {
            InstallView::download("download-files", "verify-files", String::new(), snapshot)
        }
        InstallProgress::InstallJava(snapshot) => {
            InstallView::download("download-java", "check-java", String::new(), snapshot)
        }
        InstallProgress::InstallModLoader(progress) => match progress {
            ModLoaderProgress::Prepare => InstallView::stage("install-mod-loader", loader),
            ModLoaderProgress::DownloadInstaller(snapshot) => InstallView::download(
                "download-installer-progress",
                "download-installer",
                loader.to_string(),
                snapshot,
            ),
            ModLoaderProgress::PrefetchDependencies(snapshot) => InstallView::download(
                "download-deps-progress",
                "download-deps",
                loader.to_string(),
                snapshot,
            ),
            ModLoaderProgress::RunInstaller { message } => InstallView {
                kind: "run-installer",
                name: loader.to_string(),
                message: message.clone(),
                loading: true,
                ..InstallView::default()
            },
        },
    }
}

/// Turns an active `GameInstall` task's snapshot into the strip's view.
///
/// The task centre carries the stage and measure; the loader name comes from the
/// instance because the task's spec does not repeat it.
pub(crate) fn task_view(task: &TaskSnapshot, loader: &str) -> InstallView {
    if task.state == TaskState::Queued {
        return InstallView::stage("prepare-download", "");
    }

    match task.stage {
        TaskStage::Preparing => InstallView::stage("prepare-download", ""),
        TaskStage::Verifying => InstallView::stage("verify-files", ""),
        TaskStage::Downloading | TaskStage::InstallingGame => {
            from_progress("download-files", "verify-files", "", task.progress)
        }
        TaskStage::InstallingJava => {
            from_progress("download-java", "check-java", "", task.progress)
        }
        TaskStage::InstallingLoader => from_progress(
            "download-installer-progress",
            "install-mod-loader",
            loader,
            task.progress,
        ),
        _ => InstallView::stage("prepare-download", ""),
    }
}

fn from_progress(
    kind: &'static str,
    plain_kind: &'static str,
    name: &str,
    progress: TaskProgress,
) -> InstallView {
    match progress {
        TaskProgress::Bytes { completed, total } if total > 0 => InstallView {
            kind,
            name: name.to_string(),
            current: bytes(completed),
            total: bytes(total),
            loading: false,
            value: completed as f32,
            max: total as f32,
            ..InstallView::default()
        },
        _ => InstallView::stage(plain_kind, name),
    }
}

/// Queues one `GameInstall` task for `instance`, unless the centre already holds
/// one for it, and runs the installer when the exclusive lane admits it.
pub(crate) fn start(
    centre: &Arc<TaskCenter>,
    settings: ::install::InstallSettings,
    instance: instance::Instance,
) {
    let id = instance.id.clone();
    if centre.active_on(TaskKind::GameInstall, &id).is_some() {
        return;
    }

    let spec = TaskSpec {
        kind: TaskKind::GameInstall,
        subject: instance.config.name.clone(),
        context: instance.config.runtime.minecraft.clone(),
        target: TaskTarget::Instance {
            instance_id: id.clone(),
        },
    };
    let runner = Arc::clone(centre);
    let work: TaskWork = Box::new(move |task| {
        let sink: ::install::InstallSink = {
            let task = task.clone();
            Arc::new(move |progress| {
                let (stage, progress) = crate::usecases::progress::install(&progress);
                task.update(stage, progress);
            })
        };
        let completion = task.clone();
        let handle = crate::support::runtime::spawn(async move {
            match ::install::install(settings, instance, sink).await {
                Ok(()) => completion.succeed(),
                Err(error) => {
                    log::error!("failed to install the game: {error}");
                    completion.fail(error.to_string());
                }
            }
        });
        let task_id = task.id();
        runner.attach_cancel(task_id, Arc::new(move || handle.abort()));
    });
    centre.submit(spec, work);
}

#[cfg(test)]
mod tests {
    use super::{InstallPhase, InstallView, install_view, task_view};
    use crate::i18n::Lang;
    use download::progress::{DownloadPhase, DownloadSnapshot};
    use install::{InstallProgress, ModLoaderProgress};
    use shared::task::{
        TaskKind, TaskProgress, TaskSnapshot, TaskSpec, TaskStage, TaskState, TaskTarget,
    };

    fn catalog() -> Lang {
        Lang::EnUs
    }

    fn snapshot(phase: DownloadPhase, completed: u64, total: u64) -> DownloadSnapshot {
        DownloadSnapshot {
            phase,
            completed_bytes: completed,
            total_bytes: total,
        }
    }

    #[test]
    fn nothing_queued_or_running_is_the_idle_phase() {
        let phase = InstallPhase::of_state(None);

        assert_eq!(phase, InstallPhase::Idle);
        assert!(!phase.task_active());
        assert!(!phase.queued());
    }

    #[test]
    fn the_task_centre_state_names_the_phase() {
        assert_eq!(
            InstallPhase::of_state(Some(TaskState::Queued)),
            InstallPhase::Queued
        );
        assert_eq!(
            InstallPhase::of_state(Some(TaskState::Running)),
            InstallPhase::Running
        );
        assert!(InstallPhase::of_state(Some(TaskState::Queued)).queued());
        assert!(InstallPhase::of_state(Some(TaskState::Running)).task_active());
    }

    #[test]
    fn the_button_label_follows_the_live_state_then_the_instance() {
        let catalog = catalog();

        assert_eq!(
            InstallPhase::Running.button_label(catalog, true, false),
            "Cancel"
        );
        assert_eq!(
            InstallPhase::Queued.button_label(catalog, false, false),
            "Cancel"
        );
        assert_eq!(
            InstallPhase::Idle.button_label(catalog, false, true),
            "Stop"
        );
        assert_eq!(
            InstallPhase::Idle.button_label(catalog, true, false),
            "Launch"
        );
        assert_eq!(
            InstallPhase::Idle.button_label(catalog, false, false),
            "Download"
        );
    }

    #[test]
    fn verifying_collapses_to_the_plain_stage() {
        let view = install_view(
            &InstallProgress::InstallGame(snapshot(DownloadPhase::VerifyExistingFiles, 3, 3)),
            "",
        );

        assert_eq!(view.kind, "verify-files");
        assert!(view.loading);
        assert_eq!(view.max, 0.0);
    }

    #[test]
    fn a_download_formats_its_byte_counts() {
        let view = install_view(
            &InstallProgress::InstallGame(snapshot(DownloadPhase::DownloadFiles, 1024, 2048)),
            "",
        );

        assert_eq!(view.kind, "download-files");
        assert_eq!(view.current, "1.00 KB");
        assert_eq!(view.total, "2.00 KB");
        assert!(!view.loading);
        assert_eq!(view.value, 1024.0);
        assert_eq!(view.max, 2048.0);
        assert_eq!(
            view.description(catalog()),
            "Downloading game files 1.00 KB / 2.00 KB"
        );
    }

    #[test]
    fn the_loader_name_is_shown_on_its_stages() {
        let view = install_view(
            &InstallProgress::InstallModLoader(ModLoaderProgress::DownloadInstaller(snapshot(
                DownloadPhase::DownloadFiles,
                10,
                20,
            ))),
            "Forge",
        );

        assert_eq!(view.name, "Forge");
        assert_eq!(view.kind, "download-installer-progress");
        assert!(
            view.description(catalog())
                .starts_with("Downloading Forge installer")
        );
    }

    #[test]
    fn the_installer_line_survives() {
        let view = install_view(
            &InstallProgress::InstallModLoader(ModLoaderProgress::RunInstaller {
                message: "Extracting".into(),
            }),
            "NeoForge",
        );

        assert_eq!(view.kind, "run-installer");
        assert_eq!(view.message, "Extracting");
        assert!(view.loading);
        assert_eq!(
            view.description(catalog()),
            "Running NeoForge installer: Extracting"
        );
    }

    #[test]
    fn the_prepare_stage_has_no_loader_to_name() {
        let view = install_view(&InstallProgress::Prepare, "Fabric");

        assert_eq!(view.kind, "prepare-download");
        assert_eq!(view.name, "");
        assert_eq!(view.description(catalog()), "Preparing download");
    }

    #[test]
    fn a_task_snapshot_feeds_the_install_strip() {
        let task = TaskSnapshot {
            id: 0,
            spec: TaskSpec {
                kind: TaskKind::GameInstall,
                subject: "1.21".into(),
                context: "1.21.4".into(),
                target: TaskTarget::Instance {
                    instance_id: "1.21".into(),
                },
            },
            state: TaskState::Running,
            stage: TaskStage::InstallingGame,
            progress: TaskProgress::Bytes {
                completed: 1024,
                total: 2048,
            },
            cancelling: false,
        };
        let view = task_view(&task, "Fabric");

        assert_eq!(view.kind, "download-files");
        assert_eq!(view.current, "1.00 KB");
        assert_eq!(view.total, "2.00 KB");
        assert!(!view.loading);
    }

    #[test]
    fn a_queued_task_shows_the_preparing_stage() {
        let task = TaskSnapshot {
            id: 0,
            spec: TaskSpec {
                kind: TaskKind::GameInstall,
                subject: "1.21".into(),
                context: "1.21.4".into(),
                target: TaskTarget::Instance {
                    instance_id: "1.21".into(),
                },
            },
            state: TaskState::Queued,
            stage: TaskStage::Preparing,
            progress: TaskProgress::Indeterminate,
            cancelling: false,
        };

        assert_eq!(task_view(&task, "Fabric").kind, "prepare-download");
    }

    #[test]
    fn an_unmapped_kind_still_reads_as_preparing() {
        let view = InstallView {
            kind: "not-a-stage",
            ..InstallView::default()
        };

        assert_eq!(view.description(catalog()), "Preparing");
    }
}
