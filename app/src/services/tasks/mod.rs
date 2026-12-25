// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The task centre's projection — the tasks the notification centre lists, the
//! previews that carry a newly started one into the corner, the stop the
//! confirmation asks about, and what a press on a card opens.
//!
//! `TaskCenter` stays the only copy of the registry. What lands in
//! [`Shared::tasks`] is a projection of its events, rebuilt by [`Tasks::apply`]
//! whenever the centre reports one — so nothing here caches a task, and a `view`
//! that reads `Shared` every frame needs no refresh call. Newest first; the task
//! count is not stored, because the centre draws its badge from `items.len()`.
//! The confirmation policy is the centre's, so the answer to a stop request is
//! handed in, and what a confirm stops is returned, because the calls stay with
//! the root.
//!
//! # What is the caller's
//!
//! * The beats. A preview's five seconds and its 220ms exit are the toast's own;
//!   this module only marks a preview as leaving and drops it.
//! * The sink. `TaskSink` is called from whichever thread runs the work, so the
//!   root needs a channel it drains into [`Tasks::apply`], the arrangement the
//!   notification centre documents for its own producers.
//! * The notice action. `TaskNoticeAction` turns a finished task's target into the
//!   click its `TaskFinished` notice carries, which needs the shell's own message.
//! * Whether the centre is up: the flag is handed to [`Tasks::apply`] instead of
//!   read from `Shared`.
//!
//! # Gaps
//!
//! * `failed` has no producer: the centre removes a task's row whatever its
//!   outcome, and a failure arrives as a `TaskFailed` notice carrying the detail,
//!   so no row is ever drawn red.
//! * A language change reaches a task already on screen only when it next
//!   reports, because the shared model keeps the two resolved sentences.
//! * The detail panel's mirror of a content task's progress has no producer until
//!   the content binding lands. Nothing is lost — [`Tasks::active_content_download`]
//!   is the query the panel needs — but until then a panel opened from the centre
//!   draws no progress of its own.
//! * The two observers have no home yet. The launch screen's retry and the game
//!   screen's install-button projection are screen state, so they run where the
//!   root drains an event into [`Tasks::apply`].

// The surfaces that read this are ported but the shell does not route to them yet;
// the allow goes away with the last of the controllers.
#![allow(dead_code)]

pub(crate) mod center;
pub(crate) mod progress;

use std::collections::HashMap;

use config::Config;
use install::InstallSettings;

use shared::task::{
    TaskEvent, TaskId, TaskKind, TaskProgress, TaskSnapshot, TaskStage, TaskState as TaskPhase,
    TaskTarget,
};

use crate::services::tasks::center::CancelDecision;
use crate::shared::{Dialog, Shared, TaskItem};
use iced::Task;

/// Projects the launcher configuration into the installer's inputs.
pub(crate) fn install_settings(config: &Config) -> InstallSettings {
    InstallSettings {
        download: config.download.clone(),
        prefer_mojang_java: config.prefer_mojang_java,
        disabled_java_runtimes: config.disabled_java_runtime.clone(),
        change_game_language: config.accessibility.change_game_language,
        language: config.language.clone(),
    }
}

/// The projection's own memory: what each live task's card opens, and the stop
/// the confirmation dialog is asking about.
///
/// Neither fits the shared item — the card draws a sentence and a flag, not the
/// target itself — and neither is transient UI state, so it rides with the
/// controller rather than in `Shared`.
#[derive(Default)]
pub struct Tasks {
    targets: HashMap<TaskId, TaskTarget>,
    pending: Option<PendingCancel>,
}

/// The task a raised confirmation names, kept with the prompt's own text.
struct PendingCancel {
    id: TaskId,
    subject: String,
}

impl Tasks {
    /// A projection with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// One event off the centre, projected into [`Shared::tasks`].
    ///
    /// `centre_open` is the notification centre's visibility: a new task is not
    /// previewed while the centre that lists it is already up.
    pub fn apply(&mut self, shared: &mut Shared, centre_open: bool, event: TaskEvent) {
        match event {
            TaskEvent::Added(snapshot) => self.added(shared, centre_open, snapshot),
            TaskEvent::Updated(snapshot) => self.updated(shared, snapshot),
            TaskEvent::Removed { id, .. } => self.removed(shared, id),
        }

        shared.tasks.active = !shared.tasks.items.is_empty();
    }

