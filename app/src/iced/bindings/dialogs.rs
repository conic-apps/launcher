// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/dialogs/` and the confirmations' controllers: which prompt is up,
//! what each one names, and what its two buttons do.
//!
//! `globals/dialogs.slint` was one visibility flag per prompt plus a global of
//! form data for every prompt that shows any. [`Shared::dialogs`] is the flags —
//! one [`Dialog`], because the layer draws one prompt at a time — and this module
//! is the form data, the two buttons and the work behind them. The widgets are
//! `iced_ui::components::overlays::dialogs`; what is left here is what the
//! `.slint` kept in Rust.
//!
//! # Where each confirmation's controller went
//!
//! | `.slint` | here |
//! | -------- | ---- |
//! | `main.rs`'s `on_close_requested`, `ConfirmQuitApp` | [`DialogState::close_requested`] and [`Message::Quit`] |
//! | `services/tasks.rs`'s pending cancel | [`DialogState::raise_cancel_task`] and [`Message::StopTask`] |
//! | `screens/game/wiring.rs`'s `stop-game` | [`DialogState::raise_stop_game`] and [`Message::StopGame`] |
//! | `overlays/instance_settings/dialogs.rs`'s delete | [`DialogState::open_delete_instance`] |
//! | `overlays/content/wiring.rs`'s save delete | [`DialogState::open_delete_save`] |
//! | `overlays/account_details/delete.rs` | [`DialogState::open_delete_account`] |
//! | `overlays/settings/mod.rs`'s storage change | [`raise`], then [`Message::RestartRequired`] |
//! | `services/licenses.rs` and the About section | [`Licenses`] and [`Message::Licenses`] |
//! | `screens/launch/ports.rs`'s four refusals | [`DialogState::raise_launch_error`] |
//!
//! The prompts raise themselves through [`raise`] — the `.slint`'s
//! `Dialogs.create-instance-visible = true` — and the ones that name something
//! fill their struct first, because the panel shows an instance, a save, an
//! account or a task that the surface that asked already had.
//!
//! # What stays with another area
//!
//! * The task centre. `ConfirmCancelTask` confirmed reports [`Message::StopTask`]
//!   and stops there: the centre is `usecases::tasks::TaskCenter`, whose one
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
//! * `Dialogs.stop-game-id` was a string beside the flag; here the id is in
//!   [`DialogState::raise_stop_game`]'s field, so a prompt cannot name one
//!   instance and stop another.
//! * `Dialog` carries both `ConfirmDeleteInstance` and a `DeleteInstance`, and
//!   `DeleteSave`/`DeleteAccount` for `…State.visible`, a property none of the
//!   globals ever had. The flags the `.slint` raised are the three
//!   `confirm-delete-…-visible` ones, so the layer reads `ConfirmDeleteInstance`,
//!   `DeleteSave` and `DeleteAccount` — the last because `bindings::accounts`
//!   already closes on it when a removal lands.
//! * `decode_background` also lives in the instance settings overlay, which
//!   draws the same card's picture; the two decodes move together when that
//!   overlay lands.
//! * `play_time` is `format_play_time` and `GameTime.play-time` in one function:
//!   the game screen owns both halves, and this goes with its port.
//!
//! This bin still links Slint until M7: `usecases` reaches `support`, and
//! `support::native` names the Slint component.

// The shell that routes these messages is the composition root, which has not
// wired the binding layer yet; the allow goes away with the last area.
#![allow(dead_code)]

