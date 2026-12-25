// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The confirmations' controllers: which prompt is up, what each one names, and
//! what its two buttons do.
//!
//! [`Shared::dialogs`] is the flags — one [`Dialog`], because the layer draws one
//! prompt at a time — and this module is the form data, the two buttons and the
//! work behind them. The widgets are `iced_ui::components::overlays::dialogs`.
//!
//! The prompts raise themselves through [`raise`] — and the ones that name
//! something
//! fill their struct first, because the panel shows an instance, a save, an
//! account or a task that the surface that asked already had.
//!
//! # What stays with another area
//!
//! * The task centre. `ConfirmCancelTask` confirmed reports [`Message::StopTask`]
//!   and stops there: the centre is `services::tasks::center::TaskCenter`, whose one
//!   instance the tasks area owns, so the shell routes that message to it. The
//!   prompt's subject and pending id are this module's, as they were
//!   `services/tasks.rs`'s.
//! * The reloads a completed delete asks for. `GameState.refresh` after an
//!   instance is deleted, the saves grid's re-read after a save is, and the
//!   projection `accounts::update` already rebuilds after an account is: the
//!   first two belong to the game screen and the content overlay, so the shell
//!   routes [`Message::InstanceDeleted`] and [`Message::SaveDeleted`] to them
//!   once they have a reload.
//! * The launch flow's `Dialogs.confirm-quit-app-visible = false` once the game
//!   is up (`screens/launch/ports.rs`) is one call to `Shared::dialogs.close`
//!   from that port, not a second owner of the flag here.
//!
//! # Gaps
//!
//! * The four flows under `overlays/dialogs/` proper — `create_instance`,
//!   `account_add`, `instance_import`, `mod_install` — are not here yet, so
//!   their layers stay empty. Each needs the parts its controller joined:
//!   `create_instance` the Minecraft manifest and the four loader lists,
//!   `account_add` the Microsoft browser flow and the device-code polling,
//!   `instance_import` and `mod_install` the task centre that carries the copy
//!   they start. `MultiplayerExtension` is the multiplayer overlay's, not a
//!   `Dialog`.
//! * `ConfirmWarning` is the body five of these prompts are built from, with no
//!   flag of its own; `Dialog::ConfirmWarning` therefore raises nothing.
//! * The stop-game id is in [`DialogState::raise_stop_game`]'s field, so a prompt
//!   cannot name one instance and stop another.
//! * `Dialog` carries both `ConfirmDeleteInstance` and a `DeleteInstance`, and
//!   `DeleteSave`/`DeleteAccount`. The layer reads `ConfirmDeleteInstance`,
//!   `DeleteSave` and `DeleteAccount` — the last because
//!   `crate::services::accounts` already closes on it when a removal lands.
//! * `decode_background` also lives in the instance settings overlay, which
//!   draws the same card's picture; the two decodes move together when that
//!   overlay lands.
//! * `play_time` is `format_play_time` and the play-time sentence in one
//!   function: the game screen owns both halves, and this goes with its port.

// The shell that routes these messages is the composition root, which has not
// wired the controllers yet; the allow goes away with the last area.
#![allow(dead_code)]

use crate::overlays::dialogs::confirm_cancel_task::{
    ConfirmCancelTask, Message as CancelTaskMessage,
};
use crate::overlays::dialogs::confirm_delete_account::{
    ConfirmDeleteAccount, Message as DeleteAccountMessage,
};
use crate::overlays::dialogs::confirm_delete_instance::{
    ConfirmDeleteBody, ConfirmDeleteInstance, Message as DeleteInstanceMessage,
};
use crate::overlays::dialogs::confirm_delete_save::{
    ConfirmDeleteSave, Message as DeleteSaveMessage,
};
use crate::overlays::dialogs::confirm_quit_app::{ConfirmQuitApp, Message as QuitMessage};
use crate::overlays::dialogs::confirm_stop_game::{ConfirmStopGame, Message as StopGameMessage};
use crate::overlays::dialogs::launch_errors::{
    LaunchError, LaunchErrorDialogs, Message as LaunchErrorMessage,
};
use crate::overlays::dialogs::licenses::{
    LicenseEntry, LicensesDialog, Message as LicensesMessage,
};
use crate::overlays::dialogs::restart_required::{Message as RestartMessage, RestartRequired};
use account::Account;

use iced::widget::image::Handle;
use iced::{Element, Task};
use instance::Instance;
use shared::task::TaskId;
use uuid::Uuid;

use crate::screens::Screen;
use crate::services::accounts;
use crate::shared::{Dialog, Shared};

/// `DeleteInstanceState.warning`, the paragraph above the instance card.
fn delete_instance_warning() -> &'static str {
    crate::i18n::dialogs::confirm_delete_instance::confirm_delete_instance()
}

