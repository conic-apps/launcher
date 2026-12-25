use super::*;
use iced::Task;
impl App {
    /// The title bar's window controls and actions.
    pub(crate) fn title_bar_message(&mut self, inner: title_bar::Message) -> Task<Message> {
        use title_bar::Message as Bar;

        match inner {
            Bar::Minimize => iced::window::latest().and_then(|id| iced::window::minimize(id, true)),
            Bar::ToggleMaximize => iced::window::latest().and_then(iced::window::toggle_maximize),
            Bar::Close => iced::window::latest().and_then(iced::window::close),
            Bar::OpenSettings => {
                if self.overlays.settings.is_open() {
                    self.overlays.settings.close();
                } else {
                    if self.shared.navigation.current != Screen::Game {
                        self.shared.navigation.navigate(Screen::Game);
                    }
                    self.overlays.settings.open_settings();
                }

                Task::none()
            }
            Bar::OpenHome => Task::done(Message::Screens(ScreenMessage::Navigate(Screen::Game))),
            Bar::OpenSearch => Task::done(Message::Overlays(OverlayMessage::Palette(
                crate::overlays::command_palette::controller::Message::Open,
            ))),
            Bar::OpenNotifications => {
                if !self.services.notifications.visible() {
                    crate::services::tasks::expire_previews(&mut self.shared);
                }
                self.services.notifications.toggle();

                Task::none()
            }
            Bar::OpenAccount => {
                if self.overlays.account_panels.add_open {
                    {
                        let mut cx = OverlayContext {
                            shared: &mut self.shared,
                            screens: &mut self.screens,
                            services: &mut self.services,
                        };
                        self.overlays.close_account_add(&mut cx);
                    }

                    Task::none()
                } else if self.overlays.account_panels.summary_open {
                    self.overlays.account_panels.summary_open = false;

                    Task::none()
                } else if self.shared.accounts.has_account() {
                    self.overlays.account_panels.summary_open = true;
                    self.overlays.account_panels.details_open = false;

                    if let Some(key) = self.overlays.account_panels.pending_selection.take() {
                        crate::services::accounts::select(&mut self.shared, &key)
                            .map(Message::Accounts)
                    } else {
                        crate::services::accounts::load(&mut self.shared).map(Message::Accounts)
                    }
                } else {
                    {
                        let mut cx = OverlayContext {
                            shared: &mut self.shared,
                            screens: &mut self.screens,
                            services: &mut self.services,
                        };
                        self.overlays.open_account_add(&mut cx)
                    }
                }
            }
            Bar::OpenNews => {
                if self.overlays.news.visible() || self.overlays.news_detail_visible {
                    self.overlays.news_detail_visible = false;

                    Task::done(Message::Overlays(OverlayMessage::News(
                        crate::overlays::news::controller::Message::Closed,
                    )))
                } else {
                    let height = (self.shared.window_size.height
                        - crate::window::title_bar::HEIGHT)
                        .max(0.0);
                    let mut news = std::mem::take(&mut self.overlays.news);
                    let opened = news.update(
                        crate::overlays::news::controller::Message::Opened,
                        &self.shared,
                    );
                    let resized = news.update(
                        crate::overlays::news::controller::Message::Resized(height),
                        &self.shared,
                    );
                    self.overlays.news = news;

                    let reset = iced::widget::operation::scroll_to(
                        iced::widget::Id::new(crate::overlays::news::news_panel::SCROLL_ID),
                        iced::widget::scrollable::AbsoluteOffset {
                            x: None,
                            y: Some(0.0),
                        },
                    );

                    Task::batch([
                        opened.map(|inner| Message::Overlays(OverlayMessage::News(inner))),
                        resized.map(|inner| Message::Overlays(OverlayMessage::News(inner))),
                        reset,
                    ])
                }
            }
            Bar::ToggleMusic => Task::done(Message::Overlays(OverlayMessage::Music(
                crate::services::music::Message::TogglePanel,
            ))),
            Bar::OpenMultiplayer => Task::done(Message::Overlays(OverlayMessage::Multiplayer(
                crate::overlays::multiplayer::controller::Message::Open,
            ))),
            other => self.services.title_bar.update(other, &mut self.shared),
        }
    }

    /// The title-bar properties, from what the shell knows.
    pub(crate) fn title_bar_data(&self) -> title_bar::TitleBarData {
        let account = self.shared.accounts.current.as_ref();

        title_bar::TitleBarData {
            settings_open: self.overlays.settings.is_open(),
            command_palette_open: self.overlays.palette.visible(),
            multiplayer_open: self.overlays.multiplayer.visible(),
            news_open: self.overlays.news.visible() || self.overlays.news_detail_visible,
            notifications_open: self.services.notifications.visible(),
            account_summary_open: self.overlays.account_panels.summary_open,
            account_add_open: self.overlays.account_panels.add_open,
            account_name: account
                .map(|account| account.name.clone())
                .unwrap_or_default(),
            account_skin: self.shared.accounts.chip_head(),
            unlogged: account.is_none(),
            account_status: match self.shared.accounts.refresh {
                crate::services::accounts::RefreshState::Idle => title_bar::AccountStatus::Idle,
                crate::services::accounts::RefreshState::Refreshing => {
                    title_bar::AccountStatus::Refreshing
                }
                crate::services::accounts::RefreshState::Failed => title_bar::AccountStatus::Failed,
                crate::services::accounts::RefreshState::NeedsLogin => {
                    title_bar::AccountStatus::NeedsLogin
                }
            },
            music_enabled: self.shared.config.music.enabled,
            // The search placeholder and the hotkey, which is set per platform.
            search_placeholder: crate::i18n::app::app::action_in(self.shared.i18n).to_string(),
            search_hotkey: if cfg!(target_os = "macos") {
                "⌘/".to_owned()
            } else {
                "Ctrl+/".to_owned()
            },
        }
    }
}
