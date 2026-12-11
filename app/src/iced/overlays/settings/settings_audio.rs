// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-audio.slint`: the background-music switches and the two
//! volume sliders.
//!
//! The `.slint` binds `AppConfig` directly and calls `AppConfig.changed()` from
//! every toggle and slider edit; the port takes the values as [`AudioConfig`] and
//! reports each change. The save is the caller's.
//!
//! The four music rows sit in a [`SettingReveal`], so they take no space while
//! the music is off — that is why the first row's `group-last` follows the same
//! flag instead of being fixed.
//!
//! `@tr()` strings are the catalogue's source text, which is what the iced
//! frontend draws until an i18n runtime is chosen (`MIGRATION.md`, open
//! decisions).

use crate::iced_frontend::i18n::tr;

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::iced_frontend::graphics::components::{
    SettingGroup, SettingItem, SettingReveal, SliderBar, Switch,
};
use crate::iced_frontend::graphics::theme::Tokens;

/// The section's `padding-left`/`padding-right` and its `spacing: 16px`.
const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

/// The `SliderBar`'s `min`, `max` and `step` on both volumes.
const VOLUME_MIN: i32 = 0;
const VOLUME_MAX: i32 = 100;
const VOLUME_STEP: i32 = 5;

/// `@tr("Background music")` and `@tr("Volume")`.
fn background_music() -> &'static str {
    tr("SettingsAudio", "Background music")
}
fn volume() -> &'static str {
    tr("SettingsAudio", "Volume")
}

/// `@tr("Enable background music")`.
fn enable_music() -> &'static str {
    tr("SettingsAudio", "Enable background music")
}

/// `@tr("Resume on start")`, `@tr("Show background music animation")`,
/// `@tr("Pause on game launch")` and `@tr("Open music folder")` with its
/// description.
fn resume_on_start() -> &'static str {
    tr("SettingsAudio", "Resume on start")
}
fn show_visualizer() -> &'static str {
    tr("SettingsAudio", "Show background music animation")
}
fn pause_on_launch() -> &'static str {
    tr("SettingsAudio", "Pause on game launch")
}
fn open_music_folder() -> &'static str {
    tr("SettingsAudio", "Open music folder")
}
fn open_music_folder_description() -> &'static str {
    tr(
        "SettingsAudio",
        "Place the music you want to play in this folder.",
    )
}

/// The `music` root the folder row's `AppConfig.open-path` names.
pub const MUSIC_PATH: &str = "music";

/// `@tr("Master volume")` and `@tr("Master volume (window inactive)")`.
fn master_volume() -> &'static str {
    tr("SettingsAudio", "Master volume")
}
fn background_volume() -> &'static str {
    tr("SettingsAudio", "Master volume (window inactive)")
}

/// The `AppConfig` keys this section reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioConfig {
    pub music_enabled: bool,
    pub resume_on_startup: bool,
    pub show_visualizer: bool,
    pub pause_on_launch: bool,
    /// Percent, `0..=100`.
    pub main_volume: i32,
    /// Percent, `0..=100`.
    pub background_volume: i32,
}

/// The audio section of the settings drawer.
pub struct SettingsAudio {
    config: AudioConfig,
}

impl SettingsAudio {
    pub fn new(config: AudioConfig) -> Self {
        Self { config }
    }

