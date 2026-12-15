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

use std::sync::Arc;

use download::progress::DownloadPhase;
use launch::LaunchProgress;
use shared::Sink;

use crate::usecases::generation::{Gate, Token};
use crate::usecases::launch::{self as launch_usecase, LaunchUpdate};
use crate::usecases::tasks::{TaskCenter, TaskReservation};

use iced::Task;

use crate::iced_frontend::screens::launch::{LaunchData, ProgressKind};
use crate::iced_frontend::shared::Shared;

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

/// Where a launch is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// Nothing asked for.
    #[default]
    Idle,
    /// Asked for, waiting for the task centre to go idle.
    Waiting,
    /// The flow runs and owns the exclusive lane.
    Running,
    /// The flow reported its own ending and the screen is showing it.
    Settled,
}

/// One report from the flow, as this binding carries it.
///
/// The launch crate's `LaunchUpdate` holds a boxed `Account`, which is neither
/// `Clone` nor `Debug`; the one variant that carries it is turned into a log line
/// in the sink, and everything the screen draws travels here instead. That keeps
/// the message `Clone`, which the shell's own message has to be.
#[derive(Debug, Clone)]
pub enum Event {
    /// The flow's progress.
    Launch(LaunchProgress),
    /// The account is being refreshed, before a stage bar is set.
    RefreshAccount,
    /// A failure shown on the screen rather than in a dialog.
    Error(String),
    /// A dialog the flow raised.
    Dialog(String),
    /// The run is over.
    Finished {
        /// Whether the launcher should close.
        quit_app: bool,
        /// Whether the player's setting asks for music to pause.
        pause_music: bool,
    },
}

impl Event {
    /// The event for one update, or `None` for the ones this binding does not
    /// carry: the refreshed account is the accounts binding's, and it is logged
    /// here rather than dropped in silence.
    fn of(update: &LaunchUpdate) -> Option<Self> {
        match update {
            LaunchUpdate::Launch(progress) => Some(Self::Launch(progress.clone())),
            LaunchUpdate::RefreshAccount => Some(Self::RefreshAccount),
            LaunchUpdate::Error(message) => Some(Self::Error(message.clone())),
            LaunchUpdate::Dialog(dialog) => Some(Self::Dialog(format!("{dialog:?}"))),
            LaunchUpdate::Finished {
                quit_app,
                pause_music,
            } => Some(Self::Finished {
                quit_app: *quit_app,
                pause_music: *pause_music,
            }),
            LaunchUpdate::Account(account) => {
                log::debug!(
                    target: "launch",
                    "the launch refreshed a {} account; the store already holds it",
                    account.kind()
                );

                None
            }
        }
    }
}

/// This binding's messages.
#[derive(Clone)]
pub enum Message {
    /// A surface asked for a launch of that instance.
    Request(String),
    /// A quick-join row asked for a launch that enters a world or a server.
    RequestWithTarget(String, Box<launch::LaunchTarget>),
    /// `instance.toml` was read on the runtime.
    Read(Option<Box<instance::Instance>>),
    /// One report from the running flow, and the token of the run that sent it.
    Progress(Token, Event),
    /// The launch screen's cancel button, or the screen being left.
    Cancel,
}

impl std::fmt::Debug for Message {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(id) => formatter.debug_tuple("Request").field(id).finish(),
            Self::RequestWithTarget(id, _) => formatter
                .debug_tuple("RequestWithTarget")
                .field(&id)
                .finish(),
            Self::Read(instance) => formatter
                .debug_tuple("Read")
                .field(&instance.as_ref().map(|instance| &instance.id))
                .finish(),
            Self::Progress(_, event) => formatter.debug_tuple("Progress").field(event).finish(),
            Self::Cancel => formatter.write_str("Cancel"),
        }
    }
}

