// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/settings/mod.rs`: the settings drawer's assembly, and the eight
//! sections writing back to `Shared::config`.
//!
//! The `.slint` translated the drawer in both directions: `apply_config` wrote
//! every `AppConfig` property when the drawer opened, `collect_config` read them
//! back on `changed`. Here [`SettingsBinding::view`] projects `Shared::config`
//! into the eight `*_config` structs the ported sections take — once per frame,
//! since each section's `view` borrows the config and not itself — and
//! [`SettingsBinding::update`] writes the section a press came from back into the
//! config, then asks [`ConfigBinding::changed`] for the save it owes.
//!
//! What the `.slint` did beyond the fields belongs elsewhere, and is listed
//! rather than dropped:
//!
//! * **Scroll-to.** `NavItem.selected(index)` scrolled the body to a section. The
//!   offsets come from the layout that iced only measures while drawing, so the
//!   drawer records the section the sidebar points at
//!   (`Shared::shell.active_section`) and the glide waits for the scroll view to
//!   hand its measurements over.
//! * **The Java scan.** `rescan-java` walks the disk and starts a JVM per
//!   candidate, and `java-runtimes` is what it fills. The JVM section lists
//!   [`SettingsBinding::set_runtimes`]'s slice; the scan itself is the Java
//!   binding's, and until it lands the list is empty and the rescan does
//!   nothing.
//! * **The native pickers.** `pick-data-location`, `pick-background-image`,
//!   `remove-background-image` and `open-path("music")` open dialogs, copy a
//!   picture and reveal a folder — OS integration, owed by the binding that owns
//!   each of those roots.
//! * **The links.** `open-url`, `open-path` and `licenses-visible` are the
//!   about and footer rows' own actions; the dialog layer and the OS integration
//!   behind them are not in this module.
//! * **The catalogue.** A language change moves `config.language` and the locale
//!   [`ConfigBinding::changed`] resolves; loading the catalogue is the i18n
//!   runtime's (`MIGRATION.md`, decision 2).
//! * **The transition.** The drawer's entrance is the shell's, which draws the
//!   scrim and owns the layer the drawer is composited into.

// The shell that calls this binding is still being written; until then nothing
// outside the tests drives it.
#![allow(dead_code)]

use iced::{Element, Task};

