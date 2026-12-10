// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch screen's presenter: `app/src/ui/screens/launch/presenter.rs`, whose
//! mapping is pure and therefore ports whole — the launch crate's
//! [`LaunchProgress`] becomes a write to the screen's data, and the tests come
//! with it.
//!
//! The rest of `ui/screens/launch/` (732 lines across five files) is the
//! controller, and it is the next step rather than this one. What it needs is
//! recorded here so the port does not have to rediscover it:
//!
//! * **A launch is not a task.** It waits for `TaskCenter` to go idle and then
//!   takes the exclusive lane with `reserve_exclusive()`, which is what the queue
//!   behind an install must not be held by. `TaskReservation` gives the lane back
//!   on drop, so it lives exactly as long as the flow.
//! * **No `JoinHandle::abort`.** The Slint adapter aborted the flow's task on
//!   cancel; iced cannot cancel a `Task`, so the run's `Token` from
//!   `usecases::generation` is the only guard — a late report from a dead run is
//!   dropped instead of drawing into a fresh one.
//! * **The sink becomes a stream.** `usecases::launch::run` reports through a
//!   `shared::Sink<LaunchUpdate>`; giving it an `mpsc::unbounded` sender and
//!   turning the receiver into `Task::stream` is how those updates arrive as
//!   messages, each carrying the run's token.
//! * **Cancelling stops the session too.** Once the crate has spawned the game the
//!   process outlives the flow, so a cancel terminates the pids this launch
//!   started — the ones already running for the instance are recorded first and
//!   skipped, or an older game of the same instance would die with it.
//! * `instance.toml` is read on the runtime, so the request is two steps: read,
//!   then start. `Instance` carries `config`/`id`, not the name and version the
//!   screen prints, so the projection reads them through `InstanceConfig`.
//! * The dialogs a launch can raise (`LaunchDialog`), the refreshed account, the
//!   "pause music on launch" setting and closing the app are the root's to route.
//!
//! What this module does do is the part with an obvious correct answer. Its
//! types are public because the controller will use them, so until that lands they
//! carry an allow.
//!
//! One deliberate non-fix: [`LaunchView`]'s `verify-files` stage has no case in
//! the `.slint`'s own `description()`, so it falls through to "Preparing". The
//! port keeps that, because
//! [`ProgressKind::from_name`](crate::iced_frontend::screens::launch::ProgressKind::from_name)
//! maps an unknown kind to `Preparing` and tidying one side without the other
//! would make the two disagree.

use download::progress::DownloadPhase;
use launch::LaunchProgress;

use crate::iced_frontend::screens::launch::{LaunchData, ProgressKind};

/// One write to the progress screen, computed off the UI thread.
#[allow(dead_code)] // the controller that builds it is the next step
#[derive(Debug, Default, PartialEq)]
pub struct LaunchView {
    /// The stage the screen names, which is the `.slint`'s `progress-kind`.
    pub kind: &'static str,
    /// `progress-current`: the bytes already fetched, formatted.
    pub current: String,
    /// `progress-total`.
    pub total: String,
    /// `progress-loading`: the bar scans instead of filling.
    pub loading: bool,
    /// `progress-value`.
    pub value: f32,
    /// `progress-max`.
    pub max: f32,
}

#[allow(dead_code)] // likewise
impl LaunchView {
    /// A stage with no measure of its own.
    fn stage(kind: &'static str) -> Self {
        Self {
            kind,
            loading: true,
            ..Self::default()
        }
    }

    /// Writes this view into the screen's data, which is what the `.slint`'s
    /// `apply-view` did to the global.
    pub fn apply(&self, data: &mut LaunchData) {
        data.progress_kind = ProgressKind::from_name(self.kind);
        data.progress_current.clone_from(&self.current);
        data.progress_total.clone_from(&self.total);
        data.progress_loading = self.loading;
        data.progress_value = self.value;
        data.progress_max = self.max;
    }
}

