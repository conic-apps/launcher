use super::*;

impl App {
    /// The wizard's press, as its binding names it.
    ///
    /// `None` for the ones the screen owns: the step machine, the two halves of
    /// the beat, and the add-account step, which is its own flow.
    pub(super) fn route_setup(
        &self,
        message: screens::setup::Message,
    ) -> Option<crate::screens::setup::controller::Message> {
        use screens::setup::Message as Wizard;

        match message {
            Wizard::Language(code) => {
                Some(crate::screens::setup::controller::Message::Language(code))
            }
            Wizard::FollowSystem(follow) => Some(
                crate::screens::setup::controller::Message::FollowSystem(follow),
            ),
            Wizard::PickStorage(which) => Some(
                crate::screens::setup::controller::Message::PickStorage(which),
            ),
            Wizard::Close => Some(crate::screens::setup::controller::Message::Skip),
            Wizard::Next => Some(crate::screens::setup::controller::Message::Finish),
            Wizard::CreateRelease => Some(crate::screens::setup::controller::Message::Create(
                crate::screens::setup::controller::Channel::Release,
            )),
            Wizard::CreateSnapshot => Some(crate::screens::setup::controller::Message::Create(
                crate::screens::setup::controller::Channel::Snapshot,
            )),
            Wizard::Back | Wizard::Beat(_) | Wizard::AccountAdd(_) => None,
        }
    }

    pub(super) fn wizard_message(&mut self, inner: screens::setup::Message) -> Task<Message> {
        let task = self.screens.update(
            Message::Setup(inner.clone()),
            &mut self.shared,
            &mut self.dropdown,
        );

        match self.route_setup(inner) {
            Some(binding) => task.chain(
                self.setup
                    .update(binding, &mut self.shared)
                    .map(Message::Wizard),
            ),
            None => task,
        }
    }

    pub(super) fn setup_binding_message(
        &mut self,
        inner: crate::screens::setup::controller::Message,
    ) -> Task<Message> {
        self.setup
            .update(inner, &mut self.shared)
            .map(Message::Wizard)
    }
}
