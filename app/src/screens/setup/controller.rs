// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The first-run wizard's controller — the platform answer its Java step asks
//! for, the folder chooser behind its storage rows, the two "create the latest
//! instance" flows on its last step, and the two ways out.
//!
//! The step machine is [`crate::screens::setup`]'s: which step is *mounted* lags
//! the one that was *asked for* by the 80ms beat in [`super::step_swap`], and a
//! press that changes a step is the screen's.
//!
//! Three writes the steps make come through this module, since a ported `view` has
//! no change handler to make them in: the language ([`Message::Language`]), the
//! follow-system switch ([`Message::FollowSystem`]) and the Java step's initial
//! scan ([`Setup::step_shown`]); the storage rows' picks are [`StoragePicks`].
//!
//! # What the shell owes
//!
//! * **The routing.** A press reaches this module and the screen: the screen keeps
//!   the step it is on, and this module writes what the screen may not —
//!   `Shared::config`, `storage::LOCATIONS`' bootstrap file, the instance folder.
//!   The wizard's last-step `Next` and its `Close` are [`Message::Finish`] and
//!   [`Message::Skip`] here; the screen's own arms for them are empty on purpose.
//! * **The re-seed.** Every message that answers [`Message::ConfigChanged`] or
//!   [`Message::Picked`] leaves the screen printing the old value:
//!   [`Setup::data`] is what `SetupScreen::set_data` takes, and it keeps the step
//!   the user is standing on.
//! * **The reminder.** [`Setup::screen_changed`] answers [`Message::Abandoned`],
//!   which is [`abandoned_notice`] posted to the notification centre. iced's
//!   `NoticeAction` is a boxed `FnOnce + Send`, so the notice cannot capture the
//!   app; the sender its press posts [`Message::Reopen`] through is the shell's,
//!   as it is for every notice action in this frontend
//!   (`services::notifications::task_action` is the other end of that seam).
//! * **The navigation.** [`Setup::finish`], [`Setup::skip`] and [`Message::Reopen`]
//!   write `Shared::navigation`, and [`Message::LeftWizard`] is the hook the shell
//!   applies its screen swap on — the same work its own `Navigate` does.
//! * **The instance list.** The last step asks for a refresh so the new instance is
//!   there when the game screen is next drawn. The game
//!   screen reads the store when it is entered, which is where the wizard ends, so
//!   there is nothing to ask: [`Message::Created`] only fills the button's label.
//! * **The first run.** `main.rs` opened on the wizard when
//!   `config.setup_completed` was false. That is the shell's, and it is
//!   `Shared::config.setup_completed` here.
//!
//! # Gaps
//!
//! * The folder chooser is a standalone panel rather than a sheet over the
//!   window; the async entry points are what keep the event loop out of `rfd`'s
//!   nested modal
//!   loop, which is kept. Attaching it needs the platform handle, which iced only
//!   lends inside `iced::window::run`; the panel is centered on the screen instead
//!   of on the window until then.
//! * [`Setup::finish`] and [`Setup::skip`] write `config.toml` and the bootstrap
//!   file at their real paths, so no test sends them: what they are built from —
//!   [`StoragePicks::overrides`], [`move_contents`] — is what is tested.
//! * `skip` raises the reminder itself ([`Message::Abandoned`] chained after the
//!   save), which is why [`Setup::settle`] runs first: the visit had its say, and
//!   leaving it is not a second report.

// The shell that routes these messages is the composition root, which has not
// wired the controllers yet; the allow goes away with the last area.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use iced::Task;
use instance::{InstanceConfig, InstanceLaunchConfig};
use shared::notification::{Notice, NoticeKind};

use crate::overlays::settings::settings_game;
use crate::overlays::settings::settings_jvm::{self, JavaRuntime};
use crate::screens::Screen;
use crate::screens::setup::account as setup_account;
use crate::screens::setup::setup_storage::PickStorage;
use crate::screens::setup::{ImportState, Step, WizardData};
use crate::shared::Shared;

/// The chooser's title, left untranslated: a native panel is the platform's own
/// chrome rather than the interface.
const PICK_PROMPT: &str = "Select a folder";

/// Which end of the Mojang manifest a wizard-created instance is built on —
/// `latest.release` or `latest.snapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Release,
    Snapshot,
}

impl Channel {
    /// The name the button carries, and the name the instance is created under.
    fn name(self, lang: crate::i18n::Lang) -> &'static str {
        match self {
            Self::Release => crate::i18n::setup::setup_import_instances::latest_release_in(lang),
            Self::Snapshot => crate::i18n::setup::setup_import_instances::latest_snapshot_in(lang),
        }
    }

    /// The channel in a log line.
    const fn slug(self) -> &'static str {
        match self {
            Self::Release => "release",
            Self::Snapshot => "snapshot",
        }
    }
}

