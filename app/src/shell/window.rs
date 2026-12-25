use super::*;
use iced::Task;
impl App {
    pub(crate) fn window_attached(&mut self) -> Task<Message> {
        crate::native::install_window_hooks();

        Task::none()
    }

    pub(crate) fn fullscreen(&mut self, fullscreen: bool) -> Task<Message> {
        self.shared.window.fullscreen = fullscreen;

        Task::none()
    }

    pub(crate) fn resized(&mut self, size: iced::Size) -> Task<Message> {
        self.shared.window_size = size;

        let mut tasks = vec![
            self.services
                .background
                .update(
                    crate::services::background::Message::Resized(size.width, size.height),
                    &mut self.shared,
                )
                .map(Message::Background),
        ];

        if self.overlays.content_open {
            let mut cx = OverlayContext {
                shared: &mut self.shared,
                screens: &mut self.screens,
                services: &mut self.services,
            };
            tasks.push(self.overlays.resize_content(size, &mut cx));
        }

        if self.overlays.content.save_detail_visible()
            && self
                .overlays
                .content
                .save_detail
                .as_ref()
                .is_some_and(|detail| detail.map_supported)
        {
            let map_size = crate::overlays::content::save_details_panel::map_size(size);
            self.overlays.world_map.resize(map_size);
        }

        if self.overlays.news.visible() {
            let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
            let news = self
                .overlays
                .news
                .update(
                    crate::overlays::news::controller::Message::Resized(height),
                    &self.shared,
                )
                .map(|inner| Message::Overlays(OverlayMessage::News(inner)));
            tasks.push(news);
        }

        Task::batch(tasks)
    }

    pub(crate) fn background_message(
        &mut self,
        inner: crate::services::background::Message,
    ) -> Task<Message> {
        self.services
            .background
            .update(inner, &mut self.shared)
            .map(Message::Background)
    }
}
