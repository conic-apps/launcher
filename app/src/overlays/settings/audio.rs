// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The background-music switches and the two volume sliders.
//!
//! The view takes values as [`AudioConfig`] and reports changes as [`Message`];
//! the save is the caller's. The four music rows sit in a [`SettingReveal`], so
//! the first row's group-last state follows the music-enabled flag.

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{SettingGroup, SettingItem, SettingReveal, SliderBar, Switch};
use crate::localization::settings::audio;

const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

const VOLUME_MIN: i32 = 0;
const VOLUME_MAX: i32 = 100;
const VOLUME_STEP: i32 = 5;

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

    pub fn config(mut self, config: AudioConfig) -> Self {
        self.config = config;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let music = SettingItem::new(tokens, audio::enable_background_music())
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
                SettingItem::new(tokens, audio::resume_on_start()).trailing(
                    Switch::new(tokens)
                        .checked(self.config.resume_on_startup)
                        .on_toggle(Message::ResumeOnStartup(!self.config.resume_on_startup)),
                ),
            )
            .push(
                SettingItem::new(tokens, audio::show_background_music_animation()).trailing(
                    Switch::new(tokens)
                        .checked(self.config.show_visualizer)
                        .on_toggle(Message::ShowVisualizer(!self.config.show_visualizer)),
                ),
            )
            .push(
                SettingItem::new(tokens, audio::pause_on_game_launch()).trailing(
                    Switch::new(tokens)
                        .checked(self.config.pause_on_launch)
                        .on_toggle(Message::PauseOnLaunch(!self.config.pause_on_launch)),
                ),
            )
            .push(
                SettingItem::new(tokens, audio::open_music_folder())
                    .description(audio::place_the_music_you_want_to_play_in_this_folder())
                    .group_last(true)
                    .navigable(true)
                    .on_press(Message::OpenMusicFolder),
            );

        let music_group = SettingGroup::new(tokens, [Element::from(music), Element::from(options)])
            .title(audio::background_music());

        let volumes = SettingGroup::new(
            tokens,
            [
                SettingItem::new(tokens, audio::master_volume())
                    .description(format!("{}%", self.config.main_volume))
                    .group_first(true)
                    .trailing(
                        SliderBar::new(tokens, Message::MainVolume)
                            .min(VOLUME_MIN)
                            .max(VOLUME_MAX)
                            .step(VOLUME_STEP)
                            .value(self.config.main_volume),
                    ),
                SettingItem::new(tokens, audio::master_volume_window_inactive())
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
        .title(audio::volume());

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    MusicEnabled(bool),
    ResumeOnStartup(bool),
    ShowVisualizer(bool),
    PauseOnLaunch(bool),
    OpenMusicFolder,
    /// In percent.
    MainVolume(i32),
    /// In percent.
    BackgroundVolume(i32),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AudioConfig, Message, SettingsAudio};
    use crate::graphics::theme::Tokens;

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
}
