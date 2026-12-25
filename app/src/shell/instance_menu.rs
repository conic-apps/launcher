use super::game::open_instance_folder;
use super::*;
use iced::Task;

impl Overlays {
    /// The instance list's context menu.
    ///
    /// Every row is a press the game screen already names — the summary's pill,
    /// the drawer, the star, the folder, the repair and the delete dialog — so this
    /// is a translation, not new behaviour.
    /// Closes the menu over the 200ms its reveal takes to shrink back.
    pub(crate) fn close_instance_menu(&mut self, _cx: &mut OverlayContext<'_>) -> Task<Message> {
        self.instance_menu.begin_close();

        Task::perform(
            async {
                std::thread::sleep(std::time::Duration::from_millis(220));
            },
            |()| Message::Overlays(OverlayMessage::InstanceMenuSettled),
        )
    }

    pub(crate) fn instance_menu_message(
        &mut self,
        message: iced_ui_instance_menu::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use iced_ui_instance_menu::Message as Menu;

        // Every item acts on the card the menu was raised over: a right-click
        // does not select it, so the current instance is only the fallback.
        let key = self
            .instance_menu
            .key
            .clone()
            .or_else(|| cx.screens.game_binding.list.current_id().map(str::to_owned));

        match message {
            Menu::Close => self.close_instance_menu(cx),
            Menu::Primary => {
                let task = match key {
                    Some(key) => self.menu_primary(&key, cx),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(cx), task])
            }
            // `Instance settings` is the one item that switches the selection: the
            // drawer edits the game screen's current instance.
            Menu::InstanceSettings => {
                let task = match key {
                    Some(key) => {
                        cx.screens.game_binding.list.select(&key);

                        Task::batch([
                            cx.screens.refresh_quick_join(),
                            cx.screens.push_background_instance(),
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

                Task::batch([self.close_instance_menu(cx), task])
            }
            Menu::ToggleStarred => {
                let task = match key {
                    Some(key) => self.toggle_starred(&key, cx),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(cx), task])
            }
            Menu::OpenFolder => {
                if let Some(key) = &key {
                    open_instance_folder(key);
                }

                self.close_instance_menu(cx)
            }
            Menu::RepairInstall => {
                log::debug!(target: "app", "the menu asked to repair the install");

                self.close_instance_menu(cx)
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

                Task::batch([self.close_instance_menu(cx), task])
            }
        }
    }

    /// The instance menu's first row, which follows the state the menu named:
    /// stop asks first, download and launch are the same flow, and cancel drops a
    /// running task.
    pub(crate) fn menu_primary(&mut self, key: &str, cx: &mut OverlayContext<'_>) -> Task<Message> {
        let Some(instance) = cx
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

        if cx
            .shared
            .sessions
            .running
            .iter()
            .any(|s| s.id == instance.id)
        {
            self.dialogs.raise_stop_game(&mut *cx.shared, &instance.id);

            return Task::none();
        }

        if let Some(task) = cx
            .services
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &instance.id)
        {
            return self.cancel_task(task.id, cx);
        }

        if !instance.installed {
            return self.start_install(instance, cx);
        }

        Task::done(Message::Screens(ScreenMessage::LaunchFlow(
            crate::screens::launch::controller::Message::Request(instance.id),
        )))
    }

    /// `toggle-starred` on one instance: the "starred" group is the marker, so
    /// the write is the group list and the listing is re-read after it.
    pub(crate) fn toggle_starred(
        &mut self,
        key: &str,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let Some(instance) = cx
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
        let sort = cx.screens.game_binding.list.sort();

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

    pub(crate) fn instance_menu_settled(&mut self, _cx: &mut OverlayContext<'_>) -> Task<Message> {
        self.instance_menu.settled();

        Task::none()
    }
}
