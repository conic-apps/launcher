// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The 44px bar over every screen.
//!
//! Its contents are the design system's three buttons — settings and home on the
//! left, the command palette button beside them, the account chip and the action group on
//! the right — and the platform's own controls at the right-hand end of Linux and
//! Windows.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `WindowMoveArea`: dragging the window by its empty space is a winit concern
//!   (`app/src/support/native/`), not an element's. The double click that
//!   `maximize-or-fullscreen`s is reported as a press on the bar's own surface,
//!   which is `Message::ToggleMaximize`.
//! * The touch areas' hover and press washes on the platform controls: the Linux
//!   buttons carry their own, and Windows' are the system's non-client area.
//! * The account chip's placement: it sits 8px before the action group so the
//!   group keeps its place against the window controls. A `view` cannot measure a
//!   sibling, so the chip takes the slot before the group and the group takes the
//!   slot before the inset.

mod account_button;
mod action_button;
mod command_palette_button;

use super::window_control::{LinuxWindowControlButton, SystemWindowControl, WindowControl};
use crate::graphics::widgets::TooltipArea;
use crate::graphics::{ContainerClass, Tokens};
pub use account_button::AccountStatus;
use account_button::TitleBarAccountButton;
use action_button::TitleBarActionButton;
use command_palette_button::CommandPaletteButton;

use iced::alignment::Vertical;
use iced::widget::{container, mouse_area, row};
use iced::{Color, Element, Length, Task};

use super::controller::Message as WindowMessage;
use crate::shared::Shared;

/// `height: 44px`.
pub const HEIGHT: f32 = 44.0;
/// The 28px the action buttons are, and the 4px between the two on the left.
const ACTION_SIZE: f32 = 28.0;
const LEFT_ACTION_GAP: f32 = 4.0;
/// `left-actions-width: 60px` — two 28px buttons and the 4px between them.
const LEFT_ACTIONS_WIDTH: f32 = 60.0;
/// `left-actions-start`: 16px, or 90px on macOS where the traffic lights sit.
const LEFT_START: f32 = 16.0;
const LEFT_START_MACOS: f32 = 90.0;
/// The 8px between the left actions and the command palette button.
const COMMAND_PALETTE_GAP: f32 = 8.0;
/// The 8px between the account chip and the action group, and between the actions.
const RIGHT_GAP: f32 = 8.0;
/// `Icons.stroke-commands(...)` at an 18px glyph: 32 * 18 / 512.
const STROKED_ICON_WIDTH: f32 = 1.125;
/// `controls-inset`: Linux's own 86px, or the platform's inset plus a 10px gap.
const LINUX_CONTROLS_INSET: f32 = 86.0;
const CONTROLS_GAP: f32 = 10.0;

/// Which platform's chrome the bar draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OsFamily {
    /// The native frame and traffic lights; the bar draws contents only.
    #[default]
    Macos,
    /// Frameless with the three buttons the bar draws itself.
    Linux,
    /// Frameless with the system's own caption buttons.
    Windows,
}

