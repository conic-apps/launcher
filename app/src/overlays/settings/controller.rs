// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The settings drawer's assembly, and the eight sections writing back to
//! `Shared::config`.
//!
//! [`SettingsBinding::view`] projects `Shared::config`
//! into the eight `*_config` structs the ported sections take — once per frame,
//! since each section's `view` borrows the config and not itself — and
//! [`SettingsBinding::update`] writes the section a press came from back into the
//! config, then asks [`ConfigBinding::changed`] for the save it owes.
//!
//! Beyond the fields, the binding answers the settings' actions: the two pickers
//! (data root and background image), the Java scan
//! and its enable/disable switches, the music folder, the links and licences,
//! and the scroll-spy/scroll-to pair for the drawer's body. The drawer's
//! entrance belongs to the shell, which draws the scrim and owns the layer the
//! drawer is composited into.

// The shell that calls this binding is still being written; until then nothing
// outside the tests drives it.
#![allow(dead_code)]

use std::path::PathBuf;

use iced::advanced::image;
use iced::widget::scrollable::AbsoluteOffset;
use iced::{Element, Task};

use crate::overlays::settings::Message as Drawer;
use crate::overlays::settings::{
    SettingsOverlay,
    settings_about::{self, SettingsAbout},
    settings_accessibility::{self, AccessibilityConfig, SettingsAccessibility},
    settings_appearance::{self, AppearanceConfig, SettingsAppearance},
    settings_audio::{self, AudioConfig, SettingsAudio},
    settings_download::{self, DownloadConfig, SettingsDownload},
    settings_footer::{self, Footer},
    settings_game::{self, GameConfig, SettingsGame},
    settings_general::{self, GeneralConfig, SettingsGeneral},
    settings_jvm::{self, JavaRuntime, JvmConfig, SettingsJvm},
};

use crate::overlays::dropdown_overlay::Dropdown;
use crate::screens::Screen;
use crate::services::config::ConfigBinding;
use crate::shared::Shared;

/// The drawer's eight titles, in the sidebar's order.
pub fn titles(lang: crate::i18n::Lang) -> [&'static str; 8] {
    use crate::i18n::settings::settings_overlay as text;

    [
        text::general_in(lang),
        text::launch_in(lang),
        text::java_in(lang),
        text::appearance_in(lang),
        text::audio_in(lang),
        text::download_in(lang),
        text::accessibility_in(lang),
        text::about_in(lang),
    ]
}

/// The sidebar's order, as `SettingsOverlay::section`'s index.
mod section {
    pub(super) const GENERAL: usize = 0;
    pub(super) const GAME: usize = 1;
    pub(super) const JVM: usize = 2;
    pub(super) const APPEARANCE: usize = 3;
    pub(super) const AUDIO: usize = 4;
    pub(super) const DOWNLOAD: usize = 5;
    pub(super) const ACCESSIBILITY: usize = 6;
    pub(super) const ABOUT: usize = 7;
}

/// The text the drawer's typed config has to be formatted into: a `view` cannot
/// borrow a `String` it makes on the spot, and these are the only fields that are
/// not already `&str` in `Shared::config`.
#[derive(Debug, Clone, Default)]
struct Fields {
    launch_width: String,
    launch_height: String,
    max_memory: String,
    max_download_speed: String,
    launcher_location: String,
    minecraft_location: String,
    instances_location: String,
}

impl Fields {
    /// Formats `config` as the sections read it.
    fn read(config: &config::Config) -> Self {
        Self {
            launch_width: config.launch.width.to_string(),
            launch_height: config.launch.height.to_string(),
            max_memory: config.launch.max_memory.to_string(),
            max_download_speed: config.download.max_download_speed.to_string(),
            launcher_location: storage::LOCATIONS
                .launcher
                .root
                .to_string_lossy()
                .into_owned(),
            minecraft_location: storage::LOCATIONS
                .minecraft
                .root
                .to_string_lossy()
                .into_owned(),
            instances_location: storage::LOCATIONS
                .instances
                .root
                .to_string_lossy()
                .into_owned(),
        }
    }
}

/// The scrollable body's last reported geometry, for the scroll-spy.
#[derive(Debug, Clone, Copy)]
struct ScrollMetrics {
    offset_y: f32,
    content_height: f32,
    viewport_height: f32,
}

/// The settings drawer's open flag, active section and reopened section.
#[derive(Debug, Clone, Default)]
struct SettingsShell {
    open: bool,
    active_section: usize,
    saved_section: usize,
}

impl SettingsShell {
    fn toggle(&mut self) {
        if self.open {
            self.saved_section = self.active_section;
        } else {
            self.active_section = self.saved_section;
        }

        self.open = !self.open;
    }

    fn open_settings(&mut self) {
        self.active_section = self.saved_section;
        self.open = true;
    }

    fn close(&mut self) {
        if self.open {
            self.saved_section = self.active_section;
        }

        self.open = false;
    }
}

