use super::*;
use iced::Task;
use iced::widget::scrollable::AbsoluteOffset;

/// The search field's focus, asked for when the palette opens and when an Escape
/// clears the query without closing it.
pub(crate) fn palette_focus() -> Task<Message> {
    iced::widget::operation::focus(iced::widget::Id::new(iced_ui_palette::INPUT_ID))
}

/// Drops focus when the palette closes, so the app-wide shortcuts see the keys
/// again while the closing layer is still mounted.
pub(crate) fn palette_unfocus() -> Task<Message> {
    iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
}

impl Overlays {
    /// The command palette's own presses.
    pub(crate) fn palette_overlay_message(
        &mut self,
        message: iced_ui_palette::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use iced_ui_palette::Message as Overlay;

        match message {
            Overlay::Submit => self.palette_submit(cx),
            Overlay::Press(index) => self.palette_click(index, cx),
            Overlay::Hover(index) => {
                self.palette_shell.hover = Some(index);

                Task::none()
            }
            Overlay::HoverOut(index) => {
                if self.palette_shell.hover == Some(index) {
                    self.palette_shell.hover = None;
                }

                Task::none()
            }
            Overlay::Scrolled(offset) => {
                self.palette_shell.scroll = offset.max(0.0);

                Task::none()
            }
            Overlay::Consumed => Task::none(),
            other => match iced_ui_palette::binding_message(other) {
                Some(binding) => self.palette_message(binding, cx),
                None => Task::none(),
            },
        }
    }

    /// The palette controller's own messages.
    pub(crate) fn palette_message(
        &mut self,
        inner: crate::overlays::command_palette::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::overlays::command_palette::controller::Message as Palette;

        if matches!(inner, Palette::Submit) {
            return self.palette_submit(cx);
        }

        let refocus = matches!(inner, Palette::Escape | Palette::ClearQuery);
        let task = crate::overlays::command_palette::controller::update(
            &mut self.palette,
            &mut *cx.shared,
            inner,
        )
        .map(|inner| Message::Overlays(OverlayMessage::Palette(inner)));
        let after = self.palette_after_action(cx);
        let focus = if refocus && self.palette.visible() {
            palette_focus()
        } else {
            Task::none()
        };

        Task::batch([task, after, focus])
    }

    fn palette_submit(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        if !self.palette.visible() {
            return Task::none();
        }

        let action = self.palette_take_selected(cx);
        let apply = self.palette_action(action, cx);
        let after = self.palette_after_action(cx);
        let focus = if self.palette.visible() {
            palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn palette_click(&mut self, index: usize, cx: &mut OverlayContext<'_>) -> Task<Message> {
        if !self.palette.visible() {
            return Task::none();
        }

        let mut dialogs = cx.shared.dialogs;
        let mut navigation = cx.shared.navigation.clone();
        let action = self.palette.click(&mut dialogs, &mut navigation, index);
        cx.shared.dialogs = dialogs;
        cx.shared.navigation = navigation;

        let apply = self.palette_action(action, cx);
        let after = self.palette_after_action(cx);
        let focus = if self.palette.visible() {
            palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn palette_take_selected(
        &mut self,
        cx: &mut OverlayContext<'_>,
    ) -> Option<crate::overlays::command_palette::controller::Action> {
        let mut dialogs = cx.shared.dialogs;
        let mut navigation = cx.shared.navigation.clone();
        let action = self.palette.perform_selected(&mut dialogs, &mut navigation);
        cx.shared.dialogs = dialogs;
        cx.shared.navigation = navigation;

        action
    }

    /// Carries out what a palette action hands back to the shell.
    fn palette_action(
        &mut self,
        action: Option<crate::overlays::command_palette::controller::Action>,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::overlays::command_palette::controller::{Action, InstanceCommandKind};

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
                    cx.screens
                        .route_game(screens::game::Message::SelectInstance(id.clone()), &mut scx)
                };
                let launch = Task::done(Message::Screens(ScreenMessage::LaunchFlow(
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
                    cx.screens
                        .route_game(screens::game::Message::SelectInstance(id.clone()), &mut scx)
                };
                let command = match kind {
                    InstanceCommandKind::Launch => {
                        Task::done(Message::Screens(ScreenMessage::LaunchFlow(
                            crate::screens::launch::controller::Message::Request(id),
                        )))
                    }
                    InstanceCommandKind::Settings => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
                    }
                    InstanceCommandKind::Content(panel) => {
                        self.content_open = true;
                        let mut content = std::mem::take(&mut self.content);
                        let task = content.open(&mut *cx.shared, &id, panel);
                        self.content = content;

                        Task::batch([
                            task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                            Overlays::reset_content_scroll(panel),
                        ])
                    }
                };

                Task::batch([select, command])
            }
            Some(Action::OpenProject { platform, id }) => {
                self.content_open = true;
                let instance = cx
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                    .unwrap_or_default();
                let mut content = std::mem::take(&mut self.content);
                let task = content.open_project_detail(&instance, platform.name(), &id);
                self.content = content;

                task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
            }
        }
    }

    /// The add-account dialog flag is the shell's: the palette's action closes
    /// itself and raises the flag, which this turns into the overlay's own open.
    fn palette_after_action(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        if cx.shared.dialogs.open == Some(crate::shared::Dialog::AccountAdd) {
            cx.shared.dialogs.close();

            self.open_account_add(cx)
        } else {
            Task::none()
        }
    }

    /// Scrolls the list back to the top when it is replaced, and reveals the
    /// selected row when the selection moved off screen.
    pub(crate) fn sync_palette(&mut self, _cx: &mut OverlayContext<'_>) -> Task<Message> {
        if !self.palette.visible() {
            self.palette_shell.hover = None;
            self.palette_shell.scroll = 0.0;

            return Task::none();
        }

        let items_seq = self.palette.items_seq();
        let selected_seq = self.palette.selected_seq();
        let mut tasks = Vec::new();

        if items_seq != self.palette_shell.seen_items_seq {
            self.palette_shell.seen_items_seq = items_seq;
            self.palette_shell.scroll = 0.0;
            self.palette_shell.hover = None;
            tasks.push(iced::widget::operation::scroll_to(
                iced::widget::Id::new(iced_ui_palette::LIST_ID),
                AbsoluteOffset {
                    x: None,
                    y: Some(0.0),
                },
            ));
        }

        if selected_seq != self.palette_shell.seen_selected_seq {
            self.palette_shell.seen_selected_seq = selected_seq;

            if let Some(span) = self.palette.selected_span() {
                let empty_kind = self.palette.empty_kind();
                let height = iced_ui_palette::results_viewport_height(
                    self.palette.content_height(),
                    empty_kind,
                );
                let viewport = crate::overlays::command_palette::controller::Viewport {
                    offset: self.palette_shell.scroll,
                    height,
                };

                if let Some(target) =
                    crate::overlays::command_palette::controller::reveal(span, viewport)
                {
                    self.palette_shell.scroll = target;
                    tasks.push(iced::widget::operation::scroll_to_animated(
                        iced::widget::Id::new(iced_ui_palette::LIST_ID),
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