impl OsFamily {
    /// The platform this build runs on.
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Macos
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// The bar's messages.
#[allow(dead_code)] // the two control-state variants come from the Windows caption
#[derive(Debug, Clone)]
pub enum Message {
    /// `open-home`.
    OpenHome,
    /// `open-settings`.
    OpenSettings,
    /// `open-account`.
    OpenAccount,
    /// `open-command-palette`.
    OpenCommandPalette,
    /// `open-news`.
    OpenNews,
    /// `open-multiplayer`.
    OpenMultiplayer,
    /// `open-notifications`.
    OpenNotifications,
    /// `toggle-music`.
    ToggleMusic,
    /// `maximize-or-fullscreen`.
    ToggleMaximize,
    /// `minimize-window`.
    Minimize,
    /// `close-window`.
    Close,
    /// A platform control was hovered: the index, or -1 for none.
    ControlHovered(i32),
    /// …and pressed.
    ControlPressed(i32),
}

/// What the bar reads from the app: the selection each button shows and the
/// account it prints.
#[derive(Debug, Clone, Default)]
pub struct TitleBarData {
    /// The settings drawer's open flag: the gear carries the selected fill.
    pub settings_open: bool,
    /// `CommandPaletteState.visible`.
    pub command_palette_open: bool,
    /// `MultiplayerState.visible`.
    pub multiplayer_open: bool,
    /// `NewsState.visible`.
    pub news_open: bool,
    /// `NotificationState.visible`.
    pub notifications_open: bool,
    /// `AccountSummaryState.visible`.
    pub account_summary_open: bool,
    /// The add-account overlay is open, which marks the chip as selected too.
    pub account_add_open: bool,
    /// `GameState.current-account-name`.
    pub account_name: String,
    /// `GameState.current-account-avatar`.
    pub account_skin: Option<iced::widget::image::Handle>,
    /// `!GameState.has-account`.
    pub unlogged: bool,
    /// The current account's automatic refresh state.
    pub account_status: AccountStatus,
    /// Whether background music is on at all: off hides its button and closes the
    /// player.
    pub music_enabled: bool,
    /// `command-palette-placeholder`.
    pub command_palette_placeholder: String,
    /// `command-palette-hotkey`.
    pub command_palette_hotkey: String,
}

/// The title bar.
pub struct TitleBar {
    os_family: OsFamily,
    fullscreen: bool,
    /// `window-controls-inset`: how much of the right-hand end Windows' controls
    /// take, pushed in by `src/native/windows/caption.rs`.
    window_controls_inset: f32,
    /// `window-controls`.
    window_controls: Vec<WindowControl>,
    /// `window-control-hovered`.
    window_control_hovered: i32,
    /// `window-control-pressed`.
    window_control_pressed: i32,
    data: TitleBarData,
}

impl TitleBar {
    /// The bar on this platform, with nothing selected and no account.
    pub fn new() -> Self {
        Self {
            os_family: OsFamily::current(),
            fullscreen: false,
            window_controls_inset: 0.0,
            window_controls: Vec::new(),
            window_control_hovered: -1,
            window_control_pressed: -1,
            data: TitleBarData::default(),
        }
    }

    /// `os-family`.
    #[allow(dead_code)] // the root that seeds it is not wired yet
    pub fn os_family(mut self, os_family: OsFamily) -> Self {
        self.os_family = os_family;
        self
    }

    /// `fullscreen`: macOS hides the traffic lights there, so the left actions move
    /// back to 16px.
    #[allow(dead_code)] // the root that seeds it is not wired yet
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Updates the fullscreen flag without rebuilding the bar.
    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.fullscreen = fullscreen;
    }

    /// `window-controls-inset` and the controls themselves.
    #[allow(dead_code)] // the root that seeds it is not wired yet
    pub fn window_controls(mut self, inset: f32, controls: Vec<WindowControl>) -> Self {
        self.window_controls_inset = inset;
        self.window_controls = controls;
        self
    }

    /// `window-control-hovered` / `-pressed`.
    #[allow(dead_code)] // the root that seeds it is not wired yet
    pub fn control_state(mut self, hovered: i32, pressed: i32) -> Self {
        self.window_control_hovered = hovered;
        self.window_control_pressed = pressed;
        self
    }

    /// What the bar prints and which of its buttons read as open.
    #[allow(dead_code)] // the root that seeds it is not wired yet
    /// Replaces what the bar prints and which of its buttons read as open.
    pub fn set_data(&mut self, data: TitleBarData) {
        self.data = data;
    }

    #[allow(dead_code)] // the builder form is what the tests and callers above use
    pub fn data(mut self, data: TitleBarData) -> Self {
        self.data = data;
        self
    }