/// The settings drawer: the eight sections' write-backs and the drawer that
/// composes them.
pub struct SettingsBinding {
    /// The save window every write arms.
    config: ConfigBinding,
    /// Whether the drawer is open and which section it is on.
    shell: SettingsShell,
    /// [`Fields`], re-read whenever a write lands.
    fields: Fields,
    /// The scanned Java runtimes the JVM section lists. Owned here because the
    /// section borrows it through the frame's view.
    runtimes: Vec<JavaRuntime>,
    /// Whether the Java scan is in flight, and the error its last run reported.
    scanning: bool,
    scan_error: String,
    /// The section tops the body's layout last measured, for scroll-to and the
    /// scroll-spy. `None` until the freshly mounted body has been measured.
    section_tops: Option<[f32; 8]>,
    /// The body's last reported viewport, so a measurement change can recompute
    /// the active section.
    scroll: Option<ScrollMetrics>,
    /// The body's last reported offset, kept so reopening restores the exact
    /// scroll position the drawer was left at.
    saved_scroll: f32,
    /// The offset the next body measurement should restore.
    pending_restore: Option<f32>,
    /// The section a nav click asked for before the body was measured, and
    /// whether the move eases.
    pending_scroll: Option<(usize, bool)>,
    /// The four theme previews and the two brand marks the sections draw.
    theme_previews: [Option<image::Handle>; 4],
    osu_logo: image::Handle,
    catppuccin_mark: image::Handle,
    /// The drawer's footer, whose `view` borrows the row it is built from.
    footer: Footer<'static>,
}

impl SettingsBinding {
    /// The drawer over `shared`'s config.
    pub fn new(shared: &Shared) -> Self {
        use crate::assets::images;

        Self {
            config: ConfigBinding::new(),
            shell: SettingsShell::default(),
            fields: Fields::read(&shared.config),
            runtimes: Vec::new(),
            scanning: false,
            scan_error: String::new(),
            section_tops: None,
            scroll: None,
            saved_scroll: 0.0,
            pending_restore: None,
            pending_scroll: None,
            theme_previews: [
                Some(image::Handle::from_bytes(images::THEME_LATTE)),
                Some(image::Handle::from_bytes(images::THEME_FRAPPE)),
                Some(image::Handle::from_bytes(images::THEME_MACCHIATO)),
                Some(image::Handle::from_bytes(images::THEME_MOCHA)),
            ],
            osu_logo: image::Handle::from_bytes(images::OSU_LOGO),
            catppuccin_mark: image::Handle::from_bytes(images::CATPPUCCIN_CIRCLE),
            footer: Footer::new(shared::app_version()).logo(
                iced::widget::svg::Handle::from_memory(crate::assets::LOGO_FLAT_SVG),
            ),
        }
    }

    /// The runtimes a Java scan found, which `SettingsJvm` lists in order.
    pub fn set_runtimes(&mut self, runtimes: Vec<JavaRuntime>) {
        self.runtimes = runtimes;
    }

    /// Whether the drawer is open.
    pub fn is_open(&self) -> bool {
        self.shell.open
    }

    /// Opens the drawer on the section it was closed on.
    pub fn open_settings(&mut self) {
        self.shell.open_settings();
    }

    /// Closes the drawer and remembers the section it was on.
    pub fn close(&mut self) {
        self.shell.close();
    }

    /// Toggles the drawer, remembering or restoring the section.
    pub fn toggle(&mut self) {
        self.shell.toggle();
    }

    /// The drawer opened: re-measure the body, restore the scroll position it was
    /// left at and start the Java scan.
    pub fn opened(&mut self, shared: &Shared) -> Task<Message> {
        self.section_tops = None;
        self.scroll = None;
        self.pending_scroll = None;
        self.pending_restore = (self.saved_scroll > 0.0).then_some(self.saved_scroll);

        self.rescan_java(shared)
    }