    /// `setup`'s replay: a centre that already holds tasks when the binding is
    /// built is projected in the order they were started.
    ///
    /// The centre's snapshot is oldest first and each one is `Added`, so the
    /// lists come out newest first, as they do live.
    pub fn replay(&mut self, shared: &mut Shared, centre_open: bool, snapshots: Vec<TaskSnapshot>) {
        for snapshot in snapshots {
            self.apply(shared, centre_open, TaskEvent::Added(snapshot));
        }
    }

    /// What a press on the card's body opens, or `None` when the task is gone.
    pub fn activate(&self, id: u64) -> Option<TaskTarget> {
        self.target(id).cloned()
    }

    /// `action-kind`: what the card's body does, `"none"` when it does nothing.
    pub fn action_kind(&self, id: u64) -> &'static str {
        self.target(id).map_or("none", action_kind)
    }

    /// The centre's answer to a stop the card's X asked for.
    ///
    /// A task that has not run long enough is already stopped by the answer; the
    /// one the centre asks about raises the confirmation and names its subject.
    pub fn cancel_requested(&mut self, shared: &mut Shared, decision: CancelDecision) {
        let CancelDecision::NeedsConfirm(snapshot) = decision else {
            return;
        };

        self.pending = Some(PendingCancel {
            id: snapshot.id,
            subject: snapshot.spec.subject.clone(),
        });
        shared.dialogs.open = Some(Dialog::ConfirmCancelTask);
    }

    /// `TaskState.pending-cancel-subject`, which the prompt's title interpolates.
    pub fn pending_cancel_subject(&self) -> &str {
        self.pending
            .as_ref()
            .map_or("", |pending| pending.subject.as_str())
    }

    /// The prompt's confirm button: the task to stop, for the caller to stop.
    pub fn confirm_cancel(&mut self, shared: &mut Shared) -> Option<TaskId> {
        let id = self.pending.take().map(|pending| pending.id);
        close_confirmation(shared);

        id
    }

    /// The prompt's cancel button, which leaves the task running.
    pub fn dismiss_cancel(&mut self, shared: &mut Shared) {
        self.pending = None;
        close_confirmation(shared);
    }

    /// The content download running for `project_id` in `instance_id`, with the
    /// card its id names: `active_content_download`, which the detail panel asks
    /// when it opens so a panel reached from the centre starts on Cancel instead
    /// of offering a second download of the same project.
    pub fn active_content_download<'a>(
        &self,
        shared: &'a Shared,
        instance_id: &str,
        project_id: &str,
    ) -> Option<(TaskId, &'a TaskItem)> {
        let id = self
            .targets
            .iter()
            .filter(|(_, target)| match target {
                TaskTarget::Content {
                    instance_id: running,
                    project_id: project,
                    ..
                } => running == instance_id && project == project_id,
                _ => false,
            })
            .map(|(id, _)| *id)
            .min()?;

        let item = shared
            .tasks
            .items
            .iter()
            .find(|item| item.id == shared_id(id))?;

        Some((id, item))
    }

    fn added(&mut self, shared: &mut Shared, centre_open: bool, snapshot: TaskSnapshot) {
        self.targets
            .insert(snapshot.id, snapshot.spec.target.clone());
        let row = project(shared, &snapshot);

        shared.tasks.items.insert(0, row.clone());
        if !centre_open {
            shared.tasks.previews.insert(0, row);
        }
    }

    fn updated(&mut self, shared: &mut Shared, snapshot: TaskSnapshot) {
        self.targets
            .insert(snapshot.id, snapshot.spec.target.clone());
        let row = project(shared, &snapshot);

        match shared.tasks.items.iter_mut().find(|item| item.id == row.id) {
            Some(item) => *item = row.clone(),
            // An update should follow its add, but a slow event loop must not
            // lose the card if it does not.
            None => shared.tasks.items.insert(0, row.clone()),
        }

        if let Some(preview) = shared
            .tasks
            .previews
            .iter_mut()
            .find(|preview| preview.id == row.id)
        {
            // A preview on its way out does not come back: the flag is that phase.
            let closing = preview.closing;
            *preview = row;
            preview.closing = closing;
        }
    }

    fn removed(&mut self, shared: &mut Shared, id: TaskId) {
        self.targets.remove(&id);
        shared.tasks.items.retain(|item| item.id != shared_id(id));
        close_preview(shared, shared_id(id));

        // The prompt outlives nothing: a task that left by any route takes the
        // question about stopping it with it.
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.id == id)
        {
            self.pending = None;
            close_confirmation(shared);
        }
    }

    /// The target of a live task, keyed the way the card reports a press.
    fn target(&self, id: u64) -> Option<&TaskTarget> {
        self.targets.get(&TaskId::try_from(id).ok()?)
    }
}