    /// `AppConfig`.
    pub fn config(mut self, config: AudioConfig) -> Self {
        self.config = config;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let music = SettingItem::new(tokens, enable_music())
            .group_first(true)
            .group_last(!self.config.music_enabled)
            .trailing(
                Switch::new(tokens)
                    .checked(self.config.music_enabled)
                    .on_toggle(Message::MusicEnabled(!self.config.music_enabled)),
            );

        let options = SettingReveal::new()
            .shown(self.config.music_enabled)
            .push(
                SettingItem::new(tokens, resume_on_start()).trailing(
                    Switch::new(tokens)
                        .checked(self.config.resume_on_startup)
                        .on_toggle(Message::ResumeOnStartup(!self.config.resume_on_startup)),
                ),
            )
            .push(
                SettingItem::new(tokens, show_visualizer()).trailing(
                    Switch::new(tokens)
                        .checked(self.config.show_visualizer)
                        .on_toggle(Message::ShowVisualizer(!self.config.show_visualizer)),
                ),
            )
            .push(
                SettingItem::new(tokens, pause_on_launch()).trailing(
                    Switch::new(tokens)
                        .checked(self.config.pause_on_launch)
                        .on_toggle(Message::PauseOnLaunch(!self.config.pause_on_launch)),
                ),
            )
            .push(
                SettingItem::new(tokens, open_music_folder())
                    .description(open_music_folder_description())
                    .group_last(true)
                    .navigable(true)
                    .on_press(Message::OpenMusicFolder),
            );

        let music_rows = Column::new()
            .width(Length::Fill)
            .push(Element::from(music))
            .push(Element::from(options));

        let music_group = SettingGroup::new(tokens, [music_rows]).title(background_music());

        let volumes = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, master_volume())
                    .description(format!("{}%", self.config.main_volume))
                    .group_first(true)
                    .trailing(
                        SliderBar::new(tokens, Message::MainVolume)
                            .min(VOLUME_MIN)
                            .max(VOLUME_MAX)
                            .step(VOLUME_STEP)
                            .value(self.config.main_volume),
                    ),
                SettingItem::new(tokens, background_volume())
                    .description(format!("{}%", self.config.background_volume))
                    .group_last(true)
                    .trailing(
                        SliderBar::new(tokens, Message::BackgroundVolume)
                            .min(VOLUME_MIN)
                            .max(VOLUME_MAX)
                            .step(VOLUME_STEP)
                            .value(self.config.background_volume),
                    ),
            ],
        )
        .title(volume());

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(music_group))
            .push(Element::from(volumes));

        container(rows)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: SECTION_INSET,
                bottom: 0.0,
                left: SECTION_INSET,
            })
            .into()
    }
}

/// `SettingsAudio`'s callbacks, each carrying the value the control is being
/// moved to. Every one of them is followed by `AppConfig.changed()`, which is
/// the caller's save.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// `Switch.toggled`: `AppConfig.music-enabled`.
    MusicEnabled(bool),
    /// `Switch.toggled`: `AppConfig.resume-on-startup`.
    ResumeOnStartup(bool),
    /// `Switch.toggled`: `AppConfig.show-visualizer`.
    ShowVisualizer(bool),
    /// `Switch.toggled`: `AppConfig.pause-on-launch`.
    PauseOnLaunch(bool),
    /// `AppConfig.open-path("music")`.
    OpenMusicFolder,
    /// `SliderBar.edited`: `AppConfig.main-volume`, in percent.
    MainVolume(i32),
    /// `SliderBar.edited`: `AppConfig.background-volume`, in percent.
    BackgroundVolume(i32),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AudioConfig, MUSIC_PATH, Message, SettingsAudio};
    use crate::iced_frontend::graphics::theme::Tokens;

    fn audio(music_enabled: bool) -> SettingsAudio {
        SettingsAudio::new(AudioConfig {
            music_enabled,
            resume_on_startup: true,
            show_visualizer: false,
            pause_on_launch: true,
            main_volume: 65,
            background_volume: 35,
        })
    }

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let audio = audio(true);
        let section: Element<'_, Message> = audio.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The revealed rows are absent while the music is off, so the section must
    /// still build.
    #[test]
    fn the_section_builds_with_the_music_off() {
        let audio = audio(false);
        let section: Element<'_, Message> = audio.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The folder row opens the same root the `.slint` names.
    #[test]
    fn the_music_folder_is_the_config_root() {
        assert_eq!(MUSIC_PATH, "music");
    }
}
