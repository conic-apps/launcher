// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch screen's presenter: a pure mapping — the launch crate's
//! [`LaunchProgress`] becomes a write to the screen's data, and the tests come
//! with it.
//!
//! The controller's invariants:
//!
//! * **A launch is not a task.** It waits for `TaskCenter` to go idle and then
//!   takes the exclusive lane with `reserve_exclusive()`, which is what the queue
//!   behind an install must not be held by. `TaskReservation` gives the lane back
//!   on drop, so it lives exactly as long as the flow.
//! * **Cancelling aborts the flow and ignores late reports.** The run's task is
//!   abortable and its handle is aborted on cancel, while the run's `Token` from
//!   `support::generation` also drops any report that was already queued.
//! * **The sink becomes a stream.** `screens::launch::flow::run` reports through a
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
//! * The dialogs a launch can raise (`LaunchDialog`), the "pause music on launch"
//!   setting and closing the app are carried back as messages for the shell to
//!   route. The refreshed account is projected into `LaunchData` directly.
//!
//! [`ProgressKind::from_name`](crate::screens::launch::ProgressKind::from_name)
//! maps an unknown stage to `Preparing`.

use std::sync::Arc;

use download::progress::DownloadPhase;
use launch::LaunchProgress;
use shared::Sink;

use crate::screens::launch::flow::{self as launch_flow, LaunchUpdate};
use crate::services::tasks::center::{TaskCenter, TaskReservation};
use crate::support::generation::{Gate, Token};
use iced::Task;

use crate::screens::launch::{LaunchData, ProgressKind};
use crate::shared::Shared;

/// One write to the progress screen, computed off the UI thread.
#[derive(Debug, Default, PartialEq)]
pub struct LaunchView {
    /// The stage the screen names.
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

impl LaunchView {
    /// A stage with no measure of its own.
    fn stage(kind: &'static str) -> Self {
        Self {
            kind,
            loading: true,
            ..Self::default()
        }
    }

