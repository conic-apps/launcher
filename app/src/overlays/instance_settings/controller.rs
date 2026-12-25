// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The per-instance settings overlay, from the read that opens it to the write of
//! every edit.
//!
//! The instance being edited and its editable values are kept here, both rather
//! than in `Shared`, because an overlay's draft is not state another surface may
//! read. Numbers are strings because the inputs edit text, and every edit is
//! collected back into an `InstanceConfig` and written to `instance.toml` 400ms
//! later:
//!
//! * [`Form`] is the draft. It is text where the overlay edits text, and
//!   [`Form::collect`] writes it back into the config the
//!   overlay opened with, so the fields the overlay does not show — the icon, the
//!   runtime, the group, `java_path`, `server`, `is_demo`, `launcher_name` — are
//!   carried rather than lost.
//! * [`InstanceSettings`] is the controller: the instance on disk, the form, and
//!   the debounce window. iced cannot cancel a `Task`, so a window a later edit
//!   overtook is dropped when it elapses, the way
//!   [`ConfigBinding`](crate::services::config::ConfigBinding) drops its own.
//!
//! What a press cannot do from here is in [`Request`]: the OS picker, the log
//! folder, the task centre's install and the delete dialog are the shell's, which
//! is why the row reports the request instead of carrying it out.
//!
//! Recorded rather than dropped — the parts of this overlay the module does not
//! cover:
//!
//! * **The install producer.** `screens/game/install.rs` turns an instance id into
//!   a `TaskKind::GameInstall` through `services/tasks.rs`, mirroring the
//!   installer's progress into the launch button. That producer has no iced port
//!   yet, so "Repair install" ends at [`Request::Repair`]: its two steps —
//!   `instance::remove_install_lock`, then submitting the install — are still the
//!   shell's to wire.
//! * **The picture picker.** The platform dialog copies the file in with
//!   `instance::add_background_image`.
//!   [`Request::PickBackground`] reports the row and its filter name; once the
//!   picture has landed, [`InstanceSettings::open`] re-reads the instance and the
//!   new picture shows.
//! * **The delete dialog.** `dialogs.rs`'s `open_delete_for` reads the instance
//!   again on the runtime before it raises the dialog;
//!   [`crate::overlays::dialogs::controller`] holds that port, so the row only reports
//!   [`Request::Delete`].
//! * **The reset row.** "Reset instance" is navigable and inert.
//! * **`launch-fullscreen`.** The two window-size inputs are disabled by
//!   `AppConfig.launch.fullscreen`, not the instance's, so the view needs both.

// The controllers land area by area and the shell that calls them is still being
// written; until then these have no caller outside the tests.
#![allow(dead_code)]

use std::path::PathBuf;
use std::time::Duration;

use iced::Task;
use iced::advanced::image::Handle;

use crate::overlays::instance_settings as overlay;
use instance::{Instance, InstanceConfig, InstanceLaunchConfig};

use crate::overlays::dialogs::controller::{decode_background, loader_name};
use crate::services::config::{gc_from_str, gc_to_str};
use crate::shared::Shared;

/// How long an edit waits before it reaches `instance.toml`, as
/// `SAVE_DEBOUNCE` did.
const SAVE_DELAY: Duration = Duration::from_millis(400);

/// A press the shell carries out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// `pick-background`: open the image picker for this instance. Once the file
    /// is copied in, re-read the instance so the card draws it.
    PickBackground {
        instance_id: String,
        /// The picker's filter name.
        label: &'static str,
    },
    /// "View game logs": the instance's `logs` folder, or its root when the game
    /// never ran.
    OpenGameLogFolder { path: PathBuf },
    /// "Repair install".
    Repair { instance_id: String },
    /// "Delete instance": raise the delete dialog for it.
    Delete { instance_id: String },
    /// A write that the game screen draws landed, so it re-reads the instance.
    RefreshGameView,
}

/// One of the overlay's rows, or the answer to the read it asked for.
/// The instance a read handed back.
///
/// `instance::Instance` holds no `Debug` impl, and the message it travels in has
/// to: the wrapper prints the id, which is what a log of a message needs anyway.
#[derive(Clone)]
pub struct Loaded(pub Box<Instance>);

impl std::fmt::Debug for Loaded {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("Loaded").field(&self.0.id).finish()
    }
}

impl std::ops::Deref for Loaded {
    type Target = Instance;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    /// The instance was read off the runtime, with its picture decoded.
    Opened {
        // Boxed: an `Instance` is a whole config, and every other message here is
        // a word or two. Wrapped because `Instance` is not `Debug` and this
        // message has to be.
        instance: Loaded,
        background: Option<Handle>,
    },
    /// There is no instance with that id, which leaves the overlay closed.
    Unavailable,
    /// The runtime refused a press; it was logged, and nothing changes.
    Failed,
    /// A row.
    Edit(overlay::Message),
    /// The write window armed for `revision` has elapsed.
    Save(u64),
    /// The write landed; `touches` says whether the game screen draws it.
    Written { written: bool, touches: bool },
    /// The overlay was closed from outside it — the scrim, or a row that hands
    /// over to another dialog.
    Closed,
    /// The leave animation finished, so the draft can be dropped.
    Settled(u64),
    /// A press the shell carries out.
    Request(Request),
}

impl Message {
    /// The message rendered as a request to the shell.
    fn request(request: Request) -> Task<Message> {
        Task::done(Message::Request(request))
    }
}

