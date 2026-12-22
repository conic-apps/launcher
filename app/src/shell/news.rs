use super::*;
use iced::Task;

impl App {
    /// A card in the flow was pressed: a changelog opens over the list, a news
    /// card opens its link in the browser.
    pub(super) fn open_news_card(&mut self, id: &str) -> Task<Message> {
        let Some(entry) = self.news.changelog(id).cloned() else {
            return match self.news.news_item(id) {
                Some(item) => open_external_url(&item.read_more),
                None => Task::none(),
            };
        };

        self.news_detail_visible = true;
        let open = self
            .news_detail
            .update(crate::overlays::news::detail::Message::open(&entry))
            .map(Message::NewsDetail);
        let reset = iced::widget::operation::scroll_to(
            iced::widget::Id::new("news-detail"),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        );

        Task::batch([open, reset])
    }

    /// The news overlay's component messages, translated to its controller.
    pub(super) fn news_overlay_message(
        &mut self,
        news: crate::overlays::news::Message,
    ) -> Task<Message> {
        use crate::overlays::news::Message as NewsUi;

        match news {
            NewsUi::Close => {
                self.news_detail_visible = false;

                Task::done(Message::News(
                    crate::overlays::news::controller::Message::Closed,
                ))
            }
            NewsUi::Query(query) => Task::done(Message::News(
                crate::overlays::news::controller::Message::InputQuery(query),
            )),
            NewsUi::Search => Task::done(Message::News(
                crate::overlays::news::controller::Message::Search,
            )),
            NewsUi::ListScrolled { offset, viewport } => Task::done(Message::News(
                crate::overlays::news::controller::Message::Scrolled { offset, viewport },
            )),
            NewsUi::ChipClicked { row, value } => Task::done(Message::News(
                crate::overlays::news::controller::chip_filter(&row, &value),
            )),
            NewsUi::CardClicked(id) => self.open_news_card(&id),
            NewsUi::CloseDetail | NewsUi::DetailHidden => {
                self.news_detail_visible = false;

                Task::none()
            }
            NewsUi::DetailScrolled(viewport) => self
                .news_detail
                .update(crate::overlays::news::detail::Message::Scrolled(viewport))
                .map(Message::NewsDetail),
            NewsUi::DetailLink(url) => Task::done(Message::NewsDetail(
                crate::overlays::news::detail::Message::Link(url),
            )),
            NewsUi::DetailSection(index) => self
                .news_detail
                .update(crate::overlays::news::detail::Message::SectionToggled(
                    index,
                ))
                .map(Message::NewsDetail),
        }
    }

    pub(super) fn news_message(
        &mut self,
        inner: crate::overlays::news::controller::Message,
    ) -> Task<Message> {
        self.news.update(inner, &self.shared).map(Message::News)
    }

    pub(super) fn news_detail_message(
        &mut self,
        inner: crate::overlays::news::detail::Message,
    ) -> Task<Message> {
        self.news_detail.update(inner).map(Message::NewsDetail)
    }
}

fn open_external_url(url: &str) -> Task<Message> {
    if url.is_empty() {
        return Task::none();
    }
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open '{url}': {error}");
    }

    Task::none()
}