/// The preview's deadline passed: it leaves, and [`expire_preview`] drops it once
/// the toast's exit has played.
pub fn close_preview(shared: &mut Shared, id: u64) {
    if let Some(preview) = shared
        .tasks
        .previews
        .iter_mut()
        .find(|preview| preview.id == id)
    {
        preview.closing = true;
    }
}

/// `expire-toast`: one preview goes, and the centre keeps the row of its task.
pub fn expire_preview(shared: &mut Shared, id: u64) {
    shared.tasks.previews.retain(|preview| preview.id != id);
}

/// `expire-all-toasts`: the centre was opened, so every preview goes and every
/// card stays.
pub fn expire_previews(shared: &mut Shared) {
    shared.tasks.previews.clear();
}

/// `close_confirmation`: the prompt goes. Only the prompt this binding raised is
/// closed, so a dialog that opened over it survives.
fn close_confirmation(shared: &mut Shared) {
    if shared.dialogs.open == Some(Dialog::ConfirmCancelTask) {
        shared.dialogs.close();
    }
}

fn project(shared: &Shared, snapshot: &TaskSnapshot) -> TaskItem {
    let kind = snapshot.spec.kind;
    let (value, max, indeterminate) = progress_fields(snapshot.progress);

    TaskItem {
        id: shared_id(snapshot.id),
        title: title_sentence(shared, kind, &snapshot.spec.subject),
        detail: detail_sentence(shared, snapshot),
        icon: kind_icon(kind),
        value,
        max,
        indeterminate,
        queued: snapshot.state == TaskPhase::Queued,
        cancelling: snapshot.cancelling,
        closing: false,
        running: snapshot.state == TaskPhase::Running,
        failed: false,
    }
}

/// `TaskText.title`: what the task is doing, with the subject the table
/// interpolates.
fn title_sentence(shared: &Shared, kind: TaskKind, subject: &str) -> String {
    use crate::i18n::tasks::task_text as text;

    let lang = shared.i18n;
    match kind {
        TaskKind::ContentDownload => {
            crate::i18n::fill(text::downloading_subject_in(lang), &[&subject])
        }
        TaskKind::ContentInstall | TaskKind::GameInstall => {
            crate::i18n::fill(text::installing_subject_in(lang), &[&subject])
        }
        TaskKind::InstanceImport => {
            crate::i18n::fill(text::importing_subject_in(lang), &[&subject])
        }
        TaskKind::LibraryDownload => text::downloading_conic_nexus_in(lang).to_owned(),
    }
}

/// `TaskText.detail`: the stage the task is in, unless a stop or the queue is
/// what it is waiting on.
fn detail_sentence(shared: &Shared, snapshot: &TaskSnapshot) -> String {
    use crate::i18n::tasks::task_text as text;

    if snapshot.cancelling {
        return text::stopping_in(shared.i18n).to_owned();
    }
    if snapshot.state == TaskPhase::Queued {
        return text::waiting_for_other_tasks_to_finish_in(shared.i18n).to_owned();
    }

    // The title already says "Downloading" or "Installing", so the stage line
    // would repeat it.
    if matches!(
        snapshot.spec.kind,
        TaskKind::ContentDownload | TaskKind::ContentInstall | TaskKind::LibraryDownload
    ) {
        return snapshot.spec.context.clone();
    }

    let stage = stage_sentence(shared, snapshot.stage);
    if snapshot.spec.context.is_empty() {
        stage.to_owned()
    } else {
        format!("{} · {stage}", snapshot.spec.context)
    }
}

