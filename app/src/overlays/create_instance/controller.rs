// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The new-instance dialog, its three
//! screens and the form behind them.
//!
//! The dialog fetches the Minecraft manifest and the four loader lists, holds the
//! form in one struct, and writes the instance on creation. Every asynchronous
//! answer comes back as a message so a late reply is dropped rather than applied
//! to a form the player already changed.
//!
//! Three things the caller owes here:
//!
//! * **The step machine.** The step's two timers (80ms out, then 16ms
//!   to settle) are driven by [`Message::Leave`] and [`Message::Arrive`], which
//!   the shell schedules; the screen mounted is `shown`, the screen asked for is
//!   `step`, and a step asked for while leaving turns the zoom around.
//! * **The version and loader icons.** They are loaded once out of
//!   `assets/images/`.
//! * **The background picker.** `pick-background` opens the platform's panel,
//!   writes the path back and decodes the picture.
//!
//! What the dialog does not do itself: the reload after `create()` is the
//! shell's, which is why [`Message::Created`] reports the new instance's id.

use std::path::PathBuf;
use std::sync::LazyLock;

use iced::Task;
use iced::advanced::image::Handle;
use iced::widget::image;
use instance::{InstanceConfig, InstanceLaunchConfig, InstanceRuntime, ModLoaderType};

use crate::graphics::Tokens;
use crate::overlays::create_instance::minecraft_choose::{
    MinecraftChoose, MinecraftChooseMessage, MinecraftVersionItem, VersionIcons,
};
use crate::overlays::create_instance::mod_loader_choose::{
    LoaderIcons, ModLoaderChoose, ModLoaderChooseMessage,
};
use crate::overlays::create_instance::version_list::{LOADER_LIST_ID, MINECRAFT_LIST_ID};
use crate::overlays::create_instance::{
    CreateInstance as Dialog, CreateInstanceMessage, Icon, NO_LOADER, SettingsStep,
    SettingsStepMessage, Step,
};
use crate::overlays::dialogs::shell::Dialog as Shell;
use crate::shared::Shared;

/// The dialog's panel size, 480×480.
const DIALOG_WIDTH: f32 = 480.0;
const DIALOG_HEIGHT: f32 = 480.0;

/// `leave-timer`: how long the mounted screen zooms out before the next mounts.
const LEAVE: u64 = 80;
/// `enter-timer`: one frame at the enter rest, so the renderer sees it.
const ARRIVE: u64 = 16;

/// The four loaders, in the order the form offers them, after `"None"`.
const LOADERS: [&str; 4] = ["Fabric", "Quilt", "Forge", "Neoforge"];

/// One Minecraft version, owned, so the chooser can borrow a slice of them.
#[derive(Debug, Clone)]
pub struct Version {
    pub id: String,
    pub kind: String,
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

/// What a loader's list holds: its versions, whether the fetch is in flight, and
/// whether it came back with something (an empty list disables the option).
#[derive(Debug, Clone)]
struct LoaderList {
    versions: Vec<String>,
    loading: bool,
    available: bool,
}

impl Default for LoaderList {
    fn default() -> Self {
        Self {
            versions: Vec::new(),
            loading: true,
            available: false,
        }
    }
}

/// `Dialogs.create-instance-visible = false`, only when this dialog owns it.
fn clear_dialog_flag(shared: &mut Shared) {
    if shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
        shared.dialogs.close();
    }
}

/// The create-instance dialog's state.
#[derive(Debug, Default)]
pub struct CreateInstance {
    open: bool,
    /// The generation of the pending close settle, or `None` while open. A timed
    /// close keeps the panel content mounted until the shell's leave ends.
    closing: Option<u64>,
    generation: u64,
    /// The screen asked for; the title follows it at once.
    step: Step,
    /// The screen mounted, which follows `step` after the leave.
    shown: Step,
    /// Whether the mounted screen is playing its leave half.
    leaving: bool,
    /// Whether the arriving screen is at its enter rest for one frame.
    entering: bool,
    /// Which way the zoom plays: `true` is "in".
    direction_in: bool,