use crate::iced_frontend::overlays::settings::Message as Drawer;
use crate::iced_frontend::overlays::settings::{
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

use super::config::ConfigBinding;
use crate::iced_frontend::app::Screen;
use crate::iced_frontend::i18n::tr;
use crate::iced_frontend::shared::Shared;

/// The drawer's eight titles, in the sidebar's order: the same source strings
/// the `.slint` reads through `@tr()`.
pub fn titles() -> [&'static str; 8] {
    [
        tr("SettingsOverlay", "General"),
        tr("SettingsOverlay", "Launch"),
        tr("SettingsOverlay", "Java"),
        tr("SettingsOverlay", "Appearance"),
        tr("SettingsOverlay", "Audio"),
        tr("SettingsOverlay", "Download"),
        tr("SettingsOverlay", "Accessibility"),
        tr("SettingsOverlay", "About"),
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

/// The settings drawer: the eight sections' write-backs and the drawer that
/// composes them.
pub struct SettingsBinding {
    /// The save window every write arms.
    config: ConfigBinding,
    /// [`Fields`], re-read whenever a write lands.
    fields: Fields,
    /// The scanned Java runtimes the JVM section lists. Owned here because the
    /// section borrows it through the frame's view.
    runtimes: Vec<JavaRuntime>,
    /// The drawer's footer, whose `view` borrows the row it is built from.
    footer: Footer<'static>,
}

impl SettingsBinding {
    /// The drawer over `shared`'s config.
    pub fn new(shared: &Shared) -> Self {
        Self {
            config: ConfigBinding::new(),
            fields: Fields::read(&shared.config),
            runtimes: Vec::new(),
            footer: Footer::new(shared::app_version()),
        }
    }

    /// The runtimes a Java scan found, which `SettingsJvm` lists in order.
    pub fn set_runtimes(&mut self, runtimes: Vec<JavaRuntime>) {
        self.runtimes = runtimes;
    }

    /// The drawer, with every section filled from `shared`.
    pub fn view<'a>(&'a self, shared: &'a Shared) -> Element<'a, Message> {
        let tokens = shared.tokens;
        let config = &shared.config;
        let fields = &self.fields;

        let general = GeneralConfig {
            language: config.language.as_deref().unwrap_or_default(),
            update_self_updating: crate::usecases::update::is_self_updating(),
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
            // The scan's own state is the Java binding's; a list that is not
            // being refilled is not scanning.
            scanning: false,
            scan_error: "",
        };
        let appearance = AppearanceConfig {
            theme_follow_system: config.appearance.theme_follow_system,
            selected_theme: &config.appearance.theme,
            background_image: config.appearance.background_image.as_deref().unwrap_or(""),
            background_darkness: i32::from(config.appearance.background_darkness),
            background_camera_move: config.appearance.background_camera_move,
            background_parallax: config.appearance.background_parallax,
            // The 3D world is gone, so there is never a camera to move: the row
            // stays where the `.slint` had it and greys out, which is what the
            // original did on a machine with no OpenGL.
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

        SettingsOverlay::new(tokens, titles())
            .window_width(shared.window_size.width)
            .open(shared.shell.open)
            .active_index(shared.shell.active_section)
            .section(
                section::GENERAL,
                SettingsGeneral::new(general)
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
                SettingsAbout::new().view(tokens).map(Drawer::About),
            )
            .footer(self.footer.view(tokens).map(Drawer::Footer))
            .view()
            .map(Message::Drawer)
    }

    /// This binding's messages.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> Task<Message> {
        match message {
            Message::Drawer(drawer) => self.drawer(drawer, shared),
            Message::General(general) => self.general(general, shared),
            Message::Game(game) => self.game(game, shared),
            Message::Jvm(jvm) => self.jvm(jvm, shared),
            Message::Appearance(appearance) => self.appearance(appearance, shared),
            Message::Audio(audio) => self.audio(audio, shared),
            Message::Download(download) => self.download(download, shared),
            Message::Accessibility(accessibility) => self.accessibility(accessibility, shared),
            // The about rows and the footer only raise OS integration and the
            // dialog layer, neither of which this module owns.
            Message::About(_) | Message::Footer(_) => Task::none(),
            Message::Config(config) => self.config.update(config, shared).map(Message::Config),
        }
    }

    /// The drawer's own two messages: which section the sidebar points at, and a
    /// click outside it.
    fn drawer(&mut self, message: Drawer, shared: &mut Shared) -> Task<Message> {
        match message {
            Drawer::NavSelected(index) => {
                shared.shell.active_section = index;
                Task::none()
            }
            Drawer::Closed => {
                shared.shell.close();
                Task::none()
            }
            // The drawer carries the eight sections' messages back to the
            // section that owns the row.
            Drawer::General(general) => self.general(general, shared),
            Drawer::Game(game) => self.game(game, shared),
            Drawer::Jvm(jvm) => self.jvm(jvm, shared),
            Drawer::Appearance(appearance) => self.appearance(appearance, shared),
            Drawer::Audio(audio) => self.audio(audio, shared),
            Drawer::Download(download) => self.download(download, shared),
            Drawer::Accessibility(accessibility) => self.accessibility(accessibility, shared),
            Drawer::About(_) | Drawer::Footer(_) => Task::none(),
        }
    }

    fn general(
        &mut self,
        message: settings_general::Message,
        shared: &mut Shared,
    ) -> Task<Message> {
        match message {
            settings_general::Message::Language(language) => {
                shared.config.language = (!language.is_empty()).then_some(language);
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
            // `pick-data-location`: the storage roots are the storage binding's,
            // and the folder dialog is native.
            settings_general::Message::PickDataLocation(_) => return Task::none(),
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
                launch.auto_memory = defaults.auto_memory;
                launch.max_memory = defaults.max_memory;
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
                    disabled.push(path);
                }
            }
            // The scan is the Java binding's; see the module's gap list.
            settings_jvm::Message::RescanJava => return Task::none(),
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
            }
            settings_appearance::Message::Theme(theme) => {
                shared.config.appearance.theme = theme.to_owned();
            }
            // The picture is copied into the launcher directory and the
            // controller re-reads it; both are the background binding's.
            settings_appearance::Message::PickBackgroundImage
            | settings_appearance::Message::RemoveBackgroundImage => return Task::none(),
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
            // `open-path("music")`: the OS integration behind it is the music
            // binding's.
            settings_audio::Message::OpenMusicFolder => return Task::none(),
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
            settings_download::Message::MaxDownloadSpeed(speed) => {
                shared.config.download.max_download_speed = u64::try_from(speed).unwrap_or(0);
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
            }
        }

        self.changed(shared)
    }

    /// `AppConfig.changed`: the formatted fields follow the config, then the
    /// window that writes it to disk is armed.
    fn changed(&mut self, shared: &mut Shared) -> Task<Message> {
        self.fields = Fields::read(&shared.config);
        self.config.changed(shared).map(Message::Config)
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
    Drawer(crate::iced_frontend::overlays::settings::Message),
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
    Config(super::config::Message),
}

/// `"854"` to `854`; a field the user cleared or filled with something that is
/// not a number keeps the previous value, as the `.slint` did.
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

#[cfg(test)]
mod tests {
    use super::{Message, SettingsBinding, gc_from_name, gc_name, percent, titles};
    use crate::iced_frontend::overlays::settings::{
        Message as Drawer, settings_accessibility, settings_audio, settings_game, settings_general,
        settings_jvm,
    };
    use crate::iced_frontend::shared::Shared;

    fn binding() -> (Shared, SettingsBinding) {
        let shared = Shared::new(config::Config::default());
        let binding = SettingsBinding::new(&shared);
        (shared, binding)
    }

    /// The drawer carries the eight titles the sidebar reads, in order.
    #[test]
    fn the_drawer_carries_the_eight_titles() {
        assert_eq!(titles().len(), 8);
        assert_eq!(titles()[0], "General");
        assert_eq!(titles()[7], "About");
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
    /// window size alone.
    #[test]
    fn the_reset_row_restores_the_advanced_defaults() {
        let (mut shared, mut binding) = binding();
        shared.config.launch.max_memory = 8192;
        shared.config.launch.width = 1280;
        let _task = binding.update(
            Message::Game(settings_game::Message::ResetAdvanced),
            &mut shared,
        );

        assert_eq!(shared.config.launch.max_memory, 2048);
        assert_eq!(shared.config.launch.width, 1280);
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
        shared.shell.open = true;

        let _task = binding.update(Message::Drawer(Drawer::NavSelected(3)), &mut shared);
        assert_eq!(shared.shell.active_section, 3);

        let _task = binding.update(Message::Drawer(Drawer::Closed), &mut shared);
        assert!(!shared.shell.open);
    }

    /// An open drawer fills its width; the eight sections and the footer build
    /// against one config.
    #[test]
    fn an_open_drawer_builds_every_section() {
        let (mut shared, binding) = binding();
        shared.shell.open = true;
        let view = binding.view(&shared);

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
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
}
