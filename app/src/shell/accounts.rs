use super::*;
use iced::Task;

impl Overlays {
    /// Opens the add-account overlay from whichever surface asked for it.
    pub(crate) fn open_account_add(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        self.account_panels.summary_open = false;
        self.account_panels.details_open = false;
        self.account_panels.add_open = true;
        self.account_panels.add.reset();

        crate::services::accounts::load(&mut *cx.shared).map(Message::Accounts)
    }

    /// Closes the add-account overlay, stopping every running flow.
    pub(crate) fn close_account_add(&mut self, _cx: &mut OverlayContext<'_>) {
        self.account_panels.add_open = false;
        self.account_panels.add.close();
    }

    /// The add-account overlay's presses.
    pub(crate) fn account_add_ui(
        &mut self,
        message: iced_ui_account_add::OverlayMessage,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        match crate::overlays::account_add::controller::from_overlay(message) {
            Some(message) => self
                .account_panels
                .add
                .update(message, &mut *cx.shared)
                .map(|inner| Message::Overlays(OverlayMessage::AccountAdd(inner))),
            None => {
                self.close_account_add(cx);

                Task::none()
            }
        }
    }

    /// The add-account flow's asynchronous replies.
    pub(crate) fn account_add_flow(
        &mut self,
        message: account_add_controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let done = matches!(message, account_add_controller::Message::Done);
        let task = self
            .account_panels
            .add
            .update(message, &mut *cx.shared)
            .map(|inner| Message::Overlays(OverlayMessage::AccountAdd(inner)));

        if done {
            self.close_account_add(cx);

            Task::batch([
                task,
                crate::services::accounts::added(&mut *cx.shared).map(Message::Accounts),
            ])
        } else {
            task
        }
    }

    /// The account chip's menu.
    ///
    /// Its four presses are navigation between the two account panels, a change of
    /// the current account — which is the accounts binding's — and the add-account
    /// overlay.
    pub(crate) fn account_summary(
        &mut self,
        message: iced_ui_account_summary::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use iced_ui_account_summary::Message as Menu;

        match message {
            Menu::Close => {
                self.account_panels.summary_open = false;

                Task::none()
            }
            Menu::Details => {
                self.account_panels.summary_open = false;
                self.account_panels.details_open = true;

                let task = self.account_panels.details.open(&mut *cx.shared);

                task.map(|inner| Message::Overlays(OverlayMessage::Details(inner)))
            }
            Menu::SelectAccount(key) => {
                self.account_panels.summary_open = false;
                self.account_panels.pending_selection = Some(key);

                Task::none()
            }
            Menu::AddAccount => self.open_account_add(cx),
        }
    }

    /// The account page.
    ///
    /// Everything but its close is the accounts binding's or a dialog's; the page
    /// draws the account it was opened on.
    pub(crate) fn account_details(
        &mut self,
        message: iced_ui_account_details::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use iced_ui_account_details::Message as Page;

        match message {
            Page::Close => {
                self.account_panels.details_open = false;

                Task::none()
            }
            Page::Capes(iced_ui_account_details::account_details_capes::Message::SelectCape(
                index,
            )) => {
                let task = self
                    .account_panels
                    .details
                    .select_cape(&mut *cx.shared, index);

                task.map(|inner| Message::Overlays(OverlayMessage::Details(inner)))
            }
            // The danger card raises the confirmation; the dialogs binding owns the
            // removal, and the store is what the page re-reads afterwards.
            Page::Danger(iced_ui_account_details::account_details_danger::Message::Delete) => {
                self.account_panels.details_open = false;

                self.account_panels
                    .details
                    .open_delete(&mut *cx.shared, &mut self.dialogs);

                Task::none()
            }
            Page::Empty(iced_ui_account_details::account_details_empty::Message::AddAccount) => {
                self.open_account_add(cx)
            }
            Page::Graph(never) => match never {},
            Page::Activity(never) => match never {},
        }
    }

    pub(crate) fn details_message(
        &mut self,
        inner: crate::overlays::account_details::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let task = self.account_panels.details.update(inner, &mut *cx.shared);

        task.map(|inner| Message::Overlays(OverlayMessage::Details(inner)))
    }

    pub(crate) fn accounts_message(
        &mut self,
        inner: crate::services::accounts::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let notice = match &inner {
            crate::services::accounts::Message::Session(event) => self.crash.crashed(event),
            _ => None,
        };
        let accounts =
            crate::services::accounts::update(&mut *cx.shared, inner).map(Message::Accounts);

        match notice {
            Some(notice) => Task::batch([
                accounts,
                cx.services
                    .notifications
                    .push(notice)
                    .map(Message::Notifications),
            ]),
            None => accounts,
        }
    }
}