    custom_name: String,
    /// The name the card proposes while `custom_name` is empty, kept in step with
    /// the version and the loader.
    default_name: String,
    name_editing: bool,
    background_path: String,
    background_image: Option<Handle>,
    creating: bool,

    minecraft_loading: bool,
    manifest: Vec<Version>,
    /// The rows the version chooser draws: the manifest filtered by the category
    /// and the search query.
    visible: Vec<MinecraftVersionItem>,
    category: String,
    minecraft_search: String,
    minecraft_version: String,

    loaders: [LoaderList; 4],
    /// `loader-option-enabled`: the four loaders and "None", in the select's own
    /// order.
    loader_options: [bool; 5],
    mod_loader_type: String,
    mod_loader_version: String,
    loader_search: String,

    version_scroll: (f32, f32),
    loader_scroll: (f32, f32),
}

/// The dialog's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The dialog was dismissed: the dim, Escape, or the panel's own close.
    Close,
    /// The Minecraft manifest came back.
    Manifest(Option<Vec<Version>>),
    /// One loader list came back: the index into [`LOADERS`].
    LoaderList(usize, Option<Vec<String>>),
    /// The settings step's own callbacks.
    Settings(SettingsStepMessage),
    /// The version chooser's.
    Minecraft(MinecraftChooseMessage),
    /// The loader chooser's.
    ModLoader(ModLoaderChooseMessage),
    /// The background picker's answer: the path and the decoded picture.
    Background(Option<(String, Option<Handle>)>),
    /// The leave half has played: the asked-for screen mounts.
    Leave,
    /// The arriving screen has rested for a frame and can settle.
    Arrive,
    /// `create()` wrote the instance; the id is `None` when it failed.
    Created(Option<String>),
    /// The dialog shell's leave finished; the form can be cleared.
    Settled(u64),
}

impl CreateInstance {
    /// The dialog at rest: closed, with no manifest and no loader list.
    pub fn new() -> Self {
        Self {
            category: "releases".to_owned(),
            default_name: crate::i18n::create_instance::create_instance::unnamed_instance()
                .to_owned(),
            loader_options: [true, false, false, false, false],
            mod_loader_type: NO_LOADER.to_owned(),
            ..Self::default()
        }
    }

    /// Whether the dialog is up.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The dialog the shell asked for: `Dialogs.create-instance-visible`. Opening
    /// resets the form and mounts the version chooser, which is the first screen.
    pub fn opened(&mut self) -> Task<Message> {
        if self.open {
            return Task::none();
        }

        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        *self = Self::new();
        self.generation = generation;
        self.open = true;
        self.step = Step::MinecraftChoose;
        self.shown = Step::MinecraftChoose;
        self.minecraft_loading = true;

        Task::batch([self.load_versions(), self.fetch_manifest()])
    }

    /// `load-minecraft-versions`: the manifest, cached by the crate for half an
    /// hour.
    fn fetch_manifest(&mut self) -> Task<Message> {
        Task::perform(
            async move {
                let manifest = install::get_minecraft_version_list().await.ok()?;

                Some(manifest.versions.into_iter().map(version_of).collect())
            },
            Message::Manifest,
        )
    }

    /// The category's rows, which is what the version chooser draws.
    fn load_versions(&mut self) -> Task<Message> {
        self.fetch_manifest()
    }

    /// `changed step`: where the zoom goes, and which screen is leaving.
    fn request_step(&mut self, step: Step) -> Task<Message> {
        if self.step == step {
            return Task::none();
        }

        self.step = step;

        // The direction comes from the screen being left.
        self.direction_in = step == Step::MinecraftChoose
            || (step == Step::Settings && self.shown == Step::ModLoaderChoose);

        if self.shown == Step::None {
            // The first screen just appears; mounting is not animated.
            self.shown = step;
            return Task::none();
        }

        if step == self.shown {
            // Asking for the screen that is leaving calls the swap off.
            self.leaving = false;
            return Task::none();
        }

        self.leaving = true;

        Task::perform(
            async move {
                std::thread::sleep(std::time::Duration::from_millis(LEAVE));
            },
            |()| Message::Leave,
        )
    }

