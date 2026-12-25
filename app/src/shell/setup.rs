use super::*;

use crate::screens::setup::account as setup_account;
use iced::Task;

impl Screens {
    /// Rebuilds the wizard's projection from the controller and the config.
    pub(crate) fn sync_setup_screen(&mut self, shared: &Shared) {
        let data = self.setup_binding.data(shared);
        self.setup.set_data(data);
    }

    /// Posts the reminder for a visit that ended without finishing or skipping.
    pub(crate) fn push_setup_reminder(&mut self, services: &mut Services) -> Task<Message> {
        let notice = crate::screens::setup::controller::abandoned_notice(
            crate::screens::setup::request_reopen,
        );

        services
            .notifications
            .push(notice)
            .map(Message::Notifications)
    }

    /// The wizard's press, as its binding names it.
    ///
    /// `None` for the ones the screen owns: the step machine, the two halves of
    /// the beat, and the add-account step, which is its own flow.
    pub(crate) fn route_setup(
        &self,
        message: screens::setup::Message,
        was_first_step: bool,
        was_last_step: bool,
    ) -> Option<crate::screens::setup::controller::Message> {
        use screens::setup::Message as Wizard;

        match message {
            Wizard::Language(code) => {
                Some(crate::screens::setup::controller::Message::Language(code))
            }
            Wizard::FollowSystem(follow) => Some(
                crate::screens::setup::controller::Message::FollowSystem(follow),
            ),
            Wizard::Theme(theme) => Some(crate::screens::setup::controller::Message::Theme(theme)),
            Wizard::Game(message) => {
                Some(crate::screens::setup::controller::Message::Game(message))
            }
            Wizard::Jvm(message) => Some(crate::screens::setup::controller::Message::Jvm(message)),
            Wizard::AccountAdd(message) => {
                Some(crate::screens::setup::controller::Message::Account(
                    setup_account::Message::Component(message),
                ))
            }
            Wizard::PickStorage(which) => Some(
                crate::screens::setup::controller::Message::PickStorage(which),
            ),
            Wizard::Close => Some(crate::screens::setup::controller::Message::Skip),
            // Back on the first step leaves the wizard, the same as its close
            // button.
            Wizard::Back if was_first_step => {
                Some(crate::screens::setup::controller::Message::Skip)
            }
            // The last step's forward button is the only one that finishes; an
            // intermediate one is the screen's own step swap.
            Wizard::Next if was_last_step => {
                Some(crate::screens::setup::controller::Message::Finish)
            }
            Wizard::Next => None,
            Wizard::CreateRelease => Some(crate::screens::setup::controller::Message::Create(
                crate::screens::setup::controller::Channel::Release,
            )),
            Wizard::CreateSnapshot => Some(crate::screens::setup::controller::Message::Create(
                crate::screens::setup::controller::Channel::Snapshot,
            )),
            Wizard::Back | Wizard::Beat(_) => None,
        }
    }

    pub(crate) fn wizard_message(
        &mut self,
        inner: screens::setup::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        let shown_before = self.setup.shown();
        let add_shown_before = self.setup.is_add_account_shown();
        // `Next` moves the screen's requested step, so the last-step test has
        // to be read before that update: moving *onto* the last step is not the
        // same press as pressing forward on it. A second press while the last
        // step is still sliding in is ignored rather than finishing early.
        let was_first_step =
            self.setup.is_first_step() && self.setup.shown() == self.setup.requested();
        let was_last_step =
            self.setup.is_last_step() && self.setup.shown() == self.setup.requested();
        let task = self
            .update(
                ScreenMessage::Setup(inner.clone()),
                &mut *cx.shared,
                &mut cx.overlays.dropdown,
            )
            .map(Message::Screens);
        let mut tasks = vec![task];

        if add_shown_before && !matches!(self.setup.requested(), screens::setup::Step::AddAccount) {
            let close = self
                .setup_binding
                .close_account(&*cx.shared)
                .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
            tasks.push(close);
        }

        let shown_after = self.setup.shown();
        if shown_after != shown_before {
            match shown_after {
                screens::setup::Step::JavaSettings => {
                    let task = self
                        .setup_binding
                        .step_shown(screens::setup::Step::JavaSettings, &mut *cx.shared)
                        .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                screens::setup::Step::AddAccount => {
                    let task = self
                        .setup_binding
                        .account_mounted(&*cx.shared)
                        .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                _ => {}
            }
        }

        if let Some(binding) = self.route_setup(inner, was_first_step, was_last_step) {
            let task = self
                .setup_binding
                .update(binding, &mut *cx.shared)
                .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
            tasks.push(task);
        }

        self.sync_setup_screen(cx.shared);

        Task::batch(tasks)
    }

    pub(crate) fn setup_binding_message(
        &mut self,
        inner: crate::screens::setup::controller::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        use crate::screens::setup::controller::Message as Binding;

        let config_changed = matches!(&inner, Binding::ConfigChanged);
        let account_added = matches!(&inner, Binding::AccountAdded);
        let abandoned = matches!(&inner, Binding::Abandoned);
        let created = matches!(&inner, Binding::Created { result: Ok(_), .. });

        let task = self
            .setup_binding
            .update(inner, &mut *cx.shared)
            .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
        let mut tasks = vec![task];

        if config_changed {
            tasks.push(Task::done(Message::ConfigChanged));
        }
        if account_added {
            tasks.push(crate::services::accounts::added(&mut *cx.shared).map(Message::Accounts));
        }
        if abandoned {
            tasks.push(self.push_setup_reminder(cx.services));
        }
        if created {
            tasks.push(self.reload_instances());
        }

        self.sync_setup_screen(cx.shared);

        Task::batch(tasks)
    }
}
