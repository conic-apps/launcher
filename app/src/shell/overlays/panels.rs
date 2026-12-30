// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell handlers for the panel, dialog, dropdown, menu, account, news,
//! settings, create-instance, crash, and multiplayer overlays.

use iced::Task;

use crate::overlays::dropdown_overlay::DropdownOwner;
use crate::screens::game::controller::view_state::{GroupMode, SortMode};
use crate::shell::{App, Message, OverlayMessage, ScreenMessage};

impl App {
    /// The account chip's menu: navigation between the account panels, choosing
    /// another current account, and the add-account overlay.
    pub(super) fn account_summary(
        &mut self,
        message: crate::overlays::account_summary::Message,
    ) -> Task<Message> {
        use crate::overlays::account_summary::Message as Menu;

        match message {
            Menu::Close => {
                self.overlays.account_panels.summary_open = false;

                Task::none()
            }
            Menu::Details => {
                self.overlays.account_panels.summary_open = false;
                self.overlays.account_panels.details_open = true;

                let task = self.overlays.account_panels.details.open(&mut self.shared);

                task.map(|inner| Message::Overlays(OverlayMessage::Details(inner)))
            }
            Menu::SelectAccount(key) => {
                self.overlays.account_panels.summary_open = false;
                self.overlays.account_panels.pending_selection = Some(key);

                Task::none()
            }
            Menu::AddAccount => self.open_account_add(),
        }
    }

    /// Opens the add-account overlay from whichever surface asked for it.
    pub(in crate::shell) fn open_account_add(&mut self) -> Task<Message> {
        self.overlays.account_panels.summary_open = false;
        self.overlays.account_panels.details_open = false;
        self.overlays.account_panels.add_open = true;
        self.overlays.account_panels.add.reset();

        crate::services::accounts::load(&mut self.shared).map(Message::Accounts)
    }

    /// Closes the add-account overlay, stopping every running flow.
    pub(in crate::shell) fn close_account_add(&mut self) {
        self.overlays.account_panels.add_open = false;
        self.overlays.account_panels.add.close();
    }

    /// The add-account overlay's presses.
    pub(super) fn account_add_ui(
        &mut self,
        message: crate::overlays::account_add::OverlayMessage,
    ) -> Task<Message> {
        match crate::overlays::account_add::controller::from_overlay(message) {
            Some(message) => self
                .overlays
                .account_panels
                .add
                .update(message, &mut self.shared)
                .map(|inner| Message::Overlays(OverlayMessage::AccountAdd(inner))),
            None => {
                self.close_account_add();

                Task::none()
            }
        }
    }

    /// The add-account flow's asynchronous replies.
    pub(super) fn account_add_flow(
        &mut self,
        message: crate::overlays::account_add::controller::Message,
    ) -> Task<Message> {
        let done = matches!(
            message,
            crate::overlays::account_add::controller::Message::Done
        );
        let task = self
            .overlays
            .account_panels
            .add
            .update(message, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::AccountAdd(inner)));

