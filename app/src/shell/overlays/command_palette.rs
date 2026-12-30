// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell bindings for the command palette: overlay routing, action execution,
//! focus management, and scroll-to-selection synchronization.

use iced::Task;
use iced::widget::scrollable::AbsoluteOffset;

use crate::overlays::command_palette::SubtitleKind;
use crate::overlays::command_palette::controller::{Action, InstanceCommandKind, Source};
use crate::shell::{App, Message, OverlayMessage};

/// The command palette input's focus, asked for when it opens and when an Escape
/// clears the query without closing it.
pub(in crate::shell) fn command_palette_focus() -> Task<Message> {
    iced::widget::operation::focus(iced::widget::Id::new(
        crate::overlays::command_palette::INPUT_ID,
    ))
}

/// Drops focus when the command palette closes, so the app-wide shortcuts see the keys
/// again while the closing layer is still mounted.
pub(in crate::shell) fn command_palette_unfocus() -> Task<Message> {
    iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
}

impl App {
    /// The command palette's own presses.
    pub(super) fn command_palette_overlay_message(
        &mut self,
        message: crate::overlays::command_palette::Message,
    ) -> Task<Message> {
        use crate::overlays::command_palette::Message as Overlay;

        match message {
            Overlay::Submit => self.command_palette_submit(),
            Overlay::Press(index) => self.command_palette_click(index),
            Overlay::Hover(index) => {
                self.overlays.command_palette_shell.hover = Some(index);

                Task::none()
            }
            Overlay::HoverOut(index) => {
                if self.overlays.command_palette_shell.hover == Some(index) {
                    self.overlays.command_palette_shell.hover = None;
                }

                Task::none()
            }
            Overlay::Scrolled(offset) => {
                self.overlays.command_palette_shell.scroll = offset.max(0.0);

                Task::none()
            }
            Overlay::Consumed => Task::none(),
            other => match crate::overlays::command_palette::binding_message(other) {
                Some(binding) => self.command_palette_message(binding),
                None => Task::none(),
            },
        }
    }

    /// The command palette controller's own messages.
    pub(super) fn command_palette_message(
        &mut self,
        inner: crate::overlays::command_palette::controller::Message,
    ) -> Task<Message> {
        use crate::overlays::command_palette::controller::Message as CommandPalette;

        if matches!(inner, CommandPalette::Submit) {
            return self.command_palette_submit();
        }

        let refocus = matches!(inner, CommandPalette::Escape | CommandPalette::ClearQuery);
        let task = crate::overlays::command_palette::controller::update(
            &mut self.overlays.command_palette,
            &mut self.shared,
            inner,
        )
        .map(|inner| Message::Overlays(OverlayMessage::CommandPalette(inner)));
        let after = self.command_palette_after_action();
        let focus = if refocus && self.overlays.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([task, after, focus])
    }

