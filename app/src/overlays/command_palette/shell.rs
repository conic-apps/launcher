// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell bindings for the command palette: overlay routing, action execution,
//! focus management, and scroll-to-selection synchronization.

use iced::Task;
use iced::widget::scrollable::AbsoluteOffset;

use crate::overlays::command_palette::SubtitleKind;
use crate::overlays::command_palette::controller::{Action, InstanceCommandKind, Source};
use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::{OverlayContext, Overlays};
use crate::screens::Message as ScreenMessage;
use crate::screens::ScreenContext;
use crate::shell::Message as ShellMessage;

/// The command palette input's focus, asked for when it opens and when an Escape
/// clears the query without closing it.
pub(crate) fn command_palette_focus() -> Task<ShellMessage> {
    iced::widget::operation::focus(iced::widget::Id::new(
        crate::overlays::command_palette::INPUT_ID,
    ))
}

/// Drops focus when the command palette closes, so the app-wide shortcuts see the keys
/// again while the closing layer is still mounted.
pub(crate) fn command_palette_unfocus() -> Task<ShellMessage> {
    iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
}

impl Overlays {
    /// The command palette's own presses.
    pub(crate) fn command_palette_overlay_message(
        &mut self,
        message: crate::overlays::command_palette::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::command_palette::Message as Overlay;

        match message {
            Overlay::Submit => self.command_palette_submit(cx),
            Overlay::Press(index) => self.command_palette_click(index, cx),
            Overlay::Hover(index) => {
                self.command_palette_shell.hover = Some(index);

                Task::none()
            }
            Overlay::HoverOut(index) => {
                if self.command_palette_shell.hover == Some(index) {
                    self.command_palette_shell.hover = None;
                }

                Task::none()
            }
            Overlay::Scrolled(offset) => {
                self.command_palette_shell.scroll = offset.max(0.0);

                Task::none()
            }
            Overlay::Consumed => Task::none(),
            other => match crate::overlays::command_palette::binding_message(other) {
                Some(binding) => self.command_palette_message(binding, cx),
                None => Task::none(),
            },
        }
    }

    /// The command palette controller's own messages.
    pub(crate) fn command_palette_message(
        &mut self,
        inner: crate::overlays::command_palette::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::command_palette::controller::Message as CommandPalette;

        if matches!(inner, CommandPalette::Submit) {
            return self.command_palette_submit(cx);
        }

        let refocus = matches!(inner, CommandPalette::Escape | CommandPalette::ClearQuery);
        let task = crate::overlays::command_palette::controller::update(
            &mut self.command_palette,
            &mut *cx.shared,
            inner,
        )
        .map(|inner| ShellMessage::Overlays(OverlayMessage::CommandPalette(inner)));
        let after = self.command_palette_after_action(cx);
        let focus = if refocus && self.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([task, after, focus])
    }