/// What the overlay edits, as the fields the inputs hold: the port of
/// `InstanceSettingsState`, owned by the controller because it is one open
/// overlay's draft.
#[derive(Debug, Clone, Default)]
pub struct Form {
    name: String,
    name_editing: bool,
    loader: String,
    minecraft_version: String,
    has_background: bool,
    background: Option<Handle>,
    background_darkness: i32,
    use_as_launcher_background: bool,
    enable_specific: bool,
    width: String,
    height: String,
    fullscreen: bool,
    quit_after_launch: bool,
    skip_file_check: bool,
    auto_memory: bool,
    max_memory: String,
    /// Empty for an instance whose `launch_config.gc` was never set, so no option
    /// reads as selected and the "still the default?" test fails, which is what
    /// an unset collector should do.
    gc: String,
    extra_jvm_args: String,
    extra_mc_args: String,
    extra_class_paths: String,
    before_launch: String,
    wrap_command: String,
    after_launch: String,
    ignore_invalid_certs: bool,
    ignore_patch_discrepancies: bool,
}

impl Form {
    /// The form `instance` opens with, its picture drawn by `background`.
    fn open(instance: &Instance, background: Option<Handle>) -> Self {
        let config = &instance.config;
        let launch = &config.launch_config;

        Self {
            name: config.name.clone(),
            name_editing: false,
            loader: loader_name(instance),
            minecraft_version: config.runtime.minecraft.clone(),
            has_background: instance.has_background,
            background,
            background_darkness: i32::from(config.background_darkness),
            use_as_launcher_background: config.use_as_launcher_background,
            enable_specific: launch.enable_instance_specific_settings,
            width: number_text(launch.width),
            height: number_text(launch.height),
            fullscreen: launch.fullscreen.unwrap_or(false),
            quit_after_launch: launch.quit_app_after_launch.unwrap_or(false),
            skip_file_check: launch.skip_check_files.unwrap_or(false),
            auto_memory: launch.auto_memory.unwrap_or(false),
            max_memory: number_text(launch.max_memory),
            gc: launch.gc.as_ref().map(gc_to_str).unwrap_or("").to_owned(),
            extra_jvm_args: launch.extra_jvm_args.clone().unwrap_or_default(),
            extra_mc_args: launch.extra_mc_args.clone().unwrap_or_default(),
            extra_class_paths: launch.extra_class_paths.clone().unwrap_or_default(),
            before_launch: launch.execute_before_launch.clone().unwrap_or_default(),
            wrap_command: launch.wrap_command.clone().unwrap_or_default(),
            after_launch: launch.execute_after_launch.clone().unwrap_or_default(),
            ignore_invalid_certs: launch
                .ignore_invalid_minecraft_certificates
                .unwrap_or(false),
            ignore_patch_discrepancies: launch.ignore_patch_discrepancies.unwrap_or(false),
        }
    }