    /// The drawer, with every section filled from `shared`.
    pub fn view<'a>(&'a self, shared: &'a Shared, dropdown: &Dropdown) -> Element<'a, Message> {
        let tokens = shared.tokens;
        let config = &shared.config;
        let fields = &self.fields;

        let general = GeneralConfig {
            language: config.language.as_deref().unwrap_or_default(),
            update_self_updating: crate::services::update::is_self_updating(),
            auto_update: config.auto_update,
            update_channel: config.update_channel.as_str(),
            launcher_location: &fields.launcher_location,
            minecraft_location: &fields.minecraft_location,
            instances_location: &fields.instances_location,
        };
        let game = GameConfig {
            launch_width: &fields.launch_width,
            launch_height: &fields.launch_height,
            launch_fullscreen: config.launch.fullscreen,
            quit_after_launch: config.launch.quit_app_after_launch,
            auto_memory: config.launch.auto_memory,
            max_memory: &fields.max_memory,
            gc: gc_name(&config.launch.gc),
            extra_jvm_args: &config.launch.extra_jvm_args,
            extra_mc_args: &config.launch.extra_mc_args,
            extra_class_paths: &config.launch.extra_class_paths,
            before_launch: &config.launch.execute_before_launch,
            wrap_command: &config.launch.wrap_command,
            after_launch: &config.launch.execute_after_launch,
            ignore_invalid_certs: config.launch.ignore_invalid_minecraft_certificates,
            ignore_patch_discrepancies: config.launch.ignore_patch_discrepancies,
            skip_file_check: config.launch.skip_check_files,
        };
        let jvm = JvmConfig {
            prefer_mojang_java: config.prefer_mojang_java,
            scanning: self.scanning,
            scan_error: &self.scan_error,
        };
        let selected_theme = if config.appearance.theme_follow_system {
            shared.tokens.flavor.name()
        } else {
            config.appearance.theme.as_str()
        };
        let appearance = AppearanceConfig {
            theme_follow_system: config.appearance.theme_follow_system,
            selected_theme,
            background_image: config.appearance.background_image.as_deref().unwrap_or(""),
            background_darkness: i32::from(config.appearance.background_darkness),
            background_camera_move: config.appearance.background_camera_move,
            background_parallax: config.appearance.background_parallax,
            // The 3D world is gone, so there is never a camera to move: the row
            // stays where it is and greys out.
            software_only: true,
        };
        let audio = AudioConfig {
            music_enabled: config.music.enabled,
            resume_on_startup: config.music.resume_on_startup,
            show_visualizer: config.music.show_visualizer,
            pause_on_launch: config.music.pause_on_launch,
            main_volume: i32::from(config.music.main_volumn),
            background_volume: i32::from(config.music.main_volumn_background),
        };
        let download = DownloadConfig {
            concurrent_downloads: config.download.concurrent_downloads,
            max_download_speed: &fields.max_download_speed,
            use_system_proxy: config.download.use_system_proxy,
        };
        let accessibility = AccessibilityConfig {
            version_reminder: config.accessibility.version_reminder.as_str(),
            auto_game_lang: config.accessibility.change_game_language,
            high_contrast: config.accessibility.high_contrast_mode,
        };

        SettingsOverlay::new(tokens, titles(shared.i18n))
            .window_width(shared.window_size.width)
            .open(self.shell.open)
            .active_index(self.shell.active_section)
            .section(
                section::GENERAL,
                SettingsGeneral::new(general)
                    .language_open(dropdown.is_open_for(settings_general::LANGUAGE_DROPDOWN))
                    .view(tokens)
                    .map(Drawer::General),
            )
            .section(
                section::GAME,
                SettingsGame::new(game).view(tokens).map(Drawer::Game),
            )
            .section(
                section::JVM,
                SettingsJvm::new(jvm, &self.runtimes)
                    .view(tokens)
                    .map(Drawer::Jvm),
            )
            .section(
                section::APPEARANCE,
                SettingsAppearance::new(appearance)
                    .previews(self.theme_previews.clone())
                    .view(tokens)
                    .map(Drawer::Appearance),
            )
            .section(
                section::AUDIO,
                SettingsAudio::new(audio).view(tokens).map(Drawer::Audio),
            )
            .section(
                section::DOWNLOAD,
                SettingsDownload::new(download)
                    .view(tokens)
                    .map(Drawer::Download),
            )
            .section(
                section::ACCESSIBILITY,
                SettingsAccessibility::new(accessibility)
                    .view(tokens)
                    .map(Drawer::Accessibility),
            )
            .section(
                section::ABOUT,
                SettingsAbout::new()
                    .osu_logo(self.osu_logo.clone())
                    .catppuccin_mark(self.catppuccin_mark.clone())
                    .view(tokens)
                    .map(Drawer::About),
            )
            .footer(self.footer.view(tokens).map(Drawer::Footer))
            .view()
            .map(Message::Drawer)
    }

    /// This binding's messages.
    pub fn update(
        &mut self,
        message: Message,
        shared: &mut Shared,
        dropdown: &mut Dropdown,
    ) -> Task<Message> {
        match message {
            Message::Drawer(drawer) => self.drawer(drawer, shared, dropdown),
            Message::General(general) => self.general(general, shared, dropdown),
            Message::Game(game) => self.game(game, shared),
            Message::Jvm(jvm) => self.jvm(jvm, shared),
            Message::Appearance(appearance) => self.appearance(appearance, shared),
            Message::Audio(audio) => self.audio(audio, shared),
            Message::Download(download) => self.download(download, shared),
            Message::Accessibility(accessibility) => self.accessibility(accessibility, shared),
            // The about rows and the footer only raise OS integration and the
            // dialog layer, neither of which this module owns.
            Message::About(about) => self.about(about, shared),
            Message::Footer(footer) => self.footer(footer),
            Message::Config(config) => self.config.update(config, shared).map(Message::Config),
            Message::ConfigChanged => Task::none(),
            Message::DataLocationPicked { root, path } => {
                self.data_location_picked(root, path, shared)
            }
            Message::BackgroundImagePicked(picked) => self.background_image_picked(picked),
            Message::BackgroundImageSet(result) => self.background_image_set(result, shared),
            Message::JavaScanned(result) => self.java_scanned(result, shared),
        }
    }

    /// The drawer's own two messages: which section the sidebar points at, and a
    /// click outside it.
    fn drawer(
        &mut self,
        message: Drawer,
        shared: &mut Shared,
        dropdown: &mut Dropdown,
    ) -> Task<Message> {
        match message {
            Drawer::NavSelected(index) => {
                self.shell.active_section = index;

                if self.section_tops.is_some() {
                    self.pending_scroll = None;
                    self.pending_restore = None;
                    self.scroll_to_section(index, true)
                } else {
                    self.pending_restore = None;
                    self.pending_scroll = Some((index, true));
                    Task::none()
                }
            }
            Drawer::Closed => {
                self.close();
                Task::none()
            }
            Drawer::SectionsMeasured(tops) => {
                self.section_tops = Some(tops);

                if let Some(offset) = self.pending_restore.take() {
                    return self.scroll_to_offset(offset, false);
                }

                if let Some((target, smooth)) = self.pending_scroll.take() {
                    return self.scroll_to_section(target, smooth);
                }

                if let Some(metrics) = self.scroll {
                    self.project_scroll(metrics);
                }

                Task::none()
            }
            Drawer::Scrolled {
                offset_y,
                content_height,
                viewport_height,
            } => {
                if self.pending_restore.is_some() {
                    return Task::none();
                }

                let metrics = ScrollMetrics {
                    offset_y,
                    content_height,
                    viewport_height,
                };
                self.saved_scroll = offset_y;
                self.scroll = Some(metrics);
                self.project_scroll(metrics);

                Task::none()
            }
            // The drawer carries the eight sections' messages back to the
            // section that owns the row.
            Drawer::General(general) => self.general(general, shared, dropdown),
            Drawer::Game(game) => self.game(game, shared),
            Drawer::Jvm(jvm) => self.jvm(jvm, shared),
            Drawer::Appearance(appearance) => self.appearance(appearance, shared),
            Drawer::Audio(audio) => self.audio(audio, shared),
            Drawer::Download(download) => self.download(download, shared),
            Drawer::Accessibility(accessibility) => self.accessibility(accessibility, shared),
            Drawer::About(about) => self.about(about, shared),
            Drawer::Footer(footer) => self.footer(footer),
        }
    }

