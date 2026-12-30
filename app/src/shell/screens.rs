// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell-level screen routing, navigation transitions, and cross-surface screen
//! reactions.

use iced::Task;

use super::*;
use crate::screens::{Navigation, SETTLE, SWAP, TransitionStage};

impl App {
    /// One screen message, answered by the screen it belongs to.
    pub(super) fn route_screen(&mut self, message: ScreenMessage) -> Task<Message> {
        match message {
            ScreenMessage::Navigate(screen) => self.navigate(screen),
            ScreenMessage::Game(inner) => self.game_message(inner),
            ScreenMessage::Launch(inner) => self.launch_screen_message(inner),
            ScreenMessage::Setup(inner) => self.wizard_message(inner),
            ScreenMessage::Wizard(inner) => self.setup_binding_message(inner),
            ScreenMessage::LaunchFlow(inner) => self.launch_flow(inner),
            ScreenMessage::OpenLaunch => self.open_launch(),
            ScreenMessage::InstancesSelecting(instances, id) => {
                self.instances_selecting(instances, id)
            }
            ScreenMessage::Instances(instances) => self.instances_landed(instances),
            ScreenMessage::QuickJoin(id, generation, view) => {
                self.quick_join_loaded(id, generation, view)
            }
            ScreenMessage::SwapRunning => self.swap_running(),
            ScreenMessage::Settled => self.settled(),
        }
    }

    /// Switches the shell to `screen`, starting its transition.
    pub(super) fn navigate(&mut self, screen: Screen) -> Task<Message> {
        self.shared.navigation.navigate(screen);

        Task::none()
    }

    /// The start hold elapsed; the outgoing screen begins its exit.
    fn swap_running(&mut self) -> Task<Message> {
        self.shared.navigation.stage = TransitionStage::Running;

        Task::none()
    }

    /// The swap's exit finished; the outgoing screen unmounts.
    fn settled(&mut self) -> Task<Message> {
        self.shared.navigation.leaving = None;
        self.shared.navigation.stage = TransitionStage::Idle;
        self.screens.leaving = None;

        Task::none()
    }

    /// Answers a screen change, whether it came through [`ScreenMessage::Navigate`],
    /// Escape, or a controller that wrote `Shared::navigation` itself.
    pub(super) fn reconcile_navigation(&mut self, before: &Navigation) -> Task<Message> {
        let from = before.current;
        let to = self.shared.navigation.current;

        if from == to {
            return Task::none();
        }

        if to != Screen::Game && self.overlays.settings.is_open() {
            self.overlays.settings.close();
        }

        self.screens.leaving = self.shared.navigation.leaving;

        let mut tasks = Vec::new();

        if from == Screen::Launch {
            if self.screens.launch_binding.cancel() {
                log::info!(
                    target: "launch",
                    "the launch screen was left; the launch was cancelled"
                );
            }
            if self.shared.dialogs.open == Some(crate::shared::Dialog::LaunchErrors) {
                self.shared.dialogs.close();
            }
            tasks.push(self.reload_instances());
        }

        if to == Screen::Game {
            self.screens.game_binding.restart_intro();
        }

        if from == Screen::Setup || to == Screen::Setup {
            if let Some(message) = self.screens.setup_binding.screen_changed(from, to)
                && matches!(
                    message,
                    crate::screens::setup::controller::Message::Abandoned
                )
            {
                tasks.push(self.push_setup_reminder());
            }
            if to == Screen::Setup {
                let data = self.screens.setup_binding.data(&self.shared);
                self.screens.setup.restart(data);
            } else {
                self.sync_setup_screen();
            }
        }

        if to != Screen::Game && self.overlays.content_open {
            tasks.push(self.content_message(crate::overlays::content::controller::Message::Close));
        }

        tasks.push(Task::perform(
            async {
                tokio::time::sleep(SETTLE).await;
            },
            |()| Message::Screens(ScreenMessage::SwapRunning),
        ));
        tasks.push(Task::perform(
            async {
                tokio::time::sleep(SETTLE + SWAP).await;
            },
            |()| Message::Screens(ScreenMessage::Settled),
        ));

        Task::batch(tasks)
    }