/// How much of the card background's left is faded to transparent, which the
/// decoded pixels carry because iced cannot mask a picture.
const BACKGROUND_LEFT_FADE: f32 = 0.5;

/// The prompts' presses and the work they started.
#[derive(Debug, Clone)]
pub enum Message {
    /// `DialogRoot.confirm-quit`.
    Quit(QuitMessage),
    /// `GameState.stop-game`.
    StopGame(StopGameMessage),
    /// `TaskState.confirm-cancel` and `dismiss-cancel`.
    CancelTask(CancelTaskMessage),
    /// `DeleteInstanceState`'s two callbacks.
    DeleteInstance(DeleteInstanceMessage),
    /// `DeleteSaveState`'s two callbacks.
    DeleteSave(DeleteSaveMessage),
    /// `DeleteAccountState`'s two callbacks.
    DeleteAccount(DeleteAccountMessage),
    /// `DialogRoot.restart-app`.
    RestartRequired(RestartMessage),
    /// A launch error's "Cancel launch".
    LaunchError(LaunchErrorMessage),
    /// A credits row, or the dim that dismisses the list.
    Licenses(LicensesMessage),
    /// The prompt confirmed a stop: the task centre is the tasks area's to run.
    StopTask(TaskId),
    /// The account store's own replies, forwarded by [`accounts::update`].
    Accounts(accounts::Message),
    /// `instance::delete_instance` finished.
    InstanceDeleted(Result<(), String>),
    /// `content::saves::delete_save` finished.
    SaveDeleted(Result<(), String>),
}

/// The prompts' data, and the two buttons' work.
#[derive(Default)]
pub struct DialogState {
    delete_instance: DeleteInstance,
    delete_save: DeleteSave,
    delete_account: DeleteAccount,
    /// `Dialogs.stop-game-id`.
    stop_game: String,
    /// The task the cancel prompt is asking about, with its subject.
    cancel_task: Option<CancelTask>,
    /// Which of the four refusals is up; they are one `Option<Dialog>` here
    /// because a launch is refused for one reason at a time.
    launch_error: Option<LaunchError>,
    /// The reason last shown, kept across the close so the leaving panel draws
    /// the same message it was showing.
    last_launch_error: Option<LaunchError>,
    /// `Licenses`: the credits list, read from the JSON baked into the binary.
    licenses: Licenses,
    /// The last confirmation, kept mounted while its leave animation plays.
    leaving: Option<Leaving>,
    /// Generations for the leave timer, so a stale settle cannot hide a newer
    /// dialog's leave.
    leave_generation: u64,
}

/// One confirmation still drawing its leave.
#[derive(Debug, Clone)]
struct Leaving {
    dialog: Dialog,
    generation: u64,
}

impl DialogState {
    /// The prompts at rest, with the credits list read.
    pub fn new() -> Self {
        Self {
            licenses: Licenses::load(),
            ..Self::default()
        }
    }

    /// The dialog currently raised in [`Shared::dialogs`], if it is one this
    /// layer draws. A closed confirmation stays mounted for its leave.
    pub fn view(&self, shared: &Shared) -> Element<'_, Message> {
        if let Some(dialog) = shared.dialogs.open {
            return self.draw(dialog, true, shared);
        }

        if let Some(leaving) = &self.leaving {
            return self.draw(leaving.dialog, false, shared);
        }