    pub fn update(&mut self, message: Message, _shared: &mut Shared) -> Task<WindowMessage> {
        // The shell owns what most of these open; the two the bar can answer on
        // its own are its own window controls' state.
        match message {
            Message::ControlHovered(index) => {
                self.window_control_hovered = index;

                Task::none()
            }
            Message::ControlPressed(index) => {
                self.window_control_pressed = index;

                Task::none()
            }
            other => Task::done(WindowMessage::TitleBar(other)),
        }
    }

    pub fn view(&self, shared: &Shared) -> Element<'_, WindowMessage> {
        let tokens = shared.tokens;

        // `controls-inset`: Linux's own 86px, or the platform's inset plus a gap.
        let controls_inset = match self.os_family {
            OsFamily::Linux => LINUX_CONTROLS_INSET,
            _ => self.window_controls_inset + CONTROLS_GAP,
        };

        let left_start = if self.os_family == OsFamily::Macos && !self.fullscreen {
            LEFT_START_MACOS
        } else {
            LEFT_START
        };

        let mut content = row![]
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Vertical::Center)
            .spacing(0);

        // The left actions, at their inset.
        content = content.push(iced::widget::Space::new().width(Length::Fixed(left_start)));
        content = content.push(self.left_actions(tokens));

        // The command palette button, 8px after them.
        content =
            content.push(iced::widget::Space::new().width(Length::Fixed(COMMAND_PALETTE_GAP)));
        content = content.push(
            CommandPaletteButton::new(tokens, &self.data.command_palette_placeholder)
                .hotkey(&self.data.command_palette_hotkey)
                .active(self.data.command_palette_open)
                .on_press(WindowMessage::TitleBar(Message::OpenCommandPalette))
                .view(),
        );

        content = content.push(iced::widget::Space::new().width(Length::Fill));

        // The account chip, then the action group, then the platform's controls.
        let status_hint = match self.data.account_status {
            AccountStatus::Idle => "",
            AccountStatus::Refreshing => {
                crate::i18n::title_bar::title_bar_account_button::connecting()
            }
            AccountStatus::Failed => {
                crate::i18n::title_bar::title_bar_account_button::attempting_to_reconnect()
            }
            AccountStatus::NeedsLogin => {
                crate::i18n::title_bar::title_bar_account_button::login_expired()
            }
        };
        let chip = TitleBarAccountButton::new(
            tokens,
            &self.data.account_name,
            self.data.account_skin.clone(),
        )
        .unlogged(self.data.unlogged)
        .selected(self.data.account_summary_open || self.data.account_add_open)
        .status(self.data.account_status)
        .on_press(WindowMessage::TitleBar(Message::OpenAccount))
        .view();
        content = content.push(
            TooltipArea::new(tokens, status_hint)
                .show_on_press(false)
                .view(chip),
        );
        content = content.push(iced::widget::Space::new().width(Length::Fixed(RIGHT_GAP)));
        content = content.push(self.right_actions(tokens));

        if controls_inset > 0.0 {
            content = content.push(iced::widget::Space::new().width(Length::Fixed(controls_inset)));
        }

        if let Some(controls) = self.platform_controls(tokens) {
            content = content.push(controls);
        }

        let bar = container(content)
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .style(move |_| container::Style {
                background: Some(solid(tokens.titlebar_background).into()),
                border: iced::Border::default(),
                ..container::Style::default()
            });

        // `WindowMoveArea` plus the double click: the drag itself is winit's, so
        // the bar's own surface reports the click that maximizes.
        mouse_area(bar)
            .on_press(WindowMessage::TitleBar(Message::ToggleMaximize))
            .into()
    }

    /// Settings and home, the two the bar always shows.
    fn left_actions(&self, tokens: Tokens) -> Element<'_, WindowMessage> {
        row![
            TitleBarActionButton::new(tokens, "settings")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.settings_open)
                .label(crate::i18n::title_bar::title_bar::settings())
                .on_press(WindowMessage::TitleBar(Message::OpenSettings))
                .view(),
            iced::widget::Space::new().width(Length::Fixed(LEFT_ACTION_GAP)),
            TitleBarActionButton::new(tokens, "house")
                .stroke_width(STROKED_ICON_WIDTH)
                .label(crate::i18n::title_bar::title_bar::home())
                .on_press(WindowMessage::TitleBar(Message::OpenHome))
                .view(),
        ]
        .width(Length::Fixed(LEFT_ACTIONS_WIDTH))
        .height(Length::Fixed(ACTION_SIZE))
        .align_y(Vertical::Center)
        .into()
    }

    /// Multiplayer, news, music and notifications, 8px apart.
    fn right_actions(&self, tokens: Tokens) -> Element<'_, WindowMessage> {
        let mut actions = row![]
            .height(Length::Fixed(ACTION_SIZE))
            .align_y(Vertical::Center)
            .spacing(RIGHT_GAP);

        actions = actions.push(
            TitleBarActionButton::new(tokens, "globe")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.multiplayer_open)
                .label(crate::i18n::title_bar::title_bar::multiplayer())
                .on_press(WindowMessage::TitleBar(Message::OpenMultiplayer))
                .view(),
        );
        actions = actions.push(
            TitleBarActionButton::new(tokens, "newspaper")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.news_open)
                .label(crate::i18n::title_bar::title_bar::news())
                .on_press(WindowMessage::TitleBar(Message::OpenNews))
                .view(),
        );

        if self.data.music_enabled {
            actions = actions.push(
                TitleBarActionButton::new(tokens, "musical-notes")
                    .stroke_width(STROKED_ICON_WIDTH)
                    .label(crate::i18n::title_bar::title_bar::music())
                    .on_press(WindowMessage::TitleBar(Message::ToggleMusic))
                    .view(),
            );
        }

        actions = actions.push(
            TitleBarActionButton::new(tokens, "bell")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.notifications_open)
                .label(crate::i18n::title_bar::title_bar::notifications())
                .on_press(WindowMessage::TitleBar(Message::OpenNotifications))
                .view(),
        );

        actions.into()
    }

    /// The platform's own controls, when it draws them here rather than below the
    /// bar.
    fn platform_controls(&self, tokens: Tokens) -> Option<Element<'_, WindowMessage>> {
        match self.os_family {
            // macOS keeps its traffic lights, which AppKit draws.
            OsFamily::Macos => None,
            OsFamily::Linux => {
                let button = |icon: &'static str, message: Message| {
                    LinuxWindowControlButton::new(tokens, icon)
                        .on_press(WindowMessage::TitleBar(message))
                        .view()
                };

                Some(
                    row![
                        button("M128 256H384", Message::Minimize),
                        iced::widget::Space::new().width(Length::Fixed(6.0)),
                        button("M144 144H368V368H144Z", Message::ToggleMaximize),
                        iced::widget::Space::new().width(Length::Fixed(6.0)),
                        button("M160 160L352 352M352 160L160 352", Message::Close),
                    ]
                    .align_y(Vertical::Center)
                    .into(),
                )
            }
            // The system hit-tests these, so they are non-client area.
            OsFamily::Windows => Some(
                row(self
                    .window_controls
                    .iter()
                    .map(|control| {
                        Element::new(
                            SystemWindowControl::new(control.clone())
                                .hovered(self.window_control_hovered)
                                .pressed(self.window_control_pressed),
                        )
                    })
                    .collect::<Vec<_>>())
                .height(Length::Fill)
                .into(),
            ),
        }
    }
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

/// The title bar is intentionally opaque over the window background.
fn solid(mut color: Color) -> Color {
    color.a = 1.0;
    color
}

/// The bar's container style, for a caller that draws it inside its own frame
/// rather than at the window's top edge.
#[allow(dead_code)]
pub fn style(tokens: Tokens) -> container::Style {
    container::Style {
        background: Some(solid(tokens.titlebar_background).into()),
        ..tokens.container(ContainerClass::Transparent)
    }
}