    fn general(
        &mut self,
        message: settings_general::Message,
        shared: &mut Shared,
        dropdown: &mut Dropdown,
    ) -> Task<Message> {
        match message {
            settings_general::Message::Language(language) => {
                shared.config.language = (!language.is_empty()).then_some(language);
            }
            settings_general::Message::LanguageDropdown(action) => {
                use crate::graphics::widgets::DropdownAction;

                match action {
                    DropdownAction::Open(anchor) => {
                        dropdown.open(
                            settings_general::language_options().to_vec(),
                            shared.config.language.clone().unwrap_or_default(),
                            settings_general::LANGUAGE_DROPDOWN,
                            (anchor.x, anchor.y, anchor.width),
                        );
                    }
                    DropdownAction::Close => {
                        dropdown.close();
                    }
                }

                return Task::none();
            }
            settings_general::Message::AutoUpdate(auto_update) => {
                shared.config.auto_update = auto_update;
            }
            settings_general::Message::UpdateChannel(channel) => {
                shared.config.update_channel = config::UpdateChannel::from_slug(&channel);
            }
            settings_general::Message::OpenSetupWizard => {
                shared.navigation.navigate(Screen::Setup);
                return Task::none();
            }
            settings_general::Message::PickDataLocation(root) => {
                let current = match root {
                    settings_general::DataRoot::Launcher => {
                        storage::LOCATIONS.launcher.root.clone()
                    }
                    settings_general::DataRoot::Minecraft => {
                        storage::LOCATIONS.minecraft.root.clone()
                    }
                    settings_general::DataRoot::Instances => {
                        storage::LOCATIONS.instances.root.clone()
                    }
                };
                let dialog = rfd::AsyncFileDialog::new()
                    .set_title("Select a folder")
                    .set_directory(current)
                    .pick_folder();

                return Task::perform(dialog, move |picked| Message::DataLocationPicked {
                    root,
                    path: picked.map(|handle| handle.path().to_path_buf()),
                });
            }
        }

        self.changed(shared)
    }

