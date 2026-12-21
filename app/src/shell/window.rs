use super::*;
use iced::Task;
impl App {
    pub(super) fn window_attached(&mut self) -> Task<Message> {
        crate::native::install_window_hooks();

        Task::none()
    }

    pub(super) fn fullscreen(&mut self, fullscreen: bool) -> Task<Message> {
        self.shared.window.fullscreen = fullscreen;

        Task::none()
    }

    pub(super) fn resized(&mut self, size: iced::Size) -> Task<Message> {
        self.shared.window_size = size;

        let mut tasks = vec![
            self.background
                .update(
                    crate::services::background::Message::Resized(size.width, size.height),
                    &mut self.shared,
                )
                .map(Message::Background),
        ];

        if self.content_open {
            tasks.push(
                self.content
                    .update(
                        &mut self.shared,
                        crate::overlays::content::controller::Message::Resized {
                            width: size.width,
                            height: size.height,
                        },
                    )
                    .map(Message::Content),
            );
        }

        Task::batch(tasks)
    }

    pub(super) fn background_message(
        &mut self,
        inner: crate::services::background::Message,
    ) -> Task<Message> {
        self.background
            .update(inner, &mut self.shared)
            .map(Message::Background)
    }
}