/// `TaskText.stage`: the sentence the stage `TaskStage` names.
fn stage_sentence(shared: &Shared, stage: TaskStage) -> &'static str {
    use crate::i18n::tasks::task_text as text;

    let lang = shared.i18n;
    match stage {
        TaskStage::Preparing => text::preparing_in(lang),
        TaskStage::Verifying => text::verifying_files_in(lang),
        TaskStage::Downloading => text::downloading_in(lang),
        TaskStage::InstallingGame => text::installing_game_in(lang),
        TaskStage::InstallingJava => text::installing_java_in(lang),
        TaskStage::InstallingLoader => text::installing_mod_loader_in(lang),
        TaskStage::Extracting => text::extracting_files_in(lang),
        TaskStage::Copying => text::copying_files_in(lang),
        TaskStage::Finalizing => text::finishing_in(lang),
    }
}

/// The bar's share.
///
/// A task whose size is not known yet draws the sweeping strip: `Bytes` and
/// `Steps` with a zero total are indeterminate for the same reason, so no reader
/// divides by it.
fn progress_fields(progress: TaskProgress) -> (f32, f32, bool) {
    match progress {
        TaskProgress::Indeterminate => (0.0, 0.0, true),
        TaskProgress::Bytes { total: 0, .. } => (0.0, 0.0, true),
        TaskProgress::Bytes { completed, total } => (completed as f32, total as f32, false),
        TaskProgress::Steps { total: 0, .. } => (0.0, 0.0, true),
        TaskProgress::Steps { completed, total } => (completed as f32, total as f32, false),
    }
}

fn kind_icon(kind: TaskKind) -> &'static str {
    match kind {
        TaskKind::ContentDownload => "download",
        TaskKind::ContentInstall => "file-tray-full-outline",
        TaskKind::InstanceImport => "package",
        TaskKind::GameInstall => "minecraft",
        TaskKind::LibraryDownload => "cloud-download",
    }
}

fn action_kind(target: &TaskTarget) -> &'static str {
    match target {
        TaskTarget::Content { .. } => "content",
        TaskTarget::Instance { .. } => "instance",
        TaskTarget::MultiplayerLibrary => "library",
        TaskTarget::None => "none",
    }
}

/// The shared model carries a task's id unsigned, since it is what the card
/// reports a press back with; the centre's own numbering is the signed one, and
/// counts up from zero.
fn shared_id(id: TaskId) -> u64 {
    u64::try_from(id).unwrap_or_default()
}

/// What this binding reports: one event from the centre, which it projects into
/// `Shared::tasks`.
#[derive(Debug, Clone)]
pub enum Message {
    /// One event from the centre.
    Event(TaskEvent),
}

/// The one channel the centre reports into.
///
/// A `Subscription` is built from a function, so the stream cannot be a receiver
/// the app holds: the sending end is a static and the receiving end is taken out of
/// its slot by the builder. The recipe's identity is the builder's function
/// pointer, so iced builds the stream once — which is why taking it here is safe.
static EVENT_SENDER: std::sync::OnceLock<futures::channel::mpsc::UnboundedSender<TaskEvent>> =
    std::sync::OnceLock::new();
static EVENT_RECEIVER: std::sync::Mutex<
    Option<futures::channel::mpsc::UnboundedReceiver<TaskEvent>>,
> = std::sync::Mutex::new(None);

/// The sink the task centre reports through.
pub fn sink() -> shared::task::TaskSink {
    let sender = EVENT_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = EVENT_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    });
    let sender = sender.clone();

    std::sync::Arc::new(move |event| {
        let _ = sender.unbounded_send(event);
    })
}

