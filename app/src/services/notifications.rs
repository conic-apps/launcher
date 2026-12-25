// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The notification centre — the notices a producer posts, the previews that
//! carry them, and the deadline that takes a preview away while its card stays.
//!
//! These live with the notification overlay rather than in `Shared`, because the
//! centre is the only surface that reads the list; the previews ride with it,
//! since the toast layer reads the same two lists. The title bar reads nothing but
//! [`Notifications::visible`], which is what its bell draws selected and toggles.
//!
//! # What is the caller's
//!
//! The timers, as the cards document: this module says which beat follows which
//! as a [`Task`], and the card's own widget carries the toss until it lands. The
//! durations themselves live with the notification surface.
//!
//! # The `NoticeSink`
//!
//! A producer posts through `shared::notification::NoticeSink`, which may be
//! called from any thread; here that needs a channel the event loop drains, and
//! the channel is the shell's to own. [`Notifications::push`] is where a notice
//! lands once it has crossed.
// No surface reads the centre yet: the shell that owns the notice sink and
// schedules the beats below lands with the composition root. The allow goes away
// with it.
#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use iced::{Subscription, Task};
use shared::notification::{Notice, NoticeAction, NoticeKind, NoticeSink};
use shared::task::TaskTarget;

use crate::overlays::notifications::{CLEAR_LEAVE, CLEAR_STAGGER, PREVIEW_LEAVE};

/// Notices posted from any thread wait here for the event loop to drain them.
static POSTED: Mutex<VecDeque<Notice>> = Mutex::new(VecDeque::new());
static POST_SENDER: OnceLock<futures::channel::mpsc::UnboundedSender<()>> = OnceLock::new();
static POST_RECEIVER: Mutex<Option<futures::channel::mpsc::UnboundedReceiver<()>>> =
    Mutex::new(None);

/// The [`NoticeSink`] producers post through; safe to call from any thread.
pub fn sink() -> NoticeSink {
    let sender = POST_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = POST_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    });
    let sender = sender.clone();

    std::sync::Arc::new(move |notice| {
        POSTED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push_back(notice);
        let _ = sender.unbounded_send(());
    })
}

/// Posts the startup notices: the update the previous session applied, the
/// Minecraft release reminder, and the update check.
pub(crate) fn spawn_startup_notices(config: &config::Config) {
    let notices = sink();

    if let Some(version) = crate::services::update::applied_version() {
        log::info!("the launcher was updated to {version}");
        let url = release_url(&version);
        notices(
            Notice::new(NoticeKind::UpdateApplied)
                .with_arg(version)
                .on_click(move || open_url(&url)),
        );
    }

    if config.auto_update && crate::services::update::is_self_updating() {
        let channel = config.update_channel.clone();
        let notices = notices.clone();

        crate::support::runtime::spawn(async move {
            let Some(version) = crate::services::update::run(channel).await else {
                return;
            };

            notices(
                Notice::new(NoticeKind::UpdateReady)
                    .with_arg(version)
                    .on_click(|| {
                        crate::support::process::relaunch();
                    }),
            );
        });
    }

    let reminder = config.accessibility.version_reminder;
    if reminder.reminds_release() {
        let language = crate::services::config::active_language_code(config.language.as_deref());

        crate::support::runtime::spawn(async move {
            for version in crate::services::minecraft_update::check(reminder).await {
                let language = language.clone();
                let notice_version = version.clone();
                notices(
                    Notice::new(NoticeKind::MinecraftReleased)
                        .with_arg(version)
                        .on_click(move || {
                            let url = crate::services::config::minecraft_version_wiki_url(
                                &language,
                                &notice_version,
                            );
                            open_url(&url);
                        }),
                );
            }
        });
    }
}

fn release_url(version: &str) -> String {
    let version = version.trim().trim_start_matches(['v', 'V']);
    format!("https://github.com/conic-apps/launcher/releases/tag/v{version}")
}

fn open_url(url: &str) {
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open {url}: {error}");
    }
}

/// Every posted notice as one wake-up on the event loop.
pub fn subscription() -> Subscription<Message> {
    Subscription::run(|| {
        let receiver = POST_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            futures::StreamExt::next(&mut receiver).await?;

            Some((Message::Received, Some(receiver)))
        })
    })
}

