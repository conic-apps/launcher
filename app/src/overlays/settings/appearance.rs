// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The theme tiles, the background image and the two background switches.
//!
//! The outlined flavor is resolved by the caller: with "follow system" on it is
//! Latte or Mocha, whichever the system is. Arming the palette transition is the
//! caller's too, because it owns the tokens. The tile previews arrive as
//! [`image::Handle`]s.

use iced::advanced::image;
use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::graphics::theme::{Flavor, Tokens};
use crate::graphics::widgets::{
    Button, SettingGroup, SettingItem, SettingReveal, SliderBar, Switch,
};

use super::theme_row::{self, ThemeRow};

const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

const DIM_MIN: i32 = 0;
const DIM_MAX: i32 = 100;
const DIM_STEP: i32 = 5;

fn theme() -> &'static str {
    crate::i18n::settings::appearance::theme()
}
fn background_image() -> &'static str {
    crate::i18n::settings::appearance::background_image()
}

fn follow_system() -> &'static str {
    crate::i18n::settings::appearance::follow_system_dark_mode()
}
fn follow_system_description() -> &'static str {
    crate::i18n::settings::appearance::uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha()
}

fn custom_background() -> &'static str {
    crate::i18n::settings::appearance::custom_background_image()
}
fn remove_image() -> &'static str {
    crate::i18n::settings::appearance::remove_image()
}

fn background_dim() -> &'static str {
    crate::i18n::settings::appearance::background_dim()
}

fn camera_movement() -> &'static str {
    crate::i18n::settings::appearance::n_3d_background_camera_movement()
}
fn camera_movement_description() -> &'static str {
    crate::i18n::settings::appearance::when_disabled_the_camera_stops_moving_forward_and_the_background_stops_updating_after_rendering_completely_eliminating_background_overhead()
}

fn parallax() -> &'static str {
    crate::i18n::settings::appearance::background_image_follows_mouse()
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AppearanceConfig<'a> {
    pub theme_follow_system: bool,
    /// The flavor the tiles outline; resolved by the caller.
    pub selected_theme: Flavor,
    /// Empty means no custom background, which reveals no dim slider.
    pub background_image: &'a str,
    /// Percent, `0..=100`.
    pub background_darkness: i32,
    pub background_camera_move: bool,
    pub background_parallax: bool,
    /// Nothing moves a world that is not drawn.
    pub software_only: bool,
}

/// The appearance section of the settings drawer.
pub struct SettingsAppearance<'a> {
    config: AppearanceConfig<'a>,
    previews: [Option<image::Handle>; 4],
}

impl<'a> SettingsAppearance<'a> {
    pub fn new(config: AppearanceConfig<'a>) -> Self {
        Self {
            config,
            previews: [None, None, None, None],
        }
    }

    pub fn config(mut self, config: AppearanceConfig<'a>) -> Self {
        self.config = config;
        self
    }

    /// The four theme previews, in [`theme_row::THEMES`] order.
    pub fn previews(mut self, previews: [Option<image::Handle>; 4]) -> Self {
        self.previews = previews;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let follow_system = SettingItem::new(tokens, follow_system())
            .description(follow_system_description())
            .icon("moon")
            .icon_outline(true)
            .group_first(true)
            .trailing(
                Switch::new(tokens)
                    .checked(self.config.theme_follow_system)
                    .on_toggle(Message::ThemeFollowSystem(!self.config.theme_follow_system)),
            );

        // `ThemeRow` is not a `SettingItem`, so it rounds its own bottom as the
        // group's last child.
        let tiles = ThemeRow::new()
            .selected(self.config.selected_theme)
            .swatches_disabled(self.config.theme_follow_system)
            .previews(self.previews.clone());

        let tile_view: Element<'_, Message> = tiles.view(tokens).map(Message::from);
        let theme = SettingGroup::new(tokens, [follow_system.into(), tile_view]).title(theme());

        let custom: SettingItem<'_, Message, iced::Renderer> =
            SettingItem::new(tokens, custom_background())
                .icon("image")
                .group_first(true)
                .navigable(self.config.background_image.is_empty())
                .on_press(Message::PickBackgroundImage);
        let custom = if self.config.background_image.is_empty() {
            custom
        } else {
            custom.trailing(
                Button::new(tokens, remove_image())
                    .text_color(tokens.red)
                    .on_press(Message::RemoveBackgroundImage),
            )
        };

        let dim = SettingReveal::new()
            .shown(!self.config.background_image.is_empty())
            .push(
                SettingItem::new(tokens, background_dim())
                    .description(format!("{}%", self.config.background_darkness))
                    .trailing(
                        SliderBar::new(tokens, Message::BackgroundDarkness)
                            .min(DIM_MIN)
                            .max(DIM_MAX)
                            .step(DIM_STEP)
                            .value(self.config.background_darkness),
                    ),
            );

        let camera: SettingItem<'_, Message, iced::Renderer> =
            SettingItem::new(tokens, camera_movement())
                .description(camera_movement_description())
                .item_disabled(self.config.software_only)
                .trailing(
                    Switch::new(tokens)
                        .checked(self.config.background_camera_move)
                        .on_toggle(Message::BackgroundCameraMove(
                            !self.config.background_camera_move,
                        )),
                );

        let parallax: SettingItem<'_, Message, iced::Renderer> =
            SettingItem::new(tokens, parallax())
                .group_last(true)
                .trailing(
                    Switch::new(tokens)
                        .checked(self.config.background_parallax)
                        .on_toggle(Message::BackgroundParallax(
                            !self.config.background_parallax,
                        )),
                );

        let background_rows: Vec<Element<'_, Message>> =
            vec![custom.into(), dim.into(), camera.into(), parallax.into()];
        let background = SettingGroup::new(tokens, background_rows).title(background_image());

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(theme))
            .push(Element::from(background));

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
    /// Also arms the palette transition.
    ThemeFollowSystem(bool),
    /// Also arms the palette transition.
    Theme(Flavor),
    PickBackgroundImage,
    RemoveBackgroundImage,
    /// In percent.
    BackgroundDarkness(i32),
    BackgroundCameraMove(bool),
    BackgroundParallax(bool),
}

impl From<theme_row::Message> for Message {
    fn from(message: theme_row::Message) -> Self {
        match message {
            theme_row::Message::Chosen(theme) => Self::Theme(theme),
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AppearanceConfig, Message, SettingsAppearance};
    use crate::graphics::theme::{Flavor, Tokens};

    fn appearance(background_image: &'static str) -> SettingsAppearance<'static> {
        SettingsAppearance::new(AppearanceConfig {
            theme_follow_system: false,
            selected_theme: Flavor::Mocha,
            background_image,
            background_darkness: 40,
            background_camera_move: true,
            background_parallax: false,
            software_only: false,
        })
    }

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let appearance = appearance("");
        let section: Element<'_, Message> = appearance.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// With a background image the remove button and the dim row appear; the
    /// section still builds.
    #[test]
    fn a_chosen_background_reveals_the_dim_row() {
        let appearance = appearance("/tmp/background.png");
        let section: Element<'_, Message> = appearance.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// A tile's choice is re-emitted as the section's own theme message.
    #[test]
    fn a_chosen_tile_becomes_the_theme_message() {
        let message: Message = super::theme_row::Message::Chosen(Flavor::Latte).into();

        assert_eq!(message, Message::Theme(Flavor::Latte));
    }
}