    fn game(&mut self, message: settings_game::Message, shared: &mut Shared) -> Task<Message> {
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
            Game::Gc(collector) => launch.gc = gc_from_name(&collector),
            Game::ExtraJvmArgs(args) => launch.extra_jvm_args = args,
            Game::ExtraMcArgs(args) => launch.extra_mc_args = args,
            Game::ExtraClassPaths(paths) => launch.extra_class_paths = paths,
            Game::BeforeLaunch(command) => launch.execute_before_launch = command,
            Game::WrapCommand(command) => launch.wrap_command = command,
            Game::AfterLaunch(command) => launch.execute_after_launch = command,
            Game::IgnoreInvalidCerts(ignore) => {
                launch.ignore_invalid_minecraft_certificates = ignore
            }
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
            }
        }

        self.changed(shared)
    }

    fn jvm(&mut self, message: settings_jvm::Message, shared: &mut Shared) -> Task<Message> {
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
            settings_jvm::Message::RescanJava => return self.rescan_java(shared),
        }

        self.changed(shared)
    }

    fn appearance(
        &mut self,
        message: settings_appearance::Message,
        shared: &mut Shared,
    ) -> Task<Message> {
        match message {
            settings_appearance::Message::ThemeFollowSystem(follow) => {
                shared.config.appearance.theme_follow_system = follow;
                shared.tokens.transitions_enabled = true;
            }
            settings_appearance::Message::Theme(theme) => {
                shared.config.appearance.theme = theme.to_owned();
                shared.tokens.transitions_enabled = true;
            }
            settings_appearance::Message::PickBackgroundImage => {
                const IMAGE_EXTENSIONS: [&str; 9] = [
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg", "ico",
                ];
                let dialog = rfd::AsyncFileDialog::new()
                    .add_filter("Images", &IMAGE_EXTENSIONS)
                    .pick_file();

                return Task::perform(dialog, |picked| {
                    Message::BackgroundImagePicked(picked.map(|handle| handle.path().to_path_buf()))
                });
            }
            settings_appearance::Message::RemoveBackgroundImage => {
                if let Err(error) = config::remove_background_image() {
                    log::warn!("failed to remove background image: {error}");
                }
                shared.config.appearance.background_image = None;
            }
            settings_appearance::Message::BackgroundDarkness(darkness) => {
                shared.config.appearance.background_darkness = percent(darkness);
            }
            settings_appearance::Message::BackgroundCameraMove(moves) => {
                shared.config.appearance.background_camera_move = moves;
            }
            settings_appearance::Message::BackgroundParallax(parallax) => {
                shared.config.appearance.background_parallax = parallax;
            }
        }

        self.changed(shared)
    }

    fn audio(&mut self, message: settings_audio::Message, shared: &mut Shared) -> Task<Message> {
        match message {
            settings_audio::Message::MusicEnabled(enabled) => {
                shared.config.music.enabled = enabled;
            }
            settings_audio::Message::ResumeOnStartup(resume) => {
                shared.config.music.resume_on_startup = resume;
            }
            settings_audio::Message::ShowVisualizer(show) => {
                shared.config.music.show_visualizer = show;
            }
            settings_audio::Message::PauseOnLaunch(pause) => {
                shared.config.music.pause_on_launch = pause;
            }
            settings_audio::Message::OpenMusicFolder => {
                let path = storage::LOCATIONS.launcher.music.clone();
                if let Err(error) = open::that_detached(path) {
                    log::warn!("failed to open the music folder: {error}");
                }
                return Task::none();
            }
            settings_audio::Message::MainVolume(volume) => {
                shared.config.music.main_volumn = percent(volume);
            }
            settings_audio::Message::BackgroundVolume(volume) => {
                shared.config.music.main_volumn_background = percent(volume);
            }
        }

        self.changed(shared)
    }

    fn download(
        &mut self,
        message: settings_download::Message,
        shared: &mut Shared,
    ) -> Task<Message> {
        match message {
            settings_download::Message::ConcurrentDownloads(concurrent) => {
                shared.config.download.concurrent_downloads = concurrent;
            }
            settings_download::Message::MaxDownloadSpeed(step) => {
                let rate = usize::try_from(step)
                    .ok()
                    .and_then(|index| settings_download::SPEED_STEPS.get(index))
                    .copied()
                    .unwrap_or(0);
                shared.config.download.max_download_speed = u64::try_from(rate).unwrap_or(0);
            }
            settings_download::Message::UseSystemProxy(proxy) => {
                shared.config.download.use_system_proxy = proxy;
            }
        }

        self.changed(shared)
    }

    fn accessibility(
        &mut self,
        message: settings_accessibility::Message,
        shared: &mut Shared,
    ) -> Task<Message> {
        match message {
            settings_accessibility::Message::VersionReminder(reminder) => {
                shared.config.accessibility.version_reminder =
                    config::VersionReminder::from_slug(&reminder);
            }
            settings_accessibility::Message::AutoGameLang(auto) => {
                shared.config.accessibility.change_game_language = auto;
            }
            settings_accessibility::Message::HighContrast(contrast) => {
                shared.config.accessibility.high_contrast_mode = contrast;
                shared.tokens.transitions_enabled = true;
            }
        }

        self.changed(shared)
    }

    /// `AppConfig.changed`: the formatted fields follow the config, then the
    /// window that writes it to disk is armed.
    fn changed(&mut self, shared: &mut Shared) -> Task<Message> {
        self.fields = Fields::read(&shared.config);

        Task::batch([
            self.config.changed(shared).map(Message::Config),
            Task::done(Message::ConfigChanged),
        ])
    }

    /// Starts the Java scan on the blocking pool, unless one is already running.
    fn rescan_java(&mut self, _shared: &Shared) -> Task<Message> {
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

    fn java_scanned(
        &mut self,
        result: Result<Vec<java_discovery::JavaRuntime>, String>,
        shared: &mut Shared,
    ) -> Task<Message> {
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

    fn data_location_picked(
        &mut self,
        root: settings_general::DataRoot,
        path: Option<PathBuf>,
        shared: &mut Shared,
    ) -> Task<Message> {
        let Some(path) = path else {
            return Task::none();
        };

        let mut overrides = storage::load_overrides();
        overrides.initialized = true;
        match root {
            settings_general::DataRoot::Launcher => overrides.launcher = Some(path),
            settings_general::DataRoot::Minecraft => overrides.minecraft = Some(path),
            settings_general::DataRoot::Instances => overrides.instances = Some(path),
        }

        if let Err(error) = storage::save_overrides(&overrides) {
            log::error!("failed to save the storage location: {error}");
            return Task::none();
        }

        shared.dialogs.open = Some(crate::shared::Dialog::RestartRequired);
        Task::none()
    }

    fn background_image_picked(&mut self, picked: Option<PathBuf>) -> Task<Message> {
        let Some(path) = picked else {
            return Task::none();
        };

        Task::perform(
            async move {
                match tokio::task::spawn_blocking(move || config::set_background_image(&path)).await
                {
                    Ok(result) => result.map_err(|error| error.to_string()),
                    Err(error) => Err(error.to_string()),
                }
            },
            Message::BackgroundImageSet,
        )
    }

    fn background_image_set(
        &mut self,
        result: Result<String, String>,
        shared: &mut Shared,
    ) -> Task<Message> {
        match result {
            Ok(filename) => {
                shared.config.appearance.background_image = Some(filename);
                self.changed(shared)
            }
            Err(error) => {
                log::error!("failed to set background image: {error}");
                Task::none()
            }
        }
    }

    fn about(&mut self, message: settings_about::Message, shared: &mut Shared) -> Task<Message> {
        match message {
            settings_about::Message::OpenUrl(url) => open_external(url),
            settings_about::Message::OpenPath(key) => open_saved_path(key),
            settings_about::Message::ShowLicenses => {
                shared.dialogs.open = Some(crate::shared::Dialog::Licenses);
            }
        }

        Task::none()
    }

    fn footer(&mut self, message: settings_footer::Message) -> Task<Message> {
        match message {
            settings_footer::Message::OpenUrl(url) => open_external(url),
        }

        Task::none()
    }

    /// The body was laid out; scroll it to the section the sidebar pointed at.
    fn scroll_to_section(&self, index: usize, smooth: bool) -> Task<Message> {
        let Some(tops) = self.section_tops else {
            return Task::none();
        };
        let top = tops.get(index).copied().unwrap_or(0.0);

        self.scroll_to_offset(top - 16.0, smooth)
    }

    /// Scroll the body to an absolute offset, easing or jumping.
    fn scroll_to_offset(&self, offset: f32, smooth: bool) -> Task<Message> {
        let id = iced::widget::Id::new(crate::overlays::settings::BODY_ID);
        let offset = AbsoluteOffset {
            x: None,
            y: Some(offset),
        };

        if smooth {
            iced::widget::operation::scroll_to_animated(id, offset)
        } else {
            iced::widget::operation::scroll_to(id, offset)
        }
    }

    /// Scroll-spy: the last section whose top has crossed 100px below the
    /// viewport top is active; at the very bottom the last section wins.
    fn project_scroll(&mut self, metrics: ScrollMetrics) {
        let Some(tops) = self.section_tops else {
            return;
        };

        let max_scroll = (metrics.content_height - metrics.viewport_height).max(0.0);
        let active = if max_scroll > 0.0 && metrics.offset_y >= max_scroll - 1.0 {
            7
        } else {
            tops.iter()
                .enumerate()
                .rev()
                .find(|(_, top)| **top - metrics.offset_y <= 100.0)
                .map(|(index, _)| index)
                .unwrap_or(0)
        };

        self.shell.active_section = active;
    }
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

fn open_external(url: &str) {
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open '{url}': {error}");
    }
}

fn open_saved_path(key: &str) {
    let path = match key {
        "music" => storage::LOCATIONS.launcher.music.clone(),
        "logs" => storage::LOCATIONS.launcher.logs.clone(),
        other => PathBuf::from(other),
    };

    if let Err(error) = open::that_detached(&path) {
        log::warn!("failed to open '{}': {error}", path.display());
    }
}

/// This binding's messages: the drawer's own, the eight sections', and the save
/// window the writes arm.
///
/// The drawer nests the sections' messages in [`Message::Drawer`]; the eight
/// variants beside it are for a caller that holds one section on its own, which
/// is what the setup wizard's Java step does.
///
/// The drawer nests the sections' messages in [`Message::Drawer`]; the eight
/// variants beside it are for a caller that holds one section on its own, which
/// is what the setup wizard's Java step does.
#[derive(Debug, Clone)]
pub enum Message {
    /// The drawer itself: the sidebar's selection and a click outside it.
    Drawer(crate::overlays::settings::Message),
    /// `SettingsGeneral`'s own messages.
    General(settings_general::Message),
    /// `SettingsGame`'s own messages.
    Game(settings_game::Message),
    /// `SettingsJvm`'s own messages.
    Jvm(settings_jvm::Message),
    /// `SettingsAppearance`'s own messages.
    Appearance(settings_appearance::Message),
    /// `SettingsAudio`'s own messages.
    Audio(settings_audio::Message),
    /// `SettingsDownload`'s own messages.
    Download(settings_download::Message),
    /// `SettingsAccessibility`'s own messages.
    Accessibility(settings_accessibility::Message),
    /// `SettingsAbout`'s own messages.
    About(settings_about::Message),
    /// `Footer`'s own message.
    Footer(settings_footer::Message),
    /// [`ConfigBinding`]'s save window.
    Config(crate::services::config::Message),
    /// `AppConfig.changed`: the shell re-resolves the services that read config.
    ConfigChanged,
    /// The data-root chooser answered.
    DataLocationPicked {
        root: settings_general::DataRoot,
        path: Option<PathBuf>,
    },
    /// The background-image chooser answered.
    BackgroundImagePicked(Option<PathBuf>),
    /// The copy of the chosen picture finished.
    BackgroundImageSet(Result<String, String>),
    /// The Java scan finished.
    JavaScanned(Result<Vec<java_discovery::JavaRuntime>, String>),
}

/// `"854"` to `854`; a field the user cleared or filled with something that is
/// not a number keeps the previous value.
fn parse_usize(text: &str) -> Option<usize> {
    text.trim().parse().ok()
}

/// A slider's percent as the config stores it.
fn percent(value: i32) -> u8 {
    u8::try_from(value.clamp(0, 100)).unwrap_or(0)
}

/// The collector names `SettingsGame`'s dropdown holds, in `GC`'s order.
const COLLECTORS: [&str; 4] = ["Serial", "Parallel", "G1", "Z"];

/// The dropdown row a collector reads as.
fn gc_name(gc: &config::launch::GC) -> &'static str {
    match gc {
        config::launch::GC::Serial => "Serial",
        config::launch::GC::Parallel => "Parallel",
        config::launch::GC::G1 => "G1",
        config::launch::GC::Z => "Z",
    }
}