    fn command_palette_submit(&mut self) -> Task<Message> {
        if !self.overlays.command_palette.visible() {
            return Task::none();
        }

        let action = self.command_palette_take_selected();
        let apply = self.command_palette_action(action);
        let after = self.command_palette_after_action();
        let focus = if self.overlays.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn command_palette_click(&mut self, index: usize) -> Task<Message> {
        if !self.overlays.command_palette.visible() {
            return Task::none();
        }

        let mut dialogs = self.shared.dialogs;
        let mut navigation = self.shared.navigation.clone();
        let action = self
            .overlays
            .command_palette
            .click(&mut dialogs, &mut navigation, index);
        self.shared.dialogs = dialogs;
        self.shared.navigation = navigation;

        let apply = self.command_palette_action(action);
        let after = self.command_palette_after_action();
        let focus = if self.overlays.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn command_palette_take_selected(&mut self) -> Option<Action> {
        let mut dialogs = self.shared.dialogs;
        let mut navigation = self.shared.navigation.clone();
        let action = self
            .overlays
            .command_palette
            .perform_selected(&mut dialogs, &mut navigation);
        self.shared.dialogs = dialogs;
        self.shared.navigation = navigation;

        action
    }

    /// Carries out what a command palette action hands back to the shell.
    fn command_palette_action(&mut self, action: Option<Action>) -> Task<Message> {
        match action {
            None
            | Some(Action::None)
            | Some(Action::EnterMode { .. })
            | Some(Action::EnterInstanceActions { .. })
            | Some(Action::CreateInstance)
            | Some(Action::AddAccount) => Task::none(),
            Some(Action::LaunchInstance { id }) => {
                let select =
                    self.route_game(crate::screens::game::Message::SelectInstance(id.clone()));
                let launch =
                    self.launch_flow(crate::screens::launch::controller::Message::Request(id));

                Task::batch([select, launch])
            }
            Some(Action::InstanceCommand { id, kind }) => {
                let select =
                    self.route_game(crate::screens::game::Message::SelectInstance(id.clone()));
                let command = match kind {
                    InstanceCommandKind::Launch => {
                        self.launch_flow(crate::screens::launch::controller::Message::Request(id))
                    }
                    InstanceCommandKind::Settings => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
                    }
                    InstanceCommandKind::Content(panel) => {
                        self.overlays.content_open = true;
                        let task = self.overlays.content.open(&id, panel);

                        Task::batch([
                            task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                            Self::reset_content_scroll(panel),
                        ])
                    }
                };

                Task::batch([select, command])
            }
            Some(Action::OpenProject {
                platform,
                subtitle_kind,
                id,
            }) => {
                self.overlays.content_open = true;
                let instance = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                    .unwrap_or_default();
                let platform = match platform {
                    Source::Modrinth => crate::overlays::content::model::Platform::Modrinth,
                    Source::CurseForge => crate::overlays::content::model::Platform::CurseForge,
                };
                let kind = match subtitle_kind {
                    SubtitleKind::Modpack => crate::overlays::content::model::RemoteKind::Packs,
                    SubtitleKind::Resourcepack => {
                        crate::overlays::content::model::RemoteKind::ResourcePacks
                    }
                    _ => crate::overlays::content::model::RemoteKind::Mods,
                };
                let task = self
                    .overlays
                    .content
                    .open_project_detail(&instance, platform, kind, &id);

                task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
            }
        }
    }

    /// The add-account dialog flag is the shell's: the command palette's action closes
    /// itself and raises the flag, which this turns into the overlay's own open.
    fn command_palette_after_action(&mut self) -> Task<Message> {
        if self.shared.dialogs.open == Some(crate::shared::Dialog::AccountAdd) {
            self.shared.dialogs.close();

            self.open_account_add()
        } else {
            Task::none()
        }
    }

    /// Scrolls the list back to the top when it is replaced, and reveals the
    /// selected row when the selection moved off screen.
    pub(in crate::shell) fn sync_palette(&mut self) -> Task<Message> {
        if !self.overlays.command_palette.visible() {
            self.overlays.command_palette_shell.hover = None;
            self.overlays.command_palette_shell.scroll = 0.0;

            return Task::none();
        }

        let items_seq = self.overlays.command_palette.items_seq();
        let selected_seq = self.overlays.command_palette.selected_seq();
        let mut tasks = Vec::new();

        if items_seq != self.overlays.command_palette_shell.seen_items_seq {
            self.overlays.command_palette_shell.seen_items_seq = items_seq;
            self.overlays.command_palette_shell.scroll = 0.0;
            self.overlays.command_palette_shell.hover = None;
            tasks.push(iced::widget::operation::scroll_to(
                iced::widget::Id::new(crate::overlays::command_palette::LIST_ID),
                AbsoluteOffset {
                    x: None,
                    y: Some(0.0),
                },
            ));
        }

        if selected_seq != self.overlays.command_palette_shell.seen_selected_seq {
            self.overlays.command_palette_shell.seen_selected_seq = selected_seq;

            if let Some(span) = self.overlays.command_palette.selected_span() {
                let empty_kind = self.overlays.command_palette.empty_kind();
                let height = crate::overlays::command_palette::results_viewport_height(
                    self.overlays.command_palette.content_height(),
                    empty_kind,
                );
                let viewport = crate::overlays::command_palette::controller::Viewport {
                    offset: self.overlays.command_palette_shell.scroll,
                    height,
                };

                if let Some(target) =
                    crate::overlays::command_palette::controller::reveal(span, viewport)
                {
                    self.overlays.command_palette_shell.scroll = target;
                    tasks.push(iced::widget::operation::scroll_to_animated(
                        iced::widget::Id::new(crate::overlays::command_palette::LIST_ID),
                        AbsoluteOffset {
                            x: None,
                            y: Some(target),
                        },
                    ));
                }
            }
        }

        Task::batch(tasks)
    }
}