static TARGET_SENDER: OnceLock<futures::channel::mpsc::UnboundedSender<TaskTarget>> =
    OnceLock::new();
static TARGET_RECEIVER: Mutex<Option<futures::channel::mpsc::UnboundedReceiver<TaskTarget>>> =
    Mutex::new(None);

fn target_sender() -> &'static futures::channel::mpsc::UnboundedSender<TaskTarget> {
    TARGET_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = TARGET_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    })
}

/// The click action a finished task's notice carries: it posts the target to
/// the event loop, where navigation is the shell's.
pub fn task_action() -> crate::services::tasks::center::TaskNoticeAction {
    let _ = target_sender();

    std::sync::Arc::new(|target| {
        if matches!(target, TaskTarget::None) {
            return None;
        }

        let target = target.clone();

        Some(Box::new(move || {
            let _ = target_sender().unbounded_send(target);
        }))
    })
}

/// The targets the clicked notices asked the shell to open.
pub fn target_subscription() -> Subscription<TaskTarget> {
    Subscription::run(|| {
        let receiver = TARGET_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            let target = futures::StreamExt::next(&mut receiver).await?;

            Some((target, Some(receiver)))
        })
    })
}

fn take_posted() -> Option<Notice> {
    POSTED.lock().ok().and_then(|mut queue| queue.pop_front())
}

/// `NotificationState`'s calls and the beats the cards cannot own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `activate`: the notice's action runs, then the notice's own close policy.
    Activate(u64),
    /// `dismiss`: the notice starts leaving from the centre and the previews.
    Dismiss(u64),
    /// The toast's checkmark started its toss.
    Fall(u64),
    /// The toss landed: the notice is dropped from both lists.
    FallDone(u64),
    /// The leave finished: the notice is dropped from both lists.
    Remove(u64),
    /// `expire`: only the preview goes.
    Expire(u64),
    /// `expire-all`: every preview goes, every card stays.
    ExpireAll,
    /// Clear all was pressed; the stagger starts.
    ClearAll,
    /// `clear`: the stagger ended, so the cards go.
    Clear,
    /// `close`: the scrim was pressed.
    Close,
    /// A preview's five seconds ran out.
    Deadline(u64),
    /// A producer posted a notice through the [`NoticeSink`].
    Received,
}

/// One card as the centre keeps it.
///
/// The controller has to find a card by id, know whether its action already ran
/// and whether its preview is leaving, so the two lists hold this data and the
/// overlay builds its widget from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationCard {
    pub id: u64,
    pub icon: String,
    pub title: String,
    pub body: String,
    pub has_action: bool,
    pub closing: bool,
    pub falling: bool,
}

/// An action the notice carries, and what a press does to the card after it ran.
struct PendingAction {
    action: NoticeAction,
    /// `dismiss-on-click`: remove the card, or only stop it being clickable.
    dismiss: bool,
}

/// The centre's two lists, the actions behind them, and the flag the title bar's
/// bell draws.
#[derive(Default)]
pub struct Notifications {
    items: Vec<NotificationCard>,
    previews: Vec<NotificationCard>,
    actions: HashMap<u64, PendingAction>,
    next_id: u64,
    visible: bool,
    /// Clear all is staggering its rows out; the panel reads it.
    clearing: bool,
}

impl Notifications {
    /// The centre with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// `NotificationState.visible`.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// `NotificationState.notifications`, newest first.
    pub fn items(&self) -> Vec<NotificationCard> {
        self.items.clone()
    }

    /// `NotificationState.toasts`, newest first.
    pub fn previews(&self) -> Vec<NotificationCard> {
        self.previews.clone()
    }

    /// `notification-count`, which the panel's heading draws beside its title.
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// The centre's `clearing`, which its rows are drawn with while Clear all
    /// staggers them out.
    pub fn clearing(&self) -> bool {
        self.clearing
    }

    /// Posts a notice: it goes to the front of the centre and of the previews, in
    /// that order, and its preview gets the five-second deadline.
    pub fn push(&mut self, notice: Notice) -> Task<Message> {
        log::debug!(
            target: "notifications",
            "posting {:?} notice ({} args)",
            notice.kind,
            notice.args.len()
        );

        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);