    /// `create()`: the instance is written off the event loop.
    fn create(&mut self) -> Task<Message> {
        if self.creating {
            return Task::none();
        }

        let name = if self.custom_name.is_empty() {
            self.default_name.clone()
        } else {
            self.custom_name.clone()
        };
        let minecraft = self.minecraft_version.clone();
        let loader_type = self.mod_loader_type.clone();
        let loader_version = self.mod_loader_version.clone();
        let background = self.background_path.clone();

        self.creating = true;

        Task::perform(
            async move {
                write_instance(
                    &name,
                    &minecraft,
                    &loader_type,
                    &loader_version,
                    &background,
                )
                .await
            },
            Message::Created,
        )
    }

    /// The name the card proposes: the version, and the loader when there is
    /// one.
    fn refresh_default_name(&mut self) {
        let base = if self.minecraft_version.is_empty() {
            crate::i18n::create_instance::create_instance::unnamed_instance().to_owned()
        } else {
            self.minecraft_version.clone()
        };
        self.default_name = if self.mod_loader_type.is_empty()
            || self.mod_loader_type.eq_ignore_ascii_case(NO_LOADER)
        {
            base
        } else {
            format!(
                "{}-{}{}",
                base,
                self.mod_loader_type.to_lowercase(),
                self.mod_loader_version
            )
        };
    }

    /// `loader-option-enabled`: a loader is only selectable once its list for the
    /// chosen version came back with something in it.
    fn refresh_loader_options(&mut self) {
        self.loader_options = [
            true,
            self.loaders[0].available,
            self.loaders[1].available,
            self.loaders[3].available,
            self.loaders[2].available,
        ];
    }

    /// The version rows for the category and search query on show.
    fn refilter(&mut self) {
        let query = self.minecraft_search.trim().to_lowercase();

        self.visible = self
            .manifest
            .iter()
            .filter(|version| match self.category.as_str() {
                "snapshot" => version.kind == "snapshot",
                "old" => version.kind.contains("old"),
                _ => version.kind == "release",
            })
            .filter(|version| query.is_empty() || version.id.to_lowercase().contains(&query))
            .map(|version| MinecraftVersionItem {
                id: version.id.clone(),
                kind: version.kind.clone(),
                year: version.year,
                month: version.month,
                day: version.day,
            })
            .collect();
    }

    /// `select-minecraft-version`: the four loader lists refetch for the new
    /// version, and the version picked twice is a no-op.
    fn select_version(&mut self, version: String) -> Task<Message> {
        if self.minecraft_version == version {
            return Task::none();
        }

        self.minecraft_version = version.clone();
        self.mod_loader_version.clear();
        self.loader_search.clear();
        self.loader_scroll = (0.0, 0.0);
        self.refresh_default_name();
        self.loader_options = [true, false, false, false, false];

        for loader in &mut self.loaders {
            loader.available = false;
            loader.loading = true;
        }

        Task::batch(
            (0..LOADERS.len())
                .map(|index| fetch_loader(index, version.clone()))
                .collect::<Vec<_>>(),
        )
    }

    /// One message, applied to the form.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Close => {
                clear_dialog_flag(shared);

