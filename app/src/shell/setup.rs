use super::*;
use std::sync::{Mutex, OnceLock};

use crate::screens::setup::account as setup_account;
use iced::Subscription;
use iced::Task;

static REOPEN_SENDER: OnceLock<futures::channel::mpsc::UnboundedSender<()>> = OnceLock::new();
static REOPEN_RECEIVER: Mutex<Option<futures::channel::mpsc::UnboundedReceiver<()>>> =
    Mutex::new(None);

fn reopen_sender() -> &'static futures::channel::mpsc::UnboundedSender<()> {
    REOPEN_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = REOPEN_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    })
}

/// The "return to setup" notice's click: it posts once and the shell reopens the
/// wizard.
pub(super) fn reopen_subscription() -> Subscription<Message> {
    Subscription::run(|| {
        // Create the channel before taking its receiver: the builder runs at
        // startup, before the first reminder exists, and a receiver created
        // later would never be polled.
        let _ = reopen_sender();
        let receiver = REOPEN_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            futures::StreamExt::next(&mut receiver).await?;

            Some((
                Message::Screens(ScreenMessage::Wizard(
                    crate::screens::setup::controller::Message::Reopen,
                )),
                Some(receiver),
            ))
        })
    })
}

impl App {
    /// Rebuilds the wizard's projection from the controller and the config.
    pub(super) fn sync_setup_screen(&mut self) {
        let data = self.screens.setup_binding.data(&self.shared);
        self.screens.setup.set_data(data);
    }

    /// Posts the reminder for a visit that ended without finishing or skipping.
    pub(super) fn push_setup_reminder(&mut self) -> Task<Message> {
        let notice = crate::screens::setup::controller::abandoned_notice(|| {
            let _ = reopen_sender().unbounded_send(());
        });

        self.notifications.push(notice).map(Message::Notifications)
    }

    /// The wizard's press, as its binding names it.
    ///
    /// `None` for the ones the screen owns: the step machine, the two halves of
    /// the beat, and the add-account step, which is its own flow.
    pub(super) fn route_setup(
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

    pub(super) fn wizard_message(&mut self, inner: screens::setup::Message) -> Task<Message> {
        let shown_before = self.screens.setup.shown();
        let add_shown_before = self.screens.setup.is_add_account_shown();
        // `Next` moves the screen's requested step, so the last-step test has
        // to be read before that update: moving *onto* the last step is not the
        // same press as pressing forward on it. A second press while the last
        // step is still sliding in is ignored rather than finishing early.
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
                screens::setup::Step::AddAccount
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
                screens::setup::Step::JavaSettings => {
                    let task = self
                        .screens
                        .setup_binding
                        .step_shown(screens::setup::Step::JavaSettings, &mut self.shared)
                        .map(|inner| Message::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                screens::setup::Step::AddAccount => {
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

    pub(super) fn setup_binding_message(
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