        let card = NotificationCard {
            id,
            icon: notice.icon.unwrap_or_else(|| icon(notice.kind)),
            title: title(notice.kind, notice.title.as_deref()),
            body: body(notice.kind, notice.body.as_deref(), &notice.args),
            has_action: notice.action.is_some(),
            closing: false,
            falling: false,
        };

        self.items.insert(0, card.clone());
        self.previews.insert(0, card);

        if let Some(action) = notice.action {
            self.actions.insert(
                id,
                PendingAction {
                    action,
                    dismiss: notice.dismiss_on_click,
                },
            );
        }

        Task::none()
    }

    /// One of the centre's calls, or a beat it was waiting for.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Activate(id) => {
                self.activate(id);

                Task::none()
            }
            Message::Dismiss(id) => {
                if !self.mark_closing(id) {
                    return Task::none();
                }

                Task::perform(sleep(PREVIEW_LEAVE), move |()| Message::Remove(id))
            }
            Message::Fall(id) => {
                if let Some(preview) = self.previews.iter_mut().find(|card| card.id == id)
                    && !preview.closing
                    && !preview.falling
                {
                    preview.falling = true;
                }

                Task::none()
            }
            Message::FallDone(id) => {
                let landed = self
                    .previews
                    .iter()
                    .any(|card| card.id == id && card.falling);
                if landed {
                    self.remove(id);
                }

                Task::none()
            }
            Message::Remove(id) => {
                self.remove(id);

                Task::none()
            }
            Message::Expire(id) => {
                self.previews.retain(|card| card.id != id);

                Task::none()
            }
            Message::ExpireAll => {
                self.previews.clear();

                Task::none()
            }
            Message::ClearAll => {
                if self.clearing || self.items.is_empty() {
                    return Task::none();
                }

                self.clearing = true;

                Task::perform(sleep(clear_stagger(self.items.len())), |()| Message::Clear)
            }
            Message::Clear => {
                self.clear();

                Task::none()
            }
            Message::Close => {
                self.visible = false;

                Task::none()
            }
            Message::Deadline(id) => self.leave(id),
            Message::Received => {
                while let Some(notice) = take_posted() {
                    let _ = self.push(notice);
                }

                Task::none()
            }
        }
    }

    /// `open`: the centre is up, and the previews it would list twice are dropped.
    pub fn open(&mut self) {
        self.visible = true;
        self.previews.clear();
    }

    /// `close`.
    pub fn close(&mut self) {
        self.visible = false;
    }

    /// The title bar's bell, which is `NotificationState.visible` inverted.
    pub fn toggle(&mut self) {
        if self.visible {
            self.close();
        } else {
            self.open();
        }
    }

    /// Marks a notice closing in both lists, reporting whether anything changed.
    fn mark_closing(&mut self, id: u64) -> bool {
        let mut changed = false;

        for list in [&mut self.items, &mut self.previews] {
            if let Some(card) = list.iter_mut().find(|card| card.id == id)
                && !card.closing
            {
                card.closing = true;
                changed = true;
            }
        }

        changed
    }

    /// The preview's deadline passed: it leaves for [`PREVIEW_LEAVE`] and then
    /// [`Message::Expire`] drops it. A preview already on its way out is left
    /// alone.
    fn leave(&mut self, id: u64) -> Task<Message> {
        let Some(preview) = self.previews.iter_mut().find(|card| card.id == id) else {
            return Task::none();
        };
        if preview.closing || preview.falling {
            return Task::none();
        }

        preview.closing = true;

        Task::perform(sleep(PREVIEW_LEAVE), move |()| Message::Expire(id))
    }

    /// Runs the notice's action, then applies its own close policy.
    ///
    /// Both paths are idempotent by id, because the action may itself clear or
    /// dismiss notices.
    fn activate(&mut self, id: u64) {
        let actionable = self
            .items
            .iter()
            .any(|card| card.id == id && card.has_action);
        if !actionable {
            return;
        }
        let Some(pending) = self.actions.remove(&id) else {
            return;
        };

        (pending.action)();

        if pending.dismiss {
            self.remove(id);
        } else {
            self.mark_spent(id);
        }
    }

    /// Drops a notice from both lists, and its unrun action with it.
    fn remove(&mut self, id: u64) {
        let removed = remove_from(&mut self.items, id);
        remove_from(&mut self.previews, id);

        if removed {
            self.actions.remove(&id);
        }
    }

    /// A card that stays after its action ran stops being clickable.
    fn mark_spent(&mut self, id: u64) {
        for list in [&mut self.items, &mut self.previews] {
            if let Some(card) = list.iter_mut().find(|card| card.id == id) {
                card.has_action = false;
            }
        }
    }

    /// `clear`: every card, every preview, and every action nobody ran.
    fn clear(&mut self) {
        self.items.clear();
        self.previews.clear();
        self.actions.clear();
        self.clearing = false;
    }
}