/// Every event the centre reports, as one stream.
pub fn subscription() -> iced::Subscription<Message> {
    iced::Subscription::run(|| {
        let receiver = EVENT_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            let event = futures::StreamExt::next(&mut receiver).await?;

            Some((Message::Event(event), Some(receiver)))
        })
    })
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::screens::Message as ScreenMessage;
use crate::screens::Screen;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// Queues the installer for `instance` through the task centre.
    pub(crate) fn start_install(
        &mut self,
        instance: instance::Instance,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let id = instance.id.clone();
        if cx
            .services
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &id)
            .is_some()
        {
            return Task::none();
        }

        crate::screens::game::install::start(
            &cx.services.centre,
            crate::services::tasks::install_settings(&cx.shared.config),
            instance,
        );

        Task::none()
    }

    /// Opens what a finished or running task's card points at.
    pub(crate) fn activate_task_target(
        &mut self,
        target: shared::task::TaskTarget,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        cx.services.notifications.close();

        match target {
            shared::task::TaskTarget::Content {
                instance_id,
                kind,
                platform,
                project_id,
            } => {
                let select = cx.screens.select_task_instance(&instance_id);
                let mut content = std::mem::take(&mut self.content);
                let panel = crate::overlays::content::controller::Panel::from_key(&kind)
                    .map(|panel| panel.key())
                    .unwrap_or(&kind);
                let open = content.open_task_target(
                    cx.shared,
                    &instance_id,
                    &kind,
                    &platform,
                    &project_id,
                );
                self.content = content;
                self.content_open = true;

                Task::batch([
                    select,
                    open.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll(panel),
                ])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let select = cx.screens.select_task_instance(&instance_id);

                Task::batch([
                    select,
                    Task::done(ShellMessage::Screens(ScreenMessage::Navigate(Screen::Game))),
                ])
            }
            shared::task::TaskTarget::MultiplayerLibrary => self
                .multiplayer
                .open()
                .map(|inner| ShellMessage::Overlays(OverlayMessage::Multiplayer(inner))),
            shared::task::TaskTarget::None => Task::none(),
        }
    }

    /// Asks the task centre to stop `id`, raising the confirmation after the
    /// centre's grace period.
    pub(crate) fn cancel_task(
        &mut self,
        id: shared::task::TaskId,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        match cx.services.centre.request_cancel(id) {
            crate::services::tasks::center::CancelDecision::Immediate => {
                cx.services.centre.cancel_now(id);
            }
            crate::services::tasks::center::CancelDecision::NeedsConfirm(_) => {
                self.dialogs.raise_cancel_task(cx.shared, id);
            }
            crate::services::tasks::center::CancelDecision::Unknown => {}
        }

        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use shared::task::{
        TaskEvent, TaskKind, TaskOutcome, TaskProgress, TaskSnapshot, TaskSpec, TaskStage,
        TaskState as TaskPhase, TaskTarget,
    };

    use super::{Tasks, close_preview, expire_preview, expire_previews};
    use crate::services::tasks::center::CancelDecision;
    use crate::shared::{Dialog, Shared, TaskItem};

    /// A catalogue-less `Shared`, which answers every lookup with its English
    /// source.
    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    fn content_target() -> TaskTarget {
        TaskTarget::Content {
            instance_id: "main".to_owned(),
            kind: "mod".to_owned(),
            platform: "modrinth".to_owned(),
            project_id: "sodium".to_owned(),
        }
    }

    fn snapshot(id: i32, kind: TaskKind, target: TaskTarget) -> TaskSnapshot {
        TaskSnapshot {
            id,
            spec: TaskSpec {
                kind,
                subject: "Sodium".to_owned(),
                context: "Fabric 1.21".to_owned(),
                target,
            },
            state: TaskPhase::Queued,
            stage: TaskStage::Preparing,
            progress: TaskProgress::Indeterminate,
            cancelling: false,
        }
    }

    fn running(mut snapshot: TaskSnapshot) -> TaskSnapshot {
        snapshot.state = TaskPhase::Running;

        snapshot
    }

    fn first(shared: &Shared) -> &TaskItem {
        shared.tasks.items.first().expect("one task")
    }

    #[test]
    fn an_added_task_lands_at_the_front_of_both_lists() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );
        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(1, TaskKind::GameInstall, TaskTarget::None)),
        );

        assert_eq!(shared.tasks.items.len(), 2);
        assert_eq!(shared.tasks.previews.len(), 2);
        assert!(shared.tasks.active);
        // Newest first, and the shared id is the one the card reports a press
        // with.
        assert_eq!(first(&shared).id, 1);
        assert_eq!(shared.tasks.items[1].id, 0);
        assert_eq!(shared.tasks.previews[0].id, 1);
    }

    #[test]
    fn a_centre_that_already_held_tasks_is_replayed_newest_first() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.replay(
            &mut shared,
            false,
            vec![
                snapshot(0, TaskKind::ContentDownload, content_target()),
                snapshot(1, TaskKind::GameInstall, TaskTarget::None),
            ],
        );

        assert_eq!(shared.tasks.items.len(), 2);
        assert_eq!(first(&shared).id, 1);
        assert_eq!(shared.tasks.items[1].id, 0);
        assert_eq!(shared.tasks.previews.len(), 2);
        assert!(shared.tasks.active);
        // A replayed task is live: its card's press still has a target.
        assert_eq!(tasks.activate(0), Some(content_target()));
    }

    #[test]
    fn a_queued_task_says_what_it_is_waiting_for() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );

        let item = first(&shared);
        assert!(item.queued);
        assert!(!item.running);
        assert_eq!(item.title, "Downloading Sodium");
        assert_eq!(item.detail, "Waiting for other tasks to finish");
    }

    #[test]
    fn a_preview_is_skipped_while_the_notification_centre_is_open() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            true,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );

        assert_eq!(shared.tasks.items.len(), 1);
        assert!(shared.tasks.previews.is_empty());
    }

    #[test]
    fn an_update_replaces_both_rows_and_leaves_a_leaving_preview_alone() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );
        close_preview(&mut shared, 0);
        assert!(shared.tasks.previews[0].closing);

        let mut updated = running(snapshot(0, TaskKind::ContentDownload, content_target()));
        updated.stage = TaskStage::Downloading;
        updated.progress = TaskProgress::Bytes {
            completed: 512,
            total: 1024,
        };
        tasks.apply(&mut shared, false, TaskEvent::Updated(updated));

        assert_eq!(shared.tasks.items.len(), 1);
        assert!(first(&shared).running);
        assert!(!first(&shared).queued);
        assert_eq!((first(&shared).value, first(&shared).max), (512.0, 1024.0));
        assert!(!first(&shared).indeterminate);
        // A content download's detail is its context: the title already said what
        // it is doing.
        assert_eq!(first(&shared).detail, "Fabric 1.21");

        // The preview was already leaving and does not come back.
        assert_eq!(shared.tasks.previews.len(), 1);
        assert!(shared.tasks.previews[0].closing);
        assert_eq!(shared.tasks.previews[0].value, 512.0);
    }

    #[test]
    fn an_update_for_a_row_the_centre_lost_puts_it_back() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );
        shared.tasks.items.clear();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Updated(snapshot(0, TaskKind::ContentDownload, content_target())),
        );

        assert_eq!(shared.tasks.items.len(), 1);
        assert_eq!(first(&shared).id, 0);
    }

    #[test]
    fn a_task_that_leaves_takes_its_centre_row_and_its_target_with_it() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );
        assert_eq!(tasks.activate(0), Some(content_target()));

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Removed {
                id: 0,
                outcome: TaskOutcome::Completed,
            },
        );

        assert!(shared.tasks.items.is_empty());
        assert!(!shared.tasks.active);
        // The preview is on its way out rather than gone: the toast's exit has
        // not played yet.
        assert!(shared.tasks.previews[0].closing);
        assert_eq!(tasks.activate(0), None);
        assert_eq!(tasks.action_kind(0), "none");
    }

    #[test]
    fn a_preview_expires_while_its_centre_row_stays() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );
        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Added(snapshot(1, TaskKind::GameInstall, TaskTarget::None)),
        );

        expire_preview(&mut shared, 0);

        assert_eq!(shared.tasks.previews.len(), 1);
        assert_eq!(shared.tasks.previews[0].id, 1);
        assert_eq!(shared.tasks.items.len(), 2);

        expire_previews(&mut shared);

        assert!(shared.tasks.previews.is_empty());
        assert_eq!(shared.tasks.items.len(), 2);
    }

    #[test]
    fn the_prompt_names_the_task_it_was_raised_for() {
        let mut shared = shared();
        let mut tasks = Tasks::new();
        let task = snapshot(0, TaskKind::ContentDownload, content_target());
        tasks.apply(&mut shared, false, TaskEvent::Added(task.clone()));

        tasks.cancel_requested(
            &mut shared,
            CancelDecision::NeedsConfirm(Box::new(running(task))),
        );

        assert_eq!(shared.dialogs.open, Some(Dialog::ConfirmCancelTask));
        assert_eq!(tasks.pending_cancel_subject(), "Sodium");

        assert_eq!(tasks.confirm_cancel(&mut shared), Some(0));

        assert_eq!(shared.dialogs.open, None);
        assert_eq!(tasks.pending_cancel_subject(), "");
        // Nothing is left to confirm a second time.
        assert_eq!(tasks.confirm_cancel(&mut shared), None);
    }

    #[test]
    fn a_stop_the_centre_took_itself_raises_no_prompt() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        tasks.cancel_requested(&mut shared, CancelDecision::Immediate);
        tasks.cancel_requested(&mut shared, CancelDecision::Unknown);

        assert_eq!(shared.dialogs.open, None);
        assert_eq!(tasks.pending_cancel_subject(), "");
        assert_eq!(tasks.confirm_cancel(&mut shared), None);
    }

    #[test]
    fn dismissing_the_prompt_stops_nothing() {
        let mut shared = shared();
        let mut tasks = Tasks::new();
        let task = snapshot(0, TaskKind::ContentDownload, content_target());
        tasks.apply(&mut shared, false, TaskEvent::Added(task.clone()));
        tasks.cancel_requested(
            &mut shared,
            CancelDecision::NeedsConfirm(Box::new(running(task))),
        );

        tasks.dismiss_cancel(&mut shared);

        assert_eq!(shared.dialogs.open, None);
        assert_eq!(tasks.pending_cancel_subject(), "");
        assert_eq!(tasks.confirm_cancel(&mut shared), None);
        assert_eq!(shared.tasks.items.len(), 1);
    }

    #[test]
    fn a_task_that_leaves_while_the_prompt_is_up_closes_it() {
        let mut shared = shared();
        let mut tasks = Tasks::new();
        let task = snapshot(0, TaskKind::ContentDownload, content_target());
        tasks.apply(&mut shared, false, TaskEvent::Added(task.clone()));
        tasks.cancel_requested(
            &mut shared,
            CancelDecision::NeedsConfirm(Box::new(running(task))),
        );

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Removed {
                id: 0,
                outcome: TaskOutcome::Completed,
            },
        );

        assert_eq!(shared.dialogs.open, None);
        assert_eq!(tasks.pending_cancel_subject(), "");
    }

    #[test]
    fn a_live_task_reports_what_its_card_opens() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        for (id, target, kind) in [
            (0, content_target(), "content"),
            (
                1,
                TaskTarget::Instance {
                    instance_id: "main".to_owned(),
                },
                "instance",
            ),
            (2, TaskTarget::MultiplayerLibrary, "library"),
            (3, TaskTarget::None, "none"),
        ] {
            tasks.apply(
                &mut shared,
                false,
                TaskEvent::Added(snapshot(id, TaskKind::ContentDownload, target.clone())),
            );
            assert_eq!(
                tasks.activate(u64::try_from(id).expect("a positive id")),
                Some(target)
            );
            assert_eq!(
                tasks.action_kind(u64::try_from(id).expect("a positive id")),
                kind
            );
        }

        // An id the card invented, or one whose task is gone, opens nothing.
        assert_eq!(tasks.activate(99), None);
        assert_eq!(tasks.action_kind(99), "none");
        assert_eq!(tasks.activate(i32::MAX as u64 + 1), None);
    }

    #[test]
    fn the_content_panel_finds_the_download_for_its_own_project() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        let mut task = running(snapshot(0, TaskKind::ContentDownload, content_target()));
        task.progress = TaskProgress::Bytes {
            completed: 4,
            total: 8,
        };
        tasks.apply(&mut shared, false, TaskEvent::Added(task));

        let (id, item) = tasks
            .active_content_download(&shared, "main", "sodium")
            .expect("the download of this project");

        assert_eq!(id, 0);
        assert_eq!((item.value, item.max), (4.0, 8.0));

        assert!(
            tasks
                .active_content_download(&shared, "main", "lithium")
                .is_none()
        );
        assert!(
            tasks
                .active_content_download(&shared, "other", "sodium")
                .is_none()
        );

        tasks.apply(
            &mut shared,
            false,
            TaskEvent::Removed {
                id: 0,
                outcome: TaskOutcome::Cancelled,
            },
        );
        assert!(
            tasks
                .active_content_download(&shared, "main", "sodium")
                .is_none()
        );
    }

    #[test]
    fn each_kind_draws_its_own_title_and_glyph() {
        let mut shared = shared();

        for (kind, title, icon) in [
            (TaskKind::ContentDownload, "Downloading Sodium", "download"),
            (
                TaskKind::ContentInstall,
                "Installing Sodium",
                "file-tray-full-outline",
            ),
            (TaskKind::InstanceImport, "Importing Sodium", "package"),
            (TaskKind::GameInstall, "Installing Sodium", "minecraft"),
            (
                TaskKind::LibraryDownload,
                "Downloading Conic Nexus",
                "cloud-download",
            ),
        ] {
            let mut tasks = Tasks::new();
            tasks.apply(
                &mut shared,
                true,
                TaskEvent::Added(snapshot(0, kind, TaskTarget::None)),
            );

            assert_eq!(first(&shared).title, title);
            assert_eq!(first(&shared).icon, icon);
        }
    }

    #[test]
    fn a_stage_is_joined_to_the_context_and_a_stop_says_so() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        let mut task = running(snapshot(0, TaskKind::GameInstall, TaskTarget::None));
        task.stage = TaskStage::Downloading;
        tasks.apply(&mut shared, false, TaskEvent::Added(task));
        assert_eq!(first(&shared).detail, "Fabric 1.21 · Downloading");

        let mut bare = running(snapshot(1, TaskKind::GameInstall, TaskTarget::None));
        bare.spec.context = String::new();
        bare.stage = TaskStage::InstallingJava;
        tasks.apply(&mut shared, false, TaskEvent::Added(bare));
        assert_eq!(first(&shared).detail, "Installing Java");

        let mut stopping = running(snapshot(2, TaskKind::GameInstall, TaskTarget::None));
        stopping.cancelling = true;
        stopping.stage = TaskStage::InstallingLoader;
        tasks.apply(&mut shared, false, TaskEvent::Added(stopping));
        assert_eq!(first(&shared).detail, "Stopping…");
        assert!(first(&shared).cancelling);
    }

    #[test]
    fn a_task_with_no_measure_draws_the_sweeping_strip() {
        let mut shared = shared();
        let mut tasks = Tasks::new();

        for (id, progress) in [
            (0, TaskProgress::Indeterminate),
            (
                1,
                TaskProgress::Bytes {
                    completed: 3,
                    total: 0,
                },
            ),
            (
                2,
                TaskProgress::Steps {
                    completed: 1,
                    total: 0,
                },
            ),
            (
                3,
                TaskProgress::Steps {
                    completed: 2,
                    total: 5,
                },
            ),
        ] {
            let mut task = running(snapshot(id, TaskKind::GameInstall, TaskTarget::None));
            task.progress = progress;
            tasks.apply(&mut shared, true, TaskEvent::Added(task));

            let item = first(&shared);
            if id == 3 {
                assert!(!item.indeterminate);
                assert_eq!((item.value, item.max), (2.0, 5.0));
            } else {
                assert!(item.indeterminate);
                assert_eq!((item.value, item.max), (0.0, 0.0));
            }
        }
    }

    #[test]
    fn a_catalogue_names_the_task_it_is_shown_in() {
        let mut shared = Shared::new(config::Config::default());
        shared.set_language("zh_tw");
        let mut tasks = Tasks::new();

        tasks.apply(
            &mut shared,
            true,
            TaskEvent::Added(snapshot(0, TaskKind::ContentDownload, content_target())),
        );

        assert_eq!(first(&shared).title, "正在下載 Sodium");
        // The context is data, so only the stage around it is translated.
        let mut installing = running(snapshot(1, TaskKind::GameInstall, TaskTarget::None));
        installing.stage = TaskStage::Downloading;
        tasks.apply(&mut shared, true, TaskEvent::Added(installing));
        assert_eq!(first(&shared).detail, "Fabric 1.21 · 下載中");
    }
}