                self.begin_close()
            }
            Message::Settled(generation) => {
                if self.closing == Some(generation) {
                    self.closing = None;
                    self.close();
                }

                Task::none()
            }
            Message::Manifest(manifest) => {
                self.minecraft_loading = false;

                let Some(manifest) = manifest else {
                    return Task::none();
                };

                let latest = manifest
                    .iter()
                    .find(|version| version.kind == "release")
                    .map(|version| version.id.clone());
                self.manifest = manifest;
                self.refilter();

                match latest {
                    Some(version) if self.minecraft_version.is_empty() => {
                        self.select_version(version)
                    }
                    _ => Task::none(),
                }
            }
            Message::LoaderList(index, versions) => {
                let Some(list) = self.loaders.get_mut(index) else {
                    return Task::none();
                };

                list.loading = false;
                match versions {
                    Some(versions) => {
                        list.available = !versions.is_empty();
                        list.versions = versions;
                    }
                    None => {
                        list.available = false;
                        list.versions.clear();
                    }
                }
                self.refresh_loader_options();

                Task::none()
            }
            Message::Settings(message) => match message {
                SettingsStepMessage::NameEditing(editing) => {
                    self.name_editing = editing;

                    Task::none()
                }
                SettingsStepMessage::CustomName(name) => {
                    self.custom_name = name;

                    Task::none()
                }
                SettingsStepMessage::PickBackground => Task::perform(
                    async move {
                        const IMAGE_EXTENSIONS: [&str; 9] = [
                            "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg", "ico",
                        ];

                        let file = rfd::AsyncFileDialog::new()
                            .add_filter(
                                crate::i18n::create_instance::create_instance::images(),
                                &IMAGE_EXTENSIONS,
                            )
                            .pick_file()
                            .await?;
                        let path: PathBuf = file.path().to_path_buf();
                        let handle = std::fs::read(&path).ok().map(Handle::from_bytes);

                        Some((path.to_string_lossy().into_owned(), handle))
                    },
                    Message::Background,
                ),
                SettingsStepMessage::RemoveBackground => {
                    self.background_path.clear();
                    self.background_image = None;

                    Task::none()
                }
                SettingsStepMessage::Step(step) => self.request_step(step),
                SettingsStepMessage::ModLoaderType(loader) => {
                    self.mod_loader_type = loader;
                    self.mod_loader_version.clear();
                    self.loader_search.clear();
                    self.loader_scroll = (0.0, 0.0);
                    self.refresh_default_name();

                    Task::none()
                }
                SettingsStepMessage::Create => self.create(),
            },
            Message::Minecraft(message) => match message {
                MinecraftChooseMessage::SearchChanged(query) => {
                    self.minecraft_search = query;
                    self.refilter();
                    self.version_scroll = (0.0, 0.0);

                    scroll_to_top(MINECRAFT_LIST_ID)
                }
                MinecraftChooseMessage::VersionCategory(category) => {
                    self.category = category;
                    self.refilter();
                    self.version_scroll = (0.0, 0.0);

                    scroll_to_top(MINECRAFT_LIST_ID)
                }
                // A version row picks the version and returns to the form; the
                // loader lists keep loading behind the form's spinner.
                MinecraftChooseMessage::SelectVersion(version) => {
                    let fetch = self.select_version(version);
                    let step = self.request_step(Step::Settings);

                    Task::batch([fetch, step])
                }
                MinecraftChooseMessage::Scrolled {
                    content_y,
                    viewport_height,
                } => {
                    self.version_scroll = (content_y, viewport_height);

                    Task::none()
                }
                MinecraftChooseMessage::OpenVersionWiki(version) => {
                    open_wiki(&version, shared);

                    Task::none()
                }
            },
            Message::ModLoader(message) => match message {
                ModLoaderChooseMessage::SearchChanged(query) => {
                    self.loader_search = query;
                    self.loader_scroll = (0.0, 0.0);

                    scroll_to_top(LOADER_LIST_ID)
                }
                // A loader version picks the last screen: the form.
                ModLoaderChooseMessage::SelectVersion(version) => {
                    self.mod_loader_version = version;
                    self.refresh_default_name();

                    self.request_step(Step::Settings)
                }
                ModLoaderChooseMessage::Scrolled {
                    content_y,
                    viewport_height,
                } => {
                    self.loader_scroll = (content_y, viewport_height);

                    Task::none()
                }
            },
            Message::Background(picked) => {
                let Some((path, image)) = picked else {
                    return Task::none();
                };

                self.background_path = path;
                self.background_image = image;

                Task::none()
            }
            Message::Leave => {
                if !self.leaving {
                    return Task::none();
                }

                self.leaving = false;
                if self.step != self.shown {
                    self.shown = self.step;
                    self.entering = true;

                    return Task::perform(
                        async move {
                            std::thread::sleep(std::time::Duration::from_millis(ARRIVE));
                        },
                        |()| Message::Arrive,
                    );
                }

                Task::none()
            }
            Message::Arrive => {
                self.entering = false;

                Task::none()
            }
            Message::Created(id) => {
                clear_dialog_flag(shared);
                let task = self.begin_close();

                // The shell reloads the listing with the id, which selects the new
                // instance as it lands.
                log::debug!(target: "app", "the create dialog finished: {id:?}");

                task
            }
        }
    }

    /// Starts the shell's leave; [`Message::Settled`] clears the form afterwards.
    fn begin_close(&mut self) -> Task<Message> {
        if self.closing.is_some() || !self.open {
            return Task::none();
        }

        self.open = false;
        self.leaving = false;
        self.entering = false;
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        self.closing = Some(generation);

        Task::perform(
            async move {
                std::thread::sleep(std::time::Duration::from_millis(300));
            },
            move |()| Message::Settled(generation),
        )
    }

    /// Clears the form, as `changed open` did when the dialog closed.
    pub fn close(&mut self) {
        let generation = self.generation;
        *self = Self::new();
        self.generation = generation;
    }

    /// The screen's zoom phase.
    fn phase(&self) -> Phase {
        if self.leaving {
            Phase::Leave
        } else if self.entering {
            Phase::Enter
        } else {
            Phase::Shown
        }
    }

    /// The dialog on its layer: the panel, its dim, its title and the mounted
    /// screen.
    pub fn view<'a>(&'a self, tokens: Tokens) -> iced::Element<'a, Message> {
        let content_width = Dialog::new().dialog_width(DIALOG_WIDTH).content_width();
        let version_height = Dialog::new()
            .dialog_height(DIALOG_HEIGHT)
            .version_screen_height();
        let loader_height = Dialog::new()
            .dialog_height(DIALOG_HEIGHT)
            .loader_screen_height();

        let loader = LOADERS
            .iter()
            .position(|name| *name == self.mod_loader_type);
        let loader_versions: &[String] = loader
            .and_then(|index| self.loaders.get(index))
            .map_or(&[][..], |list| &list.versions);

        let phase = self.phase();
        let direction = if self.direction_in {
            Direction::In
        } else {
            Direction::Out
        };

        let mut settings = SettingsStep::new()
            .phase(phase)
            .direction(direction)
            .custom_name(&self.custom_name)
            .default_name(&self.default_name)
            .name_editing(self.name_editing)
            .background_path(&self.background_path)
            .creating(self.creating)
            .minecraft_version(&self.minecraft_version)
            .mod_loader_type(&self.mod_loader_type)
            .mod_loader_loading(self.loaders.iter().any(|loader| loader.loading))
            .mod_loader_version(&self.mod_loader_version)
            .loader_option_enabled(&self.loader_options)
            .content_width(content_width);

        if let Some(image) = &self.background_image {
            settings = settings.background_image(image.clone());
        }

        let dialog: Dialog<'a> = Dialog::new()
            .step(self.step)
            .shown(self.shown)
            .dialog_width(DIALOG_WIDTH)
            .dialog_height(DIALOG_HEIGHT);

        let dialog = dialog
            .settings(settings)
            .minecraft(
                MinecraftChoose::new()
                    .phase(phase)
                    .direction(direction)
                    .screen_height(version_height)
                    .versions(&self.visible)
                    .version_category(&self.category)
                    .search_query(&self.minecraft_search)
                    .minecraft_loading(self.minecraft_loading)
                    .content_y(self.version_scroll.0)
                    .viewport_height(self.version_scroll.1)
                    .icons(version_icons()),
            )
            .mod_loader(
                ModLoaderChoose::new()
                    .phase(phase)
                    .direction(direction)
                    .screen_height(loader_height)
                    .loader_type(&self.mod_loader_type)
                    .versions(loader_versions)
                    .search_query(&self.loader_search)
                    .content_y(self.loader_scroll.0)
                    .viewport_height(self.loader_scroll.1)
                    .icons(loader_icons()),
            );

        let body = dialog.view(tokens).map(|inner| match inner {
            CreateInstanceMessage::Settings(message) => Message::Settings(message),
            CreateInstanceMessage::Minecraft(message) => Message::Minecraft(message),
            CreateInstanceMessage::ModLoader(message) => Message::ModLoader(message),
        });

        Shell::new(tokens, body)
            .dialog_visible(self.open)
            .dialog_width(DIALOG_WIDTH)
            .dialog_height(DIALOG_HEIGHT)
            .dismissible(!self.creating)
            .on_dismiss(Message::Close)
            .view()
    }
}