use crate::iced_frontend::i18n::tr;
use crate::iced_frontend::overlays::dialog_root::{DialogRoot, Layer};
use crate::iced_frontend::overlays::dialogs::confirm_cancel_task::{
    ConfirmCancelTask, Message as CancelTaskMessage,
};
use crate::iced_frontend::overlays::dialogs::confirm_delete_account::{
    ConfirmDeleteAccount, Message as DeleteAccountMessage,
};
use crate::iced_frontend::overlays::dialogs::confirm_delete_instance::{
    ConfirmDeleteBody, ConfirmDeleteInstance, Message as DeleteInstanceMessage,
};
use crate::iced_frontend::overlays::dialogs::confirm_delete_save::{
    ConfirmDeleteSave, Message as DeleteSaveMessage,
};
use crate::iced_frontend::overlays::dialogs::confirm_quit_app::{
    ConfirmQuitApp, Message as QuitMessage,
};
use crate::iced_frontend::overlays::dialogs::confirm_stop_game::{
    ConfirmStopGame, Message as StopGameMessage,
};
use crate::iced_frontend::overlays::dialogs::launch_errors::{
    LaunchError, LaunchErrorDialogs, Message as LaunchErrorMessage,
};
use crate::iced_frontend::overlays::dialogs::licenses::{
    LicenseEntry, LicensesDialog, Message as LicensesMessage,
};
use crate::iced_frontend::overlays::dialogs::restart_required::{
    Message as RestartMessage, RestartRequired,
};
use account::Account;

use iced::widget::image::Handle;
use iced::{Element, Task};
use instance::Instance;
use shared::task::TaskId;
use uuid::Uuid;

use crate::iced_frontend::app::Screen;
use crate::iced_frontend::bindings::accounts;
use crate::iced_frontend::shared::{Dialog, Shared};

/// `DeleteInstanceState.warning`, the paragraph above the instance card.
fn delete_instance_warning() -> &'static str {
    tr(
        "ConfirmDeleteInstance",
        "是否确认删除此实例？实例下存档、资源包、Mod 等文件也将永久丢失 (真的很久！)",
    )
}

/// `DeleteInstanceState.playtime-label`.
fn playtime_label() -> &'static str {
    tr("ConfirmDeleteInstance", "游戏时间：")
}

/// How much of the card background's left is faded to transparent, which the
/// decoded pixels carry because neither `.slint` nor iced can mask a picture.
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
    /// The instance's background, decoded for the card.
    InstancePicture { id: String, picture: Option<Handle> },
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
    /// `Licenses`: the credits list, read from the JSON baked into the binary.
    licenses: Licenses,
}

impl DialogState {
    /// The prompts at rest, with the credits list read.
    pub fn new() -> Self {
        Self {
            licenses: Licenses::load(),
            ..Self::default()
        }
    }

    /// `dialog-root.slint`: one dialog per layer, drawn in its declaration order.
    ///
    /// Every ported prompt is mounted on its layer whether it is up or not — a
    /// closed one draws nothing — so the order is fixed here rather than by which
    /// prompt happens to be open.
    pub fn view(&self, shared: &Shared) -> Element<'_, Message> {
        let tokens = shared.tokens;
        let raised = |dialog: Dialog| shared.dialogs.open == Some(dialog);

        let mut delete_body = ConfirmDeleteBody::new()
            .warning(delete_instance_warning())
            .name(&self.delete_instance.name)
            .loader(&self.delete_instance.loader)
            .minecraft_version(&self.delete_instance.minecraft_version)
            .has_background(self.delete_instance.picture.is_some())
            .playtime(&self.delete_instance.playtime)
            .playtime_label(playtime_label())
            .deleting(self.delete_instance.deleting)
            .on_cancel(DeleteInstanceMessage::Cancel)
            .on_confirm(DeleteInstanceMessage::Confirm);

        if let Some(picture) = self.delete_instance.picture.clone() {
            delete_body = delete_body.background(picture);
        }

        // Only `raise_launch_error` raises this layer, and it sets the reason
        // first; a layer raised by hand would otherwise have nothing to draw.
        let launch_error = self.launch_error.unwrap_or(LaunchError::NoAccount);