/// The wizard's presses and the replies its flows report back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A language tile was pressed: `AppConfig.language = code; changed()`.
    Language(String),
    /// The appearance step's follow-system switch moved.
    FollowSystem(bool),
    /// A theme tile was chosen.
    Theme(&'static str),
    /// A launch-options row.
    Game(settings_game::Message),
    /// A Java-settings row.
    Jvm(settings_jvm::Message),
    /// The add-account step's own messages.
    Account(setup_account::Message),
    /// The account list needs re-reading after an account was added.
    AccountAdded,
    /// The Java scan answered.
    JavaScanned(Result<Vec<java_discovery::JavaRuntime>, String>),
    /// `create-latest-release` / `-snapshot`.
    Create(Channel),
    /// The manifest fetch and the instance write finished: the version the
    /// instance is on, or why it could not be made.
    Created {
        channel: Channel,
        result: Result<String, String>,
    },
    /// A storage row asked for the folder chooser.
    PickStorage(PickStorage),
    /// The chooser answered; `None` when it was dismissed.
    Picked {
        which: PickStorage,
        path: Option<PathBuf>,
    },
    /// The last step's forward button: `finish`.
    Finish,
    /// The header's close, which is `skip`.
    Skip,
    /// The "return to setup" notice was pressed.
    Reopen,
    /// The visit ran out without finishing or skipping, so the reminder is due.
    Abandoned,
    /// A setting this module wrote. `AppConfig.changed()` re-resolved what the
    /// config decides and armed its write-back; both are `crate::services::config`'s,
    /// so the shell routes this there.
    ConfigChanged,
    /// The wizard is over and `Shared::navigation` already names the game screen.
    LeftWizard,
}

/// `SetupWizardState`, and the visit it belongs to.
pub struct Setup {
    /// Whether the visit on screen ended through `finish` or `skip`.
    ///
    /// The persisted `config.setup_completed` cannot stand in for this: the
    /// wizard is reopened from the settings drawer, so on a configured launcher
    /// it is already true when the visit starts.
    settled: bool,
    /// The "latest release" button: `creating-release`, `release-error` and
    /// `created-release`.
    release: Creating,
    /// …and its snapshot twin.
    snapshot: Creating,
    /// The three storage rows.
    picks: StoragePicks,
    /// Whether the storage step has been answered, read once at construction
    /// and moved by `finish` / `skip` so projecting the screen does not touch
    /// the bootstrap file on every keystroke.
    storage_configured: bool,
    /// Whether the Java step's `init` has run this visit.
    java_checked: bool,
    /// The add-account step's flows.
    account: setup_account::SetupAccountFlow,
    /// The detected Java runtimes and the scan's state.
    runtimes: Vec<JavaRuntime>,
    scanning: bool,
    scan_error: String,
}

impl Setup {
    /// The wizard with the storage rows printing the layout as it resolves.
    pub fn new() -> Self {
        Self {
            settled: false,
            release: Creating::default(),
            snapshot: Creating::default(),
            picks: StoragePicks::resolved(),
            storage_configured: storage::load_overrides().initialized,
            java_checked: false,
            account: crate::screens::setup::account::SetupAccountFlow::new(),
            runtimes: Vec::new(),
            scanning: false,
            scan_error: String::new(),
        }
    }

    /// What Rust knows that the wizard prints, for `SetupScreen::with_data` and
    /// for the re-seed a press asks for.
    ///
    pub fn data(&self, shared: &Shared) -> WizardData {
        WizardData {
            language: shared.config.language.clone().unwrap_or_default(),
            launcher_location: self.picks.launcher.to_string_lossy().into_owned(),
            minecraft_location: self.picks.minecraft.to_string_lossy().into_owned(),
            instances_location: self.picks.instances.to_string_lossy().into_owned(),
            follow_system: shared.config.appearance.theme_follow_system,
            jvm_auto_install_supported: jvm_auto_install_supported(),
            storage_configured: self.storage_configured,
            import: ImportState {
                creating_release: self.release.running,
                creating_snapshot: self.snapshot.running,
                release_error: self.release.failed,
                snapshot_error: self.snapshot.failed,
                created_release: self.release.version.clone(),
                created_snapshot: self.snapshot.version.clone(),
            },
            account: self.account.data(&shared.accounts),
            launch_width: shared.config.launch.width.to_string(),
            launch_height: shared.config.launch.height.to_string(),
            max_memory: shared.config.launch.max_memory.to_string(),
            java_runtimes: self.runtimes.clone(),
            java_scanning: self.scanning,
            java_scan_error: self.scan_error.clone(),
        }
    }

    /// Applies a press or a reply.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Language(code) => {
                shared.config.language = Some(code);