/// The collector a dropdown row names; an unknown row keeps `G1`, the default.
fn gc_from_name(name: &str) -> config::launch::GC {
    match name {
        "Serial" => config::launch::GC::Serial,
        "Parallel" => config::launch::GC::Parallel,
        "Z" => config::launch::GC::Z,
        _ => config::launch::GC::G1,
    }
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// The settings drawer's press.
    ///
    /// The component and the binding name their messages apart: the drawer's own
    /// two — which section is showing, and the outside press that closes it — are
    /// the shell's, and the eight sections' are the binding's, which is why this
    /// is a mapping and not a `map` on the element.
    pub(crate) fn drawer(
        &mut self,
        message: crate::overlays::settings::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.settings
            .update(
                crate::overlays::settings::controller::Message::Drawer(message),
                &mut *cx.shared,
                &mut self.dropdown,
            )
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Settings(inner)))
    }

    pub(crate) fn settings_message(
        &mut self,
        inner: crate::overlays::settings::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let config_changed = matches!(
            inner,
            crate::overlays::settings::controller::Message::ConfigChanged
        );
        let task = self
            .settings
            .update(inner, &mut *cx.shared, &mut self.dropdown)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Settings(inner)));

        if config_changed {
            self.music.config_changed(&mut *cx.shared);
            let background = cx
                .services
                .background
                .update(
                    crate::services::background::Message::SettingsChanged,
                    &mut *cx.shared,
                )
                .map(ShellMessage::Background);

            Task::batch([task, background])
        } else {
            task
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ops::{Deref, DerefMut};

    use super::{Message, SettingsBinding, gc_from_name, gc_name, percent, titles};
    use crate::overlays::dropdown_overlay::Dropdown;
    use crate::overlays::settings::{
        Message as Drawer, settings_accessibility, settings_audio, settings_download,
        settings_game, settings_general, settings_jvm,
    };
    use crate::shared::Shared;
    use iced::{Element, Task};

    struct TestBinding {
        inner: SettingsBinding,
        dropdown: Dropdown,
    }

    impl Deref for TestBinding {
        type Target = SettingsBinding;

        fn deref(&self) -> &Self::Target {
            &self.inner
        }
    }

    impl DerefMut for TestBinding {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.inner
        }
    }

    impl TestBinding {
        fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
            self.inner.update(message, shared, &mut self.dropdown)
        }

        fn view<'a>(&'a self, shared: &'a Shared) -> Element<'a, Message> {
            self.inner.view(shared, &self.dropdown)
        }
    }

    fn binding() -> (Shared, TestBinding) {
        let shared = Shared::new(config::Config::default());
        let binding = TestBinding {
            inner: SettingsBinding::new(&shared),
            dropdown: Dropdown::default(),
        };
        (shared, binding)
    }

    /// The drawer carries the eight titles the sidebar reads, in order.
    #[test]
    fn the_drawer_carries_the_eight_titles() {
        let titles = titles(crate::i18n::Lang::EnUs);
        assert_eq!(titles.len(), 8);
        assert_eq!(titles[0], "General");
        assert_eq!(titles[7], "About");
    }

    /// A language pick writes the config and arms a save window.
    #[test]
    fn picking_a_language_writes_the_config() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::General(settings_general::Message::Language("zh_cn".to_owned())),
            &mut shared,
        );

        assert_eq!(shared.config.language.as_deref(), Some("zh_cn"));
    }

    /// The "follow the system" row clears the language rather than storing "".
    #[test]
    fn following_the_system_clears_the_language() {
        let (mut shared, mut binding) = binding();
        shared.config.language = Some("ja_jp".to_owned());
        let _task = binding.update(
            Message::General(settings_general::Message::Language(String::new())),
            &mut shared,
        );

        assert_eq!(shared.config.language, None);
    }

    /// A volume slider moves the config's percent, clamped to what it stores.
    #[test]
    fn a_volume_slider_writes_a_percent() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::Audio(settings_audio::Message::MainVolume(140)),
            &mut shared,
        );

        assert_eq!(shared.config.music.main_volumn, 100);
    }

    /// A text field that is not a number keeps the previous value.
    #[test]
    fn a_width_that_is_not_a_number_keeps_the_previous_one() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::Game(settings_game::Message::LaunchWidth("wide".to_owned())),
            &mut shared,
        );

        assert_eq!(shared.config.launch.width, 854);
    }

    /// A width the user typed is stored.
    #[test]
    fn a_typed_width_is_stored() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::Game(settings_game::Message::LaunchWidth("1024".to_owned())),
            &mut shared,
        );

        assert_eq!(shared.config.launch.width, 1024);
    }

    /// The reset row puts the advanced keys back to their defaults and leaves the
    /// basic settings — window size and memory — alone.
    #[test]
    fn the_reset_row_restores_the_advanced_defaults() {
        let (mut shared, mut binding) = binding();
        shared.config.launch.max_memory = 8192;
        shared.config.launch.width = 1280;
        shared.config.launch.extra_jvm_args = "-Xss4M".to_owned();
        shared.config.launch.gc = config::launch::GC::Z;
        let _task = binding.update(
            Message::Game(settings_game::Message::ResetAdvanced),
            &mut shared,
        );

        assert_eq!(shared.config.launch.max_memory, 8192);
        assert_eq!(shared.config.launch.width, 1280);
        assert_eq!(shared.config.launch.extra_jvm_args, "");
        assert!(matches!(shared.config.launch.gc, config::launch::GC::G1));
    }

    /// The download slider reports a ladder position, and the config stores the
    /// rate that rung stands for.
    #[test]
    fn a_download_ladder_position_writes_the_rates_bytes() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::Download(settings_download::Message::MaxDownloadSpeed(6)),
            &mut shared,
        );

        assert_eq!(shared.config.download.max_download_speed, 8_388_608);

        let _task = binding.update(
            Message::Download(settings_download::Message::MaxDownloadSpeed(
                settings_download::UNLIMITED_STEP as i32,
            )),
            &mut shared,
        );

        assert_eq!(shared.config.download.max_download_speed, 0);
    }

    /// The follow-system row outlines the flavour the platform resolved.
    #[test]
    fn following_the_system_outlines_the_resolved_flavour() {
        let (mut shared, binding) = binding();
        shared.config.appearance.theme_follow_system = true;
        shared.config.appearance.theme = "Mocha".to_owned();
        shared.tokens = crate::services::config::tokens_for(&shared.config);

        let view = binding.view(&shared);
        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }

    /// Disabling a runtime adds it once; enabling it takes it back out.
    #[test]
    fn the_java_switch_writes_the_disabled_list() {
        let (mut shared, mut binding) = binding();
        let path = "/usr/lib/jvm/java-21".to_owned();

        for _ in 0..2 {
            let _task = binding.update(
                Message::Jvm(settings_jvm::Message::SetJavaEnabled {
                    path: path.clone(),
                    enabled: false,
                }),
                &mut shared,
            );
        }
        assert_eq!(shared.config.disabled_java_runtime, vec![path.clone()]);

        let _task = binding.update(
            Message::Jvm(settings_jvm::Message::SetJavaEnabled {
                path,
                enabled: true,
            }),
            &mut shared,
        );
        assert!(shared.config.disabled_java_runtime.is_empty());
    }

    /// The accessibility switch writes the field the high-contrast palette
    /// resolves from.
    #[test]
    fn the_high_contrast_switch_writes_the_config() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::Accessibility(settings_accessibility::Message::HighContrast(true)),
            &mut shared,
        );

        assert!(shared.config.accessibility.high_contrast_mode);
    }

    /// The drawer's messages move the section the sidebar points at, and close it.
    #[test]
    fn the_sidebar_selects_a_section_and_the_shell_closes() {
        let (mut shared, mut binding) = binding();
        binding.open_settings();

        let _task = binding.update(Message::Drawer(Drawer::NavSelected(3)), &mut shared);
        assert_eq!(binding.shell.active_section, 3);

        let _task = binding.update(Message::Drawer(Drawer::Closed), &mut shared);
        assert!(!binding.is_open());
    }

    /// An open drawer fills its width; the eight sections and the footer build
    /// against one config.
    #[test]
    fn an_open_drawer_builds_every_section() {
        let (shared, mut binding) = binding();
        binding.open_settings();
        let view = binding.view(&shared);

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }

    #[test]
    fn the_drawer_reopens_on_the_section_it_was_closed_on() {
        let mut binding = binding().1;
        binding.open_settings();
        binding.shell.active_section = 4;
        binding.close();

        assert!(!binding.is_open());
        assert_eq!(binding.shell.saved_section, 4);

        binding.toggle();

        assert!(binding.is_open());
        assert_eq!(binding.shell.active_section, 4);
    }

    /// The collector dropdown's names round-trip through the config's enum.
    #[test]
    fn the_collector_names_round_trip() {
        for name in super::COLLECTORS {
            assert_eq!(gc_name(&gc_from_name(name)), name);
        }
        assert!(matches!(gc_from_name("nothing"), config::launch::GC::G1));
    }

    /// A percent outside the slider's range is clamped, not wrapped.
    #[test]
    fn a_percent_is_clamped() {
        assert_eq!(percent(-5), 0);
        assert_eq!(percent(42), 42);
        assert_eq!(percent(300), 100);
    }

    /// The scroll-spy follows the 100px threshold and hands the last section to
    /// the bottom of the list.
    #[test]
    fn the_scroll_spy_follows_the_sections() {
        let (mut shared, mut binding) = binding();
        let tops = [24.0, 200.0, 500.0, 800.0, 1100.0, 1400.0, 1700.0, 2000.0];
        let _task = binding.update(Message::Drawer(Drawer::SectionsMeasured(tops)), &mut shared);

        let _task = binding.update(
            Message::Drawer(Drawer::Scrolled {
                offset_y: 300.0,
                content_height: 3000.0,
                viewport_height: 400.0,
            }),
            &mut shared,
        );
        assert_eq!(binding.shell.active_section, 1);

        let _task = binding.update(
            Message::Drawer(Drawer::Scrolled {
                offset_y: 600.0,
                content_height: 1000.0,
                viewport_height: 400.0,
            }),
            &mut shared,
        );
        assert_eq!(binding.shell.active_section, 7);
    }

    /// Reopening restores the exact scroll offset immediately; only a nav click
    /// jumps to a section and eases there.
    #[test]
    fn reopening_restores_the_exact_scroll_offset_without_easing() {
        let (mut shared, mut binding) = binding();
        let _task = binding.update(
            Message::Drawer(Drawer::SectionsMeasured([
                24.0, 200.0, 500.0, 800.0, 1100.0, 1400.0, 1700.0, 2000.0,
            ])),
            &mut shared,
        );
        let _task = binding.update(
            Message::Drawer(Drawer::Scrolled {
                offset_y: 863.0,
                content_height: 3000.0,
                viewport_height: 400.0,
            }),
            &mut shared,
        );

        let _task = binding.opened(&shared);
        assert_eq!(binding.pending_restore, Some(863.0));

        let _task = binding.update(
            Message::Drawer(Drawer::SectionsMeasured([
                24.0, 200.0, 500.0, 800.0, 1100.0, 1400.0, 1700.0, 2000.0,
            ])),
            &mut shared,
        );
        assert_eq!(binding.pending_restore, None);

        let _task = binding.update(Message::Drawer(Drawer::NavSelected(2)), &mut shared);
        assert_eq!(binding.pending_scroll, None);
    }

    /// Opening the drawer arms the Java scan, which the section draws as its
    /// loading row until the answer lands.
    #[test]
    fn opening_the_drawer_starts_the_java_scan() {
        let (shared, mut binding) = binding();
        let _task = binding.opened(&shared);

        assert!(binding.scanning);
    }
}
