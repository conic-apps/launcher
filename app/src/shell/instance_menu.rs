use super::game::open_instance_folder;
use super::*;
use iced::Task;

#[derive(Default)]
pub(super) struct InstanceMenu {
    pub(super) open: bool,
    pub(super) closing: bool,
    pub(super) anchor: (f32, f32),
    pub(super) key: Option<String>,
}

impl InstanceMenu {
    pub(super) fn open_at(&mut self, key: String, x: f32, y: f32) {
        self.open = true;
        self.closing = false;
        self.key = Some(key);
        self.anchor = (x, y);
    }

    pub(super) fn begin_close(&mut self) {
        self.open = false;
        self.closing = true;
    }

    pub(super) fn settled(&mut self) {
        self.closing = false;
    }
}

impl App {
    /// The instance list's context menu.
    ///
    /// Every row is a press the game screen already names — the summary's pill,
    /// the drawer, the star, the folder, the repair and the delete dialog — so this
    /// is a translation, not new behaviour.
    /// Closes the menu over the 200ms its reveal takes to shrink back.
    pub(super) fn close_instance_menu(&mut self) -> Task<Message> {
        self.instance_menu.begin_close();

        Task::perform(
            async {
                std::thread::sleep(std::time::Duration::from_millis(220));
            },
            |()| Message::InstanceMenuSettled,
        )
    }

    pub(super) fn instance_menu(
        &mut self,
        message: iced_ui_instance_menu::Message,
    ) -> Task<Message> {
        use iced_ui_instance_menu::Message as Menu;

        // Every item acts on the card the menu was raised over: a right-click
        // does not select it, so the current instance is only the fallback.
        let key = self
            .instance_menu
            .key
            .clone()
            .or_else(|| self.game.list.current_id().map(str::to_owned));

        match message {
            Menu::Close => self.close_instance_menu(),
            Menu::Primary => {
                let task = match key {
                    Some(key) => self.menu_primary(&key),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
            // `Instance settings` is the one item that switches the selection: the
            // drawer edits the game screen's current instance.
            Menu::InstanceSettings => {
                let task = match key {
                    Some(key) => {
                        self.game.list.select(&key);

                        Task::batch([
                            self.refresh_quick_join(),
                            self.push_background_instance(),
                            crate::overlays::instance_settings::controller::InstanceSettings::open(
                                &key,
                            )
                            .map(Message::InstanceSettings),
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
                    open_instance_folder(key);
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
                        |instance| Message::OpenDeleteInstance(instance.map(Box::new)),
                    ),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(), task])
            }
        }
    }

    /// The instance menu's first row, which follows the state the menu named:
    /// stop asks first, download and launch are the same flow, and cancel drops a
    /// running task.
    pub(super) fn menu_primary(&mut self, key: &str) -> Task<Message> {
        let Some(instance) = self
            .game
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
            self.dialogs.raise_stop_game(&mut self.shared, &instance.id);

            return Task::none();
        }

        if let Some(task) = self
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &instance.id)
        {
            return self.cancel_task(task.id);
        }

        if !instance.installed {
            return self.start_install(instance);
        }

        Task::done(Message::LaunchFlow(
            crate::screens::launch::controller::Message::Request(instance.id),
        ))
    }

    /// `toggle-starred` on one instance: the "starred" group is the marker, so
    /// the write is the group list and the listing is re-read after it.
    pub(super) fn toggle_starred(&mut self, key: &str) -> Task<Message> {
        let Some(instance) = self
            .game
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
        let sort = self.game.list.sort();

        Task::perform(
            async move {
                if let Err(error) = instance::update_instance(config, &id).await {
                    log::error!(target: "app", "failed to update instance: {error}");
                    return Vec::new();
                }

                instance::list_instances(sort).await.unwrap_or_default()
            },
            |instances| Message::Instances(std::sync::Arc::new(instances)),
        )
    }

    pub(super) fn instance_menu_settled(&mut self) -> Task<Message> {
        self.instance_menu.settled();

        Task::none()
    }
}