                Task::done(Message::ConfigChanged)
            }
            Message::FollowSystem(follow_system) => {
                shared.config.appearance.theme_follow_system = follow_system;
                // `Theme.transitions-enabled = true`: the switch moved because
                // the user moved it, so the palette fades to the new flavour
                // instead of being replaced.
                shared.tokens.transitions_enabled = true;

                Task::done(Message::ConfigChanged)
            }
            Message::Theme(theme) => {
                shared.config.appearance.theme = theme.to_owned();
                shared.tokens.transitions_enabled = true;

                Task::done(Message::ConfigChanged)
            }
            Message::Game(message) => {
                apply_game(message, shared);

                Task::done(Message::ConfigChanged)
            }
            Message::Jvm(message) => self.apply_jvm(message, shared),
            Message::Account(setup_account::Message::Added) => Task::done(Message::AccountAdded),
            Message::Account(message) => self.account.update(message, shared).map(Message::Account),
            Message::AccountAdded => Task::none(),
            Message::JavaScanned(result) => {
                self.scanning = false;
                match result {
                    Ok(runtimes) => {
                        let disabled = &shared.config.disabled_java_runtime;
                        self.runtimes = runtimes
                            .into_iter()
                            .map(|runtime| java_row(runtime, disabled))
                            .collect();
                        self.scan_error.clear();
                    }
                    Err(error) => {
                        self.runtimes.clear();
                        self.scan_error = error;
                    }
                }

                Task::none()
            }
            Message::Create(channel) => self.create_latest(channel, shared),
            Message::Created { channel, result } => {
                let state = self.channel_mut(channel);
                state.running = false;
                match result {
                    Ok(version) => {
                        state.version = version;
                        state.failed = false;
                    }
                    Err(error) => {
                        log::error!(
                            "failed to create the latest {} instance: {error}",
                            channel.slug()
                        );
                        state.failed = true;
                    }
                }

                Task::none()
            }
            Message::PickStorage(which) => self.pick_storage(which),
            Message::Picked { which, path } => {
                if let Some(path) = path {
                    self.picks.set(which, path);
                }

                Task::none()
            }
            Message::Finish => self.finish(shared),
            Message::Skip => self.skip(shared),
            Message::Reopen => {
                shared.navigation.navigate(Screen::Setup);

                Task::none()
            }
            // The three the shell answers: the notice it posts, the copy of the
            // config it re-resolves, and the screen swap it plays.
            Message::Abandoned | Message::ConfigChanged | Message::LeftWizard => Task::none(),
        }
    }

    /// `Navigation.screen-changed` for the wizard: entering starts a fresh visit,
    /// and leaving one that neither finished nor skipped answers the reminder.
    ///
    /// Every way off the screen comes through here — the title bar's home button
    /// and settings gear, the palette, Escape — which is why the reminder is
    /// raised once, here, rather than at each of them.
    pub fn screen_changed(&mut self, from: Screen, to: Screen) -> Option<Message> {
        if to == Screen::Setup {
            self.settled = false;
            // The step runs its initial work once per visit; this is that moment one
            // level up.
            self.java_checked = false;
            self.account.reset();
            // Stored picks are only committed on `finish`; an abandoned visit's
            // rows go back to the roots the launcher actually uses.
            self.picks = StoragePicks::resolved();

            return None;
        }

        if from == Screen::Setup {
            self.account.close();
            if !self.settled {
                return Some(Message::Abandoned);
            }
        }

        None
    }

    /// The add-account step was mounted: bind its browser listener when the
    /// Microsoft screen is the one showing.
    pub fn account_mounted(&mut self, shared: &Shared) -> Task<Message> {
        self.account
            .update(setup_account::Message::Mounted, shared)
            .map(Message::Account)
    }

    /// Leaving the add-account step: stop its flows and release the listener.
    pub fn close_account(&mut self, shared: &Shared) -> Task<Message> {
        self.account
            .update(setup_account::Message::Close, shared)
            .map(Message::Account)
    }

    /// The Java step's `init`: on a platform that cannot download a runtime,
    /// `prefer-mojang-java` is turned off, once per visit.
    ///
    /// `SetupScreen::shown` is what the caller passes, since a `view` has no
    /// `init` of its own.
    pub fn step_shown(&mut self, step: Step, shared: &mut Shared) -> Task<Message> {
        if step != Step::JavaSettings || self.java_checked {
            return Task::none();
        }
        self.java_checked = true;

        let mut tasks = vec![self.rescan_java()];
        if !jvm_auto_install_supported() && shared.config.prefer_mojang_java {
            shared.config.prefer_mojang_java = false;
            tasks.push(Task::done(Message::ConfigChanged));
        }

        Task::batch(tasks)
    }

    /// `AppConfig.rescan-java()`.
    fn rescan_java(&mut self) -> Task<Message> {
        if self.scanning {
            return Task::none();
        }
        self.scanning = true;
        self.scan_error.clear();

        let options = java_discovery::ScanOptions {
            extra_home_dirs: Vec::new(),
            managed_dirs: vec![storage::LOCATIONS.minecraft.runtime.clone()],
        };

        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    java_discovery::scan_java_runtimes_cached(&options)
                        .map(|result| {
                            result
                                .runtimes
                                .into_iter()
                                .filter(|runtime| !runtime.is_managed)
                                .collect::<Vec<_>>()
                        })
                        .map_err(|error| error.to_string())
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            },
            Message::JavaScanned,
        )
    }

    /// `SettingsJvm`'s write-backs.
    fn apply_jvm(&mut self, message: settings_jvm::Message, shared: &mut Shared) -> Task<Message> {
        match message {
            settings_jvm::Message::PreferMojangJava(prefer) => {
                shared.config.prefer_mojang_java = prefer;
            }
            settings_jvm::Message::SetJavaEnabled { path, enabled } => {
                let disabled = &mut shared.config.disabled_java_runtime;
                if enabled {
                    disabled.retain(|candidate| candidate != &path);
                } else if !disabled.iter().any(|candidate| candidate == &path) {
                    disabled.push(path.clone());
                }
                for runtime in &mut self.runtimes {
                    if runtime.path == path {
                        runtime.enabled = enabled;
                    }
                }
            }
            settings_jvm::Message::RescanJava => return self.rescan_java(),
        }

        Task::done(Message::ConfigChanged)
    }

    /// Opens the folder chooser for one storage row, starting at the path the row
    /// prints.
    ///
    /// Nothing is written: the wizard commits the whole storage choice in
    /// [`Self::finish`], because a launcher-data change moves `config.toml` and
    /// the process has to restart into the new location.
    fn pick_storage(&self, which: PickStorage) -> Task<Message> {
        // The dialog is built here, on the event loop's thread, and the answer is
        // what the task waits for: `rfd`'s blocking entry points would run their
        // own modal loop inside the click that opened them.
        let dialog = rfd::AsyncFileDialog::new()
            .set_title(PICK_PROMPT)
            .set_directory(self.picks.get(which))
            .pick_folder();

        Task::perform(dialog, move |chosen| Message::Picked {
            which,
            path: chosen.map(|handle| handle.path().to_path_buf()),
        })
    }

    /// Fetches the manifest, then writes the instance.
    ///
    /// The button is disabled while this runs and dead once it has failed, so it
    /// is never reached twice for one channel; the flags are checked anyway, since
    /// a second run would race the first one's write into the same instance
    /// folder.
    fn create_latest(&mut self, channel: Channel, shared: &Shared) -> Task<Message> {
        // The name is resolved here rather than on the worker: the catalogue is
        // the event loop's.
        let name = channel.name(shared.i18n).to_owned();
        let state = self.channel_mut(channel);
        if state.running || state.failed {
            return Task::none();
        }
        state.running = true;

        Task::perform(
            async move {
                // The domain's futures are tokio's (`tokio::fs`, the shared HTTP
                // client) and iced's executor is not a tokio runtime, so the work
                // is spawned onto the process's own. A panic there comes back as a
                // join error, which the button reports like any other failure.
                crate::support::runtime::spawn(create(channel, name))
                    .await
                    .unwrap_or_else(|error| Err(error.to_string()))
            },
            move |result| Message::Created { channel, result },
        )
    }

    fn channel_mut(&mut self, channel: Channel) -> &mut Creating {
        match channel {
            Channel::Release => &mut self.release,
            Channel::Snapshot => &mut self.snapshot,
        }
    }

    /// Commits the storage choice and marks the wizard done. The in-memory config
    /// is written into the new launcher directory and the data the rest of the
    /// wizard wrote — accounts most of all — is moved there beside it, before the
    /// process restarts, so no step is lost.
    pub fn finish(&mut self, shared: &mut Shared) -> Task<Message> {
        self.settle();
        self.account.close();

        let resolved = StoragePicks::resolved();
        let mut overrides = self.picks.overrides(&resolved);
        let changed = overrides.launcher.is_some()
            || overrides.minecraft.is_some()
            || overrides.instances.is_some();

        shared.config.setup_completed = true;

        // The config goes to the new launcher directory before the old one is
        // moved, so it is the copy with `setup_completed` (and the language) in it
        // that survives the restart; the move then skips the file that already
        // exists.
        if let Some(new_launcher) = &overrides.launcher
            && let Err(error) =
                config::save_config_to(&new_launcher.join("config.toml"), &shared.config)
        {
            log::error!("failed to write the config to the new location: {error}");
        }
        if let Some(new_launcher) = &overrides.launcher
            // `logs` may hold the file the logger has open, and `locations.toml` is
            // the bootstrap pointer itself — which sits inside the default launcher
            // root and must stay at the platform anchor, not move with the data.
            && let Err(error) = move_contents(
                &storage::LOCATIONS.launcher.root,
                new_launcher,
                &["logs", "locations.toml"],
            )
        {
            log::error!("failed to move the launcher data: {error}");
        }
        if let Some(new_minecraft) = &overrides.minecraft
            && let Err(error) =
                move_contents(&storage::LOCATIONS.minecraft.root, new_minecraft, &[])
        {
            log::error!("failed to move the Minecraft install: {error}");
        }
        if let Some(new_instances) = &overrides.instances
            && let Err(error) =
                move_contents(&storage::LOCATIONS.instances.root, new_instances, &[])
        {
            log::error!("failed to move the instances: {error}");
        }

        // Mark the storage step answered even when nothing moved, so reopening the
        // wizard does not ask about storage again.
        overrides.initialized = true;
        self.storage_configured = true;
        if let Err(error) = storage::save_overrides(&overrides) {
            log::error!("failed to save the storage locations: {error}");
        }

        if changed {
            // A launcher-root change already wrote the config into the new
            // directory; any other move leaves the current config file as the
            // one the next run reads.
            if overrides.launcher.is_none() {
                crate::services::config::save(shared);
            }
            // The new roots only take effect on the next start.
            if crate::support::process::relaunch() {
                return iced::exit();
            }

            // Without a child to hand over to, the wizard stays done and the
            // screen the user asked for is drawn from the roots this process
            // still has.
            return self.leave(shared);
        }

        crate::services::config::save(shared);

        self.leave(shared)
    }

    /// Marks the wizard done without applying a pending choice: the user gets the
    /// defaults (or whatever storage was already configured), and the picks made
    /// in the skipped session are discarded because nothing was ever written for
    /// them.
    pub fn skip(&mut self, shared: &mut Shared) -> Task<Message> {
        self.settle();
        self.account.close();

        shared.config.setup_completed = true;

        // Mark the storage step answered. Skipping keeps the current/default
        // roots, but the wizard should not offer to change them again.
        let mut overrides = storage::load_overrides();
        overrides.initialized = true;
        self.storage_configured = true;
        if let Err(error) = storage::save_overrides(&overrides) {
            log::error!("failed to save the storage locations: {error}");
        }
        crate::services::config::save(shared);

        self.leave(shared).chain(Task::done(Message::Abandoned))
    }

    /// The wizard is over: the game screen is where the last step ends.
    fn leave(&mut self, shared: &mut Shared) -> Task<Message> {
        shared.navigation.navigate(Screen::Game);

        Task::done(Message::LeftWizard)
    }

    /// The visit had its say: `finish` committed it and `skip` raised the reminder
    /// itself, so neither is reported a second time as abandoned.
    fn settle(&mut self) {
        self.settled = true;
    }
}