        iced::widget::Space::new()
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into()
    }

    fn draw(&self, dialog: Dialog, visible: bool, shared: &Shared) -> Element<'_, Message> {
        let tokens = shared.tokens;

        match dialog {
            Dialog::ConfirmDeleteInstance | Dialog::DeleteInstance => {
                let delete_body = ConfirmDeleteBody::new()
                    .warning(delete_instance_warning())
                    .name(&self.delete_instance.name)
                    .deleting(self.delete_instance.deleting)
                    .on_cancel(DeleteInstanceMessage::Cancel)
                    .on_confirm(DeleteInstanceMessage::Confirm);

                ConfirmDeleteInstance::new()
                    .visible(visible)
                    .body(delete_body)
                    .view(tokens)
                    .map(Message::DeleteInstance)
            }
            Dialog::LaunchErrors => {
                // Only `raise_launch_error` raises this dialog, and it sets the
                // reason first; a dialog raised by hand would otherwise have
                // nothing to draw.
                let launch_error = self
                    .launch_error
                    .or(self.last_launch_error)
                    .unwrap_or(LaunchError::NoAccount);

                LaunchErrorDialogs::new(launch_error)
                    .visible(visible)
                    .view(tokens)
                    .map(Message::LaunchError)
            }
            Dialog::Licenses => LicensesDialog::new()
                .visible(visible)
                .crates(self.licenses.crates.clone())
                .fonts(self.licenses.fonts.clone())
                .view(tokens)
                .map(Message::Licenses),
            Dialog::DeleteSave => ConfirmDeleteSave::new()
                .visible(visible)
                .level_name(&self.delete_save.level_name)
                .folder(&self.delete_save.folder)
                .deleting(self.delete_save.deleting)
                .view(tokens)
                .map(Message::DeleteSave),
            Dialog::DeleteAccount => ConfirmDeleteAccount::new()
                .visible(visible)
                .name(&self.delete_account.name)
                .deleting(self.delete_account.deleting)
                .view(tokens)
                .map(Message::DeleteAccount),
            Dialog::ConfirmCancelTask => ConfirmCancelTask::new()
                .visible(visible)
                .view(tokens)
                .map(Message::CancelTask),
            Dialog::ConfirmStopGame => ConfirmStopGame::new()
                .visible(visible)
                .view(tokens)
                .map(Message::StopGame),
            Dialog::ConfirmQuitApp => ConfirmQuitApp::new()
                .visible(visible)
                .view(tokens)
                .map(Message::Quit),
            Dialog::RestartRequired => RestartRequired::new()
                .visible(visible)
                .view(tokens)
                .map(Message::RestartRequired),
            _ => iced::widget::Space::new()
                .width(iced::Length::Fill)
                .height(iced::Length::Fill)
                .into(),
        }
    }

    /// Starts keeping `dialog` mounted while its leave animation plays; the
    /// returned generation identifies the settle that may unmount it.
    pub fn begin_leave(&mut self, dialog: Dialog) -> u64 {
        self.leave_generation = self.leave_generation.wrapping_add(1);
        let generation = self.leave_generation;
        self.leaving = Some(Leaving { dialog, generation });

        generation
    }

    /// The leave timer fired: unmount the dialog it was started for, unless a
    /// newer close has replaced it.
    pub fn settle_leave(&mut self, generation: u64) {
        if self
            .leaving
            .as_ref()
            .is_some_and(|leaving| leaving.generation == generation)
        {
            self.leaving = None;
        }
    }

    /// Drops any leaving dialog, which a newly raised prompt does.
    pub fn clear_leaving(&mut self) {
        self.leaving = None;
    }

    /// The current confirmation's cancel action, for Escape and the `2` key.
    pub fn cancel_current(&mut self, shared: &mut Shared) -> Task<Message> {
        match shared.dialogs.open {
            Some(Dialog::ConfirmQuitApp) => self.update(Message::Quit(QuitMessage::Cancel), shared),
            Some(Dialog::ConfirmStopGame) => {
                self.update(Message::StopGame(StopGameMessage::Cancel), shared)
            }
            Some(Dialog::ConfirmCancelTask) => {
                self.update(Message::CancelTask(CancelTaskMessage::Cancel), shared)
            }
            Some(Dialog::ConfirmDeleteInstance) | Some(Dialog::DeleteInstance) => self.update(
                Message::DeleteInstance(DeleteInstanceMessage::Cancel),
                shared,
            ),
            Some(Dialog::DeleteSave) => {
                self.update(Message::DeleteSave(DeleteSaveMessage::Cancel), shared)
            }
            Some(Dialog::DeleteAccount) => {
                self.update(Message::DeleteAccount(DeleteAccountMessage::Cancel), shared)
            }
            Some(Dialog::RestartRequired) => {
                self.update(Message::RestartRequired(RestartMessage::Cancel), shared)
            }
            Some(Dialog::LaunchErrors) => self.update(
                Message::LaunchError(LaunchErrorMessage::CancelLaunch),
                shared,
            ),
            Some(Dialog::Licenses) => {
                self.update(Message::Licenses(LicensesMessage::Dismiss), shared)
            }
            _ => Task::none(),
        }
    }

    /// The current confirmation's affirmative action, for Enter and the `1` key.
    /// Hold-to-confirm dialogs deliberately ignore it.
    pub fn confirm_current(&mut self, shared: &mut Shared) -> Task<Message> {
        match shared.dialogs.open {
            Some(Dialog::RestartRequired) => {
                self.update(Message::RestartRequired(RestartMessage::Confirm), shared)
            }
            _ => Task::none(),
        }
    }

    /// A numbered shortcut, in the order the buttons are drawn.
    pub fn shortcut(&mut self, index: usize, shared: &mut Shared) -> Task<Message> {
        match index {
            1 => self.confirm_current(shared),
            2 => self.cancel_current(shared),
            _ => Task::none(),
        }
    }

    /// Applies a press or a reply.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        let open = shared.dialogs.open;
        let reply = matches!(
            &message,
            Message::Accounts(_)
                | Message::InstanceDeleted(_)
                | Message::SaveDeleted(_)
                | Message::StopTask(_)
        );
        if open.is_none() && !reply {
            return Task::none();
        }

        match message {
            Message::Quit(QuitMessage::Cancel) => self.close(shared),
            Message::Quit(QuitMessage::Confirm) => self.close(shared).chain(iced::exit()),
            Message::StopGame(message) => self.stop_game(message, shared),
            Message::CancelTask(CancelTaskMessage::Cancel) => {
                self.cancel_task = None;

                self.close(shared)
            }
            // The centre outlives this prompt and is the tasks area's: the id is
            // reported rather than acted on, so nothing here cancels twice.
            Message::CancelTask(CancelTaskMessage::Confirm) => {
                let pending = self.cancel_task.take();
                let closed = self.close(shared);
                match pending {
                    Some(pending) => closed.chain(Task::done(Message::StopTask(pending.id))),
                    None => closed,
                }
            }
            Message::StopTask(_) => Task::none(),
            Message::DeleteInstance(message) => self.delete_instance(message, shared),
            Message::DeleteSave(message) => self.delete_save(message, shared),
            Message::DeleteAccount(message) => self.delete_account(message, shared),
            Message::RestartRequired(RestartMessage::Cancel) => self.close(shared),
            Message::RestartRequired(RestartMessage::Confirm) => {
                let closed = self.close(shared);

                // The child waits for this process's claim, so this one only goes
                // once the next run is really up.
                if crate::support::process::relaunch() {
                    closed.chain(iced::exit())
                } else {
                    closed
                }
            }
            Message::LaunchError(LaunchErrorMessage::CancelLaunch) => {
                self.last_launch_error = self.launch_error.take().or(self.last_launch_error);
                let closed = self.close(shared);
                shared.navigation.escape();

                closed
            }
            Message::Licenses(LicensesMessage::OpenCrate(index)) => {
                self.open_licenses_row(&self.licenses.crates, index);

                Task::none()
            }
            Message::Licenses(LicensesMessage::OpenFont(index)) => {
                self.open_licenses_row(&self.licenses.fonts, index);

                Task::none()
            }
            Message::Licenses(LicensesMessage::Dismiss) => self.close(shared),
            Message::Accounts(message) => {
                if matches!(message, accounts::Message::Deleted) {
                    self.delete_account.deleting = false;
                }

                accounts::update(shared, message).map(Message::Accounts)
            }
            Message::InstanceDeleted(result) => {
                self.delete_instance.deleting = false;
                match result {
                    Ok(()) => {
                        log::info!(target: "dialogs", "the instance was deleted");
                        self.close(shared)
                    }
                    // The prompt stays up with its button live, so the delete a
                    // failed run left half-done can be asked for again.
                    Err(error) => {
                        log::error!("failed to delete the instance: {error}");

                        Task::none()
                    }
                }
            }
            Message::SaveDeleted(result) => {
                self.delete_save.deleting = false;
                match result {
                    Ok(()) => self.close(shared),
                    Err(error) => {
                        log::error!("failed to delete the save: {error}");

                        Task::none()
                    }
                }
            }
        }
    }

    /// `on_close_requested`: whether the window must stay open for the prompt.
    ///
    /// Closing on the launch screen would abandon an install, a download or a
    /// launch, so that is the one place the prompt is raised; a request while it
    /// is already up is the exit's own close, and it must not ask twice.
    pub fn close_requested(&mut self, shared: &mut Shared) -> bool {
        if shared.dialogs.open == Some(Dialog::ConfirmQuitApp) {
            return false;
        }
        if shared.navigation.current != Screen::Launch {
            return false;
        }

        shared.dialogs.confirm_quit();

        true
    }

    /// `on_request_cancel` on a task that has run long enough to ask: confirming
    /// reports its id as [`Message::StopTask`].
    pub fn raise_cancel_task(&mut self, shared: &mut Shared, id: TaskId) {
        self.cancel_task = Some(CancelTask { id });

        raise(shared, Dialog::ConfirmCancelTask);
    }

    /// `Dialogs.stop-game-id` and the prompt that warns before the game is
    /// killed. The id is the instance the prompt will stop, which need not be the
    /// selection: the right-click menu acts on the card it was opened on.
    pub fn raise_stop_game(&mut self, shared: &mut Shared, instance_id: &str) {
        self.stop_game = instance_id.to_owned();

        raise(shared, Dialog::ConfirmStopGame);
    }

    /// `open_delete_for`'s projection: the instance the settings row and the
    /// right-click menu both act on.
    pub fn open_delete_instance(
        &mut self,
        shared: &mut Shared,
        instance: &Instance,
    ) -> Task<Message> {
        self.delete_instance = DeleteInstance {
            id: instance.id.clone(),
            name: instance.config.name.clone(),
            deleting: false,
        };

        raise(shared, Dialog::ConfirmDeleteInstance);

        Task::none()
    }

    /// The saves grid's trash button: the folder that will go, and the world it
    /// belongs to. The instance is the content overlay's selection, which is what
    /// `content::saves::delete_save` needs beside the folder.
    pub fn open_delete_save(
        &mut self,
        shared: &mut Shared,
        instance: &str,
        folder: &str,
        level_name: &str,
    ) {
        self.delete_save = DeleteSave {
            instance: instance.to_owned(),
            folder: folder.to_owned(),
            level_name: level_name.to_owned(),
            deleting: false,
        };

        raise(shared, Dialog::DeleteSave);
    }

    /// The account view's danger row: the record that will be dropped from the
    /// store, and the name the prompt shows.
    pub fn open_delete_account(&mut self, shared: &mut Shared, account: &Account) {
        self.delete_account = DeleteAccount {
            id: account.id(),
            name: account.get_profile_name(),
            deleting: false,
        };

        raise(shared, Dialog::DeleteAccount);
    }

    /// A launch that was refused: the reason, and the prompt that says so.
    pub fn raise_launch_error(&mut self, shared: &mut Shared, error: LaunchError) {
        self.launch_error = Some(error);
        self.last_launch_error = Some(error);

        raise(shared, Dialog::LaunchErrors);
    }

    /// The prompt a delete's two buttons are answered with.
    fn delete_instance(
        &mut self,
        message: DeleteInstanceMessage,
        shared: &mut Shared,
    ) -> Task<Message> {
        match message {
            DeleteInstanceMessage::Cancel => self.close(shared),
            DeleteInstanceMessage::Confirm => {
                let id = self.delete_instance.id.clone();
                if self.delete_instance.deleting || id.is_empty() {
                    return Task::none();
                }
                self.delete_instance.deleting = true;

                Task::perform(
                    async move {
                        instance::delete_instance(&id)
                            .await
                            .map_err(|error| error.to_string())
                    },
                    Message::InstanceDeleted,
                )
            }
        }
    }

    fn delete_save(&mut self, message: DeleteSaveMessage, shared: &mut Shared) -> Task<Message> {
        match message {
            DeleteSaveMessage::Cancel => self.close(shared),
            DeleteSaveMessage::Confirm => {
                if self.delete_save.deleting || self.delete_save.folder.is_empty() {
                    return Task::none();
                }
                self.delete_save.deleting = true;
                let instance = self.delete_save.instance.clone();
                let folder = self.delete_save.folder.clone();

                Task::perform(
                    async move {
                        content::saves::delete_save(&instance, &folder)
                            .await
                            .map_err(|error| error.to_string())
                    },
                    Message::SaveDeleted,
                )
            }
        }
    }

    fn delete_account(
        &mut self,
        message: DeleteAccountMessage,
        shared: &mut Shared,
    ) -> Task<Message> {
        match message {
            DeleteAccountMessage::Cancel => self.close(shared),
            DeleteAccountMessage::Confirm => {
                if self.delete_account.deleting {
                    return Task::none();
                }
                // The store is the only copy of an account, so the one it was
                // looking at is re-read: a record removed elsewhere leaves the
                // prompt asking about nothing.
                let Some(account) = account::store()
                    .list()
                    .into_iter()
                    .find(|account| account.id() == self.delete_account.id)
                else {
                    return self.close(shared);
                };
                self.delete_account.deleting = true;

                accounts::delete(&account).map(Message::Accounts)
            }
        }
    }

    fn stop_game(&mut self, message: StopGameMessage, shared: &mut Shared) -> Task<Message> {
        match message {
            StopGameMessage::Cancel => self.close(shared),
            // The id is read before closing the prompt, which is where it closed.
            StopGameMessage::Confirm => {
                let id = std::mem::take(&mut self.stop_game);
                let closed = self.close(shared);
                if id.is_empty() {
                    return closed;
                }
                // The session watcher re-projects the button once the process is
                // really gone, so a stop that found nothing leaves it on Stop.
                if launch::running::terminate_all(&id) {
                    log::info!("the player stopped the running instance '{id}'");
                } else {
                    log::debug!("instance '{id}' had no running session to stop");
                }

                closed
            }
        }
    }

    fn open_licenses_row(&self, rows: &[LicenseEntry], index: usize) {
        let Some(entry) = rows.get(index) else {
            return;
        };
        if let Err(error) = open::that_detached(&entry.url) {
            log::warn!("failed to open '{}': {error}", entry.url);
        }
    }

    /// `close`.
    fn close(&mut self, shared: &mut Shared) -> Task<Message> {
        shared.dialogs.close();

        Task::none()
    }
}