use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase};

fn version_of(info: install::vanilla::VersionInfo) -> Version {
    use chrono::{Datelike, Local};

    let date = chrono::DateTime::parse_from_rfc3339(&info.release_time)
        .map(|time| time.with_timezone(&Local))
        .ok();

    Version {
        id: info.id,
        kind: info.r#type,
        year: date.map(|date| date.year()).unwrap_or_default(),
        month: date.map(|date| date.month() as i32).unwrap_or_default(),
        day: date.map(|date| date.day() as i32).unwrap_or_default(),
    }
}

fn fetch_loader(index: usize, minecraft: String) -> Task<Message> {
    Task::perform(
        async move {
            match LOADERS.get(index).copied() {
                Some("Fabric") => {
                    install::get_fabric_version_list(&minecraft)
                        .await
                        .ok()
                        .map(|list| {
                            list.as_slice()
                                .iter()
                                .map(|artifact| artifact.loader.version.clone())
                                .collect()
                        })
                }
                Some("Quilt") => {
                    install::get_quilt_version_list(&minecraft)
                        .await
                        .ok()
                        .map(|list| {
                            list.as_slice()
                                .iter()
                                .map(|version| version.loader.version.clone())
                                .collect()
                        })
                }
                Some("Forge") => install::get_forge_version_list()
                    .await
                    .ok()
                    .map(|list| list.get(&minecraft).unwrap_or_default().to_vec()),
                _ => install::get_neoforge_version_list()
                    .await
                    .ok()
                    .map(|list| filter_neoforge_version_list(&minecraft, &list)),
            }
        },
        move |versions| Message::LoaderList(index, versions),
    )
}

