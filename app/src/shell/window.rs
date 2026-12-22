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
            tasks.push(self.resize_content(size));
        }

        if self.content.save_detail_visible()
            && self
                .content
                .save_detail
                .as_ref()
                .is_some_and(|detail| detail.map_supported)
        {
            let map_size = crate::overlays::content::save_details_panel::map_size(size);
            self.shared.world_map.resize(map_size);
        }

        if self.news.visible() {
            let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
            let news = self
                .news
                .update(
                    crate::overlays::news::controller::Message::Resized(height),
                    &self.shared,
                )
                .map(Message::News);
            tasks.push(news);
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