/// Whether `dialog` is one of the confirmation prompts the shell animates out.
pub fn is_confirmation(dialog: Dialog) -> bool {
    matches!(
        dialog,
        Dialog::ConfirmQuitApp
            | Dialog::ConfirmStopGame
            | Dialog::ConfirmCancelTask
            | Dialog::ConfirmDeleteInstance
            | Dialog::DeleteInstance
            | Dialog::DeleteSave
            | Dialog::DeleteAccount
            | Dialog::RestartRequired
            | Dialog::LaunchErrors
    )
}

/// Raises `dialog`: what `Dialogs.<flag> = true` was.
pub fn raise(shared: &mut Shared, dialog: Dialog) {
    shared.dialogs.open = Some(dialog);
}

/// The instance the delete prompt is about, as its warning and name draw it.
#[derive(Debug, Clone, Default)]
struct DeleteInstance {
    id: String,
    name: String,
    deleting: bool,
}

/// The save the confirmation is about.
#[derive(Debug, Clone, Default)]
struct DeleteSave {
    /// The instance the folder is under, which the prompt does not show but the
    /// delete needs.
    instance: String,
    folder: String,
    level_name: String,
    deleting: bool,
}

/// The account the confirmation is about.
#[derive(Debug, Clone, Default)]
struct DeleteAccount {
    id: Uuid,
    name: String,
    deleting: bool,
}