async fn write_instance(
    name: &str,
    minecraft: &str,
    loader_type: &str,
    loader_version: &str,
    background: &str,
) -> Option<String> {
    let modded = !loader_type.is_empty() && !loader_type.eq_ignore_ascii_case(NO_LOADER);
    let config = InstanceConfig {
        name: name.to_string(),
        runtime: InstanceRuntime {
            minecraft: minecraft.to_string(),
            mod_loader_type: modded.then(|| mod_loader_of(loader_type)).flatten(),
            mod_loader_version: (modded && !loader_version.is_empty())
                .then(|| loader_version.to_string()),
        },
        launch_config: InstanceLaunchConfig {
            enable_instance_specific_settings: false,
            ..Default::default()
        },
        ..Default::default()
    };

    let id = match instance::create_instance(config, None).await {
        Ok(id) => id,
        Err(error) => {
            log::error!(target: "app", "failed to create the instance: {error}");
            return None;
        }
    };

    if !background.is_empty()
        && let Err(error) =
            instance::add_background_image(std::path::Path::new(background), &id).await
    {
        log::error!(target: "app", "failed to set the background of '{id}': {error}");
    }

    Some(id)
}

fn mod_loader_of(value: &str) -> Option<ModLoaderType> {
    match value {
        "Fabric" => Some(ModLoaderType::Fabric),
        "Quilt" => Some(ModLoaderType::Quilt),
        "Forge" => Some(ModLoaderType::Forge),
        "Neoforge" => Some(ModLoaderType::Neoforge),
        _ => None,
    }
}

/// A Neoforge version as the filter picks them: those whose version string
/// encodes the given Minecraft version.
fn filter_neoforge_version_list(mcversion: &str, versions: &[String]) -> Vec<String> {
    versions
        .iter()
        .filter(|version| {
            neoforge_minecraft_version(version).is_some_and(|minecraft| minecraft == mcversion)
        })
        .cloned()
        .collect()
}