    /// The values [`overlay::InstanceSettings`] draws. `shared` supplies the one
    /// launcher setting the overlay reads, which disables the window-size inputs
    /// whatever the instance says.
    fn config<'a>(&'a self, shared: &Shared) -> overlay::InstanceSettingsConfig<'a> {
        overlay::InstanceSettingsConfig {
            name: &self.name,
            name_editing: self.name_editing,
            loader: &self.loader,
            minecraft_version: &self.minecraft_version,
            has_background: self.has_background,
            background: self.background.clone(),
            background_darkness: self.background_darkness,
            use_as_launcher_background: self.use_as_launcher_background,
            enable_specific: self.enable_specific,
            width: &self.width,
            height: &self.height,
            fullscreen: self.fullscreen,
            quit_after_launch: self.quit_after_launch,
            skip_file_check: self.skip_file_check,
            auto_memory: self.auto_memory,
            max_memory: &self.max_memory,
            gc: &self.gc,
            extra_jvm_args: &self.extra_jvm_args,
            extra_mc_args: &self.extra_mc_args,
            extra_class_paths: &self.extra_class_paths,
            before_launch: &self.before_launch,
            wrap_command: &self.wrap_command,
            after_launch: &self.after_launch,
            ignore_invalid_certs: self.ignore_invalid_certs,
            ignore_patch_discrepancies: self.ignore_patch_discrepancies,
            launch_fullscreen: shared.config.launch.fullscreen,
        }
    }

    /// Writes one of the field edits into the form, and reports whether the game
    /// screen draws the change. The messages that are not a field edit are
    /// answered by [`InstanceSettings`] before they reach here.
    fn apply(&mut self, edit: &overlay::Message) -> bool {
        match edit {
            overlay::Message::NameChanged(name) => {
                self.name.clone_from(name);
                true
            }
            overlay::Message::BackgroundDarknessChanged(value) => {
                self.background_darkness = *value;
                true
            }
            overlay::Message::UseAsLauncherBackgroundToggled(value) => {
                self.use_as_launcher_background = *value;
                true
            }
            overlay::Message::WidthChanged(text) => {
                self.width.clone_from(text);
                false
            }
            overlay::Message::HeightChanged(text) => {
                self.height.clone_from(text);
                false
            }
            overlay::Message::FullscreenToggled(value) => {
                self.fullscreen = *value;
                false
            }
            overlay::Message::QuitAfterLaunchToggled(value) => {
                self.quit_after_launch = *value;
                false
            }
            overlay::Message::SkipFileCheckToggled(value) => {
                self.skip_file_check = *value;
                false
            }
            overlay::Message::AutoMemoryToggled(value) => {
                self.auto_memory = *value;
                false
            }
            overlay::Message::MaxMemoryChanged(text) => {
                self.max_memory.clone_from(text);
                false
            }
            overlay::Message::GcSelected(label) => {
                self.gc.clone_from(label);
                false
            }
            overlay::Message::ExtraJvmArgsChanged(text) => {
                self.extra_jvm_args.clone_from(text);
                false
            }
            overlay::Message::ExtraMcArgsChanged(text) => {
                self.extra_mc_args.clone_from(text);
                false
            }
            overlay::Message::ExtraClassPathsChanged(text) => {
                self.extra_class_paths.clone_from(text);
                false
            }
            overlay::Message::BeforeLaunchChanged(text) => {
                self.before_launch.clone_from(text);
                false
            }
            overlay::Message::WrapCommandChanged(text) => {
                self.wrap_command.clone_from(text);
                false
            }
            overlay::Message::AfterLaunchChanged(text) => {
                self.after_launch.clone_from(text);
                false
            }
            overlay::Message::IgnoreInvalidCertsToggled(value) => {
                self.ignore_invalid_certs = *value;
                false
            }
            overlay::Message::IgnorePatchDiscrepanciesToggled(value) => {
                self.ignore_patch_discrepancies = *value;
                false
            }
            _ => false,
        }
    }

    /// `apply_launch`: the launch fields as `launch` has them, which is what the
    /// specific switch pushes back after it replaced the whole group.
    fn apply_launch(&mut self, launch: &InstanceLaunchConfig, enabled: bool) {
        self.enable_specific = enabled;
        self.width = number_text(launch.width);
        self.height = number_text(launch.height);
        self.fullscreen = launch.fullscreen.unwrap_or(false);
        self.quit_after_launch = launch.quit_app_after_launch.unwrap_or(false);
        self.skip_file_check = launch.skip_check_files.unwrap_or(false);
        self.auto_memory = launch.auto_memory.unwrap_or(false);
        self.max_memory = number_text(launch.max_memory);
        self.gc = launch.gc.as_ref().map(gc_to_str).unwrap_or("").to_owned();
        self.extra_jvm_args = launch.extra_jvm_args.clone().unwrap_or_default();
        self.extra_mc_args = launch.extra_mc_args.clone().unwrap_or_default();
        self.extra_class_paths = launch.extra_class_paths.clone().unwrap_or_default();
        self.before_launch = launch.execute_before_launch.clone().unwrap_or_default();
        self.wrap_command = launch.wrap_command.clone().unwrap_or_default();
        self.after_launch = launch.execute_after_launch.clone().unwrap_or_default();
        self.apply_advanced(launch);
    }

    /// The nine advanced fields, which are the whole of the collapse and the only
    /// part `AdvancedReset` replaces.
    fn apply_advanced(&mut self, launch: &InstanceLaunchConfig) {
        self.gc = launch.gc.as_ref().map(gc_to_str).unwrap_or("").to_owned();
        self.extra_jvm_args = launch.extra_jvm_args.clone().unwrap_or_default();
        self.extra_mc_args = launch.extra_mc_args.clone().unwrap_or_default();
        self.extra_class_paths = launch.extra_class_paths.clone().unwrap_or_default();
        self.before_launch = launch.execute_before_launch.clone().unwrap_or_default();
        self.wrap_command = launch.wrap_command.clone().unwrap_or_default();
        self.after_launch = launch.execute_after_launch.clone().unwrap_or_default();
        self.ignore_invalid_certs = launch
            .ignore_invalid_minecraft_certificates
            .unwrap_or(false);
        self.ignore_patch_discrepancies = launch.ignore_patch_discrepancies.unwrap_or(false);
    }

    /// `collect`: the form written back into `config`, which is the instance the
    /// overlay opened with — so the fields the overlay does not show survive.
    ///
    /// `carried` holds the launch fields the form cannot: they are replaced
    /// wholesale by the specific switch, which is why they are read from there
    /// rather than from `config`.
    fn collect(&self, config: &InstanceConfig, carried: &InstanceLaunchConfig) -> InstanceConfig {
        let mut config = config.clone();
        config.name.clone_from(&self.name);
        config.use_as_launcher_background = self.use_as_launcher_background;
        // The slider is 0..=100, so the conversion only fails on a value the
        // overlay cannot produce; keeping the stored one is the safe answer then.
        config.background_darkness =
            u8::try_from(self.background_darkness).unwrap_or(config.background_darkness);

        config.launch_config = InstanceLaunchConfig {
            enable_instance_specific_settings: self.enable_specific,
            java_path: carried.java_path.clone(),
            auto_memory: Some(self.auto_memory),
            max_memory: parse_number(&self.max_memory, carried.max_memory),
            server: carried.server.clone(),
            width: parse_number(&self.width, carried.width),
            height: parse_number(&self.height, carried.height),
            fullscreen: Some(self.fullscreen),
            extra_jvm_args: Some(self.extra_jvm_args.clone()),
            extra_mc_args: Some(self.extra_mc_args.clone()),
            is_demo: carried.is_demo,
            ignore_invalid_minecraft_certificates: Some(self.ignore_invalid_certs),
            ignore_patch_discrepancies: Some(self.ignore_patch_discrepancies),
            extra_class_paths: Some(self.extra_class_paths.clone()),
            // An empty label is an unset collector, which stays unset rather than
            // becoming the default one.
            gc: if self.gc.is_empty() {
                carried.gc
            } else {
                Some(gc_from_str(&self.gc))
            },
            launcher_name: carried.launcher_name.clone(),
            wrap_command: Some(self.wrap_command.clone()),
            execute_before_launch: Some(self.before_launch.clone()),
            execute_after_launch: Some(self.after_launch.clone()),
            skip_check_files: Some(self.skip_file_check),
            quit_app_after_launch: Some(self.quit_after_launch),
        };

        config
    }
}