/// The id `confirm_cancel` reads back.
#[derive(Debug, Clone)]
struct CancelTask {
    id: TaskId,
}

/// `Licenses`: the third-party credits, read once from the list
/// `tools/generate-licenses.py` writes.
#[derive(Debug, Clone, Default)]
struct Licenses {
    /// The launcher's direct dependencies, sorted by name.
    crates: Vec<LicenseEntry>,
    /// The typefaces the UI embeds, which are not Cargo packages.
    fonts: Vec<LicenseEntry>,
}

impl Licenses {
    fn load() -> Self {
        let document: Document = match serde_json::from_str(crate::assets::LICENSES_JSON) {
            Ok(document) => document,
            // The credits list is not something to hold the app hostage for.
            Err(error) => {
                log::error!("assets/licenses.json is not readable: {error}");

                return Self::default();
            }
        };

        Self {
            crates: document.crates.into_iter().map(Row::entry).collect(),
            fonts: document.fonts.into_iter().map(Row::entry).collect(),
        }
    }
}

/// The shape `tools/generate-licenses.py` writes.
#[derive(serde::Deserialize)]
struct Document {
    crates: Vec<Row>,
    fonts: Vec<Row>,
}

#[derive(serde::Deserialize)]
struct Row {
    name: String,
    version: String,
    license: String,
    #[serde(default)]
    author: String,
    url: String,
}