/// The delay Clear all waits before it asks for [`Message::Clear`]:
/// `(count - 1) * 40ms + 220ms`.
fn clear_stagger(count: usize) -> Duration {
    CLEAR_STAGGER * count.saturating_sub(1) as u32 + CLEAR_LEAVE
}

/// One `Task` that reports back when `duration` elapses: `iced::time` has
/// `every` but no `sleep` in this feature set.
async fn sleep(duration: Duration) {
    tokio::time::sleep(duration).await;
}

fn remove_from(cards: &mut Vec<NotificationCard>, id: u64) -> bool {
    let Some(index) = cards.iter().position(|card| card.id == id) else {
        return false;
    };

    cards.remove(index);

    true
}

/// `NotificationText.notification-title`.
fn title(kind: NoticeKind, literal: Option<&str>) -> String {
    match literal.filter(|title| !title.is_empty()) {
        Some(title) => title.to_owned(),
        None if kind == NoticeKind::GameCrashed => {
            crate::i18n::notifications::notification_text::game_did_not_exit_normally().to_owned()
        }
        None => String::new(),
    }
}

/// `NotificationText.notification-body`, with `arg(item, i)` read off the
/// notice's own argument list.
fn body(kind: NoticeKind, literal: Option<&str>, args: &[String]) -> String {
    if let Some(body) = literal.filter(|body| !body.is_empty()) {
        return body.to_owned();
    }

    let arg = |index: usize| args.get(index).map(String::as_str).unwrap_or("");

    match kind {
        NoticeKind::GameCrashed => crate::i18n::notifications::notification_text::seems_to_have_crashed_click_here_to_view_the_crash_report().replace("{}", arg(0)
        ),
        NoticeKind::UpdateReady => {
            crate::i18n::notifications::notification_text::an_update_is_ready_to_install_click_here_to_restart_the_launcher().to_owned()
        }
        NoticeKind::UpdateApplied => crate::i18n::notifications::notification_text::conic_launcher_has_been_updated_to_version_click_here_to_view_the_release_notes().replace("{}", arg(0)
        ),
        NoticeKind::TaskFailed => arg(0).to_owned(),
        NoticeKind::TaskFinished => match arg(1) {
            "content-download" | "library-download" => {
                crate::i18n::notifications::notification_text::downloaded_click_here_to_view().replace("{}", arg(0))
            }
            "instance-import" | "game-install" => {
                crate::i18n::notifications::notification_text::installed_click_here_to_view().replace("{}", arg(0))
            }
            // A dropped file has no project page behind it, so only the copy the
            // other kinds add would be a dead link.
            "content-install" => {
                crate::i18n::notifications::notification_text::installed().replace("{}", arg(0))
            }
            _ => crate::i18n::notifications::notification_text::the_task_finished().to_owned(),
        },
        NoticeKind::SetupSkipped => crate::i18n::notifications::notification_text::click_here_to_return_to_first_run_setup().to_owned(),
        NoticeKind::MinecraftReleased => crate::i18n::notifications::notification_text::minecraft_has_been_released_click_here_for_details().replace("{}", arg(0)
        ),
        NoticeKind::Custom => String::new(),
    }
}

/// The kind's glyph, which a notice's own `icon` overrides.
fn icon(kind: NoticeKind) -> String {
    match kind {
        NoticeKind::UpdateReady => "download",
        NoticeKind::UpdateApplied | NoticeKind::TaskFinished => "checkmark-outline",
        NoticeKind::TaskFailed | NoticeKind::GameCrashed => "warning",
        NoticeKind::SetupSkipped => "refresh",
        NoticeKind::MinecraftReleased => "minecraft",
        NoticeKind::Custom => "bell",
    }
    .to_owned()
}

