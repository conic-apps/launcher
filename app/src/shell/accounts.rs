use super::*;
use iced::Task;

pub(super) struct AccountPanels {
    pub(super) summary_open: bool,
    pub(super) details_open: bool,
    pub(super) pending_selection: Option<String>,
    pub(super) add_open: bool,
    pub(super) add: crate::overlays::account_add::controller::AccountAddFlow,
}

impl AccountPanels {
    pub(super) fn new() -> Self {
        Self {
            summary_open: false,
            details_open: false,
            pending_selection: None,
            add_open: false,
            add: crate::overlays::account_add::controller::AccountAddFlow::new(),
        }
    }
}

impl App {
    /// Opens the add-account overlay from whichever surface asked for it.
    pub(super) fn open_account_add(&mut self) -> Task<Message> {
        self.account_panels.summary_open = false;
        self.account_panels.details_open = false;
        self.account_panels.add_open = true;
        self.account_panels.add.reset();

        crate::services::accounts::load(&mut self.shared).map(Message::Accounts)
    }

    /// Closes the add-account overlay, stopping every running flow.
    pub(super) fn close_account_add(&mut self) {
        self.account_panels.add_open = false;
        self.account_panels.add.close();
    }

    /// The add-account overlay's presses.
    pub(super) fn account_add_ui(
        &mut self,
        message: iced_ui_account_add::OverlayMessage,
    ) -> Task<Message> {
        match crate::overlays::account_add::controller::from_overlay(message) {
            Some(message) => self
                .account_panels
                .add
                .update(message, &mut self.shared)
                .map(Message::AccountAdd),
            None => {
                self.close_account_add();

                Task::none()
            }
        }
    }

    /// The add-account flow's asynchronous replies.
    pub(super) fn account_add_flow(
        &mut self,
        message: account_add_controller::Message,
    ) -> Task<Message> {
        let done = matches!(message, account_add_controller::Message::Done);
        let task = self
            .account_panels
            .add
            .update(message, &mut self.shared)
            .map(Message::AccountAdd);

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

    /// The account chip's menu.
    ///
    /// Its four presses are navigation between the two account panels, a change of
    /// the current account — which is the accounts binding's — and the add-account
    /// overlay.
    pub(super) fn account_summary(
        &mut self,
        message: iced_ui_account_summary::Message,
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

                let mut page = std::mem::take(&mut self.shared.account_details);
                let task = page.open(&mut self.shared);
                self.shared.account_details = page;

                task.map(Message::Details)
            }
            Menu::SelectAccount(key) => {
                self.account_panels.summary_open = false;
                self.account_panels.pending_selection = Some(key);

                Task::none()
            }
            Menu::AddAccount => self.open_account_add(),
        }
    }

    /// The account page.
    ///
    /// Everything but its close is the accounts binding's or a dialog's; the page
    /// draws the account it was opened on.
    pub(super) fn account_details(
        &mut self,
        message: iced_ui_account_details::Message,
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
                let mut page = std::mem::take(&mut self.shared.account_details);
                let task = page.select_cape(&mut self.shared, index);
                self.shared.account_details = page;

                task.map(Message::Details)
            }
            // The danger card raises the confirmation; the dialogs binding owns the
            // removal, and the store is what the page re-reads afterwards.
            Page::Danger(iced_ui_account_details::account_details_danger::Message::Delete) => {
                self.account_panels.details_open = false;

                let page = std::mem::take(&mut self.shared.account_details);
                page.open_delete(&mut self.shared, &mut self.dialogs);
                self.shared.account_details = page;

                Task::none()
            }
            Page::Empty(iced_ui_account_details::account_details_empty::Message::AddAccount) => {
                self.open_account_add()
            }
            Page::Graph(never) => match never {},
            Page::Activity(never) => match never {},
        }
    }

    pub(super) fn details_message(
        &mut self,
        inner: crate::overlays::account_details::controller::Message,
    ) -> Task<Message> {
        let mut page = std::mem::take(&mut self.shared.account_details);
        let task = page.update(inner, &mut self.shared);
        self.shared.account_details = page;

        task.map(Message::Details)
    }

    pub(super) fn accounts_message(
        &mut self,
        inner: crate::services::accounts::Message,
    ) -> Task<Message> {
        let notice = match &inner {
            crate::services::accounts::Message::Session(event) => self.crash.crashed(event),
            _ => None,
        };
        let accounts =
            crate::services::accounts::update(&mut self.shared, inner).map(Message::Accounts);

        match notice {
            Some(notice) => Task::batch([
                accounts,
                self.notifications.push(notice).map(Message::Notifications),
            ]),
            None => accounts,
        }
    }
}