/// The view for a launch event, or `None` for the ones the screen does not show.
#[allow(dead_code)] // the controller that calls it is the next step
pub fn launch_view(progress: &LaunchProgress) -> Option<LaunchView> {
    let view = match progress {
        LaunchProgress::Prepare => LaunchView::stage("preparing-launch"),
        // The authlib-injector step updates no screen state.
        LaunchProgress::InstallAuthlibInjector(_) => return None,
        LaunchProgress::CompleteFiles(snapshot) => {
            // A zero total is not a download of nothing to show as "0 / 0": it is
            // the snapshot before `complete_files` has produced any, or a batch
            // with everything already on disk.
            if snapshot.phase == DownloadPhase::VerifyExistingFiles || snapshot.total_bytes == 0 {
                LaunchView::stage("verify-files")
            } else {
                LaunchView {
                    kind: "download-files",
                    current: crate::support::formatting::bytes(snapshot.completed_bytes),
                    total: crate::support::formatting::bytes(snapshot.total_bytes),
                    loading: false,
                    value: snapshot.completed_bytes as f32,
                    max: snapshot.total_bytes as f32,
                }
            }
        }
        LaunchProgress::GenerateScriptlet => LaunchView::stage("generate-script"),
        // The three startup markers share one screen state. Cancelling still works:
        // the process exists by now, so the screen stops it rather than leaving it
        // running.
        LaunchProgress::WaitForLaunch
        | LaunchProgress::LogSettingUser
        | LaunchProgress::LogLwjglVersion
        | LaunchProgress::LogOpenALLoaded => LaunchView {
            kind: "wait-for-launch",
            loading: true,
            ..LaunchView::default()
        },
        LaunchProgress::LogTextureLoaded => LaunchView {
            kind: "game-started",
            loading: true,
            ..LaunchView::default()
        },
    };

    Some(view)
}

#[cfg(test)]
mod tests {
    use super::{LaunchView, launch_view};
    use download::progress::{DownloadPhase, DownloadSnapshot};
    use launch::LaunchProgress;

    fn snapshot(phase: DownloadPhase, completed_bytes: u64, total_bytes: u64) -> DownloadSnapshot {
        DownloadSnapshot {
            phase,
            completed_bytes,
            total_bytes,
        }
    }

    #[test]
    fn a_download_batch_carries_the_two_byte_counts() {
        let view = launch_view(&LaunchProgress::CompleteFiles(snapshot(
            DownloadPhase::DownloadFiles,
            1024,
            4096,
        )))
        .expect("a download is shown");

        assert_eq!(view.kind, "download-files");
        assert!(!view.loading);
        assert_eq!(view.value, 1024.0);
        assert_eq!(view.max, 4096.0);
    }

    #[test]
    fn a_batch_that_only_verifies_names_the_verify_stage() {
        let view = launch_view(&LaunchProgress::CompleteFiles(snapshot(
            DownloadPhase::VerifyExistingFiles,
            0,
            4096,
        )))
        .expect("a verify is shown");

        assert_eq!(view.kind, "verify-files");
        assert!(view.loading);
    }

    #[test]
    fn a_batch_with_nothing_to_fetch_is_a_verify_and_not_zero_over_zero() {
        let view = launch_view(&LaunchProgress::CompleteFiles(snapshot(
            DownloadPhase::DownloadFiles,
            0,
            0,
        )))
        .expect("an empty batch is shown");

        assert_eq!(view.kind, "verify-files");
    }

    #[test]
    fn the_startup_markers_share_one_stage() {
        for progress in [
            LaunchProgress::WaitForLaunch,
            LaunchProgress::LogSettingUser,
            LaunchProgress::LogLwjglVersion,
            LaunchProgress::LogOpenALLoaded,
        ] {
            let view = launch_view(&progress).expect("a startup marker is shown");

            assert_eq!(view.kind, "wait-for-launch");
        }
    }

    #[test]
    fn the_authlib_step_updates_nothing() {
        assert!(
            launch_view(&LaunchProgress::InstallAuthlibInjector(snapshot(
                DownloadPhase::DownloadFiles,
                1,
                2
            )))
            .is_none()
        );
    }

    #[test]
    fn a_stage_view_leaves_the_measure_behind() {
        let view = launch_view(&LaunchProgress::Prepare).expect("a stage is shown");

        assert_eq!(
            view,
            LaunchView {
                kind: "preparing-launch",
                loading: true,
                ..LaunchView::default()
            }
        );
    }
}