impl Default for Setup {
    fn default() -> Self {
        Self::new()
    }
}

/// The reminder a visit that ended without finishing or skipping raises.
///
/// `reopen` is the press: iced's `NoticeAction` is a boxed `FnOnce + Send`, so it
/// cannot capture the app, and the shell passes whatever sends
/// [`Message::Reopen`] into its own queue.
pub fn abandoned_notice(reopen: impl FnOnce() + Send + 'static) -> Notice {
    Notice::new(NoticeKind::SetupSkipped).on_click(reopen)
}

/// Whether this machine can have a Java runtime downloaded for it.
///
/// The Mojang runtimes are published for x86-64 and arm64 on Windows and macOS,
/// and for x86-64 only on Linux.
fn jvm_auto_install_supported() -> bool {
    let platform = &platform::PLATFORM_INFO;

    match platform.os_family {
        platform::OsFamily::Windows | platform::OsFamily::Macos => matches!(
            platform.arch,
            platform::OsArch::X64 | platform::OsArch::Aarch64
        ),
        platform::OsFamily::Linux => platform.arch == platform::OsArch::X64,
    }
}

/// One of the two "create the latest instance" buttons.
#[derive(Debug, Clone, Default)]
struct Creating {
    /// `creating-release` / `creating-snapshot`.
    running: bool,
    /// `release-error` / `snapshot-error`: never cleared, so a failed attempt stays
    /// red for the rest of the session.
    failed: bool,
    /// `created-release` / `created-snapshot`: the version the instance is on, or
    /// empty. The button reads it as its label.
    version: String,
}

