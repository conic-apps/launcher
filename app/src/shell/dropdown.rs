use super::*;
use iced::Task;

impl App {
    /// The app-root dropdown list's press: a chosen key goes back to the field
    /// that opened it through the owner id, and an outside press closes it.
    pub(super) fn dropdown_overlay_message(
        &mut self,
        message: crate::overlays::dropdown_overlay::Message,
    ) -> Task<Message> {
        use crate::overlays::dropdown_overlay::Message as Overlay;

        match message {
            Overlay::Chosen(key) => {
                let owner = self.overlays.dropdown.owner().to_owned();
                self.overlays.dropdown.close();

                match owner.as_str() {
                    crate::overlays::settings::settings_general::LANGUAGE_DROPDOWN => self
                        .settings_message(crate::overlays::settings::controller::Message::General(
                            crate::overlays::settings::settings_general::Message::Language(key),
                        )),
                    "instance-sort" => self.game_message(screens::game::Message::SetSort(key)),
                    "instance-group" => self.game_message(screens::game::Message::SetGroup(key)),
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
                self.overlays.dropdown.close();

                Task::none()
            }
            Overlay::Consumed => Task::none(),
        }
    }
}