        if done {
            self.close_account_add();

            Task::batch([
                task,
                crate::services::accounts::added(&mut self.shared).map(Message::Accounts),
            ])
        } else {
            task
        }
    }

    /// The account details page.
    pub(super) fn account_details(
        &mut self,
        message: crate::overlays::account_details::Message,
    ) -> Task<Message> {
        use crate::overlays::account_details::Message as Page;

        match message {
            Page::Close => {
                self.overlays.account_panels.details_open = false;

                Task::none()
            }
            Page::Capes(
                crate::overlays::account_details::account_details_capes::Message::SelectCape(index),
            ) => {
                let task = self
                    .overlays
                    .account_panels
                    .details
                    .select_cape(&mut self.shared, index);

                task.map(|inner| Message::Overlays(OverlayMessage::Details(inner)))
            }
            Page::Danger(
                crate::overlays::account_details::account_details_danger::Message::Delete,
            ) => {
                self.overlays.account_panels.details_open = false;

                self.overlays
                    .account_panels
                    .details
                    .open_delete(&mut self.shared, &mut self.overlays.dialogs);

                Task::none()
            }
            Page::Empty(
                crate::overlays::account_details::account_details_empty::Message::AddAccount,
            ) => self.open_account_add(),
            Page::Graph(never) => match never {},
            Page::Activity(never) => match never {},
        }
    }

    pub(super) fn details_message(
        &mut self,
        inner: crate::overlays::account_details::controller::Message,
    ) -> Task<Message> {
        let task = self
            .overlays
            .account_panels
            .details
            .update(inner, &mut self.shared);

        task.map(|inner| Message::Overlays(OverlayMessage::Details(inner)))
    }

    /// The app-root dropdown list's press: a chosen key goes back to the field
    /// that opened it through the owner id, and an outside press closes it.
    pub(super) fn dropdown_overlay_message(
        &mut self,
        message: crate::overlays::dropdown_overlay::Message,
    ) -> Task<Message> {
        use crate::overlays::dropdown_overlay::Message as Overlay;

        match message {
            Overlay::Chosen(key) => {
                let owner = self.overlays.dropdown.owner.clone();
                self.overlays.dropdown.close();

                match owner {
                    DropdownOwner::Language => self.settings_message(
                        crate::overlays::settings::controller::Message::Drawer(
                            crate::overlays::settings::Message::General(
                                crate::overlays::settings::general::Message::Language(key),
                            ),
                        ),
                    ),
                    DropdownOwner::InstanceSort => self.game_message(
                        crate::screens::game::Message::SetSort(SortMode::from_key(&key)),
                    ),
                    DropdownOwner::InstanceGroup => self.game_message(
                        crate::screens::game::Message::SetGroup(GroupMode::from_key(&key)),
                    ),
                    DropdownOwner::Other(other) => {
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

    /// Closes the instance context menu over the 200ms its reveal takes to shrink back.
    fn close_instance_menu(&mut self) -> Task<Message> {
        self.overlays.instance_menu.begin_close();

        Task::perform(
            async {
                tokio::time::sleep(std::time::Duration::from_millis(220)).await;
            },
            |()| Message::Overlays(OverlayMessage::InstanceMenuSettled),
        )
    }

    pub(super) fn instance_menu_message(
        &mut self,
        message: crate::overlays::instance_menu::Message,
    ) -> Task<Message> {
        use crate::overlays::instance_menu::Message as Menu;

        let key = self.overlays.instance_menu.key.clone().or_else(|| {
            self.screens
                .game_binding
                .list
                .current_id()
                .map(str::to_owned)
        });

        match message {
            Menu::Close => self.close_instance_menu(),
            Menu::Primary => {
                let task = match key {
                    Some(key) => self.menu_primary(&key),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            Menu::InstanceSettings => {
                let task = match key {
                    Some(key) => {
                        self.screens.game_binding.list.select(&key);

                        Task::batch([
                            self.refresh_quick_join(),
                            self.push_background_instance(),
                            crate::overlays::instance_settings::controller::InstanceSettings::open(
                                &key,
                            )
                            .map(|inner| {
                                Message::Overlays(OverlayMessage::InstanceSettings(inner))
                            }),
                        ])
                    }
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            Menu::ToggleStarred => {
                let task = match key {
                    Some(key) => self.toggle_starred(&key),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            Menu::OpenFolder => {
                if let Some(key) = &key {
                    crate::shell::screens::open_instance_folder(key);
                }

                self.close_instance_menu()
            }
            Menu::RepairInstall => {
                log::debug!(target: "app", "the menu asked to repair the install");

                self.close_instance_menu()
            }
            Menu::DeleteInstance => {
                let task = match key {
                    Some(id) => Task::perform(
                        async move { instance::get_instance_by_id(&id).await },
                        |instance| {
                            Message::Overlays(OverlayMessage::OpenDeleteInstance(
                                instance.map(Box::new),
                            ))
                        },
                    ),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
        }
    }

    fn menu_primary(&mut self, key: &str) -> Task<Message> {
        let Some(instance) = self
            .screens
            .game_binding
            .list
            .instances()
            .iter()
            .find(|instance| instance.id == key)
            .cloned()
        else {
            return Task::none();
        };

        if self
            .shared
            .sessions
            .running
            .iter()
            .any(|s| s.id == instance.id)
        {
            self.overlays
                .dialogs
                .raise_stop_game(&mut self.shared, &instance.id);

            return Task::none();
        }

        if let Some(task) = self.services.centre.active_install_on(&instance.id) {
            return self.cancel_task(task.id);
        }

        if !instance.installed {
            return self.start_install(instance);
        }

        self.launch_flow(crate::screens::launch::controller::Message::Request(
            instance.id,
        ))
    }

    pub(in crate::shell) fn toggle_starred(&mut self, key: &str) -> Task<Message> {
        let Some(instance) = self
            .screens
            .game_binding
            .list
            .instances()
            .iter()
            .find(|instance| instance.id == key)
            .cloned()
        else {
            return Task::none();
        };

        let mut config = instance.config.clone();
        let mut groups = config.group.clone().unwrap_or_default();
        if instance.is_starred() {
            groups.retain(|group| group != "starred");
        } else {
            groups.push("starred".to_owned());
        }
        config.group = Some(groups);
        let id = instance.id;
        let sort = self.screens.game_binding.list.sort();

        Task::perform(
            async move {
                if let Err(error) = instance::update_instance(config, &id).await {
                    log::error!(target: "app", "failed to update instance: {error}");
                    return Vec::new();
                }

                instance::list_instances(sort).await.unwrap_or_default()
            },
            |instances| Message::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances))),
        )
    }

    pub(super) fn instance_menu_settled(&mut self) -> Task<Message> {
        self.overlays.instance_menu.settled();

        Task::none()
    }

    pub(super) fn settings_message(
        &mut self,
        inner: crate::overlays::settings::controller::Message,
    ) -> Task<Message> {
        let config_changed = matches!(
            inner,
            crate::overlays::settings::controller::Message::ConfigChanged
        );
        let task = self
            .overlays
            .settings
            .update(inner, &mut self.shared, &mut self.overlays.dropdown)
            .map(|inner| Message::Overlays(OverlayMessage::Settings(inner)));

        if config_changed {
            self.services.music.config_changed(&mut self.shared);
            let background = self
                .services
                .background
                .update(
                    crate::services::background::Message::SettingsChanged,
                    &mut self.shared,
                )
                .map(Message::Background);

            Task::batch([task, background])
        } else {
            task
        }
    }

    fn open_news_card(&mut self, id: &str) -> Task<Message> {
        let Some(entry) = self.overlays.news.changelog(id).cloned() else {
            if let Some(item) = self.overlays.news.news_item(id) {
                crate::support::process::open_url(&item.read_more);
            }
            return Task::none();
        };

        self.overlays.news_detail_visible = true;
        let open = self
            .overlays
            .news_detail
            .update(crate::overlays::news::detail::Message::open(&entry))
            .map(|inner| Message::Overlays(OverlayMessage::NewsDetail(inner)));
        let reset = iced::widget::operation::scroll_to(
            iced::widget::Id::new("news-detail"),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        );

        Task::batch([open, reset])
    }

    pub(super) fn news_overlay_message(
        &mut self,
        news: crate::overlays::news::Message,
    ) -> Task<Message> {
        use crate::overlays::news::Message as NewsUi;

        match news {
            NewsUi::Close => {
                self.overlays.news_detail_visible = false;

                self.news_message(crate::overlays::news::controller::Message::Closed)
            }
            NewsUi::Query(query) => self.news_message(
                crate::overlays::news::controller::Message::InputQuery(query),
            ),
            NewsUi::Search => self.news_message(crate::overlays::news::controller::Message::Search),
            NewsUi::ListScrolled {
                raw_offset,
                offset,
                viewport,
                content,
            } => self.news_message(crate::overlays::news::controller::Message::Scrolled {
                raw_offset,
                offset,
                viewport,
                content,
            }),
            NewsUi::ScrollToTop => {
                let target = self.overlays.news.toggle_scroll_back();
                iced::widget::operation::scroll_to_animated(
                    iced::widget::Id::new(crate::overlays::news::news_panel::SCROLL_ID),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(target),
                    },
                )
            }
            NewsUi::ChipClicked { row, value } => {
                self.news_message(crate::overlays::news::controller::chip_filter(row, &value))
            }
            NewsUi::CardClicked(id) => self.open_news_card(&id),
            NewsUi::CloseDetail => {
                self.overlays.news_detail_visible = false;

                Task::none()
            }
            NewsUi::DetailScrolled(viewport) => self
                .overlays
                .news_detail
                .update(crate::overlays::news::detail::Message::Scrolled(viewport))
                .map(|inner| Message::Overlays(OverlayMessage::NewsDetail(inner))),
            NewsUi::DetailLink(url) => {
                self.news_detail_message(crate::overlays::news::detail::Message::Link(url))
            }
            NewsUi::DetailSection(index) => self
                .overlays
                .news_detail
                .update(crate::overlays::news::detail::Message::SectionToggled(
                    index,
                ))
                .map(|inner| Message::Overlays(OverlayMessage::NewsDetail(inner))),
        }
    }

    pub(super) fn news_message(
        &mut self,
        inner: crate::overlays::news::controller::Message,
    ) -> Task<Message> {
        self.overlays
            .news
            .update(inner)
            .map(|inner| Message::Overlays(OverlayMessage::News(inner)))
    }

    pub(super) fn news_detail_message(
        &mut self,
        inner: crate::overlays::news::detail::Message,
    ) -> Task<Message> {
        self.overlays
            .news_detail
            .update(inner)
            .map(|inner| Message::Overlays(OverlayMessage::NewsDetail(inner)))
    }

    fn instance_settings_request(
        &mut self,
        request: crate::overlays::instance_settings::controller::Request,
    ) -> Task<Message> {
        use crate::overlays::instance_settings::controller::Request;

        match request {
            Request::RefreshGameView => self.reload_instances(),
            Request::OpenGameLogFolder { path } => {
                if let Err(error) = open::that(&path) {
                    log::warn!(
                        target: "app",
                        "failed to open the game logs at {}: {error}",
                        path.display()
                    );
                }

                Task::none()
            }
            Request::PickBackground { instance_id, label } => Task::perform(
                async move {
                    const IMAGE_EXTENSIONS: [&str; 9] = [
                        "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg", "ico",
                    ];

                    let file = rfd::AsyncFileDialog::new()
                        .add_filter(label, &IMAGE_EXTENSIONS)
                        .pick_file()
                        .await?;

                    if let Err(error) =
                        instance::add_background_image(file.path(), &instance_id).await
                    {
                        log::error!(
                            target: "app",
                            "failed to set the background of '{instance_id}': {error}"
                        );
                    }

                    Some(instance_id)
                },
                |picked| match picked {
                    Some(id) => Message::Overlays(OverlayMessage::ReopenInstanceSettings(id)),
                    None => Message::Overlays(OverlayMessage::InstanceSettings(
                        crate::overlays::instance_settings::controller::Message::Closed,
                    )),
                },
            ),
            Request::Repair { instance_id } => {
                log::warn!(
                    target: "app",
                    "repairing '{instance_id}' needs the install producer, which is not wired yet"
                );

                Task::none()
            }
            Request::Delete { instance_id } => Task::perform(
                async move { instance::get_instance_by_id(&instance_id).await },
                |instance| {
                    Message::Overlays(OverlayMessage::OpenDeleteInstance(instance.map(Box::new)))
                },
            ),
        }
    }

    pub(super) fn instance_settings_message(
        &mut self,
        inner: crate::overlays::instance_settings::controller::Message,
    ) -> Task<Message> {
        if let crate::overlays::instance_settings::controller::Message::Request(request) = inner {
            return self.instance_settings_request(request);
        }

        self.overlays
            .instance_settings
            .update(inner, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
    }

    pub(super) fn reopen_instance_settings(&mut self, id: String) -> Task<Message> {
        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
    }

    pub(super) fn crash_message(
        &mut self,
        inner: crate::overlays::crash::controller::Message,
    ) -> Task<Message> {
        self.overlays
            .crash
            .update(inner)
            .map(|inner| Message::Overlays(OverlayMessage::Crash(inner)))
    }

    pub(super) fn dialogs_message(
        &mut self,
        inner: crate::overlays::dialogs::controller::Message,
    ) -> Task<Message> {
        let deleted = matches!(
            &inner,
            crate::overlays::dialogs::controller::Message::InstanceDeleted(Ok(()))
        );
        let stop_task = match &inner {
            crate::overlays::dialogs::controller::Message::StopTask(id) => Some(*id),
            _ => None,
        };
        let save_deleted = matches!(
            &inner,
            crate::overlays::dialogs::controller::Message::SaveDeleted(Ok(()))
        );
        let task = self
            .overlays
            .dialogs
            .update(inner, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)));
        if let Some(id) = stop_task {
            self.services.centre.cancel_now(id);
        }

        let mut follow = Vec::new();
        if deleted {
            follow.push(self.reload_instances());
        }
        if save_deleted {
            let instance = self.overlays.content.current_instance().to_owned();
            let refresh = self
                .overlays
                .content
                .refresh(&instance, crate::overlays::content::controller::Grid::Saves);
            follow.push(refresh.map(|inner| Message::Overlays(OverlayMessage::Content(inner))));
            self.invalidate_quick_join(&instance);
            follow.push(self.refresh_quick_join());
        }

        if follow.is_empty() {
            task
        } else {
            follow.push(task);
            Task::batch(follow)
        }
    }

    pub(super) fn dialog_confirm(&mut self) -> Task<Message> {
        if self.overlays.content.incompatible_confirm_open() {
            return self.content_message(
                crate::overlays::content::controller::Message::ConfirmIncompatible,
            );
        }

        self.overlays
            .dialogs
            .confirm_current(&mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(super) fn dialog_shortcut(&mut self, index: usize) -> Task<Message> {
        if self.overlays.content.incompatible_confirm_open() {
            return match index {
                1 => self.content_message(
                    crate::overlays::content::controller::Message::ConfirmIncompatible,
                ),
                2 => self.content_message(
                    crate::overlays::content::controller::Message::CancelIncompatible,
                ),
                _ => Task::none(),
            };
        }

        self.overlays
            .dialogs
            .shortcut(index, &mut self.shared)
            .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(super) fn dialog_leave_settled(&mut self, generation: u64) -> Task<Message> {
        self.overlays.dialogs.settle_leave(generation);

        Task::none()
    }

    pub(super) fn open_delete_instance(
        &mut self,
        instance: Option<Box<instance::Instance>>,
    ) -> Task<Message> {
        match instance {
            Some(instance) => self
                .overlays
                .dialogs
                .open_delete_instance(&mut self.shared, &instance)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner))),
            None => Task::none(),
        }
    }

    pub(super) fn create_instance_message(
        &mut self,
        inner: crate::overlays::create_instance::controller::Message,
    ) -> Task<Message> {
        use crate::overlays::create_instance::controller::Message as Create;

        match inner {
            Create::Created(ref id) => {
                let written = id.clone();
                if self.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    self.shared.dialogs.close();
                }
                let task = self
                    .overlays
                    .create_instance
                    .update(inner, &mut self.shared);

                Task::batch([
                    task.map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner))),
                    match written {
                        Some(id) => self.reload_selecting(id),
                        None => self.reload_instances(),
                    },
                ])
            }
            Create::Close => {
                if self.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    self.shared.dialogs.close();
                }

                self.overlays
                    .create_instance
                    .update(inner, &mut self.shared)
                    .map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner)))
            }
            inner => self
                .overlays
                .create_instance
                .update(inner, &mut self.shared)
                .map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner))),
        }
    }

    pub(super) fn multiplayer_message(
        &mut self,
        inner: crate::overlays::multiplayer::controller::Message,
    ) -> Task<Message> {
        let task = self
            .overlays
            .multiplayer
            .update(inner, &mut self.shared, &self.services.centre);

        task.map(|inner| Message::Overlays(OverlayMessage::Multiplayer(inner)))
    }
}