        DialogRoot::new()
            .layer(
                Layer::ConfirmDeleteInstance,
                ConfirmDeleteInstance::new()
                    .visible(raised(Dialog::ConfirmDeleteInstance))
                    .body(delete_body)
                    .view(tokens)
                    .map(Message::DeleteInstance),
            )
            .layer(
                Layer::LaunchErrors,
                LaunchErrorDialogs::new(launch_error)
                    .visible(raised(Dialog::LaunchErrors))
                    .view(tokens)
                    .map(Message::LaunchError),
            )
            .layer(
                Layer::Licenses,
                LicensesDialog::new()
                    .visible(raised(Dialog::Licenses))
                    .crates(self.licenses.crates.clone())
                    .fonts(self.licenses.fonts.clone())
                    .view(tokens)
                    .map(Message::Licenses),
            )
            .layer(
                Layer::ConfirmDeleteSave,
                ConfirmDeleteSave::new()
                    .visible(raised(Dialog::DeleteSave))
                    .level_name(&self.delete_save.level_name)
                    .folder(&self.delete_save.folder)
                    .deleting(self.delete_save.deleting)
                    .view(tokens)
                    .map(Message::DeleteSave),
            )
            .layer(
                Layer::ConfirmDeleteAccount,
                ConfirmDeleteAccount::new()
                    .visible(raised(Dialog::DeleteAccount))
                    .name(&self.delete_account.name)
                    .deleting(self.delete_account.deleting)
                    .view(tokens)
                    .map(Message::DeleteAccount),
            )
            .layer(
                Layer::ConfirmCancelTask,
                ConfirmCancelTask::new()
                    .visible(raised(Dialog::ConfirmCancelTask))
                    .subject(
                        self.cancel_task
                            .as_ref()
                            .map(|pending| pending.subject.as_str())
                            .unwrap_or_default(),
                    )
                    .view(tokens)
                    .map(Message::CancelTask),
            )
            .layer(
                Layer::ConfirmStopGame,
                ConfirmStopGame::new()
                    .visible(raised(Dialog::ConfirmStopGame))
                    .view(tokens)
                    .map(Message::StopGame),
            )
            .layer(
                Layer::ConfirmQuitApp,
                ConfirmQuitApp::new()
                    .visible(raised(Dialog::ConfirmQuitApp))
                    .view(tokens)
                    .map(Message::Quit),
            )
            .layer(
                Layer::RestartRequired,
                RestartRequired::new()
                    .visible(raised(Dialog::RestartRequired))
                    .view(tokens)
                    .map(Message::RestartRequired),
            )
            .view()
    }

    /// Applies a press or a reply.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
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
                if relaunch() {
                    closed.chain(iced::exit())
                } else {
                    closed
                }
            }
            Message::LaunchError(LaunchErrorMessage::CancelLaunch) => {
                self.launch_error = None;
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
            Message::InstancePicture { id, picture } => {
                // A decode that lands after the prompt moved on belongs to the
                // instance it was started for, not to the one on show.
                if self.delete_instance.id == id {
                    self.delete_instance.picture = picture;
                }

                Task::none()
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

    /// `on_request_cancel` on a task that has run long enough to ask: the prompt
    /// names the task, and confirming reports its id as [`Message::StopTask`].
    pub fn raise_cancel_task(&mut self, shared: &mut Shared, id: TaskId, subject: &str) {
        self.cancel_task = Some(CancelTask {
            id,
            subject: subject.to_owned(),
        });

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
    /// right-click menu both act on, and its picture once it has been decoded.
    pub fn open_delete_instance(
        &mut self,
        shared: &mut Shared,
        instance: &Instance,
    ) -> Task<Message> {
        let playtime = instance::calculate_playtime(&instance.id).unwrap_or_default();
        self.delete_instance = DeleteInstance {
            id: instance.id.clone(),
            name: instance.config.name.clone(),
            loader: loader_name(instance),
            minecraft_version: instance.config.runtime.minecraft.clone(),
            picture: None,
            playtime: play_time(playtime),
            deleting: false,
        };

        raise(shared, Dialog::ConfirmDeleteInstance);

        if !instance.has_background {
            return Task::none();
        }

        let path = instance::get_background_path(&instance.id);
        let id = instance.id.clone();

        Task::perform(async move { decode_background(&path) }, move |picture| {
            Message::InstancePicture { id, picture }
        })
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
                // The store is the only copy of an account, and the `.slint`
                // re-read the one it was looking at for the same reason: a record
                // removed elsewhere leaves the prompt asking about nothing.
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
            // The `.slint` read `Dialogs.stop-game-id` in its `stop-game` handler,
            // which is where it closed the prompt; reading it before closing is
            // the same order.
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

/// Raises `dialog`: what `Dialogs.<flag> = true` was.
pub fn raise(shared: &mut Shared, dialog: Dialog) {
    shared.dialogs.open = Some(dialog);
}

/// The instance the delete prompt is about, as its card and paragraph draw it.
#[derive(Debug, Clone, Default)]
struct DeleteInstance {
    id: String,
    name: String,
    /// The mod loader's display name, empty for a vanilla instance.
    loader: String,
    minecraft_version: String,
    /// The decoded picture, faded at its left edge; absent while it decodes or
    /// when the instance has none.
    picture: Option<Handle>,
    /// `GameTime.play-time`, resolved when the prompt opened.
    playtime: String,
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

/// The task the cancel prompt is about: `TaskState.pending-cancel-subject` and
/// the id `confirm_cancel` reads back.
#[derive(Debug, Clone)]
struct CancelTask {
    id: TaskId,
    subject: String,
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
                log::error!("ui/assets/licenses.json is not readable: {error}");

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
    url: String,
}

impl Row {
    fn entry(self) -> LicenseEntry {
        LicenseEntry::new(self.name, self.version, self.license, self.url)
    }
}

/// `GameTime.play-time(kind, value)` over `format_play_time`'s two halves: the
/// card prints one line, so they are resolved together.
fn play_time(seconds: u64) -> String {
    if seconds < 60 {
        return format!("{seconds} sec");
    }
    let minutes = seconds as f64 / 60.0;
    if minutes < 60.0 {
        return format!("{} min", decimal(minutes));
    }

    format!("{} hr", decimal(minutes / 60.0))
}

/// A number of hours or minutes to one decimal, without a trailing `.0`.
fn decimal(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if rounded.fract().abs() < f64::EPSILON {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded}")
    }
}

/// An instance's background, decoded and faded at its left edge, because neither
/// `.slint` nor iced can put a gradient over a picture.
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

/// `app_config::relaunch`: the next run, carrying the flag that tells it to wait
/// for this process's single-instance claim.
fn relaunch() -> bool {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            log::error!("failed to restart: {error}");

            return false;
        }
    };
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();

    match std::process::Command::new(exe)
        .args(args)
        .env("CONIC_RELAUNCH", "1")
        .spawn()
    {
        Ok(_) => true,
        Err(error) => {
            log::error!("failed to restart: {error}");

            false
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
        assert_eq!(dialogs.delete_instance.minecraft_version, "1.20.1");
        assert_eq!(dialogs.delete_instance.loader, "", "a vanilla instance");
        assert_eq!(dialogs.delete_instance.playtime, "0 sec");
        assert!(dialogs.delete_instance.picture.is_none());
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
        dialogs.raise_cancel_task(&mut shared, 7, "Installing Fabric");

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
        dialogs.raise_cancel_task(&mut shared, 9, "Installing Forge");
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
    fn a_play_time_is_one_line_of_its_own_unit() {
        assert_eq!(play_time(0), "0 sec");
        assert_eq!(play_time(59), "59 sec");
        assert_eq!(play_time(60), "1 min");
        assert_eq!(play_time(90), "1.5 min");
        assert_eq!(play_time(3_600), "1 hr");
        assert_eq!(play_time(5_400), "1.5 hr");
    }

    #[test]
    fn the_layer_draws_a_full_window() {
        let shared = shared();
        let dialogs = DialogState::new();

        let view = dialogs.view(&shared);

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }
}