/// The launch flow: the one thing that takes the task centre's exclusive lane.
///
/// A launch is not a task. It waits for the centre to go idle and then takes the
/// lane, because it has its own screen and its own cancel button rather than a row
/// in the queue. Cancelling is not only dropping the flow: once the crate has
/// spawned the game the process outlives it, so a cancel stops the session too —
/// which is why the screen's cancel button is never disabled.
pub struct LaunchBinding {
    /// Where the launch is in its life.
    phase: Phase,
    /// The instance the pending or running launch belongs to. It outlives the
    /// request because a cancel must still name the process it has to stop.
    instance_id: Option<String>,
    /// The pids already running for that instance when the launch was asked for: a
    /// cancel stops only what this launch started.
    running_before: Vec<u32>,
    /// The world or server the launch should enter, which only a quick-join row
    /// asks for.
    target: Option<launch::LaunchTarget>,
    /// The run whose reports still apply.
    token: Option<Token>,
    /// The one gate every run's token comes from.
    gate: Gate,
    /// The exclusive lane, held while the flow runs. Dropping it admits whatever
    /// queued behind the launch.
    reservation: Option<TaskReservation>,
}

impl LaunchBinding {
    /// Nothing asked for.
    pub fn new() -> Self {
        Self {
            phase: Phase::Idle,
            instance_id: None,
            running_before: Vec::new(),
            target: None,
            token: None,
            gate: Gate::new(),
            reservation: None,
        }
    }

    /// Where the launch is in its life, which the screen's cancel button reads.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether anything is in flight — waiting, running or already settled.
    pub fn busy(&self) -> bool {
        self.phase == Phase::Waiting || self.phase == Phase::Running || self.reservation.is_some()
    }

    /// Asks for a launch of `instance_id`, reading the instance on the runtime.
    ///
    /// Idempotent: a second ask while one launch is waiting or running is dropped
    /// and logged, which is what the Slint adapter did.
    pub fn request(&mut self, instance_id: String) -> Task<Message> {
        self.request_with_target(instance_id, None)
    }

    /// The same ask, entering a world or a server once the game is up: what a
    /// quick-join row in the game screen's second column sends.
    pub fn request_with_target(
        &mut self,
        instance_id: String,
        target: Option<launch::LaunchTarget>,
    ) -> Task<Message> {
        if self.busy() {
            log::warn!(
                target: "launch",
                "a launch of '{instance_id}' was ignored: another one is waiting or running"
            );

            return Task::none();
        }

        self.instance_id = Some(instance_id.clone());
        self.target = target;
        self.phase = Phase::Waiting;

        Task::perform(
            async move {
                instance::get_instance_by_id(&instance_id)
                    .await
                    .map(Box::new)
            },
            Message::Read,
        )
    }

    /// This binding's messages.
    pub fn update(
        &mut self,
        message: Message,
        shared: &mut Shared,
        centre: &Arc<TaskCenter>,
    ) -> Task<Message> {
        match message {
            Message::Request(instance_id) => self.request(instance_id),
            Message::RequestWithTarget(instance_id, target) => {
                self.request_with_target(instance_id, Some(*target))
            }
            Message::Read(read) => self.read(read, shared, centre),
            Message::Progress(token, event) => self.progress(token, event, shared),
            Message::Cancel => {
                if self.cancel(shared) {
                    log::info!(target: "launch", "the launch was cancelled");
                }

                Task::none()
            }
        }
    }

    /// The instance has been read: open the screen and either start the flow or
    /// wait for the centre.
    fn read(
        &mut self,
        read: Option<Box<instance::Instance>>,
        shared: &mut Shared,
        centre: &Arc<TaskCenter>,
    ) -> Task<Message> {
        let Some(instance) = read else {
            log::error!(target: "launch", "failed to read the instance to launch");
            self.phase = Phase::Idle;
            self.instance_id = None;

            return Task::none();
        };

        // The pids already running for this instance, so a cancel leaves an older
        // game of the same instance alone.
        self.running_before = launch::running::running_instances()
            .into_iter()
            .filter(|session| session.id == instance.id)
            .map(|session| session.pid)
            .collect();
        self.instance_id = Some(instance.id.clone());

        // The screen opens at once, so the wait has somewhere to be shown and a
        // cancel button.
        let data = &mut shared.launch;
        data.has_instance = true;
        data.instance_name = instance.config.name.clone();
        data.minecraft_version = instance.config.runtime.minecraft.clone();
        data.has_loader = instance.config.runtime.mod_loader_type.is_some();
        data.loader_type = instance
            .config
            .runtime
            .mod_loader_type
            .as_ref()
            .map(|loader| loader.to_string())
            .unwrap_or_default();
        data.loader_version = instance
            .config
            .runtime
            .mod_loader_version
            .clone()
            .unwrap_or_default();
        data.progress_kind = ProgressKind::PreparingLaunch;
        data.progress_loading = true;
        data.error = false;
        data.error_message.clear();

        self.start(shared, centre, *instance)
    }