/// A number field as text: an `Option` the instance never set is an empty field,
/// where the placeholder shows.
fn number_text(value: Option<usize>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

/// A blank field is `None`, which clears the setting rather than making it zero.
/// Anything else that does not parse keeps `previous`: a field mid-edit is
/// briefly unparseable, and a save must not throw the setting away over it.
fn parse_number(value: &str, previous: Option<usize>) -> Option<usize> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    Some(value.parse().unwrap_or_else(|_| previous.unwrap_or(0)))
}

/// The launched instance's settings, as one overlay's controller.
#[derive(Default)]
pub struct InstanceSettings {
    /// The instance as it was read, and the id the writes name. Its config is
    /// never edited: [`Form::collect`] writes the draft over a copy of it.
    stored: Option<Instance>,
    /// The launch fields the fields above cannot hold, replaced wholesale when the
    /// specific switch moves.
    carried: InstanceLaunchConfig,
    form: Option<Form>,
    /// Whether a pending write moves what the game screen draws; taken by the
    /// write and put back if it fails.
    touches_game_view: bool,
    /// The write window the last edit armed.
    revision: u64,
    /// The scrim closed the overlay and its leave animation is playing.
    closing: Option<u64>,
}

impl InstanceSettings {
    /// A controller with no overlay open.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the overlay still holds a draft, including while it leaves.
    pub fn is_open(&self) -> bool {
        self.form.is_some()
    }

    /// `panel-visible`: false once the scrim closes it, while the draft outlives
    /// the leave animation.
    pub fn panel_visible(&self) -> bool {
        self.form.is_some() && self.closing.is_none()
    }

