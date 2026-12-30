// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell-scoped service bridges on [`Overlays`]: music, notifications, accounts
//! and task-centre routing live here rather than inside `services/` so service
//! modules never depend upward on overlays, screens or the shell.

use iced::Task;

use crate::overlays::state::{Message as OverlayMessage, OverlayContext, Overlays};
use crate::screens::{Message as ScreenMessage, Screen};
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// A music player press. The component draws the card and transport; the
    /// binding owns the player behind them.
    pub(crate) fn player(
        &mut self,
        message: crate::overlays::music_player::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let converted = crate::overlays::music_player::binding_message(message);

        self.music
            .update(converted, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Music(inner)))
    }

    pub(crate) fn music_message(
        &mut self,
        inner: crate::services::music::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.music
            .update(inner, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Music(inner)))
    }

    /// The notification centre's press.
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

    pub(crate) fn accounts_message(
        &mut self,
        inner: crate::services::accounts::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let exited_instance = match &inner {
            crate::services::accounts::Message::Session(
                launch::running::SessionEvent::Exited { instance, .. },
            ) => Some(instance.id.clone()),
            _ => None,
        };
        let notice = match &inner {
            crate::services::accounts::Message::Session(event) => self.crash.crashed(event),
            _ => None,
        };
        let accounts =
            crate::services::accounts::update(&mut *cx.shared, inner).map(ShellMessage::Accounts);

        let mut tasks = vec![accounts];
        if let Some(instance_id) = exited_instance {
            cx.screens.invalidate_quick_join(&instance_id);
            if cx.screens.game_binding.list.current_id() == Some(instance_id.as_str()) {
                tasks.push(cx.screens.refresh_quick_join());
            }
        }
        if let Some(notice) = notice {
            tasks.push(
                cx.services
                    .notifications
                    .push(notice)
                    .map(ShellMessage::Notifications),
            );
        }

        Task::batch(tasks)
    }

    /// Queues the installer for `instance` through the task centre.
    pub(crate) fn start_install(
        &mut self,
        instance: instance::Instance,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let id = instance.id.clone();
        if cx.services.centre.active_install_on(&id).is_some() {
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
                let select = if instance_id.is_empty() {
                    Task::none()
                } else {
                    cx.screens.select_task_instance(&instance_id)
                };
                let panel = crate::overlays::content::controller::Panel::from_remote(
                    crate::overlays::content::model::RemoteKind::from_target(kind),
                );
                let open = self
                    .content
                    .open_task_target(&instance_id, kind, platform, &project_id);
                self.content_open = true;

                Task::batch([
                    select,
                    open.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll(panel),
                ])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let close_content = if self.content_open {
                    self.content_message(crate::overlays::content::controller::Message::Close, cx)
                } else {
                    Task::none()
                };
                let select = cx.screens.select_task_instance(&instance_id);

                Task::batch([
                    close_content,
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
