use super::*;
use iced::Task;
use iced::widget::scrollable::AbsoluteOffset;

/// The search field's focus, asked for when the palette opens and when an Escape
/// clears the query without closing it.
pub(super) fn palette_focus() -> Task<Message> {
    iced::widget::operation::focus(iced::widget::Id::new(iced_ui_palette::INPUT_ID))
}

/// Drops focus when the palette closes, so the app-wide shortcuts see the keys
/// again while the closing layer is still mounted.
pub(super) fn palette_unfocus() -> Task<Message> {
    iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
}

impl App {
    /// The command palette's own presses.
    pub(super) fn palette_overlay_message(
        &mut self,
        message: iced_ui_palette::Message,
    ) -> Task<Message> {
        use iced_ui_palette::Message as Overlay;

        match message {
            Overlay::Submit => self.palette_submit(),
            Overlay::Press(index) => self.palette_click(index),
            Overlay::Hover(index) => {
                self.overlays.palette_shell.hover = Some(index);

                Task::none()
            }
            Overlay::HoverOut(index) => {
                if self.overlays.palette_shell.hover == Some(index) {
                    self.overlays.palette_shell.hover = None;
                }

                Task::none()
            }
            Overlay::Scrolled(offset) => {
                self.overlays.palette_shell.scroll = offset.max(0.0);

                Task::none()
            }
            Overlay::Consumed => Task::none(),
            other => match iced_ui_palette::binding_message(other) {
                Some(binding) => self.palette_message(binding),
                None => Task::none(),
            },
        }
    }

    /// The palette controller's own messages.
    pub(super) fn palette_message(
        &mut self,
        inner: crate::overlays::command_palette::controller::Message,
    ) -> Task<Message> {
        use crate::overlays::command_palette::controller::Message as Palette;

        if matches!(inner, Palette::Submit) {
            return self.palette_submit();
        }

        let refocus = matches!(inner, Palette::Escape | Palette::ClearQuery);
        let task = crate::overlays::command_palette::controller::update(
            &mut self.overlays.palette,
            &mut self.shared,
            inner,
        )
        .map(|inner| Message::Overlays(OverlayMessage::Palette(inner)));
        let after = self.palette_after_action();
        let focus = if refocus && self.overlays.palette.visible() {
            palette_focus()
        } else {
            Task::none()
        };

        Task::batch([task, after, focus])
    }

    fn palette_submit(&mut self) -> Task<Message> {
        if !self.overlays.palette.visible() {
            return Task::none();
        }

        let action = self.palette_take_selected();
        let apply = self.palette_action(action);
        let after = self.palette_after_action();
        let focus = if self.overlays.palette.visible() {
            palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn palette_click(&mut self, index: usize) -> Task<Message> {
        if !self.overlays.palette.visible() {
            return Task::none();
        }

        let mut dialogs = self.shared.dialogs;
        let mut navigation = self.shared.navigation.clone();
        let action = self
            .overlays
            .palette
            .click(&mut dialogs, &mut navigation, index);
        self.shared.dialogs = dialogs;
        self.shared.navigation = navigation;

        let apply = self.palette_action(action);
        let after = self.palette_after_action();
        let focus = if self.overlays.palette.visible() {
            palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn palette_take_selected(
        &mut self,
    ) -> Option<crate::overlays::command_palette::controller::Action> {
        let mut dialogs = self.shared.dialogs;
        let mut navigation = self.shared.navigation.clone();
        let action = self
            .overlays
            .palette
            .perform_selected(&mut dialogs, &mut navigation);
        self.shared.dialogs = dialogs;
        self.shared.navigation = navigation;

        action
    }

    /// Carries out what a palette action hands back to the shell.
    fn palette_action(
        &mut self,
        action: Option<crate::overlays::command_palette::controller::Action>,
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
                let select = self.route_game(screens::game::Message::SelectInstance(id.clone()));
                let launch = Task::done(Message::Screens(ScreenMessage::LaunchFlow(
                    crate::screens::launch::controller::Message::Request(id),
                )));

                Task::batch([select, launch])
            }
            Some(Action::InstanceCommand { id, kind }) => {
                let select = self.route_game(screens::game::Message::SelectInstance(id.clone()));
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
                        self.overlays.content_open = true;
                        let mut content = std::mem::take(&mut self.overlays.content);
                        let task = content.open(&mut self.shared, &id, panel);
                        self.overlays.content = content;

                        Task::batch([
                            task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                            App::reset_content_scroll(panel),
                        ])
                    }
                };

                Task::batch([select, command])
            }
            Some(Action::OpenProject { platform, id }) => {
                self.overlays.content_open = true;
                let instance = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                    .unwrap_or_default();
                let mut content = std::mem::take(&mut self.overlays.content);
                let task = content.open_project_detail(&instance, platform.name(), &id);
                self.overlays.content = content;

                task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
            }
        }
    }

    /// The add-account dialog flag is the shell's: the palette's action closes
    /// itself and raises the flag, which this turns into the overlay's own open.
    fn palette_after_action(&mut self) -> Task<Message> {
        if self.shared.dialogs.open == Some(crate::shared::Dialog::AccountAdd) {
            self.shared.dialogs.close();

            self.open_account_add()
        } else {
            Task::none()
        }
    }

    /// Scrolls the list back to the top when it is replaced, and reveals the
    /// selected row when the selection moved off screen.
    pub(super) fn sync_palette(&mut self) -> Task<Message> {
        if !self.overlays.palette.visible() {
            self.overlays.palette_shell.hover = None;
            self.overlays.palette_shell.scroll = 0.0;

            return Task::none();
        }

        let items_seq = self.overlays.palette.items_seq();
        let selected_seq = self.overlays.palette.selected_seq();
        let mut tasks = Vec::new();

        if items_seq != self.overlays.palette_shell.seen_items_seq {
            self.overlays.palette_shell.seen_items_seq = items_seq;
            self.overlays.palette_shell.scroll = 0.0;
            self.overlays.palette_shell.hover = None;
            tasks.push(iced::widget::operation::scroll_to(
                iced::widget::Id::new(iced_ui_palette::LIST_ID),
                AbsoluteOffset {
                    x: None,
                    y: Some(0.0),
                },
            ));
        }

        if selected_seq != self.overlays.palette_shell.seen_selected_seq {
            self.overlays.palette_shell.seen_selected_seq = selected_seq;

            if let Some(span) = self.overlays.palette.selected_span() {
                let empty_kind = self.overlays.palette.empty_kind();
                let height = iced_ui_palette::results_viewport_height(
                    self.overlays.palette.content_height(),
                    empty_kind,
                );
                let viewport = crate::overlays::command_palette::controller::Viewport {
                    offset: self.overlays.palette_shell.scroll,
                    height,
                };

                if let Some(target) =
                    crate::overlays::command_palette::controller::reveal(span, viewport)
                {
                    self.overlays.palette_shell.scroll = target;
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