    /// Starts the flow if the centre is idle, which is what the Slint adapter did
    /// on every task event: the centre going idle is the only thing that releases
    /// a launch.
    pub fn start(
        &mut self,
        shared: &mut Shared,
        centre: &Arc<TaskCenter>,
        instance: instance::Instance,
    ) -> Task<Message> {
        if self.phase != Phase::Waiting {
            return Task::none();
        }

        let Some(reservation) = centre.reserve_exclusive() else {
            return Task::none();
        };

        let token = self.gate.issue();
        self.token = Some(token.clone());
        self.reservation = Some(reservation);
        self.phase = Phase::Running;

        let config = shared.config.clone();
        let (sender, receiver) = futures::channel::mpsc::unbounded::<Event>();
        let sink: Sink<LaunchUpdate> = Arc::new(move |update| {
            // The account the flow refreshed has no place in the message; it is
            // logged by `Event::of` and the store already holds it.
            if let Some(event) = Event::of(&update) {
                let _ = sender.unbounded_send(event);
            }
        });

        let flow = Task::stream(futures::StreamExt::map(receiver, move |event| {
            Message::Progress(token.clone(), event)
        }));

        let target = self.target.take();

        Task::batch([
            Task::perform(
                launch_usecase::run(config, Some(instance), target, sink),
                |()| Message::Cancel,
            )
            .discard(),
            flow,
        ])
    }

    /// One update from the flow, applied only while its token is current.
    fn progress(&mut self, token: Token, event: Event, shared: &mut Shared) -> Task<Message> {
        if !token.is_current() {
            return Task::none();
        }

        match event {
            Event::Launch(progress) => {
                if let Some(view) = launch_view(&progress) {
                    view.apply(&mut shared.launch);
                }
            }
            Event::RefreshAccount => {
                shared.launch.progress_kind = ProgressKind::PreparingLaunch;
                shared.launch.progress_loading = true;
            }
            Event::Error(message) => {
                shared.launch.error = true;
                shared.launch.progress_kind = ProgressKind::Error;
                shared.launch.error_message = message;
                shared.launch.progress_loading = false;
            }
            Event::Dialog(dialog) => {
                log::info!(target: "launch", "the launch raised {dialog}");
            }
            Event::Finished {
                pause_music,
                quit_app,
            } => {
                self.settle();
                shared.launch.progress_kind = ProgressKind::GameStarted;
                shared.launch.progress_loading = false;
                log::info!(
                    target: "launch",
                    "the launch finished (quit_app={quit_app}, pause_music={pause_music})"
                );
            }
        }

        Task::none()
    }

    /// The flow reported its own ending. The lane goes back at once: an error
    /// screen is not work, and queued installs should not wait for the player to
    /// close it.
    fn settle(&mut self) {
        self.reservation = None;
        self.phase = Phase::Settled;
        // The game stays as it is: this launch is over, not cancelled.
        self.instance_id = None;
        self.running_before.clear();
        self.token = None;
    }

    /// Cancels the waiting request or the running flow, and stops the process this
    /// launch already spawned. Returns whether there was anything to cancel.
    pub fn cancel(&mut self, shared: &mut Shared) -> bool {
        let busy = self.busy();

        // A newer token makes every report from the run that was going stop being
        // current, which is this side's stand-in for aborting its task.
        self.token = None;
        self.target = None;
        self.gate.invalidate();
        self.reservation = None;
        self.phase = Phase::Idle;
        shared.launch = LaunchData::default();

        if busy {
            self.stop_session();
        }

        busy
    }

    /// Stops the session this launch started, when the game is already up. The
    /// pids recorded at request time are skipped, so an older game of the same
    /// instance is left alone.
    fn stop_session(&mut self) {
        let Some(id) = self.instance_id.take() else {
            return;
        };
        let before = std::mem::take(&mut self.running_before);

        for session in launch::running::running_instances() {
            if session.id == id && !before.contains(&session.pid) {
                log::info!(
                    target: "launch",
                    "cancelling the launch stops the process {} of '{id}'",
                    session.pid
                );
                launch::running::terminate(session.pid);
            }
        }
    }
}

impl Default for LaunchBinding {
    fn default() -> Self {
        Self::new()
    }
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
