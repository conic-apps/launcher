// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The install crate's stages become the strip beside the launch button, and the
//! task centre's view of the instance becomes that button's three states.
//!
//! [`InstallView`] is the stage, [`InstallView::description`] is the strip's
//! sentence, and [`InstallPhase`] is the button.
//!
//! The work runs in the task centre as a `GameInstall` task. iced cannot cancel a
//! `Task`, so cancellation uses the installer's own abort handle.

use std::sync::Arc;

use crate::services::tasks::center::{TaskCenter, TaskWork};
use crate::support::formatting::bytes;
#[cfg(test)]
use download::progress::{DownloadPhase, DownloadSnapshot};
#[cfg(test)]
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

    /// Whether an install is active, which turns the button into a cancel.
    pub(crate) fn task_active(self) -> bool {
        self != Self::Idle
    }

    /// Whether the task waits for the exclusive lane.
    pub(crate) fn queued(self) -> bool {
        self == Self::Queued
    }
}

/// What the install is doing, as the strip describes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum InstallKind {
    #[default]
    PrepareDownload,
    VerifyFiles,
    DownloadFiles,
    CheckJava,
    DownloadJava,
    InstallModLoader,
    #[cfg(test)]
    DownloadInstaller,
    DownloadInstallerProgress,
    #[cfg(test)]
    DownloadDeps,
    #[cfg(test)]
    DownloadDepsProgress,
    #[cfg(test)]
    RunInstaller,
}

/// One write to the strip, computed off the UI thread: the stage, its parts and
/// the measure the bar fills by.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct InstallView {
    pub kind: InstallKind,
    /// The mod loader's display name on its stages.
    pub name: String,
    /// The bytes already fetched, formatted.
    pub current: String,
    pub total: String,
    /// What the loader's installer printed last.
    #[cfg(test)]
    pub message: String,
    /// The bar sweeps instead of filling.
    pub loading: bool,
    pub value: f32,
    pub max: f32,
}

impl InstallView {
    /// A stage with no measure of its own.
    fn stage(kind: InstallKind, name: &str) -> Self {
        Self {
            kind,
            name: name.to_string(),
            loading: true,
            ..Self::default()
        }
    }

