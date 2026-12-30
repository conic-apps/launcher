// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::overlays::state::OverlaySlot;
use iced::widget::column;
use iced::{Element, Length};

impl App {
    /// The title bar over the screen stack, both inside the window's own
    /// background.
    pub fn view(&self) -> Element<'_, Message> {
        let screens = self.screens_layer();
        let layers = self.overlays_layer();
        let multiplayer_dialog = self.multiplayer_dialog_layer();

        // `stack!` is `Length::Shrink` by construction, so the root states
        // `Fill` itself and keeps every slot mounted to avoid replaying screen
        // entrance animations when an overlay opens.
        let root: Element<'_, Message> = iced::widget::stack![screens, layers, multiplayer_dialog]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        // Linux has no native window frame, so the app draws the rounded
        // corners, hairline outline and 6px resize border while unmaximized.
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let root: Element<'_, Message> =
            crate::window::resize_border::ResizeBorder::new(root, |direction| {
                Message::Window(crate::window::controller::Message::DragResize(direction))
            })
            .enabled(!self.shared.window.maximized)
            .into();

        root
    }

    fn screen_shadow(&self) -> bool {
        self.overlays.command_palette.visible()
            || self.overlays.settings.is_open()
            || self.overlays.news.visible()
            || self.overlays.music.panel_open()
            || self.overlays.account_panels.details_open
            || self.overlays.account_panels.summary_open
            || self.overlays.account_panels.add_open
            || self.services.notifications.visible()
            || self.overlays.crash.is_visible()
            || self.overlays.content_open
            || self.overlays.instance_settings.panel_visible()
    }

    fn screens_layer(&self) -> Element<'_, Message> {
        let background = crate::window::WindowBackground::new(
            self.shared.tokens,
            self.services.background.data(&self.shared),
        )
        .view()
        .map(|()| Message::Overlays(OverlayMessage::Escape));

        // The screen stack reserves the bar's 44px row while the bar mounts as
        // a separate layer so the command palette and dialogs can cover it.
        let screens: Element<'_, Message> = column![
            iced::widget::Space::new().height(Length::Fixed(crate::window::title_bar::HEIGHT)),
            self.screens
                .view(&self.shared, &self.overlays.dropdown, self.screen_shadow())
                .map(Message::Screens),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

        let screens: Element<'_, Message> = iced::widget::stack![background, screens]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        crate::window::window_background::screen_shift(
            screens,
            self.services.background.screen_offset(),
        )
    }

    fn dialogs_layer(&self) -> Element<'_, Message> {
        let version_picker = self
            .overlays
            .content
            .version_picker_view(self.shared.tokens, self.shared.window_size)
            .map(|element| element.map(|inner| Message::Overlays(OverlayMessage::Content(inner))))
            .unwrap_or_else(empty_slot);

        let incompatible_confirm = self
            .overlays
            .content
            .incompatible_confirm_view(self.shared.tokens)
            .map(|element| element.map(|inner| Message::Overlays(OverlayMessage::Content(inner))))
            .unwrap_or_else(empty_slot);

        iced::widget::stack![
            self.overlays
                .create_instance
                .view(self.shared.tokens)
                .map(|inner| Message::Overlays(OverlayMessage::CreateInstance(inner))),
            version_picker,
            incompatible_confirm,
            self.overlays
                .dialogs
                .view(&self.shared)
                .map(|inner| Message::Overlays(OverlayMessage::Dialogs(inner))),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn instance_settings_layer(&self) -> Option<Element<'_, Message>> {
        self.overlays
            .instance_settings
            .view(&self.shared, self.shared.window_size)
            .map(|layer| {
                let layer =
                    layer.map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)));

                iced::widget::container(layer)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(iced::Padding {
                        top: crate::window::title_bar::HEIGHT,
                        ..iced::Padding::ZERO
                    })
                    .into()
            })
    }

    fn instance_menu_layer(&self) -> Option<Element<'_, Message>> {
        let menu_instance = self.overlays.instance_menu.key.as_deref().and_then(|key| {
            self.screens
                .game_binding
                .list
                .instances()
                .iter()
                .find(|instance| instance.id == key)
        });
        (self.overlays.instance_menu.open || self.overlays.instance_menu.closing).then(|| {
            crate::screens::game::controller::instance_menu(
                &self.shared,
                menu_instance,
                self.overlays.instance_menu.anchor,
            )
            .visible(self.overlays.instance_menu.open)
            .view(self.shared.tokens)
            .map(|inner| {
                Message::Overlays(OverlayMessage::Overlay(overlays::Message::InstanceMenu(
                    inner,
                )))
            })
        })
    }

    fn overlays_layer(&self) -> Element<'_, Message> {
        let tokens = self.shared.tokens;
        let window_size = self.shared.window_size;

        let content = self
            .overlays
            .layers
            .active(OverlaySlot::Content, self.overlays.content_open)
            .then(|| {
                crate::overlays::content::overlay::view(
                    &self.overlays.content,
                    tokens,
                    window_size,
                    &self.overlays.world_map,
                )
                .map(Message::Overlays)
            });

        let news = (self
            .overlays
            .layers
            .active(OverlaySlot::News, self.overlays.news.visible())
            || self
                .overlays
                .layers
                .active(OverlaySlot::NewsDetail, self.overlays.news_detail_visible))
        .then(|| {
            crate::overlays::news::view(
                &self.overlays.news,
                &self.overlays.news_detail,
                tokens,
                window_size,
                self.overlays.news_detail_visible,
            )
            .map(|inner| Message::Overlays(OverlayMessage::Overlay(overlays::Message::News(inner))))
        });

        let settings = self
            .overlays
            .layers
            .active(OverlaySlot::Settings, self.overlays.settings.is_open())
            .then(|| {
                self.overlays
                    .settings
                    .view(&self.shared, &self.overlays.dropdown)
                    .map(|inner| Message::Overlays(OverlayMessage::Settings(inner)))
            });

        let dropdown = self
            .overlays
            .layers
            .active(OverlaySlot::Dropdown, self.overlays.dropdown.is_open())
            .then(|| {
                self.overlays.dropdown.overlay(tokens).map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(overlays::Message::Dropdown(inner)))
                })
            });

        let music = self
            .overlays
            .layers
            .active(OverlaySlot::Music, self.overlays.music.panel_open())
            .then(|| {
                let overlay_height =
                    (window_size.height - crate::window::title_bar::HEIGHT).max(0.0);
                crate::overlays::music_player::MusicPlayerOverlay::from_music(
                    &self.shared.music,
                    self.overlays.music.panel_open(),
                    self.overlays.music.playlist_open(),
                    overlay_height,
                )
                .view(tokens)
                .map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(overlays::Message::Music(inner)))
                })
            });

        let account_details = self
            .overlays
            .layers
            .active(
                OverlaySlot::AccountDetails,
                self.overlays.account_panels.details_open,
            )
            .then(|| {
                self.overlays
                    .account_panels
                    .details
                    .view(
                        &self.shared,
                        window_size,
                        self.overlays.account_panels.details_open,
                    )
                    .map(|inner| {
                        Message::Overlays(OverlayMessage::Overlay(
                            overlays::Message::AccountDetails(inner),
                        ))
                    })
            });

        let account_summary = self
            .overlays
            .layers
            .active(
                OverlaySlot::AccountSummary,
                self.overlays.account_panels.summary_open,
            )
            .then(|| {
                crate::overlays::account_summary::from_shared(
                    &self.shared,
                    self.overlays.account_panels.summary_open,
                    tokens,
                )
                .map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(overlays::Message::AccountSummary(
                        inner,
                    )))
                })
            });

        let account_add = self
            .overlays
            .layers
            .active(
                OverlaySlot::AccountAdd,
                self.overlays.account_panels.add_open,
            )
            .then(|| {
                self.overlays
                    .account_panels
                    .add
                    .view(&self.shared, self.overlays.account_panels.add_open)
                    .map(|inner| {
                        Message::Overlays(OverlayMessage::Overlay(overlays::Message::AccountAdd(
                            inner,
                        )))
                    })
            });

        let notifications = crate::overlays::notifications::overlay_layer(
            &self.services.notifications,
            &self.shared.tasks,
            tokens,
        )
        .map(|inner| {
            Message::Overlays(OverlayMessage::Overlay(overlays::Message::Notifications(
                inner,
            )))
        });

        let toasts = crate::overlays::notifications::toasts_layer(
            &self.services.notifications,
            &self.shared.tasks,
            tokens,
        )
        .map(|inner| {
            Message::Overlays(OverlayMessage::Overlay(overlays::Message::Notifications(
                inner,
            )))
        });

        let crash = self
            .overlays
            .layers
            .active(OverlaySlot::Crash, self.overlays.crash.is_visible())
            .then(|| {
                self.overlays.crash.view(tokens, window_size).map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(overlays::Message::Crash(inner)))
                })
            });

        let command_palette = self
            .overlays
            .layers
            .active(
                OverlaySlot::CommandPalette,
                self.overlays.command_palette.visible(),
            )
            .then(|| {
                crate::overlays::command_palette::controller::command_palette(
                    &self.overlays.command_palette,
                    self.overlays.command_palette_shell.hover,
                    window_size.width,
                )
                .view(tokens)
                .map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(overlays::Message::CommandPalette(
                        inner,
                    )))
                })
            });

        overlays::view(overlays::Layers {
            instance_settings: self.instance_settings_layer(),
            content,
            settings,
            dropdown,
            instance_menu: self.instance_menu_layer(),
            music,
            news,
            account_details,
            account_summary,
            account_add,
            notifications,
            toasts,
            crash,
            title_bar: self
                .services
                .title_bar
                .view(&self.shared)
                .map(Message::Window),
            command_palette,
            dialogs: self.dialogs_layer(),
        })
    }

    fn multiplayer_dialog_layer(&self) -> Element<'_, Message> {
        let extension = self.overlays.multiplayer.overlay();
        if !self.overlays.layers.active(
            OverlaySlot::Multiplayer,
            self.overlays.multiplayer.visible(),
        ) {
            return empty_slot();
        }

        let dialog_width = extension.dialog_width();
        let body = extension.view(self.shared.tokens).map(|inner| {
            Message::Overlays(OverlayMessage::Multiplayer(
                crate::overlays::multiplayer::controller::Message::Extension(inner),
            ))
        });

        crate::overlays::dialogs::shell::Dialog::new(self.shared.tokens, body)
            .dialog_visible(self.overlays.multiplayer.visible())
            .dialog_width(dialog_width)
            .dismissible(true)
            .on_dismiss(Message::Overlays(OverlayMessage::Multiplayer(
                crate::overlays::multiplayer::controller::Message::Close,
            )))
            .view()
    }
}

fn empty_slot<'a>() -> Element<'a, Message> {
    iced::widget::Space::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