/// The three storage rows, in the order they are drawn.
#[derive(Debug, Clone)]
struct StoragePicks {
    launcher: PathBuf,
    minecraft: PathBuf,
    instances: PathBuf,
}

impl StoragePicks {
    /// The rows as the resolved layout prints them, which is where the chooser
    /// starts.
    fn resolved() -> Self {
        Self {
            launcher: storage::LOCATIONS.launcher.root.clone(),
            minecraft: storage::LOCATIONS.minecraft.root.clone(),
            instances: storage::LOCATIONS.instances.root.clone(),
        }
    }

    fn get(&self, which: PickStorage) -> &Path {
        match which {
            PickStorage::Launcher => &self.launcher,
            PickStorage::Minecraft => &self.minecraft,
            PickStorage::Instances => &self.instances,
        }
    }

    fn set(&mut self, which: PickStorage, path: PathBuf) {
        let row = match which {
            PickStorage::Launcher => &mut self.launcher,
            PickStorage::Minecraft => &mut self.minecraft,
            PickStorage::Instances => &mut self.instances,
        };
        *row = path;
    }

    /// The overrides the rows ask for: each row that differs from the root
    /// `resolved` names becomes an override, an unchanged one stays absent.
    fn overrides(&self, resolved: &Self) -> storage::LocationOverrides {
        fn difference(picked: &Path, resolved: &Path) -> Option<PathBuf> {
            (picked != resolved).then(|| picked.to_path_buf())
        }

        storage::LocationOverrides {
            // `initialized` is the two ways out's to answer, not the rows'.
            initialized: false,
            launcher: difference(&self.launcher, &resolved.launcher),
            minecraft: difference(&self.minecraft, &resolved.minecraft),
            instances: difference(&self.instances, &resolved.instances),
        }
    }
}

/// The version the manifest's requested channel names, then the instance on it.
async fn create(channel: Channel, name: String) -> Result<String, String> {
    let version = install::get_minecraft_version_list()
        .await
        .map(|manifest| match channel {
            Channel::Release => manifest.latest.release,
            Channel::Snapshot => manifest.latest.snapshot,
        })
        .map_err(|error| error.to_string())?;

    create_instance(&name, &version).await?;

    // The version, not the new instance's id, is what the button shows
    // afterwards.
    Ok(version)
}

/// Writes the instance with the launch config the wizard uses. No `id`, so the
/// instance crate derives one from the name.
async fn create_instance(name: &str, version: &str) -> Result<(), String> {
    let mut config = InstanceConfig::new(name, version);
    config.launch_config = InstanceLaunchConfig {
        enable_instance_specific_settings: false,
        ..InstanceLaunchConfig::default()
    };

    instance::create_instance(config, None)
        .await
        .map(|_id| ())
        .map_err(|error| error.to_string())
}

/// Moves every entry of `from` into `to`, leaving `skip_entries` behind.
///
/// A same-filesystem move is a `rename`; a cross-device one is a copy followed by
/// a delete. An entry the destination already has is left where it is rather than
/// overwritten — the config the caller just wrote is the case that matters.
fn move_contents(from: &Path, to: &Path, skip_entries: &[&str]) -> std::io::Result<()> {
    if from == to {
        return Ok(());
    }
    if to.starts_with(from) || from.starts_with(to) {
        // Moving a directory into itself, or into a child of itself, would
        // recurse. The picker usually prevents this; a warned no-op is enough for
        // the odd case it does not.
        log::warn!(
            "not moving nested locations ({} and {})",
            from.display(),
            to.display()
        );

        return Ok(());
    }

    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skip_entries
            .iter()
            .any(|skipped| name.to_string_lossy() == *skipped)
        {
            continue;
        }
        let destination = to.join(&name);
        if destination.exists() {
            continue;
        }
        let source = entry.path();
        if std::fs::rename(&source, &destination).is_ok() {
            continue;
        }
        copy_recursively(&source, &destination)?;
        if source.is_dir() {
            std::fs::remove_dir_all(&source)?;
        } else {
            std::fs::remove_file(&source)?;
        }
    }

    Ok(())
}

fn copy_recursively(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy_recursively(&entry.path(), &to.join(entry.file_name()))?;
        }
    } else {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from, to)?;
    }

    Ok(())
}

