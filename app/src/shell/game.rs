use super::*;
use iced::Task;

impl Screens {
    /// Re-reads the listing, which is what the game screen draws.
    pub(crate) fn reload_instances(&self) -> Task<Message> {
        crate::screens::game::controller::instances::Listing::reload(self.game_binding.list.sort())
            .map(|instances| {
                Message::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances)))
            })
    }

    /// Re-reads the listing and makes `id` the current instance as it lands.
    pub(crate) fn reload_selecting(&self, id: String) -> Task<Message> {
        crate::screens::game::controller::instances::Listing::reload(self.game_binding.list.sort())
            .map(move |instances| {
                Message::Screens(ScreenMessage::InstancesSelecting(
                    std::sync::Arc::new(instances),
                    id.clone(),
                ))
            })
    }

    /// Reads the quick-join targets for the current instance, once per selection.
    pub(crate) fn refresh_quick_join(&mut self) -> Task<Message> {
        let id = self.game_binding.list.current_id().map(str::to_owned);

        if self.game_shell.quick_join_for == id {
            return Task::none();
        }

        self.game_shell.quick_join_for = id.clone();

        let Some(id) = id else {
            self.game_shell.quick_join = crate::screens::game::quick_join_data::QuickJoin::idle();
            return Task::none();
        };

        let Some(instance) = self.game_binding.list.current().cloned() else {
            return Task::none();
        };

        Task::perform(
            async move {
                let view = crate::usecases::quick_join::load(&instance).await;
                (id, view)
            },
            |(id, view)| {
                Message::Screens(ScreenMessage::QuickJoin(std::sync::Arc::new((id, view))))
            },
        )
    }

    /// Tells the background which instance is current, which is what decides
    /// whether the instance's own picture is the one showing.
    pub(crate) fn push_background_instance(&mut self) -> Task<Message> {
        let id = self.game_binding.list.current_id().map(str::to_owned);

        Task::perform(
            async move {
                let instance = instance::get_instance_by_id(&id?).await?;

                Some((
                    instance.id.clone(),
                    instance.config.use_as_launcher_background,
                    instance.has_background,
                    instance.config.background_darkness,
                ))
            },
            |instance| {
                Message::Background(crate::services::background::Message::Instance(instance))
            },
        )
    }

    /// The game screen's presses: the list's own two the binding applies, the
    /// rest the shell routes.
    pub(crate) fn route_game(
        &mut self,
        message: screens::game::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        use screens::game::Message as GameMessage;

        // The screen keeps its own transient state (open menus, focus) in
        // `GameScreen::update`; these have no shell route.
        match &message {
            GameMessage::SortDropdown(_)
            | GameMessage::GroupDropdown(_)
            | GameMessage::FocusCleared
            | GameMessage::Ignored => return Task::none(),
            GameMessage::MoveSelection(delta) => {
                let delta = *delta;
                if cx.overlays.palette.visible() {
                    return Task::none();
                }
                if self.game_binding.list.move_selection(delta) {
                    return Task::batch([
                        self.refresh_quick_join(),
                        self.push_background_instance(),
                    ]);
                }
                return Task::none();
            }
            GameMessage::SearchChanged(query) => {
                let query = query.clone();
                self.game_binding.list.set_search(&query);

                return Task::none();
            }
            GameMessage::SetGroup(key) => {
                let group = if key == "loader" {
                    crate::usecases::game::GroupMode::Loader
                } else {
                    crate::usecases::game::GroupMode::None
                };
                self.game_binding.list.set_group(group);

                return Task::none();
            }
            GameMessage::SetSort(key) => {
                let sort = match key.as_str() {
                    "name" => instance::SortBy::Name,
                    "version" => instance::SortBy::Version,
                    "lastplay" => instance::SortBy::LastPlayed,
                    _ => instance::SortBy::Playtime,
                };
                self.game_binding.list.set_sort(sort);

                return self.reload_instances();
            }
            _ => {}
        }

        let selecting = matches!(&message, GameMessage::SelectInstance(_));
        let before = self.game_binding.list.current_id().map(str::to_owned);

        // The list's own presses are the binding's: a card press selects, a group
        // header flips its group, and both are written to the saved view state
        // there. What comes back is the shell's to route.
        match self.game_binding.update(message, &mut *cx.shared) {
            Some(message) => self.route_game_shell(message, cx),
            None if selecting && before.as_deref() != self.game_binding.list.current_id() => {
                // The selection moved: the background and the quick-join targets
                // are the new instance's; the list itself glides to the new row
                // through the serial its controller bumped.
                Task::batch([self.refresh_quick_join(), self.push_background_instance()])
            }
            None => Task::none(),
        }
    }

    /// The game screen's presses that the binding did not take.
    pub(crate) fn route_game_shell(
        &mut self,
        message: screens::game::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        use screens::game::Message as GameMessage;

        match message {
            // The footer's tiles open the content manager on their list.
            GameMessage::OpenContent(kind) => {
                let panel = match kind {
                    screens::game::footer::ContentKind::Saves => {
                        crate::overlays::content::controller::Panel::Saves
                    }
                    screens::game::footer::ContentKind::Mods => {
                        crate::overlays::content::controller::Panel::Mods
                    }
                    screens::game::footer::ContentKind::ResourcePacks => {
                        crate::overlays::content::controller::Panel::ResourcePacks
                    }
                };
                let Some(instance) = self.game_binding.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                cx.overlays.content_open = true;

                let mut content = std::mem::take(&mut cx.overlays.content);
                let task = content.open(&mut *cx.shared, &instance, panel.key());
                cx.overlays.content = content;

                Task::batch([
                    task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll(panel.key()),
                ])
            }
            // The modpack tile: the remote list, seeded from the instance.
            GameMessage::OpenPacks => {
                let Some(instance) = self.game_binding.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                cx.overlays.content_open = true;

                let mut content = std::mem::take(&mut cx.overlays.content);
                let task = content.open_packs(&instance);
                cx.overlays.content = content;

                Task::batch([
                    task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    Overlays::reset_content_scroll("packs"),
                ])
            }
            GameMessage::InstanceMenu { key, x, y } => {
                cx.overlays.instance_menu.open_at(key, x, y);

                Task::none()
            }
            GameMessage::OpenSettings => {
                let id = self.game_binding.list.current_id().map(str::to_owned);

                match id {
                    Some(id) => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
                    }
                    None => Task::none(),
                }
            }
            // The summary's pill acts on what the current instance is: cancel its
            // install, ask before stopping its running game, install it when it is
            // not installed, and launch it only once it is.
            GameMessage::SummaryPress => {
                let Some(id) = self.game_binding.list.current_id().map(str::to_owned) else {
                    return Task::none();
                };

                if cx
                    .shared
                    .sessions
                    .running
                    .iter()
                    .any(|session| session.id == id)
                {
                    cx.overlays.dialogs.raise_stop_game(&mut *cx.shared, &id);

                    return Task::none();
                }

                if let Some(task) = cx
                    .services
                    .centre
                    .active_on(shared::task::TaskKind::GameInstall, &id)
                {
                    let mut ocx = OverlayContext {
                        shared: &mut *cx.shared,
                        screens: self,
                        services: &mut *cx.services,
                    };
                    return cx.overlays.cancel_task(task.id, &mut ocx);
                }

                let Some(instance) = self.game_binding.list.current().cloned() else {
                    return Task::none();
                };
                if !instance.installed {
                    let mut ocx = OverlayContext {
                        shared: &mut *cx.shared,
                        screens: self,
                        services: &mut *cx.services,
                    };
                    return cx.overlays.start_install(instance, &mut ocx);
                }

                Task::done(Message::Screens(ScreenMessage::LaunchFlow(
                    crate::screens::launch::controller::Message::Request(id),
                )))
            }
            // `open-instance-folder`: the instance's own root, in the file manager.
            GameMessage::OpenFolder => {
                if let Some(id) = self.game_binding.list.current_id() {
                    open_instance_folder(id);
                }

                Task::none()
            }
            // `toggle-starred`: the "starred" group is the marker.
            GameMessage::ToggleStarred => {
                match self.game_binding.list.current_id().map(str::to_owned) {
                    Some(id) => {
                        let mut ocx = OverlayContext {
                            shared: &mut *cx.shared,
                            screens: self,
                            services: &mut *cx.services,
                        };
                        cx.overlays.toggle_starred(&id, &mut ocx)
                    }
                    None => Task::none(),
                }
            }
            // The footer's "new instance": the create dialog, which the dialog
            // layer mounts.
            GameMessage::NewInstance => {
                cx.shared.dialogs.open = Some(crate::shared::Dialog::CreateInstance);

                Task::none()
            }
            // A quick-join row enters a world or a server once the game is up.
            GameMessage::QuickJoin { kind, index } => {
                let Some(instance_id) = self.game_binding.list.current_id().map(str::to_owned)
                else {
                    return Task::none();
                };

                let row = match kind {
                    screens::game::quick_join::Kind::World => cx.shared.game.worlds.get(index),
                    screens::game::quick_join::Kind::Server => cx.shared.game.servers.get(index),
                };

                let Some(row) = row else {
                    return Task::none();
                };

                let target = match kind {
                    screens::game::quick_join::Kind::World => ::launch::LaunchTarget::World {
                        folder: row.name.clone(),
                    },
                    screens::game::quick_join::Kind::Server => ::launch::LaunchTarget::Server(
                        ::launch::ServerTarget::parse(&row.description),
                    ),
                };

                Task::perform(
                    async move { (instance_id, target) },
                    |(instance_id, target)| {
                        Message::Screens(ScreenMessage::LaunchFlow(
                            crate::screens::launch::controller::Message::RequestWithTarget(
                                instance_id,
                                Box::new(target),
                            ),
                        ))
                    },
                )
            }
            // The footer's visualiser: the width it has, which is how many bars
            // the music binding samples.
            GameMessage::VisualizerResized(bars) => Task::done(Message::Overlays(
                OverlayMessage::Music(crate::services::music::Message::Resized(bars)),
            )),
            GameMessage::QuickJoinTab(kind) => {
                self.game_shell.quick_join.mode = kind;

                Task::none()
            }
            other => {
                log::debug!(target: "app", "the game screen reported {other:?}; nothing routes it yet");

                Task::none()
            }
        }
    }

    pub(crate) fn quick_join_loaded(
        &mut self,
        read: std::sync::Arc<(String, crate::usecases::quick_join::QuickJoinView)>,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        let (id, view) = read.as_ref();
        if self.game_binding.list.current_id() != Some(id.as_str()) {
            return Task::none();
        }

        self.game_shell.quick_join = crate::screens::game::quick_join_data::QuickJoin::project(
            view,
            cx.shared.i18n,
            chrono::Local::now(),
        );
        self.game_shell.quick_join_for = Some(id.clone());

        Task::none()
    }

    pub(crate) fn instances_selecting(
        &mut self,
        instances: std::sync::Arc<Vec<instance::Instance>>,
        id: String,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        self.game_binding
            .list
            .land(std::sync::Arc::unwrap_or_clone(instances));
        self.game_binding.list.select(&id);
        let content = {
            let mut ocx = OverlayContext {
                shared: &mut *cx.shared,
                screens: self,
                services: &mut *cx.services,
            };
            cx.overlays.warm_content_lists(&mut ocx)
        };

        Task::batch([
            self.push_background_instance(),
            self.refresh_quick_join(),
            content,
        ])
    }

    pub(crate) fn instances_landed(
        &mut self,
        instances: std::sync::Arc<Vec<instance::Instance>>,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        self.game_binding
            .list
            .land(std::sync::Arc::unwrap_or_clone(instances));
        let content = {
            let mut ocx = OverlayContext {
                shared: &mut *cx.shared,
                screens: self,
                services: &mut *cx.services,
            };
            cx.overlays.warm_content_lists(&mut ocx)
        };

        Task::batch([
            self.push_background_instance(),
            self.refresh_quick_join(),
            content,
        ])
    }

    pub(crate) fn game_message(
        &mut self,
        inner: screens::game::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        let screen = self
            .game
            .update(inner.clone(), cx.shared, &mut cx.overlays.dropdown)
            .map(Message::Screens);

        screen.chain(self.route_game(inner, cx))
    }
}