    fn command_palette_submit(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if !self.command_palette.visible() {
            return Task::none();
        }

        let action = self.command_palette_take_selected(cx);
        let apply = self.command_palette_action(action, cx);
        let after = self.command_palette_after_action(cx);
        let focus = if self.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn command_palette_click(
        &mut self,
        index: usize,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        if !self.command_palette.visible() {
            return Task::none();
        }

        let mut dialogs = cx.shared.dialogs;
        let mut navigation = cx.shared.navigation.clone();
        let action = self
            .command_palette
            .click(&mut dialogs, &mut navigation, index);
        cx.shared.dialogs = dialogs;
        cx.shared.navigation = navigation;

        let apply = self.command_palette_action(action, cx);
        let after = self.command_palette_after_action(cx);
        let focus = if self.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn command_palette_take_selected(&mut self, cx: &mut OverlayContext<'_>) -> Option<Action> {
        let mut dialogs = cx.shared.dialogs;
        let mut navigation = cx.shared.navigation.clone();
        let action = self
            .command_palette
            .perform_selected(&mut dialogs, &mut navigation);
        cx.shared.dialogs = dialogs;
        cx.shared.navigation = navigation;

        action
    }

    /// Carries out what a command palette action hands back to the shell.
    fn command_palette_action(
        &mut self,
        action: Option<Action>,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        match action {
            None
            | Some(Action::None)
            | Some(Action::EnterMode { .. })
            | Some(Action::EnterInstanceActions { .. })
            | Some(Action::CreateInstance)
            | Some(Action::AddAccount) => Task::none(),
            Some(Action::LaunchInstance { id }) => {
                let select = {
                    let mut scx = ScreenContext {
                        shared: &mut *cx.shared,
                        overlays: &mut *self,
                        services: &mut *cx.services,
                    };
                    cx.screens.route_game(
                        crate::screens::game::Message::SelectInstance(id.clone()),
                        &mut scx,
                    )
                };
                let launch = Task::done(ShellMessage::Screens(ScreenMessage::LaunchFlow(
                    crate::screens::launch::controller::Message::Request(id),
                )));

                Task::batch([select, launch])
            }
            Some(Action::InstanceCommand { id, kind }) => {
                let select = {
                    let mut scx = ScreenContext {
                        shared: &mut *cx.shared,
                        overlays: &mut *self,
                        services: &mut *cx.services,
                    };
                    cx.screens.route_game(
                        crate::screens::game::Message::SelectInstance(id.clone()),
                        &mut scx,
                    )
                };
                let command = match kind {
                    InstanceCommandKind::Launch => {
                        Task::done(ShellMessage::Screens(ScreenMessage::LaunchFlow(
                            crate::screens::launch::controller::Message::Request(id),
                        )))
                    }
                    InstanceCommandKind::Settings => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| {
                                ShellMessage::Overlays(OverlayMessage::InstanceSettings(inner))
                            })
                    }
                    InstanceCommandKind::Content(panel) => {
                        self.content_open = true;
                        let task = self.content.open(&id, panel);

                        Task::batch([
                            task.map(|inner| {
                                ShellMessage::Overlays(OverlayMessage::Content(inner))
                            }),
                            Overlays::reset_content_scroll(panel),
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
                self.content_open = true;
                let instance = cx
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
                    .content
                    .open_project_detail(&instance, platform, kind, &id);

                task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
            }
        }
    }

    /// The add-account dialog flag is the shell's: the command palette's action closes
    /// itself and raises the flag, which this turns into the overlay's own open.
    fn command_palette_after_action(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if cx.shared.dialogs.open == Some(crate::shared::Dialog::AccountAdd) {
            cx.shared.dialogs.close();

            self.open_account_add(cx)
        } else {
            Task::none()
        }
    }

    /// Scrolls the list back to the top when it is replaced, and reveals the
    /// selected row when the selection moved off screen.
    pub(crate) fn sync_palette(&mut self, _cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if !self.command_palette.visible() {
            self.command_palette_shell.hover = None;
            self.command_palette_shell.scroll = 0.0;

            return Task::none();
        }

        let items_seq = self.command_palette.items_seq();
        let selected_seq = self.command_palette.selected_seq();
        let mut tasks = Vec::new();

        if items_seq != self.command_palette_shell.seen_items_seq {
            self.command_palette_shell.seen_items_seq = items_seq;
            self.command_palette_shell.scroll = 0.0;
            self.command_palette_shell.hover = None;
            tasks.push(iced::widget::operation::scroll_to(
                iced::widget::Id::new(crate::overlays::command_palette::LIST_ID),
                AbsoluteOffset {
                    x: None,
                    y: Some(0.0),
                },
            ));
        }

        if selected_seq != self.command_palette_shell.seen_selected_seq {
            self.command_palette_shell.seen_selected_seq = selected_seq;

            if let Some(span) = self.command_palette.selected_span() {
                let empty_kind = self.command_palette.empty_kind();
                let height = crate::overlays::command_palette::results_viewport_height(
                    self.command_palette.content_height(),
                    empty_kind,
                );
                let viewport = crate::overlays::command_palette::controller::Viewport {
                    offset: self.command_palette_shell.scroll,
                    height,
                };

                if let Some(target) =
                    crate::overlays::command_palette::controller::reveal(span, viewport)
                {
                    self.command_palette_shell.scroll = target;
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