use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// The notification centre's press.
    ///
    /// A task's cancel is the task binding's — it owns the confirmation — so the
    /// centre reports it and the shell does not answer it here.
    pub(crate) fn notice(
        &mut self,
        message: crate::overlays::notifications::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::notifications::Message as Centre;
        use crate::services::notifications::Message as Binding;

        match message {
            Centre::TaskActivate(id) => {
                crate::services::tasks::expire_preview(&mut *cx.shared, id);

                match cx.services.tasks.activate(id) {
                    Some(target) => self.activate_task_target(target, cx),
                    None => Task::none(),
                }
            }
            Centre::TaskDeadline(id) => {
                crate::services::tasks::close_preview(&mut *cx.shared, id);

                Task::none()
            }
            Centre::TaskExpireToast(id) => {
                crate::services::tasks::expire_preview(&mut *cx.shared, id);

                Task::none()
            }
            Centre::NotificationDeadline(id) => cx
                .services
                .notifications
                .update(Binding::Deadline(id))
                .map(ShellMessage::Notifications),
            Centre::TaskCancel(id) => match shared::task::TaskId::try_from(id) {
                Ok(task_id) => self.cancel_task(task_id, cx),
                Err(_) => Task::none(),
            },
            Centre::NotificationActivate(id) => {
                let activated = cx
                    .services
                    .notifications
                    .update(Binding::Activate(id))
                    .map(ShellMessage::Notifications);
                let expired = cx
                    .services
                    .notifications
                    .update(Binding::Expire(id))
                    .map(ShellMessage::Notifications);
                self.crash.activated();

                Task::batch([activated, expired])
            }
            other => {
                let converted = match other {
                    Centre::Close => Some(Binding::Close),
                    Centre::ClearAll => Some(Binding::ClearAll),
                    Centre::NotificationExpire(id) => Some(Binding::Expire(id)),
                    Centre::NotificationDismiss(id) => Some(Binding::Dismiss(id)),
                    Centre::NotificationFall(id) => Some(Binding::Fall(id)),
                    Centre::NotificationFallDone(id) => Some(Binding::FallDone(id)),
                    Centre::NotificationActivate(_)
                    | Centre::TaskActivate(_)
                    | Centre::TaskCancel(_)
                    | Centre::TaskDeadline(_)
                    | Centre::TaskExpireToast(_)
                    | Centre::NotificationDeadline(_) => None,
                };

                match converted {
                    Some(message) => cx
                        .services
                        .notifications
                        .update(message)
                        .map(ShellMessage::Notifications),
                    None => Task::none(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    };

    use super::{Message, NotificationCard, Notifications};
    use shared::notification::{Notice, NoticeKind};

    struct DropFlag(Arc<AtomicBool>);

    impl Drop for DropFlag {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    fn first(notifications: &Notifications) -> &NotificationCard {
        notifications.items.first().expect("one notice")
    }

    #[test]
    fn ids_are_stable_and_an_action_runs_once() {
        let mut notifications = Notifications::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let hit = Arc::clone(&hits);
        let _ = notifications.push(Notice::new(NoticeKind::TaskFinished).on_click(move || {
            hit.fetch_add(1, Ordering::SeqCst);
        }));

        assert!(first(&notifications).has_action);
        let id = first(&notifications).id;

        let _ = notifications.update(Message::Activate(id));

        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert_eq!(notifications.count(), 0);
        assert_eq!(notifications.previews().len(), 0);

        // A second press finds neither a card nor an action.
        let _ = notifications.update(Message::Activate(id));
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn new_notices_go_to_the_front_of_both_lists() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFinished));
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed));

        assert_eq!(notifications.count(), 2);
        assert_eq!(notifications.previews().len(), 2);
        assert_eq!(notifications.items[0].id, notifications.previews[0].id);
        // Later notices carry the higher id.
        assert!(notifications.items[0].id > notifications.items[1].id);
    }

    #[test]
    fn an_expired_preview_keeps_the_centre_card() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed));
        let id = first(&notifications).id;

        let _ = notifications.update(Message::Expire(id));

        assert_eq!(notifications.previews().len(), 0);
        assert_eq!(notifications.count(), 1);
    }

    #[test]
    fn a_falling_preview_tosses_before_the_notice_goes() {
        let mut notifications = Notifications::new();
        let dropped = Arc::new(AtomicBool::new(false));
        let flag = DropFlag(Arc::clone(&dropped));
        let _ = notifications.push(Notice::new(NoticeKind::TaskFinished).on_click(move || {
            drop(flag);
        }));
        let id = first(&notifications).id;

        let _ = notifications.update(Message::Fall(id));

        assert!(notifications.previews[0].falling);
        assert!(!notifications.previews[0].closing);
        assert_eq!(notifications.count(), 1);
        assert!(!dropped.load(Ordering::SeqCst));

        // A deadline cannot cut a toss short: the fall owns the exit.
        let _ = notifications.update(Message::Deadline(id));
        assert!(!notifications.previews[0].closing);
        assert_eq!(notifications.previews().len(), 1);

        let _ = notifications.update(Message::FallDone(id));

        assert!(dropped.load(Ordering::SeqCst));
        assert_eq!(notifications.count(), 0);
        assert_eq!(notifications.previews().len(), 0);
    }

    #[test]
    fn a_toss_cancelled_by_opening_the_centre_drops_no_card() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFinished));
        let id = first(&notifications).id;

        let _ = notifications.update(Message::Fall(id));
        notifications.open();
        let _ = notifications.update(Message::FallDone(id));

        assert_eq!(notifications.count(), 1);
        assert_eq!(notifications.previews().len(), 0);
    }

    #[test]
    fn a_deadline_marks_the_preview_closing_once() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFinished));
        let id = first(&notifications).id;

        assert!(!notifications.previews[0].closing);

        let _ = notifications.update(Message::Deadline(id));
        assert!(notifications.previews[0].closing);

        // A second beat neither re-arms nor drops the card: the leave was already
        // started.
        let _ = notifications.update(Message::Deadline(id));
        assert!(notifications.previews[0].closing);
        assert_eq!(notifications.previews().len(), 1);

        // A deadline for a preview that is already gone is a no-op.
        let _ = notifications.update(Message::Deadline(id + 1));
        assert_eq!(notifications.previews().len(), 1);
    }

    #[test]
    fn expiring_every_preview_keeps_the_centre_cards() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFinished));
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed));

        let _ = notifications.update(Message::ExpireAll);

        assert_eq!(notifications.previews().len(), 0);
        assert_eq!(notifications.count(), 2);
    }

    #[test]
    fn opening_the_centre_drops_the_previews() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed));

        assert!(!notifications.visible());
        notifications.open();

        assert!(notifications.visible());
        assert_eq!(notifications.previews().len(), 0);
        assert_eq!(notifications.count(), 1);

        notifications.close();
        assert!(!notifications.visible());

        // `toggle` is the bell: opening again drops what arrived meanwhile.
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed));
        notifications.toggle();
        assert!(notifications.visible());
        assert_eq!(notifications.previews().len(), 0);
        notifications.toggle();
        assert!(!notifications.visible());
    }

    #[test]
    fn a_kept_card_loses_its_action_but_stays_in_the_centre() {
        let mut notifications = Notifications::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let hit = Arc::clone(&hits);
        let _ = notifications.push(
            Notice::new(NoticeKind::TaskFinished)
                .keep_open_on_click()
                .on_click(move || {
                    hit.fetch_add(1, Ordering::SeqCst);
                }),
        );
        let id = first(&notifications).id;

        let _ = notifications.update(Message::Activate(id));

        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert_eq!(notifications.count(), 1);
        assert!(!first(&notifications).has_action);

        // Nothing is left to run.
        let _ = notifications.update(Message::Activate(id));
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_plain_notice_is_not_actionable() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed));
        let id = first(&notifications).id;

        assert!(!first(&notifications).has_action);

        let _ = notifications.update(Message::Activate(id));
        assert_eq!(notifications.count(), 1);
    }

    #[test]
    fn a_literal_title_wins_over_the_kinds_own() {
        let mut notifications = Notifications::new();
        let _ =
            notifications.push(Notice::new(NoticeKind::GameCrashed).with_title("Network error"));
        assert_eq!(first(&notifications).title, "Network error");

        let mut crashed = Notifications::new();
        let _ = crashed.push(Notice::new(NoticeKind::GameCrashed));
        assert_eq!(first(&crashed).title, "Game did not exit normally");

        let mut plain = Notifications::new();
        let _ = plain.push(Notice::new(NoticeKind::TaskFailed));
        assert_eq!(first(&plain).title, "");
    }

    #[test]
    fn a_kinds_body_is_filled_from_its_args_in_order() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(
            Notice::new(NoticeKind::TaskFinished)
                .with_arg("Mods")
                .with_arg("content-download"),
        );

        assert_eq!(
            first(&notifications).body,
            "Mods downloaded. Click here to view"
        );

        let mut dropped = Notifications::new();
        let _ = dropped.push(
            Notice::new(NoticeKind::TaskFinished)
                .with_arg("Sodium")
                .with_arg("content-install"),
        );
        // A dropped file has nowhere to go, so its copy says nothing about a
        // place to click.
        assert_eq!(first(&dropped).body, "Sodium installed");

        let mut bare = Notifications::new();
        let _ = bare.push(Notice::new(NoticeKind::TaskFinished));
        assert_eq!(first(&bare).body, "The task finished");

        let mut failed = Notifications::new();
        let _ = failed.push(Notice::new(NoticeKind::TaskFailed).with_arg("network down"));
        assert_eq!(first(&failed).body, "network down");
    }

    #[test]
    fn a_custom_body_reaches_the_card_with_the_bell() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::custom("Custom body"));

        let card = first(&notifications);
        assert_eq!(card.body, "Custom body");
        assert_eq!(card.icon, "bell");
        assert_eq!(card.title, "");
    }

    #[test]
    fn a_notices_own_icon_wins_over_its_kinds() {
        let mut notifications = Notifications::new();
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed).with_icon("bell"));
        assert_eq!(first(&notifications).icon, "bell");
    }

    #[test]
    fn clearing_drops_unrun_actions() {
        let mut notifications = Notifications::new();
        let dropped = Arc::new(AtomicBool::new(false));
        let flag = DropFlag(Arc::clone(&dropped));
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed).on_click(move || {
            drop(flag);
        }));

        let _ = notifications.update(Message::ClearAll);
        assert!(notifications.clearing());
        // The cards stay until the stagger runs out.
        assert_eq!(notifications.count(), 1);

        let _ = notifications.update(Message::Clear);

        assert!(dropped.load(Ordering::SeqCst));
        assert!(!notifications.clearing());
        assert_eq!(notifications.count(), 0);
        assert_eq!(notifications.previews().len(), 0);
    }

    #[test]
    fn clear_all_on_an_empty_centre_never_starts_the_stagger() {
        let mut notifications = Notifications::new();

        let _ = notifications.update(Message::ClearAll);

        assert!(!notifications.clearing());
    }

    #[test]
    fn dismissing_removes_by_id_and_drops_its_action() {
        let mut notifications = Notifications::new();
        let dropped = Arc::new(AtomicBool::new(false));
        let flag = DropFlag(Arc::clone(&dropped));
        let _ = notifications.push(Notice::new(NoticeKind::TaskFailed).on_click(move || {
            drop(flag);
        }));
        let id = first(&notifications).id;

        let _ = notifications.update(Message::Dismiss(id));

        // The card stays for its leave animation and is dropped afterwards.
        assert!(first(&notifications).closing);
        assert!(!dropped.load(Ordering::SeqCst));

        let _ = notifications.update(Message::Remove(id));

        assert!(dropped.load(Ordering::SeqCst));
        assert_eq!(notifications.count(), 0);
        assert_eq!(notifications.previews().len(), 0);

        // A second dismiss of the same id is a no-op.
        let _ = notifications.update(Message::Dismiss(id));
        assert_eq!(notifications.count(), 0);
    }

    #[test]
    fn closing_lowers_the_bell() {
        let mut notifications = Notifications::new();
        notifications.open();

        let _ = notifications.update(Message::Close);

        assert!(!notifications.visible());
    }
}