    /// The overlay as the shell mounts it, or `None` while no draft is open.
    ///
    /// The panel is sized from the window the shell passes, because the
    /// container measures itself before the body is built.
    pub fn view<'a>(
        &'a self,
        shared: &Shared,
        window_size: iced::Size,
    ) -> Option<iced::Element<'a, Message>> {
        let config = self.config(shared)?;

        let probe: crate::overlays::overlay_panel::OverlayPanel<'_, Message> =
            crate::overlays::overlay_panel::OverlayPanel::new(
                shared.tokens,
                iced::widget::Space::new(),
            )
            .window_size(window_size);

        let page = overlay::InstanceSettings::new(config)
            .panel_width(probe.panel_width())
            .panel_height(probe.panel_height());
        let body = page.view(shared.tokens).map(Message::Edit);

        Some(
            crate::overlays::overlay_panel::OverlayPanel::new(shared.tokens, body)
                .window_size(window_size)
                .panel_visible(self.panel_visible())
                .on_closed(Message::Closed)
                .view(),
        )
    }

    /// The instance being edited, which is what a write names.
    pub fn instance_id(&self) -> Option<&str> {
        self.stored.as_ref().map(|instance| instance.id.as_str())
    }

    /// Reads `instance_id` on the runtime and opens the overlay on it. Also the
    /// re-read after its picture changed: the picture is not part of
    /// `instance.toml`, so only a fresh read knows whether there is one.
    ///
    /// A pending write is dropped by the re-read, so it belongs after a discrete
    /// press rather than inside a run of keystrokes.
    pub fn open(instance_id: &str) -> Task<Message> {
        let id = instance_id.to_owned();

        Task::perform(
            async move {
                let Some(instance) = instance::get_instance_by_id(&id).await else {
                    log::warn!("the instance settings were opened without '{id}'");
                    return Message::Unavailable;
                };
                let background = picture_of(&instance);
                Message::Opened {
                    instance: Loaded(Box::new(instance)),
                    background,
                }
            },
            |message| message,
        )
    }

    /// Closes the overlay and drops its draft.
    pub fn close(&mut self) {
        *self = Self {
            revision: self.revision,
            ..Self::default()
        };
    }

    /// Starts the leave animation; [`Message::Settled`] drops the draft after it.
    fn begin_close(&mut self) -> Task<Message> {
        let generation = self.revision.wrapping_add(1);
        self.closing = Some(generation);

        Task::perform(
            async move {
                tokio::time::sleep(std::time::Duration::from_millis(520)).await;
                generation
            },
            Message::Settled,
        )
    }

    /// The values [`overlay::InstanceSettings`] draws, or `None` while it is
    /// closed.
    pub fn config<'a>(&'a self, shared: &Shared) -> Option<overlay::InstanceSettingsConfig<'a>> {
        Some(self.form.as_ref()?.config(shared))
    }

    /// This controller's messages.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Opened {
                instance,
                background,
            } => {
                let instance = *instance.0;
                self.carried = instance.config.launch_config.clone();
                self.form = Some(Form::open(&instance, background));
                self.stored = Some(instance);
                self.closing = None;
                Task::none()
            }
            Message::Unavailable => {
                self.close();
                Task::none()
            }
            Message::Failed => Task::none(),
            Message::Edit(edit) => self.edit(edit, shared),
            Message::Save(revision) => {
                if revision == self.revision {
                    self.write()
                } else {
                    Task::none()
                }
            }
            Message::Written { written, touches } => {
                if !written {
                    self.touches_game_view |= touches;
                    return Task::none();
                }
                if touches {
                    return Message::request(Request::RefreshGameView);
                }
                Task::none()
            }
            Message::Closed => {
                if self.form.is_none() || self.closing.is_some() {
                    return Task::none();
                }

                self.begin_close()
            }
            Message::Settled(generation) => {
                if self.closing == Some(generation) {
                    self.close();
                }
                Task::none()
            }
            // The shell's to carry out; nothing here to do.
            Message::Request(_) => Task::none(),
        }
    }

    /// One of the overlay's rows: the presses it cannot serve itself are reported
    /// as [`Request`]s, and every field edit arms the write-back.
    fn edit(&mut self, edit: overlay::Message, shared: &mut Shared) -> Task<Message> {
        if self.form.is_none() {
            return Task::none();
        }

        match &edit {
            overlay::Message::NameEditStarted => {
                if let Some(form) = self.form.as_mut() {
                    form.name_editing = true;
                }
                return Task::none();
            }
            overlay::Message::NameEdited => {
                if let Some(form) = self.form.as_mut() {
                    form.name_editing = false;
                }
                return Task::none();
            }
            overlay::Message::PickBackground => {
                let Some(instance_id) = self.instance_id().map(str::to_owned) else {
                    return Task::none();
                };
                return Message::request(Request::PickBackground {
                    instance_id,
                    label: overlay::pick_background_label(),
                });
            }
            overlay::Message::RemoveBackground => return self.remove_background(),
            overlay::Message::OpenGameLogFolder => return self.open_logs(),
            overlay::Message::RepairInstall => {
                let Some(instance_id) = self.instance_id().map(str::to_owned) else {
                    return Task::none();
                };
                self.close();
                return Message::request(Request::Repair { instance_id });
            }
            overlay::Message::OpenDelete => {
                let Some(instance_id) = self.instance_id().map(str::to_owned) else {
                    return Task::none();
                };
                self.close();
                return Message::request(Request::Delete { instance_id });
            }
            overlay::Message::SpecificToggled(enabled) => {
                return self.set_specific(*enabled, shared);
            }
            overlay::Message::AdvancedReset => {
                self.reset_advanced();
                return self.arm();
            }
            _ => {}
        }

        let Some(form) = self.form.as_mut() else {
            return Task::none();
        };
        if form.apply(&edit) {
            self.touches_game_view = true;
        }

        self.arm()
    }

    /// `set-specific`: the launch group either inherits the launcher's own launch
    /// settings or holds nothing at all, so both branches replace every field and
    /// the form is pushed what was stored rather than what was asked for.
    fn set_specific(&mut self, enabled: bool, shared: &mut Shared) -> Task<Message> {
        let launch = if enabled {
            inherit_launch_config(&shared.config.launch)
        } else {
            InstanceLaunchConfig::default()
        };

        self.carried = launch.clone();
        if let Some(form) = self.form.as_mut() {
            form.apply_launch(&launch, enabled);
        }

        self.arm()
    }

    /// The nine advanced fields back to what a fresh config holds, and nothing
    /// else: the window size, the memory and the file check are left alone.
    fn reset_advanced(&mut self) {
        let defaults = config::Config::default().launch;

        self.carried.gc = Some(defaults.gc);
        self.carried.extra_jvm_args = Some(defaults.extra_jvm_args.clone());
        self.carried.extra_mc_args = Some(defaults.extra_mc_args.clone());
        self.carried.extra_class_paths = Some(defaults.extra_class_paths.clone());
        self.carried.execute_before_launch = Some(defaults.execute_before_launch.clone());
        self.carried.wrap_command = Some(defaults.wrap_command.clone());
        self.carried.execute_after_launch = Some(defaults.execute_after_launch.clone());
        self.carried.ignore_invalid_minecraft_certificates =
            Some(defaults.ignore_invalid_minecraft_certificates);
        self.carried.ignore_patch_discrepancies = Some(defaults.ignore_patch_discrepancies);

        let carried = self.carried.clone();
        if let Some(form) = self.form.as_mut() {
            form.apply_advanced(&carried);
        }
    }

    /// Arms the write-back, replacing any window the last edit armed.
    fn arm(&mut self) -> Task<Message> {
        self.revision += 1;
        let revision = self.revision;

        Task::perform(
            async move {
                tokio::time::sleep(SAVE_DELAY).await;
                revision
            },
            Message::Save,
        )
    }

    /// Writes the draft as it stands. The instance travels with the write rather
    /// than being looked up when it fires, since the overlay can be closed in
    /// between.
    fn write(&mut self) -> Task<Message> {
        let (Some(instance), Some(form)) = (self.stored.as_ref(), self.form.as_ref()) else {
            return Task::none();
        };
        let config = form.collect(&instance.config, &self.carried);
        let id = instance.id.clone();
        let touches = std::mem::take(&mut self.touches_game_view);

        Task::perform(
            async move {
                let result = instance::update_instance(config, &id).await;
                (id, result)
            },
            move |(id, result)| match result {
                Ok(()) => Message::Written {
                    written: true,
                    touches,
                },
                Err(error) => {
                    log::error!("failed to save the instance '{id}': {error}");
                    Message::Written {
                        written: false,
                        touches,
                    }
                }
            },
        )
    }

    /// `remove-background`: the file goes, then the instance is read again,
    /// because `has_background` is the file's existence rather than a field.
    fn remove_background(&mut self) -> Task<Message> {
        let Some(id) = self.instance_id().map(str::to_owned) else {
            return Task::none();
        };

        Task::perform(
            async move {
                if let Err(error) = instance::remove_background(&id).await {
                    log::error!("failed to remove the background of '{id}': {error}");
                    return Message::Failed;
                }
                let Some(instance) = instance::get_instance_by_id(&id).await else {
                    return Message::Failed;
                };
                let background = picture_of(&instance);
                // The file is gone, so the form's copy of it is stale, and so is
                // `has_background` — which is the file's existence, not a field.
                Message::Opened {
                    background,
                    instance: Loaded(Box::new(instance)),
                }
            },
            |message| message,
        )
    }

    /// "View game logs": where the game writes them, or the instance root when it
    /// never ran.
    fn open_logs(&mut self) -> Task<Message> {
        let Some(id) = self.instance_id().map(str::to_owned) else {
            return Task::none();
        };
        let root = storage::LOCATIONS.instances.get_instance_root(&id);
        let logs = root.join("logs");
        let path = if logs.is_dir() { logs } else { root };
        self.close();

        Message::request(Request::OpenGameLogFolder { path })
    }
}

