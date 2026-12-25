use super::*;
use iced::Task;

impl Overlays {
    /// The app-root dropdown list's press: a chosen key goes back to the field
    /// that opened it through the owner id, and an outside press closes it.
    pub(crate) fn dropdown_overlay_message(
        &mut self,
        message: crate::overlays::dropdown_overlay::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::overlays::dropdown_overlay::Message as Overlay;

        match message {
            Overlay::Chosen(key) => {
                let owner = self.dropdown.owner().to_owned();
                self.dropdown.close();

                match owner.as_str() {
                    crate::overlays::settings::settings_general::LANGUAGE_DROPDOWN => self
                        .settings_message(
                            crate::overlays::settings::controller::Message::General(
                                crate::overlays::settings::settings_general::Message::Language(key),
                            ),
                            cx,
                        ),
                    "instance-sort" => {
                        let mut scx = ScreenContext {
                            shared: &mut *cx.shared,
                            overlays: self,
                            services: &mut *cx.services,
                        };
                        cx.screens
                            .game_message(screens::game::Message::SetSort(key), &mut scx)
                    }
                    "instance-group" => {
                        let mut scx = ScreenContext {
                            shared: &mut *cx.shared,
                            overlays: self,
                            services: &mut *cx.services,
                        };
                        cx.screens
                            .game_message(screens::game::Message::SetGroup(key), &mut scx)
                    }
                    other => {
                        log::debug!(
                            target: "app",
                            "the dropdown owned by '{other}' chose '{key}', with no surface to route it to"
                        );

                        Task::none()
                    }
                }
            }
            Overlay::Dismissed => {
                self.dropdown.close();

                Task::none()
            }
            Overlay::Consumed => Task::none(),
        }
    }
}