/// Applies one launch-options row to the config.
fn apply_game(message: settings_game::Message, shared: &mut Shared) {
    use settings_game::Message as Game;

    let launch = &mut shared.config.launch;
    match message {
        Game::LaunchWidth(width) => {
            if let Some(width) = parse_usize(&width) {
                launch.width = width;
            }
        }
        Game::LaunchHeight(height) => {
            if let Some(height) = parse_usize(&height) {
                launch.height = height;
            }
        }
        Game::LaunchFullscreen(fullscreen) => launch.fullscreen = fullscreen,
        Game::QuitAfterLaunch(quit) => launch.quit_app_after_launch = quit,
        Game::AutoMemory(auto) => launch.auto_memory = auto,
        Game::MaxMemory(memory) => {
            if let Some(memory) = parse_usize(&memory) {
                launch.max_memory = memory;
            }
        }
        Game::Gc(collector) => launch.gc = crate::services::config::gc_from_str(&collector),
        Game::ExtraJvmArgs(args) => launch.extra_jvm_args = args,
        Game::ExtraMcArgs(args) => launch.extra_mc_args = args,
        Game::ExtraClassPaths(paths) => launch.extra_class_paths = paths,
        Game::BeforeLaunch(command) => launch.execute_before_launch = command,
        Game::WrapCommand(command) => launch.wrap_command = command,
        Game::AfterLaunch(command) => launch.execute_after_launch = command,
        Game::IgnoreInvalidCerts(ignore) => launch.ignore_invalid_minecraft_certificates = ignore,
        Game::IgnorePatchDiscrepancies(ignore) => launch.ignore_patch_discrepancies = ignore,
        Game::SkipFileCheck(skip) => launch.skip_check_files = skip,
        Game::ResetAdvanced => {
            let defaults = config::launch::LaunchConfig::default();
            let launch = &mut shared.config.launch;
            launch.gc = defaults.gc;
            launch.extra_jvm_args = defaults.extra_jvm_args;
            launch.extra_mc_args = defaults.extra_mc_args;
            launch.extra_class_paths = defaults.extra_class_paths;
            launch.wrap_command = defaults.wrap_command;
            launch.execute_before_launch = defaults.execute_before_launch;
            launch.execute_after_launch = defaults.execute_after_launch;
            launch.ignore_invalid_minecraft_certificates =
                defaults.ignore_invalid_minecraft_certificates;
            launch.ignore_patch_discrepancies = defaults.ignore_patch_discrepancies;
        }
    }
}

/// `"854"` to `854`; a non-numeric edit keeps the previous value.
fn parse_usize(text: &str) -> Option<usize> {
    text.trim().parse().ok()
}

/// Formats one scanned runtime as the row `SettingsJvm` draws.
fn java_row(runtime: java_discovery::JavaRuntime, disabled: &[String]) -> JavaRuntime {
    let path = runtime.path.to_string_lossy().to_string();
    let display_path = if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        rest.to_owned()
    } else {
        path.clone()
    };

    JavaRuntime {
        major: runtime.major_version.to_string(),
        vendor: runtime.vendor.display_name().to_owned(),
        version: runtime.version,
        arch: runtime.arch.display_name().to_owned(),
        display_path,
        enabled: !disabled.iter().any(|candidate| candidate == &path),
        path,
    }
}

use crate::screens::Message as ScreenMessage;
use crate::screens::ScreenContext;
use crate::screens::Screens;
use crate::services::Services;
use crate::shell::Message as ShellMessage;

impl Screens {
    /// Rebuilds the wizard's projection from the controller and the config.
    pub(crate) fn sync_setup_screen(&mut self, shared: &Shared) {
        let data = self.setup_binding.data(shared);
        self.setup.set_data(data);
    }

    /// Posts the reminder for a visit that ended without finishing or skipping.
    pub(crate) fn push_setup_reminder(&mut self, services: &mut Services) -> Task<ShellMessage> {
        let notice = crate::screens::setup::controller::abandoned_notice(
            crate::screens::setup::request_reopen,
        );

        services
            .notifications
            .push(notice)
            .map(ShellMessage::Notifications)
    }