impl Row {
    fn entry(self) -> LicenseEntry {
        LicenseEntry::new(self.name, self.version, self.license, self.author, self.url)
    }
}

/// An instance's background, decoded and faded at its left edge, because iced
/// cannot put a gradient over a picture.
pub(crate) fn decode_background(path: &std::path::Path) -> Option<Handle> {
    let bytes = std::fs::read(path).ok()?;
    let mut rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = rgba.dimensions();
    let fade = (width as f32 * BACKGROUND_LEFT_FADE) as u32;
    if fade > 0 {
        for (x, _, pixel) in rgba.enumerate_pixels_mut() {
            if x < fade {
                pixel[3] = (pixel[3] as f32 * (x as f32 / fade as f32)) as u8;
            }
        }
    }

    Some(Handle::from_rgba(width, height, rgba.into_raw()))
}

/// The mod loader's display name, empty for a vanilla instance — which is what the
/// card reads as "Vanilla".
pub(crate) fn loader_name(instance: &Instance) -> String {
    instance
        .config
        .runtime
        .mod_loader_type
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_default()
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    pub(crate) fn crash_message(
        &mut self,
        inner: crate::overlays::crash::controller::Message,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.crash
            .update(inner)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Crash(inner)))
    }

    pub(crate) fn dialogs_message(
        &mut self,
        inner: crate::overlays::dialogs::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let deleted = matches!(
            &inner,
            crate::overlays::dialogs::controller::Message::InstanceDeleted(Ok(()))
        );
        let stop_task = match &inner {
            crate::overlays::dialogs::controller::Message::StopTask(id) => Some(*id),
            _ => None,
        };
        let save_deleted = matches!(
            &inner,
            crate::overlays::dialogs::controller::Message::SaveDeleted(Ok(()))
        );
        let task = self
            .dialogs
            .update(inner, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Dialogs(inner)));
        if let Some(id) = stop_task {
            cx.services.centre.cancel_now(id);
        }

        let mut follow = Vec::new();
        if deleted {
            follow.push(cx.screens.reload_instances());
        }
        if save_deleted {
            let instance = self.content.current_instance().to_owned();
            let mut content = std::mem::take(&mut self.content);
            let refresh =
                content.refresh(&instance, crate::overlays::content::controller::Grid::Saves);
            self.content = content;
            follow
                .push(refresh.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner))));
            cx.screens.game_shell.quick_join_for = None;
            follow.push(cx.screens.refresh_quick_join());
        }

        if follow.is_empty() {
            task
        } else {
            follow.push(task);
            Task::batch(follow)
        }
    }

    pub(crate) fn dialog_confirm(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        self.dialogs
            .confirm_current(&mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(crate) fn dialog_shortcut(
        &mut self,
        index: usize,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.dialogs
            .shortcut(index, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Dialogs(inner)))
    }

    pub(crate) fn dialog_leave_settled(
        &mut self,
        generation: u64,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.dialogs.settle_leave(generation);

        Task::none()
    }

    pub(crate) fn open_delete_instance(
        &mut self,
        instance: Option<Box<instance::Instance>>,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        match instance {
            Some(instance) => self
                .dialogs
                .open_delete_instance(&mut *cx.shared, &instance)
                .map(|inner| ShellMessage::Overlays(OverlayMessage::Dialogs(inner))),
            None => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use instance::{InstanceConfig, InstanceRuntime};

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    fn instance() -> Instance {
        Instance {
            id: "test-instance".to_owned(),
            config: InstanceConfig {
                name: "New World".to_owned(),
                runtime: InstanceRuntime {
                    minecraft: "1.20.1".to_owned(),
                    ..InstanceRuntime::default()
                },
                ..InstanceConfig::default()
            },
            ..Instance::default()
        }
    }

    #[test]
    fn the_close_request_asks_only_while_a_launch_would_be_abandoned() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();

        // The game screen closes at once: nothing is running there.
        assert!(!dialogs.close_requested(&mut shared));
        assert!(!shared.dialogs.any());

        shared.navigation.navigate(Screen::Launch);

        assert!(dialogs.close_requested(&mut shared));
        assert_eq!(shared.dialogs.open, Some(Dialog::ConfirmQuitApp));
        // The exit's own close comes back through the same request and must not
        // ask a second time.
        assert!(!dialogs.close_requested(&mut shared));
    }

    #[test]
    fn the_delete_prompt_names_the_instance_it_was_opened_for() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        let instance = instance();

        // No background, so there is nothing to decode and no task to run.
        let _ = dialogs.open_delete_instance(&mut shared, &instance);

        assert_eq!(shared.dialogs.open, Some(Dialog::ConfirmDeleteInstance));
        assert_eq!(dialogs.delete_instance.id, "test-instance");
        assert_eq!(dialogs.delete_instance.name, "New World");
        assert!(!dialogs.delete_instance.deleting);
    }

    #[test]
    fn a_deleted_instance_closes_its_prompt_and_a_failed_one_keeps_it() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        let _ = dialogs.open_delete_instance(&mut shared, &instance());

        let _ = dialogs.update(
            Message::DeleteInstance(DeleteInstanceMessage::Confirm),
            &mut shared,
        );
        // Nothing ran in this test, so the reply is handed in by hand: a failed
        // delete leaves the prompt up and its button live.
        let _ = dialogs.update(
            Message::InstanceDeleted(Err("the folder is in use".to_owned())),
            &mut shared,
        );
        assert_eq!(shared.dialogs.open, Some(Dialog::ConfirmDeleteInstance));
        assert!(!dialogs.delete_instance.deleting);

        let _ = dialogs.update(Message::InstanceDeleted(Ok(())), &mut shared);
        assert!(!shared.dialogs.any());

        // Cancelling is the flag going down, and the instance stays.
        let _ = dialogs.open_delete_instance(&mut shared, &instance());
        let _ = dialogs.update(
            Message::DeleteInstance(DeleteInstanceMessage::Cancel),
            &mut shared,
        );
        assert!(!shared.dialogs.any());
    }

    #[test]
    fn a_save_needs_a_folder_before_it_can_be_deleted() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();

        dialogs.open_delete_save(&mut shared, "test-instance", "", "");
        assert_eq!(shared.dialogs.open, Some(Dialog::DeleteSave));
        let _ = dialogs.update(Message::DeleteSave(DeleteSaveMessage::Confirm), &mut shared);
        assert!(
            !dialogs.delete_save.deleting,
            "an empty folder is not asked for"
        );

        dialogs.open_delete_save(&mut shared, "test-instance", "New World", "New World");
        let _ = dialogs.update(Message::DeleteSave(DeleteSaveMessage::Confirm), &mut shared);
        assert!(dialogs.delete_save.deleting);

        let _ = dialogs.update(Message::SaveDeleted(Ok(())), &mut shared);
        assert!(!shared.dialogs.any());
        assert!(!dialogs.delete_save.deleting);
    }

    #[test]
    fn an_account_delete_in_flight_is_not_asked_for_twice() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        // Confirming walks the store, which is the user's own file, so this test
        // stops at the guard that a running delete trips: the button reports once
        // and the second press asks for nothing.
        dialogs.delete_account = DeleteAccount {
            id: Uuid::new_v4(),
            name: "Conic".to_owned(),
            deleting: true,
        };
        raise(&mut shared, Dialog::DeleteAccount);

        let _ = dialogs.update(
            Message::DeleteAccount(DeleteAccountMessage::Confirm),
            &mut shared,
        );

        assert_eq!(shared.dialogs.open, Some(Dialog::DeleteAccount));

        let _ = dialogs.update(
            Message::DeleteAccount(DeleteAccountMessage::Cancel),
            &mut shared,
        );
        assert!(!shared.dialogs.any(), "the credentials are kept");
    }

    #[test]
    fn a_confirmed_stop_clears_the_id_it_acts_on() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        dialogs.raise_stop_game(&mut shared, "test-instance");

        assert_eq!(shared.dialogs.open, Some(Dialog::ConfirmStopGame));
        assert_eq!(dialogs.stop_game, "test-instance");

        // No session is running in this test, so a stop finds nothing to end; the
        // id is taken all the same, so a second press cannot stop someone else.
        let _ = dialogs.update(Message::StopGame(StopGameMessage::Confirm), &mut shared);

        assert!(!shared.dialogs.any());
        assert!(dialogs.stop_game.is_empty());
    }

    #[test]
    fn cancelling_a_task_prompt_reports_the_task_and_drops_the_subject() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        dialogs.raise_cancel_task(&mut shared, 7);

        assert_eq!(shared.dialogs.open, Some(Dialog::ConfirmCancelTask));
        assert_eq!(
            dialogs.cancel_task.as_ref().map(|pending| pending.id),
            Some(7)
        );

        let _ = dialogs.update(Message::CancelTask(CancelTaskMessage::Confirm), &mut shared);

        assert!(dialogs.cancel_task.is_none());
        assert!(!shared.dialogs.any());

        // The "keep waiting" button drops the pending task too: a later confirm
        // must not stop what this prompt was asking about.
        dialogs.raise_cancel_task(&mut shared, 9);
        let _ = dialogs.update(Message::CancelTask(CancelTaskMessage::Cancel), &mut shared);
        assert!(dialogs.cancel_task.is_none());
        assert!(!shared.dialogs.any());
    }

    #[test]
    fn a_refused_launch_shows_its_reason_and_going_back_closes_it() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        shared.navigation.navigate(Screen::Launch);
        dialogs.raise_launch_error(&mut shared, LaunchError::NoSuitableJava);

        assert_eq!(shared.dialogs.open, Some(Dialog::LaunchErrors));
        assert_eq!(dialogs.launch_error, Some(LaunchError::NoSuitableJava));

        let _ = dialogs.update(
            Message::LaunchError(LaunchErrorMessage::CancelLaunch),
            &mut shared,
        );

        assert!(!shared.dialogs.any());
        assert!(dialogs.launch_error.is_none());
        assert_eq!(shared.navigation.current, Screen::Game, "back to the list");
        assert!(shared.navigation.back);
    }

    #[test]
    fn the_credits_list_keeps_both_of_its_halves() {
        let licenses = Licenses::load();

        assert!(!licenses.crates.is_empty(), "the launcher links crates");
        assert!(!licenses.fonts.is_empty(), "and embeds typefaces");

        let mut dialogs = DialogState::new();
        assert_eq!(dialogs.licenses.crates, licenses.crates);
        dialogs.licenses = licenses;
        assert!(
            dialogs
                .licenses
                .crates
                .iter()
                .all(|row| !row.url.is_empty())
        );
    }

    #[test]
    fn escape_and_the_number_keys_drive_the_current_confirmation() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();

        dialogs.raise_stop_game(&mut shared, "test-instance");
        let _ = dialogs.cancel_current(&mut shared);
        assert!(!shared.dialogs.any());

        dialogs.open_delete_save(&mut shared, "test-instance", "New World", "New World");
        let _ = dialogs.shortcut(2, &mut shared);
        assert!(!shared.dialogs.any(), "2 presses the cancel button");
    }

    #[test]
    fn a_confirmation_can_stay_mounted_for_its_leave() {
        let mut shared = shared();
        let mut dialogs = DialogState::new();
        dialogs.raise_cancel_task(&mut shared, 7);

        let generation = dialogs.begin_leave(Dialog::ConfirmCancelTask);
        shared.dialogs.close();

        let view = dialogs.view(&shared);
        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
        drop(view);

        // A newer close's timer must not unmount the dialog it did not start.
        dialogs.settle_leave(generation.wrapping_add(1));
        assert!(dialogs.leaving.is_some());
        dialogs.settle_leave(generation);
        assert!(dialogs.leaving.is_none());
    }

    #[test]
    fn the_layer_draws_a_full_window() {
        let shared = shared();
        let dialogs = DialogState::new();

        let view = dialogs.view(&shared);

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }
}