    /// Writes this view into the screen's data.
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
#[derive(Debug, Clone)]
pub enum Event {
    /// The flow's progress.
    Launch(LaunchProgress),
    /// The account is being refreshed, before a stage bar is set.
    RefreshAccount,
    /// The flow refreshed and selected an account.
    Account {
        /// The account kind, which names the auth service and tints the ring.
        kind: &'static str,
        /// The profile name shown in the summary.
        profile_name: String,
        /// The 48px head the launch screen draws.
        avatar: Option<iced::widget::image::Handle>,
    },
    /// A failure shown on the screen rather than in a dialog.
    Error(String),
    /// A refusal the root shows as one of the launch-error dialogs.
    Dialog(launch_flow::LaunchDialog),
    /// The run is over.
    Finished {
        /// Whether the launcher should close.
        quit_app: bool,
        /// Whether the player's setting asks for music to pause.
        pause_music: bool,
    },
}

impl Event {
    /// The event for one update.
    fn of(update: &LaunchUpdate) -> Self {
        match update {
            LaunchUpdate::Launch(progress) => Self::Launch(progress.clone()),
            LaunchUpdate::RefreshAccount => Self::RefreshAccount,
            LaunchUpdate::Error(message) => Self::Error(message.clone()),
            LaunchUpdate::Dialog(dialog) => Self::Dialog(*dialog),
            LaunchUpdate::Finished {
                quit_app,
                pause_music,
            } => Self::Finished {
                quit_app: *quit_app,
                pause_music: *pause_music,
            },
            LaunchUpdate::Account(account) => Self::Account {
                kind: account.kind(),
                profile_name: account.get_profile_name(),
                avatar: crate::services::accounts::account_head(
                    Some(account),
                    crate::graphics::widgets::display::player_skin::HERO_SIZE,
                ),
            },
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
    /// A task event: a launch waiting for the centre asks for the lane again.
    TryStart,
    /// Show one of the four launch refusals.
    Dialog(launch_flow::LaunchDialog),
    /// The flow finished; the shell pauses music, quits, or returns to the game.
    Finished {
        /// Whether the launcher should close.
        quit_app: bool,
        /// Whether the player's setting asks for music to pause.
        pause_music: bool,
    },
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
            Self::TryStart => formatter.write_str("TryStart"),
            Self::Dialog(dialog) => formatter.debug_tuple("Dialog").field(dialog).finish(),
            Self::Finished {
                quit_app,
                pause_music,
            } => formatter
                .debug_tuple("Finished")
                .field(quit_app)
                .field(pause_music)
                .finish(),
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
    /// The instance read for a launch that is still waiting for the centre. It is
    /// kept until the exclusive lane is taken so a later task event can retry.
    pending: Option<instance::Instance>,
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
    /// Aborts the running flow's task, so a cancelled launch cannot spawn the
    /// game after the button was pressed.
    abort: Option<iced::task::Handle>,
}

impl LaunchBinding {
    /// Nothing asked for.
    pub fn new() -> Self {
        Self {
            phase: Phase::Idle,
            instance_id: None,
            pending: None,
            running_before: Vec::new(),
            target: None,
            token: None,
            gate: Gate::new(),
            reservation: None,
            abort: None,
        }
    }

    /// Where the launch is in its life, which the screen's cancel button reads.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether anything is in flight — waiting or running.
    pub fn busy(&self) -> bool {
        self.phase == Phase::Waiting || self.phase == Phase::Running || self.reservation.is_some()
    }

    /// Asks for a launch of `instance_id`, reading the instance on the runtime.
    ///
    /// Idempotent: a second ask while one launch is waiting or running is dropped
    /// and logged.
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
        self.pending = None;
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
            Message::TryStart => self.try_start(shared, centre),
            Message::Dialog(_) | Message::Finished { .. } => Task::none(),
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
            self.pending = None;
            shared.launch = LaunchData::default();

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
        // cancel button. A fresh projection clears whatever the previous launch
        // left on screen.
        let mut data = LaunchData {
            has_instance: true,
            instance_name: instance.config.name.clone(),
            minecraft_version: instance.config.runtime.minecraft.clone(),
            has_loader: instance.config.runtime.mod_loader_type.is_some(),
            loader_type: instance
                .config
                .runtime
                .mod_loader_type
                .as_ref()
                .map(|loader| loader.to_string())
                .unwrap_or_default(),
            loader_version: instance
                .config
                .runtime
                .mod_loader_version
                .clone()
                .unwrap_or_default(),
            progress_kind: ProgressKind::WaitingTasks,
            progress_loading: true,
            ..LaunchData::default()
        };

        if let Some(account) = account::store().selected() {
            data.has_account = true;
            data.account_kind = account.kind().to_owned();
            data.profile_name = account.get_profile_name();
            data.account_avatar = crate::services::accounts::account_head(
                Some(&account),
                crate::graphics::widgets::display::player_skin::HERO_SIZE,
            );
        }

        shared.launch = data;
        self.pending = Some(*instance);

        self.try_start(shared, centre)
    }

    /// Starts the flow if the centre is idle, on every task event: the centre going
    /// idle is the only thing that releases
    /// a launch. The instance stays pending until the exclusive lane is taken.
    fn try_start(&mut self, shared: &mut Shared, centre: &Arc<TaskCenter>) -> Task<Message> {
        if self.phase != Phase::Waiting || self.pending.is_none() {
            return Task::none();
        }

        let Some(reservation) = centre.reserve_exclusive() else {
            return Task::none();
        };

        let Some(instance) = self.pending.take() else {
            return Task::none();
        };

        let token = self.gate.issue();
        self.token = Some(token.clone());
        self.reservation = Some(reservation);
        self.phase = Phase::Running;

        // The waiting line gives way to the first stage; the flow's own first
        // report follows shortly.
        shared.launch.progress_kind = ProgressKind::PreparingLaunch;
        shared.launch.progress_loading = true;

        let config = shared.config.clone();
        let (sender, receiver) = futures::channel::mpsc::unbounded::<Event>();
        let sink: Sink<LaunchUpdate> = Arc::new(move |update| {
            let _ = sender.unbounded_send(Event::of(&update));
        });

        let flow = Task::stream(futures::StreamExt::map(receiver, move |event| {
            Message::Progress(token.clone(), event)
        }));

        let target = self.target.take();

        let instance_id = instance.id.clone();
        let (run, abort) = Task::perform(
            async move {
                // The request may have waited behind an install that changed the
                // instance on disk, so re-read before launching.
                let instance = instance::get_instance_by_id(&instance_id)
                    .await
                    .unwrap_or(instance);
                launch_flow::run(config, Some(instance), target, sink).await;
            },
            |()| Message::Cancel,
        )
        .discard()
        .abortable();
        self.abort = Some(abort);

        Task::batch([run, flow])
    }

    /// One update from the flow, applied only while its token is current.
    fn progress(&mut self, token: Token, event: Event, shared: &mut Shared) -> Task<Message> {
        if !token.is_current() {
            return Task::none();
        }

        match event {
            Event::Launch(progress) => {
                if matches!(
                    progress,
                    LaunchProgress::LogLwjglVersion
                        | LaunchProgress::LogOpenALLoaded
                        | LaunchProgress::LogTextureLoaded
                ) && shared.dialogs.open == Some(crate::shared::Dialog::ConfirmQuitApp)
                {
                    shared.dialogs.close();
                }
                if let Some(view) = launch_view(&progress) {
                    view.apply(&mut shared.launch);
                }
            }
            Event::RefreshAccount => {
                shared.launch.progress_kind = ProgressKind::RefreshAccount;
                shared.launch.progress_loading = true;
            }
            Event::Account {
                kind,
                profile_name,
                avatar,
            } => {
                shared.launch.has_account = true;
                shared.launch.account_kind = kind.to_owned();
                shared.launch.profile_name = profile_name;
                shared.launch.account_avatar = avatar;
            }
            Event::Error(message) => {
                self.settle();
                shared.launch.error = true;
                shared.launch.progress_kind = ProgressKind::Error;
                shared.launch.error_message = message;
                shared.launch.progress_loading = false;
            }
            Event::Dialog(dialog) => {
                log::info!(target: "launch", "the launch raised {dialog:?}");
                self.settle();

                return Task::done(Message::Dialog(dialog));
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

                return Task::done(Message::Finished {
                    quit_app,
                    pause_music,
                });
            }
        }

        Task::none()
    }

    /// The flow reported its own ending. The lane goes back at once: an error
    /// screen is not work, and queued installs should not wait for the player to
    /// close it.
    fn settle(&mut self) {
        if let Some(abort) = self.abort.take() {
            abort.abort();
        }
        self.reservation = None;
        self.phase = Phase::Settled;
        // The game stays as it is: this launch is over, not cancelled.
        self.instance_id = None;
        self.pending = None;
        self.running_before.clear();
        self.token = None;
    }

    /// Cancels the waiting request or the running flow, and stops the process this
    /// launch already spawned. Returns whether there was anything to cancel.
    pub fn cancel(&mut self, shared: &mut Shared) -> bool {
        let busy = self.busy();

        // Abort the task and make every report from the run that was going stop
        // being current.
        if let Some(abort) = self.abort.take() {
            abort.abort();
        }
        self.token = None;
        self.target = None;
        self.pending = None;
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

use crate::overlays::state::Message as OverlayMessage;
use crate::screens::Message as ScreenMessage;
use crate::screens::Screen;
use crate::screens::ScreenContext;
use crate::screens::Screens;
use crate::shell::Message as ShellMessage;

impl Screens {
    /// The launch flow's own messages and the shell's answers to them.
    pub(crate) fn launch_flow(
        &mut self,
        inner: crate::screens::launch::controller::Message,

        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::screens::launch::controller::Message as LaunchMessage;

        let centre = std::sync::Arc::clone(&cx.services.centre);
        let requested = matches!(
            inner,
            LaunchMessage::Request(_) | LaunchMessage::RequestWithTarget(_, _)
        );
        let dialog = match &inner {
            LaunchMessage::Dialog(dialog) => Some(*dialog),
            _ => None,
        };
        let finished = match &inner {
            LaunchMessage::Finished {
                quit_app,
                pause_music,
            } => Some((*quit_app, *pause_music)),
            _ => None,
        };
        let task = self
            .launch_binding
            .update(inner, &mut *cx.shared, &centre)
            .map(|inner| ShellMessage::Screens(ScreenMessage::LaunchFlow(inner)));

        if let Some(dialog) = dialog {
            cx.overlays
                .dialogs
                .raise_launch_error(&mut *cx.shared, launch_error(dialog));

            return task;
        }

        if let Some((quit_app, pause_music)) = finished {
            let mut tasks = vec![task];

            if pause_music {
                tasks.push(
                    cx.overlays
                        .music
                        .update(crate::services::music::Message::Pause, &mut *cx.shared)
                        .map(|inner| ShellMessage::Overlays(OverlayMessage::Music(inner))),
                );
            }

            if quit_app {
                crate::native::leave_dock();
                tasks.push(iced::exit());
            } else {
                tasks.push(Task::done(ShellMessage::Screens(ScreenMessage::Navigate(
                    Screen::Game,
                ))));
            }

            return Task::batch(tasks);
        }

        if requested {
            task.chain(Task::done(ShellMessage::Screens(ScreenMessage::OpenLaunch)))
        } else if self.launch_binding.phase() == crate::screens::launch::controller::Phase::Idle
            && cx.shared.navigation.current == Screen::Launch
        {
            task.chain(Task::done(ShellMessage::Screens(ScreenMessage::Navigate(
                Screen::Game,
            ))))
        } else {
            task
        }
    }

    /// Opens the launch screen once its instance exists.
    pub(crate) fn open_launch(&mut self, cx: &mut ScreenContext<'_>) -> Task<ShellMessage> {
        if cx.shared.launch.has_instance {
            Task::done(ShellMessage::Screens(ScreenMessage::Navigate(
                Screen::Launch,
            )))
        } else {
            Task::none()
        }
    }

    /// The launch screen's one press is the cancel.
    pub(crate) fn launch_screen_message(
        &mut self,
        inner: crate::screens::launch::Message,

        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        let task = self
            .update(
                ScreenMessage::Launch(inner.clone()),
                &mut *cx.shared,
                &mut cx.overlays.dropdown,
            )
            .map(ShellMessage::Screens);

        match inner {
            crate::screens::launch::Message::Cancel => {
                task.chain(Task::done(ShellMessage::Screens(
                    ScreenMessage::LaunchFlow(crate::screens::launch::controller::Message::Cancel),
                )))
            }
        }
    }
}

fn launch_error(
    dialog: crate::screens::launch::flow::LaunchDialog,
) -> crate::overlays::dialogs::launch_errors::LaunchError {
    use crate::overlays::dialogs::launch_errors::LaunchError;
    use crate::screens::launch::flow::LaunchDialog;

    match dialog {
        LaunchDialog::NoAccount => LaunchError::NoAccount,
        LaunchDialog::NoMicrosoftAccount => LaunchError::NoMicrosoftAccount,
        LaunchDialog::AccountRefreshFailed => LaunchError::AccountRefreshFailed,
        LaunchDialog::NoSuitableJava => LaunchError::NoSuitableJava,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{LaunchBinding, LaunchView, Message, Phase, launch_view};
    use crate::services::tasks::center::TaskCenter;
    use crate::shared::Shared;
    use download::progress::{DownloadPhase, DownloadSnapshot};
    use launch::LaunchProgress;

    fn centre() -> Arc<TaskCenter> {
        TaskCenter::new(Arc::new(|_| {}), Arc::new(|_| {}), Arc::new(|_| None))
    }

    fn pending_instance() -> instance::Instance {
        instance::Instance {
            config: instance::InstanceConfig::new("Test", "1.20.1"),
            id: "test".to_owned(),
            ..instance::Instance::default()
        }
    }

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

    #[test]
    fn a_refusal_and_a_finish_keep_their_details_for_the_shell() {
        use super::Event;
        use crate::screens::launch::flow::{LaunchDialog, LaunchUpdate};

        assert!(matches!(
            Event::of(&LaunchUpdate::Dialog(LaunchDialog::NoSuitableJava)),
            Event::Dialog(LaunchDialog::NoSuitableJava)
        ));
        assert!(matches!(
            Event::of(&LaunchUpdate::Finished {
                quit_app: true,
                pause_music: false,
            }),
            Event::Finished {
                quit_app: true,
                pause_music: false
            }
        ));
    }

    #[test]
    fn a_waiting_launch_keeps_its_instance_and_starts_when_the_lane_frees() {
        let centre = centre();
        let held = centre.reserve_exclusive().expect("the lane starts free");
        let mut binding = LaunchBinding::new();
        binding.phase = Phase::Waiting;
        binding.pending = Some(pending_instance());
        let mut shared = Shared::new(config::Config::default());

        let _task = binding.update(Message::TryStart, &mut shared, &centre);
        assert_eq!(binding.phase, Phase::Waiting);
        assert!(binding.pending.is_some());

        drop(held);
        let _task = binding.update(Message::TryStart, &mut shared, &centre);
        assert_eq!(binding.phase, Phase::Running);
        assert!(binding.pending.is_none());
        assert!(binding.reservation.is_some());
        assert!(binding.abort.is_some());

        assert!(binding.cancel(&mut shared));
        assert_eq!(binding.phase, Phase::Idle);
        assert!(binding.reservation.is_none());
        assert!(binding.abort.is_none());
    }

    #[test]
    fn cancelling_a_waiting_launch_drops_the_pending_instance() {
        let mut binding = LaunchBinding::new();
        binding.phase = Phase::Waiting;
        binding.pending = Some(pending_instance());
        let mut shared = Shared::new(config::Config::default());

        assert!(binding.cancel(&mut shared));
        assert_eq!(binding.phase, Phase::Idle);
        assert!(binding.pending.is_none());
    }
}
