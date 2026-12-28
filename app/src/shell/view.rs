// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::overlays::state::OverlaySlot;
use iced::Element;
use iced::widget::column;

impl App {
    /// The title bar over the screen stack, both inside the window's own
    /// background.
    pub fn view(&self) -> Element<'_, Message> {
        // An empty `BackgroundData` draws the window colour and nothing else,
        // which is what a boot with no data looks like.
        let background = crate::window::WindowBackground::new(
            self.shared.tokens,
            self.services.background.data(&self.shared),
        )
        .view()
        .map(|()| Message::Overlays(OverlayMessage::Escape));

        let screen_shadow = self.overlays.command_palette.visible()
            || self.overlays.settings.is_open()
            || self.overlays.news.visible()
            || self.overlays.music.panel_open()
            || self.overlays.account_panels.details_open
            || self.overlays.account_panels.summary_open
            || self.overlays.account_panels.add_open
            || self.services.notifications.visible()
            || self.overlays.crash.is_visible()
            || self.overlays.content_open
            || self.overlays.instance_settings.panel_visible();

        // The screen stack reserves the bar's 44px row and the bar is mounted as a
        // layer of its own, which is what lets the command palette and the dialogs cover
        // it while the news, music and notification layers stay under it.
        let screens: Element<'_, Message> = column![
            iced::widget::Space::new().height(iced::Length::Fixed(44.0)),
            self.screens
                .view(&self.shared, &self.overlays.dropdown, screen_shadow)
                .map(Message::Screens),
        ]
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        // The background and the current screen move together while the overlays
        // and the title bar stay put.
        let screens: Element<'_, Message> = iced::widget::stack![background, screens]
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into();
        let screens: Element<'_, Message> =
            iced::widget::Position::new(screens, self.services.background.screen_offset(), 0.0)
                .clip(true)
                .into();

        // The prompts, in layer order: the create dialog and version picker sit
        // below confirmation dialogs; a closed one draws nothing.
        let version_picker: Element<'_, Message> = self
            .overlays
            .content
            .version_picker_view(self.shared.tokens, self.shared.window_size)
            .map(|element| element.map(|inner| Message::Overlays(OverlayMessage::Content(inner))))
            .unwrap_or_else(|| {
                iced::widget::Space::new()
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .into()
            });

        let incompatible_confirm: Element<'_, Message> = self
            .overlays
            .content
            .incompatible_confirm_view(self.shared.tokens)
            .map(|element| element.map(|inner| Message::Overlays(OverlayMessage::Content(inner))))
            .unwrap_or_else(|| {
                iced::widget::Space::new()
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .into()
            });

        let dialogs: Element<'_, Message> = iced::widget::stack![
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
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        let tokens = self.shared.tokens;
        let window_size = self.shared.window_size;

        // Windows paints its own caption; every theme change has to reach it.
        crate::native::sync_theme(tokens);

        // The content manager's overlay sits over the screens and under the bar.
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

        // The news browser: the list and the changelog detail.
        let news: Option<Element<'_, Message>> = (self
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

        // The per-instance drawer: only an open form has anything to draw.
        let instance_settings: Option<Element<'_, Message>> = self
            .overlays
            .instance_settings
            .view(&self.shared, window_size)
            .map(|layer| {
                let layer =
                    layer.map(|inner| Message::Overlays(OverlayMessage::InstanceSettings(inner)));

                // The drawer sits below the title bar's 44px: its own top edge is
                // under the bar.
                iced::widget::container(layer)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .padding(iced::Padding {
                        top: crate::window::title_bar::HEIGHT,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .into()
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

        let menu_instance = self.overlays.instance_menu.key.as_deref().and_then(|key| {
            self.screens
                .game_binding
                .list
                .instances()
                .iter()
                .find(|instance| instance.id == key)
        });
        let instance_menu =
            (self.overlays.instance_menu.open || self.overlays.instance_menu.closing).then(|| {
                crate::screens::game::controller::instance_menu(
                    &self.shared,
                    menu_instance,
                    self.overlays.instance_menu.anchor,
                )
                .visible(self.overlays.instance_menu.open)
                .view(tokens)
                .map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(overlays::Message::InstanceMenu(
                        inner,
                    )))
                })
            });

        let description_tooltip = self
            .shared
            .tooltips
            .description
            .as_ref()
            .map(|description| {
                crate::overlays::description_tooltip::overlay(description, tokens).map(|inner| {
                    Message::Overlays(OverlayMessage::Overlay(
                        overlays::Message::DescriptionTooltip(inner),
                    ))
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

        let tooltip = self.shared.tooltips.generic.as_ref().map(|tooltip| {
            crate::overlays::tooltip_overlay::overlay(tooltip, tokens).map(|never| match never {})
        });

        let layers: Element<'_, Message> = overlays::view(overlays::Layers {
            instance_settings,
            content,
            settings,
            dropdown,
            instance_menu,
            description_tooltip,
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
            dialogs,
            tooltip,
        });

        // The Conic Nexus dialog sits above the layer stack because its body comes
        // from the multiplayer extension.
        let extension = self.overlays.multiplayer.overlay();
        let dialog: Element<'_, Message> = if self.overlays.layers.active(
            OverlaySlot::Multiplayer,
            self.overlays.multiplayer.visible(),
        ) {
            // `MultiplayerExtension` is the dialog's *body*: `Dialog` is what mounts
            // it over the scrim, centres it and closes on a press outside.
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
        } else {
            iced::widget::Space::new()
                .width(iced::Length::Fill)
                .height(iced::Length::Fill)
                .into()
        };

        // `stack!` is `Length::Shrink` by construction, and a shrinking stack lays
        // its layers out inside the base layer's intrinsic size: a `Fill` background
        // resolves to nothing and every later layer is clamped to nothing. The
        // stack states that size itself. Every slot stays present so opening a
        // layer does not change the tree above the screens and replay their
        // entrance.
        let root: Element<'_, Message> = iced::widget::stack![screens, layers, dialog]
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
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
}