pub(crate) fn open_instance_folder(id: &str) {
    let path = storage::LOCATIONS.instances.get_instance_root(id);

    if let Err(error) = open::that(&path) {
        log::warn!(
            target: "app",
            "failed to open the instance folder {}: {error}",
            path.display()
        );
    }
}

impl Overlays {
    /// The presses the instance-settings drawer reports for the shell to carry
    /// out: the picks, the folders and the delete prompt.
    pub(crate) fn instance_settings_request(
        &mut self,
        request: crate::overlays::instance_settings::controller::Request,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::overlays::instance_settings::controller::Request;

        match request {
            Request::RefreshGameView => {
                let sort = cx.screens.game_binding.list.sort();
                crate::screens::game::controller::instances::Listing::reload(sort).map(
                    |instances| {
                        Message::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances)))
                    },
                )
            }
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
            // `pick-background`: the panel, then the copy into the instance, then a
            // fresh read so the card and the window background show the picture.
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
            // "Repair install" needs the install producer, which is not ported yet:
            // logged rather than half-done, so the lock is never dropped without
            // the reinstall behind it.
            Request::Repair { instance_id } => {
                log::warn!(
                    target: "app",
                    "repairing '{instance_id}' needs the install producer, which is not wired yet"
                );

                Task::none()
            }
            // `open-delete-for`: the instance is read again on the runtime, then
            // the confirm prompt is raised over it.
            Request::Delete { instance_id } => Task::perform(
                async move { instance::get_instance_by_id(&instance_id).await },
                |instance| {
                    Message::Overlays(OverlayMessage::OpenDeleteInstance(instance.map(Box::new)))
                },
            ),
        }
    }

    pub(crate) fn instance_settings_message(
        &mut self,
        inner: crate::overlays::instance_settings::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        if let crate::overlays::instance_settings::controller::Message::Request(request) = inner {
            return self.instance_settings_request(request, cx);
        }

        self.instance_settings
            .update(inner, &mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
    }

    pub(crate) fn reopen_instance_settings(
        &mut self,
        id: String,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
    }
}