/// The Minecraft version a Neoforge version targets: a four-group version's first
/// three groups with a trailing `0` dropped, and a three-group version with the
/// omitted leading `1` put back.
pub(crate) fn neoforge_minecraft_version(version: &str) -> Option<String> {
    if let Some(groups) = neoforge_groups(version, 4) {
        let (major, minor, patch) = (groups[0], groups[1], groups[2]);
        return Some(if patch == "0" {
            if minor == "0" {
                major.to_string()
            } else {
                format!("{major}.{minor}")
            }
        } else {
            format!("{major}.{minor}.{patch}")
        });
    }

    if let Some(groups) = neoforge_groups(version, 3) {
        let (minor, patch) = (groups[0], groups[1]);
        return Some(if patch == "0" {
            format!("1.{minor}")
        } else {
            format!("1.{minor}.{patch}")
        });
    }

    None
}

fn neoforge_groups(version: &str, count: usize) -> Option<Vec<&str>> {
    let (numbers, suffix) = match version.split_once('-') {
        Some((numbers, suffix)) => (numbers, Some(suffix)),
        None => (version, None),
    };

    if let Some(suffix) = suffix
        && (suffix.is_empty()
            || !suffix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_'))
    {
        return None;
    }

    let groups: Vec<&str> = numbers.split('.').collect();
    let numeric = |group: &&str| !group.is_empty() && group.chars().all(|c| c.is_ascii_digit());

    (groups.len() == count && groups.iter().all(numeric)).then_some(groups)
}

/// Puts a chooser list back at the top after its rows change.
fn scroll_to_top(list_id: &'static str) -> Task<Message> {
    iced::widget::operation::scroll_to(
        iced::widget::Id::new(list_id),
        iced::widget::scrollable::AbsoluteOffset {
            x: None,
            y: Some(0.0),
        },
    )
}

/// `open-minecraft-version-wiki`: the version's page, on the Chinese wiki for a
/// Chinese locale and the English one otherwise.
fn open_wiki(version: &str, shared: &Shared) {
    let language = shared.config.language.as_deref().unwrap_or("en_us");
    let chinese = matches!(language, "zh_cn" | "zh_tw");
    let url = if chinese {
        format!("https://zh.minecraft.wiki/w/Java版{}", version)
    } else {
        format!("https://minecraft.wiki/w/Java_Edition_{}", version)
    };

    if let Err(error) = open::that(url) {
        log::warn!(target: "app", "failed to open the version wiki: {error}");
    }
}

/// `version-icon(kind)`: the three bitmaps out of `assets/images/`.
fn version_icons() -> VersionIcons {
    static RELEASE: LazyLock<Icon> =
        LazyLock::new(|| Icon::Raster(Handle::from_bytes(RELEASE_BYTES.to_vec())));
    static SNAPSHOT: LazyLock<Icon> =
        LazyLock::new(|| Icon::Raster(Handle::from_bytes(SNAPSHOT_BYTES.to_vec())));
    static OLD: LazyLock<Icon> =
        LazyLock::new(|| Icon::Raster(Handle::from_bytes(OLD_BYTES.to_vec())));

    VersionIcons {
        release: Some(RELEASE.clone()),
        snapshot: Some(SNAPSHOT.clone()),
        old: Some(OLD.clone()),
    }
}

/// `loader-icon(loader-type)`: the four marks out of `assets/images/`.
fn loader_icons() -> LoaderIcons {
    static FABRIC: LazyLock<Icon> =
        LazyLock::new(|| Icon::Raster(Handle::from_bytes(FABRIC_BYTES.to_vec())));
    static QUILT: LazyLock<Icon> =
        LazyLock::new(|| Icon::Vector(iced::widget::svg::Handle::from_memory(QUILT_BYTES)));
    static FORGE: LazyLock<Icon> =
        LazyLock::new(|| Icon::Vector(iced::widget::svg::Handle::from_memory(FORGE_BYTES)));
    static NEOFORGE: LazyLock<Icon> =
        LazyLock::new(|| Icon::Raster(Handle::from_bytes(NEOFORGE_BYTES.to_vec())));

    LoaderIcons {
        fabric: Some(FABRIC.clone()),
        quilt: Some(QUILT.clone()),
        forge: Some(FORGE.clone()),
        neoforge: Some(NEOFORGE.clone()),
    }
}

const RELEASE_BYTES: &[u8] = crate::assets::images::MINECRAFT;
const SNAPSHOT_BYTES: &[u8] = crate::assets::images::COMMAND_BLOCK;
const OLD_BYTES: &[u8] = crate::assets::images::ANCIENT_DEBRIS;
const FABRIC_BYTES: &[u8] = crate::assets::images::FABRIC;
const QUILT_BYTES: &[u8] = crate::assets::images::QUILT;
const FORGE_BYTES: &[u8] = crate::assets::images::FORGE;
const NEOFORGE_BYTES: &[u8] = crate::assets::images::NEOFORGE;

/// Unused import guard: `iced::widget::image` is what `MinecraftChoose` draws the
/// icons with.
#[allow(unused)]
type _Image = image::Handle;

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    pub(crate) fn create_instance_message(
        &mut self,
        inner: crate::overlays::create_instance::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::create_instance::controller::Message as Create;

        match inner {
            Create::Created(ref id) => {
                let written = id.clone();
                if cx.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    cx.shared.dialogs.close();
                }
                let task = self.create_instance.update(inner, &mut *cx.shared);

                Task::batch([
                    task.map(|inner| ShellMessage::Overlays(OverlayMessage::CreateInstance(inner))),
                    match written {
                        Some(id) => cx.screens.reload_selecting(id),
                        None => cx.screens.reload_instances(),
                    },
                ])
            }
            Create::Close => {
                if cx.shared.dialogs.open == Some(crate::shared::Dialog::CreateInstance) {
                    cx.shared.dialogs.close();
                }

                self.create_instance
                    .update(inner, &mut *cx.shared)
                    .map(|inner| ShellMessage::Overlays(OverlayMessage::CreateInstance(inner)))
            }
            inner => self
                .create_instance
                .update(inner, &mut *cx.shared)
                .map(|inner| ShellMessage::Overlays(OverlayMessage::CreateInstance(inner))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CreateInstance, neoforge_minecraft_version};
    use crate::overlays::create_instance::NO_LOADER;

    /// A Neoforge version names the Minecraft version it targets, in both the
    /// four-group and the short form.
    #[test]
    fn a_neoforge_version_names_its_minecraft_version() {
        assert_eq!(
            neoforge_minecraft_version("20.4.237").as_deref(),
            Some("1.20.4")
        );
        assert_eq!(
            neoforge_minecraft_version("21.1.0").as_deref(),
            Some("1.21.1")
        );
        assert_eq!(
            neoforge_minecraft_version("21.0.167-beta").as_deref(),
            Some("1.21")
        );
        assert_eq!(
            neoforge_minecraft_version("1.20.4.237").as_deref(),
            Some("1.20.4")
        );
        assert_eq!(neoforge_minecraft_version("not-a-version"), None);
    }

    #[test]
    fn the_default_name_leaves_out_the_no_loader_choice() {
        let mut dialog = CreateInstance::new();
        dialog.minecraft_version = "1.20.1".to_owned();
        dialog.mod_loader_type = NO_LOADER.to_owned();

        dialog.refresh_default_name();

        assert_eq!(dialog.default_name, "1.20.1");
    }

    #[test]
    fn the_default_name_carries_the_loader_and_its_version() {
        let mut dialog = CreateInstance::new();
        dialog.minecraft_version = "1.20.1".to_owned();
        dialog.mod_loader_type = "Fabric".to_owned();
        dialog.mod_loader_version = "0.15.11".to_owned();

        dialog.refresh_default_name();

        assert_eq!(dialog.default_name, "1.20.1-fabric0.15.11");
    }
}
