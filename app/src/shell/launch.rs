use super::*;
use iced::Task;
impl Screens {
    /// The launch flow's own messages and the shell's answers to them.
    pub(crate) fn launch_flow(
        &mut self,
        inner: crate::screens::launch::controller::Message,

        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        use crate::screens::launch::controller::Message as LaunchMessage;

        let centre = std::sync::Arc::clone(&cx.services.centre);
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
            .launch_binding
            .update(inner, &mut *cx.shared, &centre)
            .map(|inner| Message::Screens(ScreenMessage::LaunchFlow(inner)));

        if let Some(dialog) = dialog {
            cx.overlays
                .dialogs
                .raise_launch_error(&mut *cx.shared, launch_error(dialog));

            return task;
        }

        if let Some((quit_app, pause_music)) = finished {
            let mut tasks = vec![task];

            if pause_music {
                tasks.push(
                    cx.overlays
                        .music
                        .update(crate::services::music::Message::Pause, &mut *cx.shared)
                        .map(|inner| Message::Overlays(OverlayMessage::Music(inner))),
                );
            }

            if quit_app {
                crate::native::leave_dock();
                tasks.push(iced::exit());
            } else {
                tasks.push(Task::done(Message::Screens(ScreenMessage::Navigate(
                    Screen::Game,
                ))));
            }

            return Task::batch(tasks);
        }

        if requested {
            task.chain(Task::done(Message::Screens(ScreenMessage::OpenLaunch)))
        } else if self.launch_binding.phase() == crate::screens::launch::controller::Phase::Idle
            && cx.shared.navigation.current == Screen::Launch
        {
            task.chain(Task::done(Message::Screens(ScreenMessage::Navigate(
                Screen::Game,
            ))))
        } else {
            task
        }
    }

    /// Opens the launch screen once its instance exists.
    pub(crate) fn open_launch(&mut self, cx: &mut ScreenContext<'_>) -> Task<Message> {
        if cx.shared.launch.has_instance {
            Task::done(Message::Screens(ScreenMessage::Navigate(Screen::Launch)))
        } else {
            Task::none()
        }
    }

    /// The launch screen's one press is the cancel.
    pub(crate) fn launch_screen_message(
        &mut self,
        inner: screens::launch::Message,

        cx: &mut ScreenContext<'_>,
    ) -> Task<Message> {
        let task = self
            .update(
                ScreenMessage::Launch(inner.clone()),
                &mut *cx.shared,
                &mut cx.overlays.dropdown,
            )
            .map(Message::Screens);

        match inner {
            screens::launch::Message::Cancel => task.chain(Task::done(Message::Screens(
                ScreenMessage::LaunchFlow(crate::screens::launch::controller::Message::Cancel),
            ))),
        }
    }
}

fn launch_error(
    dialog: crate::usecases::launch::LaunchDialog,
) -> crate::overlays::dialogs::launch_errors::LaunchError {
    use crate::overlays::dialogs::launch_errors::LaunchError;
    use crate::usecases::launch::LaunchDialog;

    match dialog {
        LaunchDialog::NoAccount => LaunchError::NoAccount,
        LaunchDialog::NoMicrosoftAccount => LaunchError::NoMicrosoftAccount,
        LaunchDialog::AccountRefreshFailed => LaunchError::AccountRefreshFailed,
        LaunchDialog::NoSuitableJava => LaunchError::NoSuitableJava,
    }
}