    /// A download: a determinate bar when there is a total to count against, and
    /// the plain stage text otherwise.
    #[cfg(test)]
    fn download(
        kind: InstallKind,
        plain_kind: InstallKind,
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
    pub(crate) fn description(&self) -> String {
        match self.kind {
            InstallKind::PrepareDownload => {
                crate::localization::game::game_install_text::preparing_download().to_string()
            }
            InstallKind::VerifyFiles => {
                crate::localization::game::game_install_text::verifying_game_files().to_string()
            }
            InstallKind::DownloadFiles => crate::localization::fill(
                crate::localization::game::game_install_text::downloading_game_files(),
                &[&self.current, &self.total],
            ),
            InstallKind::CheckJava => {
                crate::localization::game::game_install_text::checking_java_runtime().to_string()
            }
            InstallKind::DownloadJava => crate::localization::fill(
                crate::localization::game::game_install_text::downloading_java(),
                &[&self.current, &self.total],
            ),
            InstallKind::InstallModLoader => crate::localization::fill(
                crate::localization::game::game_install_text::installing(),
                &[&self.name],
            ),
            #[cfg(test)]
            InstallKind::DownloadInstaller => crate::localization::fill(
                crate::localization::game::game_install_text::downloading_installer(),
                &[&self.name],
            ),
            InstallKind::DownloadInstallerProgress => format!(
                "{} {} / {}",
                crate::localization::fill(
                    crate::localization::game::game_install_text::downloading_installer(),
                    &[&self.name]
                ),
                self.current,
                self.total
            ),
            #[cfg(test)]
            InstallKind::DownloadDeps => {
                crate::localization::game::game_install_text::downloading_dependencies().to_string()
            }
            #[cfg(test)]
            InstallKind::DownloadDepsProgress => format!(
                "{} {} / {}",
                crate::localization::game::game_install_text::downloading_dependencies(),
                self.current,
                self.total
            ),
            #[cfg(test)]
            InstallKind::RunInstaller => crate::localization::fill(
                crate::localization::game::game_install_text::running_installer(),
                &[&self.name, &self.message],
            ),
        }
    }
}

/// The view for an install event. `loader` is the instance's mod loader name,
/// which the loader stages show.
#[cfg(test)]
pub(crate) fn install_view(progress: &InstallProgress, loader: &str) -> InstallView {
    match progress {
        InstallProgress::Prepare => InstallView::stage(InstallKind::PrepareDownload, ""),
        InstallProgress::InstallGame(snapshot) => InstallView::download(
            InstallKind::DownloadFiles,
            InstallKind::VerifyFiles,
            String::new(),
            snapshot,
        ),
        InstallProgress::InstallJava(snapshot) => InstallView::download(
            InstallKind::DownloadJava,
            InstallKind::CheckJava,
            String::new(),
            snapshot,
        ),
        InstallProgress::InstallModLoader(progress) => match progress {
            ModLoaderProgress::Prepare => InstallView::stage(InstallKind::InstallModLoader, loader),
            ModLoaderProgress::DownloadInstaller(snapshot) => InstallView::download(
                InstallKind::DownloadInstallerProgress,
                InstallKind::DownloadInstaller,
                loader.to_string(),
                snapshot,
            ),
            ModLoaderProgress::PrefetchDependencies(snapshot) => InstallView::download(
                InstallKind::DownloadDepsProgress,
                InstallKind::DownloadDeps,
                loader.to_string(),
                snapshot,
            ),
            ModLoaderProgress::RunInstaller { message } => InstallView {
                kind: InstallKind::RunInstaller,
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
        return InstallView::stage(InstallKind::PrepareDownload, "");
    }

    match task.stage {
        TaskStage::Preparing => InstallView::stage(InstallKind::PrepareDownload, ""),
        TaskStage::Verifying => InstallView::stage(InstallKind::VerifyFiles, ""),
        TaskStage::Downloading | TaskStage::InstallingGame => from_progress(
            InstallKind::DownloadFiles,
            InstallKind::VerifyFiles,
            "",
            task.progress,
        ),
        TaskStage::InstallingJava => from_progress(
            InstallKind::DownloadJava,
            InstallKind::CheckJava,
            "",
            task.progress,
        ),
        TaskStage::InstallingLoader => from_progress(
            InstallKind::DownloadInstallerProgress,
            InstallKind::InstallModLoader,
            loader,
            task.progress,
        ),
        _ => InstallView::stage(InstallKind::PrepareDownload, ""),
    }
}

fn from_progress(
    kind: InstallKind,
    plain_kind: InstallKind,
    name: &str,
    progress: TaskProgress,
) -> InstallView {
    match progress {
        TaskProgress::Bytes { completed, total } if total > 0 => InstallView {
            kind,
            name: name.to_string(),
            current: bytes(completed),
            total: bytes(total),
            #[cfg(test)]
            message: String::new(),
            loading: false,
            value: completed as f32,
            max: total as f32,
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
    if centre.active_install_on(&id).is_some() {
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
                let (stage, progress) = crate::services::tasks::progress::install(&progress);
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
    use super::{InstallKind, InstallPhase, install_view, task_view};
    use download::progress::{DownloadPhase, DownloadSnapshot};
    use install::{InstallProgress, ModLoaderProgress};
    use shared::task::{
        TaskKind, TaskProgress, TaskSnapshot, TaskSpec, TaskStage, TaskState, TaskTarget,
    };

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
    fn verifying_collapses_to_the_plain_stage() {
        let view = install_view(
            &InstallProgress::InstallGame(snapshot(DownloadPhase::VerifyExistingFiles, 3, 3)),
            "",
        );

        assert_eq!(view.kind, InstallKind::VerifyFiles);
        assert!(view.loading);
        assert_eq!(view.max, 0.0);
    }

    #[test]
    fn a_download_formats_its_byte_counts() {
        let view = install_view(
            &InstallProgress::InstallGame(snapshot(DownloadPhase::DownloadFiles, 1024, 2048)),
            "",
        );

        assert_eq!(view.kind, InstallKind::DownloadFiles);
        assert_eq!(view.current, "1.00 KB");
        assert_eq!(view.total, "2.00 KB");
        assert!(!view.loading);
        assert_eq!(view.value, 1024.0);
        assert_eq!(view.max, 2048.0);
        assert_eq!(
            view.description(),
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
        assert_eq!(view.kind, InstallKind::DownloadInstallerProgress);
        assert!(
            view.description()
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

        assert_eq!(view.kind, InstallKind::RunInstaller);
        assert_eq!(view.message, "Extracting");
        assert!(view.loading);
        assert_eq!(view.description(), "Running NeoForge installer: Extracting");
    }

    #[test]
    fn the_prepare_stage_has_no_loader_to_name() {
        let view = install_view(&InstallProgress::Prepare, "Fabric");

        assert_eq!(view.kind, InstallKind::PrepareDownload);
        assert_eq!(view.name, "");
        assert_eq!(view.description(), "Preparing download");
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

        assert_eq!(view.kind, InstallKind::DownloadFiles);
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

        assert_eq!(
            task_view(&task, "Fabric").kind,
            InstallKind::PrepareDownload
        );
    }
}
