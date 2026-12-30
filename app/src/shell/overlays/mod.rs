// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell-level overlay routing, Escape handling, overlay settle lifecycle, and
//! cross-surface service bridges.

mod command_palette;
mod content;
mod panels;

pub(super) use command_palette::{command_palette_focus, command_palette_unfocus};

use iced::Task;

use super::*;
use crate::overlays::state::OverlaySlot;

impl App {
    /// One overlay message, answered by the overlay it belongs to.
    pub(super) fn route_overlay(&mut self, message: OverlayMessage) -> Task<Message> {
        match message {
            OverlayMessage::Overlay(inner) => self.route_overlay_surface(inner),
            OverlayMessage::Escape => self.escape(),
            OverlayMessage::Music(inner) => self.music_message(inner),
            OverlayMessage::Settings(inner) => self.settings_message(inner),
            OverlayMessage::Crash(inner) => self.crash_message(inner),
            OverlayMessage::Dialogs(inner) => self.dialogs_message(inner),
            OverlayMessage::DialogConfirm => self.dialog_confirm(),
            OverlayMessage::DialogShortcut(index) => self.dialog_shortcut(index),
            OverlayMessage::DialogLeaveSettled(generation) => self.dialog_leave_settled(generation),
            OverlayMessage::InstanceSettings(inner) => self.instance_settings_message(inner),
            OverlayMessage::News(inner) => self.news_message(inner),
            OverlayMessage::NewsDetail(inner) => self.news_detail_message(inner),
            OverlayMessage::CreateInstance(inner) => self.create_instance_message(inner),
            OverlayMessage::Multiplayer(inner) => self.multiplayer_message(inner),
            OverlayMessage::Content(inner) => self.content_message(inner),
            OverlayMessage::WorldMap(inner) => self.world_map_message(inner),
            OverlayMessage::CommandPalette(inner) => self.command_palette_message(inner),
            OverlayMessage::AccountAdd(inner) => self.account_add_flow(inner),
            OverlayMessage::Details(inner) => self.details_message(inner),
            OverlayMessage::InstanceMenuSettled => self.instance_menu_settled(),
            OverlayMessage::OverlaySettled(slot, generation) => {
                self.overlay_settled(slot, generation)
            }
            OverlayMessage::OpenDeleteInstance(instance) => self.open_delete_instance(instance),
            OverlayMessage::ReopenInstanceSettings(id) => self.reopen_instance_settings(id),
        }
    }

    /// A layered surface's own message, translated to its binding.
    fn route_overlay_surface(&mut self, message: crate::overlays::Message) -> Task<Message> {
        match message {
            crate::overlays::Message::CommandPalette(inner) => {
                self.command_palette_overlay_message(inner)
            }
            crate::overlays::Message::Notifications(inner) => self.notice(inner),
            crate::overlays::Message::Music(inner) => self.player(inner),
            crate::overlays::Message::AccountSummary(inner) => self.account_summary(inner),
            crate::overlays::Message::AccountAdd(inner) => self.account_add_ui(inner),
            crate::overlays::Message::InstanceMenu(inner) => self.instance_menu_message(inner),
            crate::overlays::Message::AccountDetails(inner) => self.account_details(inner),
            crate::overlays::Message::Crash(inner) => self.crash_message(inner),
            crate::overlays::Message::News(news) => self.news_overlay_message(news),
            crate::overlays::Message::Dropdown(inner) => self.dropdown_overlay_message(inner),
        }
    }

    /// An overlay layer's leave track finished; drop it when the generation matches.
    fn overlay_settled(&mut self, slot: OverlaySlot, generation: u64) -> Task<Message> {
        if !self.overlays.layers.settled(slot, generation) {
            return Task::none();
        }

        if slot == OverlaySlot::Content && !self.overlays.content_open {
            self.overlays.content.clear_mounted_panel();
        }
        if slot == OverlaySlot::NewsDetail && !self.overlays.news_detail_visible {
            self.overlays.news_detail.hidden();
        }
        if slot == OverlaySlot::AccountSummary
            && !self.overlays.account_panels.summary_open
            && let Some(key) = self.overlays.account_panels.pending_selection.take()
        {
            return crate::services::accounts::select(&mut self.shared, &key)
                .map(Message::Accounts);
        }

        Task::none()
    }