/// [`InstanceSettings::open`]'s picture read, off the event loop: the decode is a
/// whole file, and the card only needs the finished handle.
fn picture_of(instance: &Instance) -> Option<Handle> {
    if !instance.has_background {
        return None;
    }
    let path = instance::get_background_path(&instance.id);
    let picture = decode_background(&path);
    if picture.is_none() {
        log::warn!("failed to decode '{}'", path.display());
    }

    picture
}

/// The instance's launch settings, seeded from the launcher's own.
///
/// Every field of the launcher's `config.launch` is named **except**
/// `skip_refresh_account`, which therefore goes back to the default. `java_path`
/// has no counterpart and is left empty.
pub fn inherit_launch_config(launcher: &config::launch::LaunchConfig) -> InstanceLaunchConfig {
    InstanceLaunchConfig {
        enable_instance_specific_settings: true,
        java_path: None,
        auto_memory: Some(launcher.auto_memory),
        max_memory: Some(launcher.max_memory),
        server: launcher
            .server
            .as_ref()
            .filter(|server| !server.ip.is_empty())
            .map(|server| config::launch::Server {
                ip: server.ip.clone(),
                port: server.port,
            }),
        width: Some(launcher.width),
        height: Some(launcher.height),
        fullscreen: Some(launcher.fullscreen),
        extra_jvm_args: Some(launcher.extra_jvm_args.clone()),
        extra_mc_args: Some(launcher.extra_mc_args.clone()),
        is_demo: Some(launcher.is_demo),
        ignore_invalid_minecraft_certificates: Some(launcher.ignore_invalid_minecraft_certificates),
        ignore_patch_discrepancies: Some(launcher.ignore_patch_discrepancies),
        extra_class_paths: Some(launcher.extra_class_paths.clone()),
        gc: Some(launcher.gc),
        launcher_name: Some(launcher.launcher_name.clone()),
        wrap_command: Some(launcher.wrap_command.clone()),
        execute_before_launch: Some(launcher.execute_before_launch.clone()),
        execute_after_launch: Some(launcher.execute_after_launch.clone()),
        skip_check_files: Some(launcher.skip_check_files),
        quit_app_after_launch: Some(launcher.quit_app_after_launch),
    }
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::screens::Message as ScreenMessage;
use crate::screens::Screens;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// The presses the instance-settings drawer reports for the shell to carry
    /// out: the picks, the folders and the delete prompt.
    pub(crate) fn instance_settings_request(
        &mut self,
        request: crate::overlays::instance_settings::controller::Request,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::instance_settings::controller::Request;

        match request {
            Request::RefreshGameView => {
                let sort = cx.screens.game_binding.list.sort();
                crate::screens::game::controller::instances::Listing::reload(sort).map(
                    |instances| {
                        ShellMessage::Screens(ScreenMessage::Instances(std::sync::Arc::new(
                            instances,
                        )))
                    },
                )
            }
            Request::OpenGameLogFolder { path } => {
                if let Err(error) = open::that(&path) {
                    log::warn!(
                        target: "app",
                        "failed to open the game logs at {}: {error}",
                        path.display()
                    );
                }

                Task::none()
            }
            // `pick-background`: the panel, then the copy into the instance, then a
            // fresh read so the card and the window background show the picture.
            Request::PickBackground { instance_id, label } => Task::perform(
                async move {
                    const IMAGE_EXTENSIONS: [&str; 9] = [
                        "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg", "ico",
                    ];

                    let file = rfd::AsyncFileDialog::new()
                        .add_filter(label, &IMAGE_EXTENSIONS)
                        .pick_file()
                        .await?;

                    if let Err(error) =
                        instance::add_background_image(file.path(), &instance_id).await
                    {
                        log::error!(
                            target: "app",
                            "failed to set the background of '{instance_id}': {error}"
                        );
                    }

                    Some(instance_id)
                },
                |picked| match picked {
                    Some(id) => ShellMessage::Overlays(OverlayMessage::ReopenInstanceSettings(id)),
                    None => ShellMessage::Overlays(OverlayMessage::InstanceSettings(
                        crate::overlays::instance_settings::controller::Message::Closed,
                    )),
                },
            ),
            // "Repair install" needs the install producer, which is not ported yet:
            // logged rather than half-done, so the lock is never dropped without
            // the reinstall behind it.
            Request::Repair { instance_id } => {
                log::warn!(
                    target: "app",
                    "repairing '{instance_id}' needs the install producer, which is not wired yet"
                );

                Task::none()
            }
            // `open-delete-for`: the instance is read again on the runtime, then
            // the confirm prompt is raised over it.
            Request::Delete { instance_id } => Task::perform(
                async move { instance::get_instance_by_id(&instance_id).await },
                |instance| {
                    ShellMessage::Overlays(OverlayMessage::OpenDeleteInstance(
                        instance.map(Box::new),
                    ))
                },
            ),
        }
    }

    pub(crate) fn instance_settings_message(
        &mut self,
        inner: crate::overlays::instance_settings::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        if let crate::overlays::instance_settings::controller::Message::Request(request) = inner {
            return self.instance_settings_request(request, cx);
        }

        self.instance_settings
            .update(inner, &mut *cx.shared)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::InstanceSettings(inner)))
    }

    pub(crate) fn reopen_instance_settings(
        &mut self,
        id: String,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::InstanceSettings(inner)))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Form, InstanceSettings, Message, gc_to_str, inherit_launch_config, overlay, parse_number,
    };
    use crate::shared::Shared;
    use instance::{Instance, InstanceConfig};

    fn instance() -> Instance {
        let mut config = InstanceConfig::new("Survival", "1.21");
        config.launch_config.enable_instance_specific_settings = true;
        config.launch_config.java_path = Some("/usr/bin/java".to_owned());
        config.launch_config.is_demo = Some(true);
        config.icon = Some("icon.png".to_owned());

        Instance {
            config,
            installed: true,
            id: "survival".to_owned(),
            last_played: None,
            has_background: false,
            last_exit_abnormal: false,
        }
    }

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    fn opened(instance: Instance) -> (InstanceSettings, Shared) {
        use super::Loaded;

        let mut controller = InstanceSettings::new();
        let mut shared = shared();
        let _ = controller.update(
            Message::Opened {
                instance: Loaded(Box::new(instance)),
                background: None,
            },
            &mut shared,
        );

        (controller, shared)
    }

    /// Every write the controller makes goes through `collect`, so this is the
    /// config a write of the overlay as it stands would store.
    fn collected(controller: &InstanceSettings) -> InstanceConfig {
        let (Some(form), Some(stored)) = (controller.form.as_ref(), controller.stored.as_ref())
        else {
            panic!("the overlay is open");
        };

        form.collect(&stored.config, &controller.carried)
    }

    /// The fields the overlay does not show survive a write, including the two
    /// the whole `launch_config` is replaced over.
    #[test]
    fn a_write_keeps_what_the_overlay_does_not_show() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::NameChanged("Creative".to_owned())),
            &mut shared,
        );

        let config = collected(&controller);

        assert_eq!(config.name, "Creative");
        assert_eq!(config.icon.as_deref(), Some("icon.png"));
        assert_eq!(config.runtime.minecraft, "1.21");
        assert_eq!(
            config.launch_config.java_path.as_deref(),
            Some("/usr/bin/java")
        );
        assert_eq!(config.launch_config.is_demo, Some(true));
    }

    #[test]
    fn a_blank_number_clears_the_setting_and_an_unparseable_one_keeps_it() {
        assert_eq!(parse_number("", Some(2048)), None);
        assert_eq!(parse_number(" 4096 ", Some(2048)), Some(4096));
        assert_eq!(parse_number("-", Some(2048)), Some(2048));
    }

    /// Off the instance's default, the advanced group reads as changed — an unset
    /// collector included, since the default is `G1`.
    #[test]
    fn a_reset_puts_the_nine_advanced_fields_back() {
        let mut instance = instance();
        instance.config.launch_config.gc = None;
        instance.config.launch_config.extra_jvm_args = Some("-Xss4M".to_owned());
        instance.config.launch_config.ignore_patch_discrepancies = Some(true);
        let (mut controller, mut shared) = opened(instance);

        {
            let before = controller.config(&shared).expect("open");
            assert_eq!(before.gc, "");
        }

        let _ = controller.update(Message::Edit(overlay::Message::AdvancedReset), &mut shared);

        let after = controller.config(&shared).expect("open");
        assert_eq!(after.gc, "G1");
        assert_eq!(after.extra_jvm_args, "");
        assert!(!after.ignore_patch_discrepancies);
    }

    /// A reset is the nine advanced fields only: a window size and a memory cap
    /// typed a moment before are still there afterwards.
    #[test]
    fn a_reset_leaves_the_window_size_and_the_memory_alone() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::WidthChanged("1920".to_owned())),
            &mut shared,
        );
        let _ = controller.update(
            Message::Edit(overlay::Message::MaxMemoryChanged("4096".to_owned())),
            &mut shared,
        );

        let _ = controller.update(Message::Edit(overlay::Message::AdvancedReset), &mut shared);

        let after = controller.config(&shared).expect("open");
        assert_eq!(after.width, "1920");
        assert_eq!(after.max_memory, "4096");
    }

    /// A removal the runtime refused leaves the picture the card draws.
    #[test]
    fn a_refused_removal_leaves_the_picture() {
        let mut instance = instance();
        instance.has_background = true;
        let (mut controller, mut shared) = opened(instance);

        let _ = controller.update(Message::Failed, &mut shared);

        assert!(controller.config(&shared).expect("open").has_background);
    }

    /// The switch replaces every launch field: on, the launcher's own settings;
    /// off, nothing at all.
    #[test]
    fn the_specific_switch_replaces_the_whole_launch_group() {
        let (mut controller, mut shared) = opened(instance());
        shared.config.launch.max_memory = 8192;
        shared.config.launch.fullscreen = true;

        let _ = controller.update(
            Message::Edit(overlay::Message::SpecificToggled(true)),
            &mut shared,
        );

        {
            let on = controller.config(&shared).expect("open");
            assert_eq!(on.max_memory, "8192");
            assert!(on.fullscreen);
        }

        let _ = controller.update(
            Message::Edit(overlay::Message::SpecificToggled(false)),
            &mut shared,
        );

        let off = controller.config(&shared).expect("open");
        assert!(!off.enable_specific);
        assert_eq!(off.max_memory, "");
        assert!(!off.fullscreen);
    }

    /// A name edit moves the game screen's summary and card; an argument does not.
    #[test]
    fn only_the_fields_the_game_screen_draws_ask_it_to_re_read() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::ExtraJvmArgsChanged("-Xmx1G".to_owned())),
            &mut shared,
        );
        assert!(!controller.touches_game_view);

        let _ = controller.update(
            Message::Edit(overlay::Message::NameChanged("Hardcore".to_owned())),
            &mut shared,
        );
        assert!(controller.touches_game_view);

        // A write that landed asks the game screen to re-read, and carries the
        // flag off with it.
        let _touches = std::mem::take(&mut controller.touches_game_view);
        assert!(!controller.touches_game_view);
    }

    /// A write that failed puts the flag back, so the next successful one still
    /// refreshes the game screen.
    #[test]
    fn a_write_that_failed_keeps_the_game_view_dirty() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::NameChanged("Hardcore".to_owned())),
            &mut shared,
        );
        let touches = std::mem::take(&mut controller.touches_game_view);

        let _ = controller.update(
            Message::Written {
                written: false,
                touches,
            },
            &mut shared,
        );

        assert!(controller.touches_game_view);
    }

    /// A window a later edit overtook is dropped, so a run of keystrokes is one
    /// write.
    #[test]
    fn a_write_window_a_later_edit_overtook_is_dropped() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::WidthChanged("1".to_owned())),
            &mut shared,
        );
        let _ = controller.update(
            Message::Edit(overlay::Message::WidthChanged("12".to_owned())),
            &mut shared,
        );

        assert_eq!(controller.revision, 2);
        let _ = controller.update(Message::Save(1), &mut shared);

        // The draft is untouched by the stale window, and the live one writes it.
        assert!(controller.is_open());
        assert_eq!(controller.config(&shared).expect("open").width, "12");
    }

    /// The three presses that leave the overlay close it, and name what the shell
    /// has to do.
    #[test]
    fn the_presses_the_shell_owns_close_the_overlay() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::OpenGameLogFolder),
            &mut shared,
        );
        assert!(!controller.is_open());

        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(Message::Edit(overlay::Message::OpenDelete), &mut shared);
        assert!(!controller.is_open());

        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(Message::Edit(overlay::Message::RepairInstall), &mut shared);
        assert!(!controller.is_open());
    }

    /// Picking a picture and the two beats of the name field leave the draft
    /// alone, so neither is a write.
    #[test]
    fn the_card_and_the_picker_do_not_touch_the_draft() {
        let (mut controller, mut shared) = opened(instance());
        let _ = controller.update(
            Message::Edit(overlay::Message::NameEditStarted),
            &mut shared,
        );
        assert!(controller.config(&shared).expect("open").name_editing);

        let _ = controller.update(Message::Edit(overlay::Message::NameEdited), &mut shared);
        assert!(!controller.config(&shared).expect("open").name_editing);

        let _ = controller.update(Message::Edit(overlay::Message::PickBackground), &mut shared);
        assert!(controller.is_open());
        assert_eq!(controller.revision, 0);
    }

    #[test]
    fn inheriting_the_launcher_settings_leaves_the_specific_switch_on() {
        let launcher = config::Config::default().launch;
        let inherit = inherit_launch_config(&launcher);

        assert!(inherit.enable_instance_specific_settings);
        assert_eq!(inherit.auto_memory, Some(launcher.auto_memory));
        assert_eq!(
            inherit.gc.as_ref().map(gc_to_str),
            Some(gc_to_str(&launcher.gc))
        );
        assert_eq!(inherit.java_path, None);
    }

    /// The card draws the picture the read found, and has none when the file is
    /// not there.
    #[test]
    fn the_card_draws_the_picture_the_read_found() {
        let plain = Form::open(&instance(), None);
        assert!(!plain.has_background);

        let mut with_picture = instance();
        with_picture.has_background = true;
        assert!(Form::open(&with_picture, None).has_background);
    }

    #[test]
    fn a_closed_overlay_draws_nothing() {
        let controller = InstanceSettings::new();
        let shared = shared();

        assert!(!controller.is_open());
        assert!(controller.config(&shared).is_none());
        assert_eq!(controller.instance_id(), None);
    }

    #[test]
    fn a_read_that_found_nothing_leaves_the_overlay_closed() {
        let (mut controller, mut shared) = opened(instance());

        let _ = controller.update(Message::Unavailable, &mut shared);

        assert!(!controller.is_open());
    }
}