    /// Re-reads the listing, which is what the game screen draws.
    pub(super) fn reload_instances(&self) -> Task<Message> {
        crate::screens::game::controller::instances::Listing::reload(
            self.screens.game_binding.list.sort(),
        )
        .map(|instances| Message::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances))))
    }

    /// Re-reads the listing and makes `id` the current instance as it lands.
    pub(super) fn reload_selecting(&self, id: String) -> Task<Message> {
        crate::screens::game::controller::instances::Listing::reload(
            self.screens.game_binding.list.sort(),
        )
        .map(move |instances| {
            Message::Screens(ScreenMessage::InstancesSelecting(
                std::sync::Arc::new(instances),
                id.clone(),
            ))
        })
    }

    /// Ensures the quick-join panel matches the current instance, serving from
    /// cache when fresh or spawning an async read.
    pub(super) fn refresh_quick_join(&mut self) -> Task<Message> {
        let Some(instance) = self.screens.game_binding.list.current().cloned() else {
            self.screens.game_shell.quick_join.ensure(None);
            return Task::none();
        };

        let crate::screens::game::quick_join_data::Ensure::Load(generation) = self
            .screens
            .game_shell
            .quick_join
            .ensure(Some(&instance.id))
        else {
            return Task::none();
        };

        let id = instance.id.clone();
        Task::perform(
            async move {
                let view = crate::screens::game::quick_join_data::load(&instance).await;
                (id, generation, std::sync::Arc::new(view))
            },
            |(id, generation, view)| {
                Message::Screens(ScreenMessage::QuickJoin(id, generation, view))
            },
        )
    }

    /// Drops one instance's cached quick-join targets so the next refresh
    /// re-reads them from disk.
    pub(super) fn invalidate_quick_join(&mut self, instance_id: &str) {
        self.screens.game_shell.quick_join.invalidate(instance_id);
    }

    /// Re-projects the cached quick-join panel after a language change.
    pub(super) fn reproject_quick_join(&mut self) {
        let current = self
            .screens
            .game_binding
            .list
            .current_id()
            .map(str::to_owned);
        self.screens
            .game_shell
            .quick_join
            .reproject(current.as_deref());
    }

    /// Tells the background which instance is current, which is what decides
    /// whether the instance's own picture is the one showing.
    pub(super) fn push_background_instance(&mut self) -> Task<Message> {
        let id = self
            .screens
            .game_binding
            .list
            .current_id()
            .map(str::to_owned);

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

    /// Makes a task target's instance current, re-reading the listing when it
    /// has not landed yet.
    pub(super) fn select_task_instance(&mut self, instance_id: &str) -> Task<Message> {
        let listed = self
            .screens
            .game_binding
            .list
            .instances()
            .iter()
            .any(|instance| instance.id == instance_id);

        if listed {
            self.screens.game_binding.list.select(instance_id);
            self.screens.game_binding.list.center();

            Task::batch([self.push_background_instance(), self.refresh_quick_join()])
        } else {
            self.reload_selecting(instance_id.to_owned())
        }
    }

    pub(super) fn game_message(&mut self, inner: crate::screens::game::Message) -> Task<Message> {
        let screen = self
            .screens
            .game
            .update(inner.clone(), &mut self.shared, &mut self.overlays.dropdown)
            .map(Message::Screens);

        screen.chain(self.route_game(inner))
    }

    /// The game screen's presses: the list's own two the binding applies, the
    /// rest the shell routes.
    pub(super) fn route_game(&mut self, message: crate::screens::game::Message) -> Task<Message> {
        use crate::screens::game::Message as GameMessage;

        match &message {
            GameMessage::SortDropdown(_)
            | GameMessage::GroupDropdown(_)
            | GameMessage::FocusCleared
            | GameMessage::Ignored => return Task::none(),
            GameMessage::MoveSelection(delta) => {
                let delta = *delta;
                if self.overlays.command_palette.visible() {
                    return Task::none();
                }
                if self.screens.game_binding.list.move_selection(delta) {
                    return Task::batch([
                        self.refresh_quick_join(),
                        self.push_background_instance(),
                    ]);
                }
                return Task::none();
            }
            GameMessage::SearchChanged(query) => {
                let query = query.clone();
                self.screens.game_binding.list.set_search(&query);

                return Task::none();
            }
            GameMessage::SetGroup(group) => {
                self.screens.game_binding.list.set_group(*group);

                return Task::none();
            }
            GameMessage::SetSort(sort) => {
                self.screens.game_binding.list.set_sort(*sort);

                return self.reload_instances();
            }
            _ => {}
        }

        let selecting = matches!(&message, GameMessage::SelectInstance(_));
        let before = self
            .screens
            .game_binding
            .list
            .current_id()
            .map(str::to_owned);

        match self.screens.game_binding.update(message, &mut self.shared) {
            Some(message) => self.route_game_shell(message),
            None if selecting
                && before.as_deref() != self.screens.game_binding.list.current_id() =>
            {
                Task::batch([self.refresh_quick_join(), self.push_background_instance()])
            }
            None => Task::none(),
        }
    }

    fn route_game_shell(&mut self, message: crate::screens::game::Message) -> Task<Message> {
        use crate::screens::game::Message as GameMessage;

        match message {
            GameMessage::OpenContent(kind) => {
                let panel = match kind {
                    crate::screens::game::footer::ContentKind::Saves => {
                        crate::overlays::content::controller::Panel::Saves
                    }
                    crate::screens::game::footer::ContentKind::Mods => {
                        crate::overlays::content::controller::Panel::Mods
                    }
                    crate::screens::game::footer::ContentKind::ResourcePacks => {
                        crate::overlays::content::controller::Panel::ResourcePacks
                    }
                };
                let Some(instance) = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                else {
                    return Task::none();
                };

                self.overlays.content_open = true;

                let task = self.overlays.content.open(&instance, panel);

                Task::batch([
                    task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    Self::reset_content_scroll(panel),
                ])
            }
            GameMessage::OpenPacks => {
                let instance = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                    .unwrap_or_default();

                self.overlays.content_open = true;

                let task = self.overlays.content.open_packs(&instance);

                Task::batch([
                    task.map(|inner| Message::Overlays(OverlayMessage::Content(inner))),
                    Self::reset_content_scroll(crate::overlays::content::controller::Panel::Packs),
                ])
            }
            GameMessage::InstanceMenu { key, x, y } => {
                self.overlays.instance_menu.open_at(key, x, y);

                Task::none()
            }
            GameMessage::OpenSettings => {
                let id = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned);

                match id {
                    Some(id) => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)))
                    }
                    None => Task::none(),
                }
            }
            GameMessage::SummaryPress => {
                let Some(id) = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                else {
                    return Task::none();
                };

                if self
                    .shared
                    .sessions
                    .running
                    .iter()
                    .any(|session| session.id == id)
                {
                    self.overlays.dialogs.raise_stop_game(&mut self.shared, &id);

                    return Task::none();
                }

                if let Some(task) = self.services.centre.active_install_on(&id) {
                    return self.cancel_task(task.id);
                }

                let Some(instance) = self.screens.game_binding.list.current().cloned() else {
                    return Task::none();
                };
                if !instance.installed {
                    return self.start_install(instance);
                }

                self.launch_flow(crate::screens::launch::controller::Message::Request(id))
            }
            GameMessage::OpenFolder => {
                if let Some(id) = self.screens.game_binding.list.current_id() {
                    open_instance_folder(id);
                }

                Task::none()
            }
            GameMessage::ToggleStarred => {
                match self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                {
                    Some(id) => self.toggle_starred(&id),
                    None => Task::none(),
                }
            }
            GameMessage::NewInstance => {
                self.shared.dialogs.open = Some(crate::shared::Dialog::CreateInstance);

                Task::none()
            }
            GameMessage::QuickJoin { kind, index } => {
                let Some(instance_id) = self
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                else {
                    return Task::none();
                };

                let panel = self.screens.game_shell.quick_join.panel();
                if panel.loading {
                    return Task::none();
                }

                let Some(row) = panel.list(kind).get(index) else {
                    return Task::none();
                };
                if row.id.is_empty() {
                    return Task::none();
                }

                let target = match kind {
                    crate::screens::game::quick_join::Kind::World => {
                        ::launch::LaunchTarget::World {
                            folder: row.id.clone(),
                        }
                    }
                    crate::screens::game::quick_join::Kind::Server => {
                        ::launch::LaunchTarget::Server(::launch::ServerTarget::parse(&row.id))
                    }
                };

                self.launch_flow(
                    crate::screens::launch::controller::Message::RequestWithTarget(
                        instance_id,
                        Box::new(target),
                    ),
                )
            }
            GameMessage::VisualizerResized(bars) => {
                self.music_message(crate::services::music::Message::Resized(bars))
            }
            GameMessage::QuickJoinTab(kind) => {
                self.screens.game_shell.quick_join.select_tab(kind);

                Task::none()
            }
            other => {
                log::debug!(target: "app", "the game screen reported {other:?}; nothing routes it yet");

                Task::none()
            }
        }
    }

    fn quick_join_loaded(
        &mut self,
        id: String,
        generation: u64,
        view: std::sync::Arc<crate::screens::game::quick_join_data::QuickJoinView>,
    ) -> Task<Message> {
        let current = self
            .screens
            .game_binding
            .list
            .current_id()
            .map(str::to_owned);
        self.screens
            .game_shell
            .quick_join
            .land(&id, generation, view, current.as_deref());

        Task::none()
    }

    fn instances_selecting(
        &mut self,
        instances: std::sync::Arc<Vec<instance::Instance>>,
        id: String,
    ) -> Task<Message> {
        self.screens
            .game_binding
            .list
            .land(std::sync::Arc::unwrap_or_clone(instances));
        self.screens.game_binding.list.select(&id);
        self.screens.game_shell.quick_join.forget_all();
        let content = self.warm_content_lists();

        Task::batch([
            self.push_background_instance(),
            self.refresh_quick_join(),
            content,
        ])
    }

    fn instances_landed(
        &mut self,
        instances: std::sync::Arc<Vec<instance::Instance>>,
    ) -> Task<Message> {
        self.screens
            .game_binding
            .list
            .land(std::sync::Arc::unwrap_or_clone(instances));
        self.screens.game_shell.quick_join.forget_all();
        let content = self.warm_content_lists();

        Task::batch([
            self.push_background_instance(),
            self.refresh_quick_join(),
            content,
        ])
    }

    /// The launch flow's own messages and the shell's answers to them.
    pub(super) fn launch_flow(
        &mut self,
        inner: crate::screens::launch::controller::Message,
    ) -> Task<Message> {
        use crate::screens::launch::controller::Message as LaunchMessage;

        let centre = std::sync::Arc::clone(&self.services.centre);
        let requested = matches!(
            inner,
            LaunchMessage::Request(_) | LaunchMessage::RequestWithTarget(_, _)
        );
        let dialog = match &inner {
            LaunchMessage::Dialog(dialog) => Some(*dialog),
            _ => None,
        };
        let finished = match &inner {
            LaunchMessage::Finished {
                quit_app,
                pause_music,
            } => Some((*quit_app, *pause_music)),
            _ => None,
        };
        let task = self
            .screens
            .launch_binding
            .update(inner, &mut self.shared, &centre)
            .map(|inner| Message::Screens(ScreenMessage::LaunchFlow(inner)));

        if let Some(dialog) = dialog {
            self.overlays
                .dialogs
                .raise_launch_error(&mut self.shared, launch_error(dialog));

            return task;
        }

        if let Some((quit_app, pause_music)) = finished {
            let mut tasks = vec![task];

            if pause_music {
                tasks.push(
                    self.services
                        .music
                        .update(crate::services::music::Message::Pause, &mut self.shared)
                        .map(|inner| Message::Overlays(OverlayMessage::Music(inner))),
                );
            }

            if quit_app {
                crate::native::leave_dock();
                tasks.push(iced::exit());
            } else {
                self.shared.navigation.navigate(Screen::Game);
            }

            return Task::batch(tasks);
        }

        if requested {
            // `OpenLaunch` must run after `task` completes because the async
            // instance lookup populates `launch_binding.data().has_instance`.
            task.chain(Task::done(Message::Screens(ScreenMessage::OpenLaunch)))
        } else if self.screens.launch_binding.phase()
            == crate::screens::launch::controller::Phase::Idle
            && self.shared.navigation.current == Screen::Launch
        {
            self.shared.navigation.navigate(Screen::Game);
            task
        } else {
            task
        }
    }

    /// Opens the launch screen once its instance exists.
    fn open_launch(&mut self) -> Task<Message> {
        if self.screens.launch_binding.data().has_instance {
            self.shared.navigation.navigate(Screen::Launch);
        }

        Task::none()
    }

    /// The launch screen's one press is the cancel.
    fn launch_screen_message(&mut self, inner: crate::screens::launch::Message) -> Task<Message> {
        let task = self
            .screens
            .update(
                ScreenMessage::Launch(inner.clone()),
                &mut self.shared,
                &mut self.overlays.dropdown,
            )
            .map(Message::Screens);

        match inner {
            crate::screens::launch::Message::Cancel => {
                task.chain(self.launch_flow(crate::screens::launch::controller::Message::Cancel))
            }
        }
    }

    /// Rebuilds the wizard's projection from the controller and the config.
    pub(super) fn sync_setup_screen(&mut self) {
        let data = self.screens.setup_binding.data(&self.shared);
        self.screens.setup.set_data(data);
    }

    /// Posts the reminder for a visit that ended without finishing or skipping.
    fn push_setup_reminder(&mut self) -> Task<Message> {
        let notice = crate::screens::setup::controller::abandoned_notice(
            crate::screens::setup::request_reopen,
        );

        self.services
            .notifications
            .push(notice)
            .map(Message::Notifications)
    }

    /// Routes a wizard press to a controller message, or `None` when the screen
    /// owns it: the step machine, the beat halves and the add-account step.
    fn route_setup(
        &self,
        message: crate::screens::setup::Message,
        was_first_step: bool,
        was_last_step: bool,
    ) -> Option<crate::screens::setup::controller::Message> {
        use crate::screens::setup::Message as Wizard;
        use crate::screens::setup::controller::Message as SetupMsg;

        match message {
            Wizard::Language(code) => Some(SetupMsg::Language(code)),
            Wizard::FollowSystem(follow) => Some(SetupMsg::FollowSystem(follow)),
            Wizard::Theme(theme) => Some(SetupMsg::Theme(theme)),
            Wizard::Game(message) => Some(SetupMsg::Game(message)),
            Wizard::Jvm(message) => Some(SetupMsg::Jvm(message)),
            Wizard::AccountAdd(message) => Some(SetupMsg::Account(
                crate::screens::setup::account::Message::Component(message),
            )),
            Wizard::PickStorage(which) => Some(SetupMsg::PickStorage(which)),
            Wizard::Close => Some(SetupMsg::Skip),
            Wizard::Back if was_first_step => Some(SetupMsg::Skip),
            Wizard::Next if was_last_step => Some(SetupMsg::Finish),
            Wizard::Next => None,
            Wizard::CreateRelease => Some(SetupMsg::Create(
                crate::screens::setup::controller::Channel::Release,
            )),
            Wizard::CreateSnapshot => Some(SetupMsg::Create(
                crate::screens::setup::controller::Channel::Snapshot,
            )),
            Wizard::Back | Wizard::Beat(_) => None,
        }
    }

    fn wizard_message(&mut self, inner: crate::screens::setup::Message) -> Task<Message> {
        let shown_before = self.screens.setup.shown();
        let add_shown_before = self.screens.setup.is_add_account_shown();
        let was_first_step = self.screens.setup.is_first_step()
            && self.screens.setup.shown() == self.screens.setup.requested();
        let was_last_step = self.screens.setup.is_last_step()
            && self.screens.setup.shown() == self.screens.setup.requested();
        let task = self
            .screens
            .update(
                ScreenMessage::Setup(inner.clone()),
                &mut self.shared,
                &mut self.overlays.dropdown,
            )
            .map(Message::Screens);
        let mut tasks = vec![task];

        if add_shown_before
            && !matches!(
                self.screens.setup.requested(),
                crate::screens::setup::Step::AddAccount
            )
        {
            let close = self
                .screens
                .setup_binding
                .close_account(&self.shared)
                .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
            tasks.push(close);
        }

        let shown_after = self.screens.setup.shown();
        if shown_after != shown_before {
            match shown_after {
                crate::screens::setup::Step::JavaSettings => {
                    let task = self
                        .screens
                        .setup_binding
                        .step_shown(crate::screens::setup::Step::JavaSettings, &mut self.shared)
                        .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                crate::screens::setup::Step::AddAccount => {
                    let task = self
                        .screens
                        .setup_binding
                        .account_mounted(&self.shared)
                        .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                _ => {}
            }
        }

        if let Some(binding) = self.route_setup(inner, was_first_step, was_last_step) {
            let task = self
                .screens
                .setup_binding
                .update(binding, &mut self.shared)
                .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
            tasks.push(task);
        }

        self.sync_setup_screen();

        Task::batch(tasks)
    }

    fn setup_binding_message(
        &mut self,
        inner: crate::screens::setup::controller::Message,
    ) -> Task<Message> {
        use crate::screens::setup::controller::Message as Binding;

        let config_changed = matches!(&inner, Binding::ConfigChanged);
        let account_added = matches!(&inner, Binding::AccountAdded);
        let abandoned = matches!(&inner, Binding::Abandoned);
        let created = matches!(&inner, Binding::Created { result: Ok(_), .. });

        let task = self
            .screens
            .setup_binding
            .update(inner, &mut self.shared)
            .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
        let mut tasks = vec![task];

        if config_changed {
            tasks.push(self.config_changed());
        }
        if account_added {
            tasks.push(crate::services::accounts::added(&mut self.shared).map(Message::Accounts));
        }
        if abandoned {
            tasks.push(self.push_setup_reminder());
        }
        if created {
            tasks.push(self.reload_instances());
        }

        self.sync_setup_screen();

        Task::batch(tasks)
    }
}

pub(super) fn open_instance_folder(id: &str) {
    let path = storage::LOCATIONS.instances.get_instance_root(id);

    if let Err(error) = open::that(&path) {
        log::warn!(
            target: "app",
            "failed to open the instance folder {}: {error}",
            path.display()
        );
    }
}

fn launch_error(
    dialog: crate::screens::launch::flow::LaunchDialog,
) -> crate::overlays::dialogs::launch_errors::LaunchError {
    use crate::overlays::dialogs::launch_errors::LaunchError;
    use crate::screens::launch::flow::LaunchDialog;

    match dialog {
        LaunchDialog::NoAccount => LaunchError::NoAccount,
        LaunchDialog::NoMicrosoftAccount => LaunchError::NoMicrosoftAccount,
        LaunchDialog::AccountRefreshFailed => LaunchError::AccountRefreshFailed,
        LaunchDialog::NoSuitableJava => LaunchError::NoSuitableJava,
    }
}