    /// The app-wide Escape shortcut: closes the topmost transient surface or
    /// leaves the current screen.
    fn escape(&mut self) -> Task<Message> {
        if self
            .shared
            .dialogs
            .open
            .is_some_and(crate::overlays::dialogs::controller::is_confirmation)
        {
            return self
                .overlays
                .dialogs
                .cancel_current(&mut self.shared)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)));
        }

        if self.overlays.content.incompatible_confirm_open() {
            return self.content_message(
                crate::overlays::content::controller::Message::CancelIncompatible,
            );
        }

        if self.overlays.content.version_picker_open() {
            return self.content_message(
                crate::overlays::content::controller::Message::VersionPicker(
                    crate::overlays::content::version_picker::Message::Close,
                ),
            );
        }

        if self.overlays.dropdown.is_open() {
            self.overlays.dropdown.close();

            return Task::none();
        }

        if self.overlays.account_panels.add_open {
            self.close_account_add();

            return Task::none();
        }

        if self.overlays.command_palette.visible() {
            return self.command_palette_message(
                crate::overlays::command_palette::controller::Message::Escape,
            );
        }

        if self.services.music.panel_open() {
            return self.player(crate::overlays::music_player::Message::ClosePanel);
        }

        let close_content = if self.overlays.content_open {
            self.content_message(crate::overlays::content::controller::Message::Close)
        } else {
            Task::none()
        };

        self.shared.navigation.escape();

        close_content
    }

    /// A music player press. The component draws the card and transport; the
    /// binding owns the player behind them.
    fn player(&mut self, message: crate::overlays::music_player::Message) -> Task<Message> {
        let converted = crate::overlays::music_player::binding_message(message);

        self.services
            .music
            .update(converted, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Music(inner)))
    }

    pub(in crate::shell) fn music_message(
        &mut self,
        inner: crate::services::music::Message,
    ) -> Task<Message> {
        self.services
            .music
            .update(inner, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Music(inner)))
    }

    /// The notification centre's press.
    fn notice(&mut self, message: crate::overlays::notifications::Message) -> Task<Message> {
        use crate::overlays::notifications::Message as Centre;
        use crate::services::notifications::Message as Binding;

        match message {
            Centre::TaskActivate(id) => {
                crate::services::tasks::expire_preview(&mut self.shared, id);

                match self.services.tasks.activate(id) {
                    Some(target) => self.activate_task_target(target),
                    None => Task::none(),
                }
            }
            Centre::TaskDeadline(id) => {
                crate::services::tasks::close_preview(&mut self.shared, id);

                Task::none()
            }
            Centre::TaskExpireToast(id) => {
                crate::services::tasks::expire_preview(&mut self.shared, id);

                Task::none()
            }
            Centre::NotificationDeadline(id) => self
                .services
                .notifications
                .update(Binding::Deadline(id))
                .map(Message::Notifications),
            Centre::TaskCancel(id) => match shared::task::TaskId::try_from(id) {
                Ok(task_id) => self.cancel_task(task_id),
                Err(_) => Task::none(),
            },
            Centre::NotificationActivate(id) => {
                let activated = self
                    .services
                    .notifications
                    .update(Binding::Activate(id))
                    .map(Message::Notifications);
                let expired = self
                    .services
                    .notifications
                    .update(Binding::Expire(id))
                    .map(Message::Notifications);
                self.overlays.crash.activated();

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
                    Some(message) => self
                        .services
                        .notifications
                        .update(message)
                        .map(Message::Notifications),
                    None => Task::none(),
                }
            }
        }
    }

    pub(super) fn accounts_message(
        &mut self,
        inner: crate::services::accounts::Message,
    ) -> Task<Message> {
        let exited_instance = match &inner {
            crate::services::accounts::Message::Session(
                launch::running::SessionEvent::Exited { instance, .. },
            ) => Some(instance.id.clone()),
            _ => None,
        };
        let notice = match &inner {
            crate::services::accounts::Message::Session(event) => {
                self.overlays.crash.crashed(event)
            }
            _ => None,
        };
        let accounts =
            crate::services::accounts::update(&mut self.shared, inner).map(Message::Accounts);

        let mut tasks = vec![accounts];
        if let Some(instance_id) = exited_instance {
            self.invalidate_quick_join(&instance_id);
            if self.screens.game_binding.list.current_id() == Some(instance_id.as_str()) {
                tasks.push(self.refresh_quick_join());
            }
        }
        if let Some(notice) = notice {
            tasks.push(
                self.services
                    .notifications
                    .push(notice)
                    .map(Message::Notifications),
            );
        }

        Task::batch(tasks)
    }

    /// Queues the installer for `instance` through the task centre.
    pub(in crate::shell) fn start_install(
        &mut self,
        instance: instance::Instance,
    ) -> Task<Message> {
        let id = instance.id.clone();
        if self.services.centre.active_install_on(&id).is_some() {
            return Task::none();
        }

        crate::screens::game::install::start(
            &self.services.centre,
            crate::services::tasks::install_settings(&self.shared.config),
            instance,
        );

        Task::none()
    }

    /// Opens what a finished or running task's card points at.
    pub(super) fn activate_task_target(
        &mut self,
        target: shared::task::TaskTarget,
    ) -> Task<Message> {
        self.services.notifications.close();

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
                    self.select_task_instance(&instance_id)
                };
                let panel = crate::overlays::content::controller::Panel::from_remote(
                    crate::overlays::content::model::RemoteKind::from_target(kind),
                );
                let open = self.overlays.content.open_task_target(
                    &instance_id,
                    kind,
                    platform,
                    &project_id,
                );
                self.overlays.content_open = true;

                Task::batch([
                    select,
                    open.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    Self::reset_content_scroll(panel),
                ])
            }
            shared::task::TaskTarget::Instance { instance_id } => {
                let close_content = if self.overlays.content_open {
                    self.content_message(crate::overlays::content::controller::Message::Close)
                } else {
                    Task::none()
                };
                let select = self.select_task_instance(&instance_id);
                self.shared.navigation.navigate(Screen::Game);

                Task::batch([close_content, select])
            }
            shared::task::TaskTarget::MultiplayerLibrary => self
                .overlays
                .multiplayer
                .open()
                .map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner))),
            shared::task::TaskTarget::None => Task::none(),
        }
    }

    /// Asks the task centre to stop `id`, raising the confirmation after the
    /// centre's grace period.
    pub(in crate::shell) fn cancel_task(&mut self, id: shared::task::TaskId) -> Task<Message> {
        match self.services.centre.request_cancel(id) {
            crate::services::tasks::center::CancelDecision::Immediate => {
                self.services.centre.cancel_now(id);
            }
            crate::services::tasks::center::CancelDecision::NeedsConfirm(_) => {
                self.overlays
                    .dialogs
                    .raise_cancel_task(&mut self.shared, id);
            }
            crate::services::tasks::center::CancelDecision::Unknown => {}
        }

        Task::none()
    }
}