    /// The wizard's press, as its binding names it.
    ///
    /// `None` for the ones the screen owns: the step machine, the two halves of
    /// the beat, and the add-account step, which is its own flow.
    pub(crate) fn route_setup(
        &self,
        message: crate::screens::setup::Message,
        was_first_step: bool,
        was_last_step: bool,
    ) -> Option<crate::screens::setup::controller::Message> {
        use crate::screens::setup::Message as Wizard;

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
        inner: crate::screens::setup::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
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
            .map(ShellMessage::Screens);
        let mut tasks = vec![task];

        if add_shown_before
            && !matches!(
                self.setup.requested(),
                crate::screens::setup::Step::AddAccount
            )
        {
            let close = self
                .setup_binding
                .close_account(&*cx.shared)
                .map(|inner| ShellMessage::Screens(ScreenMessage::Wizard(inner)));
            tasks.push(close);
        }

        let shown_after = self.setup.shown();
        if shown_after != shown_before {
            match shown_after {
                crate::screens::setup::Step::JavaSettings => {
                    let task = self
                        .setup_binding
                        .step_shown(crate::screens::setup::Step::JavaSettings, &mut *cx.shared)
                        .map(|inner| ShellMessage::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                crate::screens::setup::Step::AddAccount => {
                    let task = self
                        .setup_binding
                        .account_mounted(&*cx.shared)
                        .map(|inner| ShellMessage::Screens(ScreenMessage::Wizard(inner)));
                    tasks.push(task);
                }
                _ => {}
            }
        }

        if let Some(binding) = self.route_setup(inner, was_first_step, was_last_step) {
            let task = self
                .setup_binding
                .update(binding, &mut *cx.shared)
                .map(|inner| ShellMessage::Screens(ScreenMessage::Wizard(inner)));
            tasks.push(task);
        }

        self.sync_setup_screen(cx.shared);

        Task::batch(tasks)
    }

    pub(crate) fn setup_binding_message(
        &mut self,
        inner: crate::screens::setup::controller::Message,
        cx: &mut ScreenContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::screens::setup::controller::Message as Binding;

        let config_changed = matches!(&inner, Binding::ConfigChanged);
        let account_added = matches!(&inner, Binding::AccountAdded);
        let abandoned = matches!(&inner, Binding::Abandoned);
        let created = matches!(&inner, Binding::Created { result: Ok(_), .. });

        let task = self
            .setup_binding
            .update(inner, &mut *cx.shared)
            .map(|inner| ShellMessage::Screens(ScreenMessage::Wizard(inner)));
        let mut tasks = vec![task];

        if config_changed {
            tasks.push(Task::done(ShellMessage::ConfigChanged));
        }
        if account_added {
            tasks.push(
                crate::services::accounts::added(&mut *cx.shared).map(ShellMessage::Accounts),
            );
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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    use super::{
        Channel, Creating, Message, Setup, StoragePicks, abandoned_notice,
        jvm_auto_install_supported, move_contents,
    };
    use crate::screens::Screen;
    use crate::screens::setup::Step;
    use crate::screens::setup::setup_storage::PickStorage;
    use crate::shared::Shared;

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    fn rows() -> StoragePicks {
        StoragePicks {
            launcher: PathBuf::from("/tmp/conic-setup/launcher"),
            minecraft: PathBuf::from("/tmp/conic-setup/minecraft"),
            instances: PathBuf::from("/tmp/conic-setup/instances"),
        }
    }

    /// A wizard whose storage rows are the ones `rows` names, so nothing here
    /// reads the machine's real layout.
    fn setup() -> Setup {
        Setup {
            settled: false,
            release: Creating::default(),
            snapshot: Creating::default(),
            picks: rows(),
            storage_configured: false,
            java_checked: false,
            account: crate::screens::setup::account::SetupAccountFlow::new(),
            runtimes: Vec::new(),
            scanning: false,
            scan_error: String::new(),
        }
    }

    /// A directory of its own, under the OS temp directory.
    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("conic-setup-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&path).ok();
        std::fs::create_dir_all(&path).expect("a temp dir");

        path
    }

    fn write(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("the parent directory");
        }
        std::fs::write(path, contents).expect("a file");
    }

    #[test]
    fn a_row_that_still_prints_the_resolved_root_asks_for_no_override() {
        let overrides = rows().overrides(&rows());

        assert_eq!(overrides, storage::LocationOverrides::default());
        assert!(!overrides.initialized);
    }

    #[test]
    fn only_the_rows_that_moved_become_overrides() {
        let resolved = rows();
        let mut picks = rows();
        picks.set(
            PickStorage::Minecraft,
            PathBuf::from("/mnt/games/minecraft"),
        );

        let overrides = picks.overrides(&resolved);

        assert_eq!(
            overrides.minecraft,
            Some(PathBuf::from("/mnt/games/minecraft"))
        );
        assert_eq!(overrides.launcher, None);
        assert_eq!(overrides.instances, None);
    }

    #[test]
    fn a_picked_folder_moves_its_own_row_and_no_other() {
        let mut shared = shared();
        let mut setup = setup();

        let _ = setup.update(
            Message::Picked {
                which: PickStorage::Instances,
                path: Some(PathBuf::from("/mnt/games/instances")),
            },
            &mut shared,
        );

        let data = setup.data(&shared);
        assert_eq!(data.instances_location, "/mnt/games/instances");
        assert_eq!(data.launcher_location, "/tmp/conic-setup/launcher");
    }

    #[test]
    fn a_dismissed_chooser_leaves_the_row_as_it_was() {
        let mut shared = shared();
        let mut setup = setup();

        let _ = setup.update(
            Message::Picked {
                which: PickStorage::Instances,
                path: None,
            },
            &mut shared,
        );

        assert_eq!(
            setup.data(&shared).instances_location,
            "/tmp/conic-setup/instances"
        );
    }

    #[test]
    fn a_language_tile_writes_the_config_the_tiles_then_read() {
        let mut shared = shared();
        let mut setup = setup();

        let _ = setup.update(Message::Language("ja_jp".to_owned()), &mut shared);

        assert_eq!(shared.config.language.as_deref(), Some("ja_jp"));
        assert_eq!(setup.data(&shared).language, "ja_jp");
    }

    #[test]
    fn the_follow_system_switch_arms_the_palette_fade() {
        let mut shared = shared();
        let mut setup = setup();
        assert!(!shared.tokens.transitions_enabled);

        let _ = setup.update(Message::FollowSystem(false), &mut shared);

        assert!(!shared.config.appearance.theme_follow_system);
        assert!(shared.tokens.transitions_enabled);
    }

    #[test]
    fn the_java_step_turns_auto_install_off_only_where_it_cannot_work() {
        let mut shared = shared();
        let mut setup = setup();
        shared.config.prefer_mojang_java = true;

        let _ = setup.step_shown(Step::JavaSettings, &mut shared);

        assert_eq!(
            shared.config.prefer_mojang_java,
            jvm_auto_install_supported()
        );

        // The visit's `init` runs once, not once per frame the step is drawn.
        shared.config.prefer_mojang_java = true;
        let _ = setup.step_shown(Step::JavaSettings, &mut shared);
        assert!(shared.config.prefer_mojang_java);
    }

    #[test]
    fn another_step_does_not_touch_the_java_setting() {
        let mut shared = shared();
        let mut setup = setup();
        shared.config.prefer_mojang_java = true;

        let _ = setup.step_shown(Step::Language, &mut shared);

        assert!(shared.config.prefer_mojang_java);
        assert!(!setup.java_checked);
    }

    #[test]
    fn a_visit_that_run_out_asks_for_the_reminder_once() {
        let mut setup = setup();

        assert_eq!(setup.screen_changed(Screen::Game, Screen::Setup), None);
        assert_eq!(
            setup.screen_changed(Screen::Setup, Screen::Game),
            Some(Message::Abandoned)
        );

        // Finishing settles the visit, so leaving it is not a second report.
        setup.settle();
        assert_eq!(setup.screen_changed(Screen::Setup, Screen::Game), None);

        // …and the next visit starts unanswered again.
        let _ = setup.screen_changed(Screen::Game, Screen::Setup);
        assert_eq!(
            setup.screen_changed(Screen::Setup, Screen::Game),
            Some(Message::Abandoned)
        );
    }

    #[test]
    fn a_button_that_already_ran_or_failed_is_not_reached_again() {
        let mut shared = shared();
        let mut setup = setup();
        setup.release.failed = true;

        let _ = setup.update(Message::Create(Channel::Release), &mut shared);
        assert!(!setup.release.running, "a failed channel stays dead");

        setup.snapshot.running = true;
        let _ = setup.update(Message::Create(Channel::Snapshot), &mut shared);
        assert_eq!(
            setup.snapshot.version, "",
            "a running one is not started twice"
        );

        // The other channel is untouched by either.
        setup.snapshot.running = false;
        let _ = setup.update(
            Message::Created {
                channel: Channel::Snapshot,
                result: Ok("25w01a".to_owned()),
            },
            &mut shared,
        );
        assert_eq!(setup.snapshot.version, "25w01a");
        assert_eq!(setup.release.version, "");
    }

    #[test]
    fn a_failed_create_keeps_the_button_red() {
        let mut shared = shared();
        let mut setup = setup();
        setup.release.running = true;

        let _ = setup.update(
            Message::Created {
                channel: Channel::Release,
                result: Err("the manifest could not be read".to_owned()),
            },
            &mut shared,
        );

        assert!(!setup.release.running);
        assert!(setup.release.failed);
        assert_eq!(setup.release.version, "");
        // The import step reads the red state and the empty label from here.
        let data = setup.data(&shared);
        assert!(data.import.release_error);
        assert_eq!(data.import.created_release, "");
    }

    #[test]
    fn the_reminder_returns_to_the_wizard_when_it_is_pressed() {
        let pressed = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&pressed);

        let notice = abandoned_notice(move || flag.store(true, Ordering::SeqCst));

        assert_eq!(notice.kind, shared::notification::NoticeKind::SetupSkipped);
        assert!(notice.dismiss_on_click);
        let action = notice.action.expect("the reminder is pressable");
        assert!(!pressed.load(Ordering::SeqCst));
        action();
        assert!(pressed.load(Ordering::SeqCst));
    }

    #[test]
    fn the_move_leaves_the_bootstrap_file_and_the_logs_behind() {
        let root = temp_dir("move");
        let from = root.join("old");
        let to = root.join("new");
        write(&from.join("config.toml"), "setup_completed = true");
        write(&from.join("accounts/accounts.jsonl"), "{}");
        write(&from.join("logs/latest.log"), "a line");
        write(&from.join("locations.toml"), "initialized = false");

        move_contents(&from, &to, &["logs", "locations.toml"]).expect("the move");

        assert_eq!(
            std::fs::read_to_string(to.join("config.toml")).expect("the moved config"),
            "setup_completed = true"
        );
        assert!(to.join("accounts/accounts.jsonl").is_file());
        // The logger's file and the bootstrap pointer stay where they were.
        assert!(from.join("logs/latest.log").is_file());
        assert!(from.join("locations.toml").is_file());
        assert!(!to.join("logs").exists());
        assert!(!to.join("locations.toml").exists());

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn an_entry_the_destination_already_has_stays_where_it_is() {
        let root = temp_dir("collision");
        let from = root.join("old");
        let to = root.join("new");
        write(&from.join("config.toml"), "the one the move would bring");
        write(&to.join("config.toml"), "the one the caller just wrote");

        move_contents(&from, &to, &[]).expect("the move");

        assert_eq!(
            std::fs::read_to_string(to.join("config.toml")).expect("the written config"),
            "the one the caller just wrote"
        );
        assert!(from.join("config.toml").is_file());

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_nested_move_moves_nothing() {
        let root = temp_dir("nested");
        let from = root.join("old");
        write(&from.join("config.toml"), "setup_completed = true");

        move_contents(&from, &from.join("inside"), &[]).expect("a warned no-op");
        move_contents(&from, &from, &[]).expect("the same directory");

        assert!(from.join("config.toml").is_file());
        assert!(!from.join("inside/config.toml").exists());

        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn the_platform_answer_names_the_runtimes_mojang_publishes() {
        // The three families are asked about by name rather than recomputed here,
        // so a change to the question shows up as a failing assertion.
        let supported = jvm_auto_install_supported();
        let platform = &platform::PLATFORM_INFO;

        match platform.os_family {
            platform::OsFamily::Windows | platform::OsFamily::Macos => assert_eq!(
                supported,
                matches!(
                    platform.arch,
                    platform::OsArch::X64 | platform::OsArch::Aarch64
                )
            ),
            platform::OsFamily::Linux => {
                assert_eq!(supported, platform.arch == platform::OsArch::X64);
            }
        }
    }
}
