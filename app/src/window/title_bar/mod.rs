// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The 44px bar over every screen.
//!
//! Its contents are settings and home on the left, the command palette button
//! beside them, the account chip and the action group on the right, and the
//! platform's own controls at the right-hand end of Linux and Windows.
//!
//! Empty space in the bar starts a native window drag on a single press and
//! toggles maximize (or fullscreen on macOS) on a double click, without
//! intercepting presses meant for its child controls.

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

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse as core_mouse;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::alignment::Vertical;
use iced::widget::{container, row};
use iced::{Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, mouse};

use super::controller::Message as WindowMessage;
use crate::shared::Shared;

/// The bar's height.
pub const HEIGHT: f32 = 44.0;
/// The action buttons' size and the 4px gap between the two on the left.
const ACTION_SIZE: f32 = 28.0;
const LEFT_ACTION_GAP: f32 = 4.0;
/// Two 28px buttons and the 4px between them.
const LEFT_ACTIONS_WIDTH: f32 = 60.0;
/// The left inset, and the larger one on macOS where the traffic lights sit.
const LEFT_START: f32 = 16.0;
const LEFT_START_MACOS: f32 = 90.0;
/// The gap between the left actions and the command palette button.
const COMMAND_PALETTE_GAP: f32 = 8.0;
/// The gap between the account chip and the action group, and between the actions.
const RIGHT_GAP: f32 = 8.0;
/// The stroke width for a stroked icon at an 18px glyph: 32 * 18 / 512.
const STROKED_ICON_WIDTH: f32 = 1.125;
/// Gap between the right actions and the platform controls (or the right edge
/// on macOS), matching `ui/window/title-bar.slint`.
const CONTROLS_GAP: f32 = 10.0;
/// Linux's custom controls: 8px gap after the right actions, three 18px buttons
/// 6px apart (66px), and 12px right padding = 86px total inset from the right edge.
const LINUX_CONTROLS_GAP: f32 = 8.0;
const LINUX_CONTROLS_BUTTON_GAP: f32 = 6.0;
const LINUX_CONTROLS_RIGHT_PADDING: f32 = 12.0;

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
#[derive(Debug, Clone)]
pub enum Message {
    OpenHome,
    OpenSettings,
    OpenAccount,
    OpenCommandPalette,
    OpenNews,
    OpenMultiplayer,
    OpenNotifications,
    ToggleMusic,
    /// Starts an OS window drag from empty space in the bar.
    DragWindow,
    /// Double-click on the bar: fullscreen on macOS, maximize elsewhere.
    MaximizeOrFullscreen,
    /// Linux maximize button: always toggles maximize.
    ToggleMaximize,
    Minimize,
    Close,
}

/// What the bar reads from the app: the selection each button shows and the
/// account it prints.
#[derive(Debug, Clone, Default)]
pub struct TitleBarData {
    /// The settings drawer's open flag: the gear carries the selected fill.
    pub settings_open: bool,
    pub command_palette_open: bool,
    pub multiplayer_open: bool,
    pub news_open: bool,
    pub notifications_open: bool,
    pub account_summary_open: bool,
    /// The add-account overlay is open, which marks the chip as selected too.
    pub account_add_open: bool,
    pub account_name: String,
    pub account_skin: Option<iced::widget::image::Handle>,
    /// No account is logged in.
    pub unlogged: bool,
    /// The current account's automatic refresh state.
    pub account_status: AccountStatus,
    /// Whether background music is on at all: off hides its button and closes the
    /// player.
    pub music_enabled: bool,
    pub command_palette_hotkey: String,
}

/// The title bar.
pub struct TitleBar {
    os_family: OsFamily,
    fullscreen: bool,
    /// How much of the right-hand end Windows' controls take, matching
    /// `app/src/native/windows/caption.rs`.
    window_controls_inset: f32,
    window_controls: Vec<WindowControl>,
    window_control_hovered: i32,
    window_control_pressed: i32,
    data: TitleBarData,
}

impl TitleBar {
    /// The bar on this platform, with nothing selected and no account.
    pub fn new() -> Self {
        Self {
            os_family: OsFamily::current(),
            fullscreen: false,
            window_controls_inset: crate::native::window_controls_inset(),
            window_controls: Vec::new(),
            window_control_hovered: -1,
            window_control_pressed: -1,
            data: TitleBarData::default(),
        }
    }

    #[allow(dead_code)]
    pub fn os_family(mut self, os_family: OsFamily) -> Self {
        self.os_family = os_family;
        self
    }

    /// Updates the fullscreen flag without rebuilding the bar.
    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        self.fullscreen = fullscreen;
    }

    /// Replaces the rendered Windows caption controls.
    pub fn set_window_controls(&mut self, controls: Vec<WindowControl>) {
        self.window_controls = controls;
    }

    /// Updates the hovered and pressed Windows caption control indices.
    pub fn set_control_state(&mut self, hovered: i32, pressed: i32) {
        self.window_control_hovered = hovered;
        self.window_control_pressed = pressed;
    }

    /// Replaces what the bar prints and which of its buttons read as open.
    pub fn set_data(&mut self, data: TitleBarData) {
        self.data = data;
    }

    pub fn view(&self, shared: &Shared) -> Element<'_, WindowMessage> {
        let tokens = shared.tokens;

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

        content = content.push(iced::widget::Space::new().width(Length::Fixed(left_start)));
        content = content.push(self.left_actions(tokens));

        content =
            content.push(iced::widget::Space::new().width(Length::Fixed(COMMAND_PALETTE_GAP)));
        content = content.push(
            CommandPaletteButton::new(tokens, crate::localization::title_bar::title_bar::action())
                .hotkey(&self.data.command_palette_hotkey)
                .active(self.data.command_palette_open)
                .on_press(WindowMessage::TitleBar(Message::OpenCommandPalette))
                .view(),
        );

        content = content.push(iced::widget::Space::new().width(Length::Fill));

        let status_hint = match self.data.account_status {
            AccountStatus::Idle => "",
            AccountStatus::Refreshing => {
                crate::localization::title_bar::title_bar_account_button::connecting()
            }
            AccountStatus::Failed => {
                crate::localization::title_bar::title_bar_account_button::attempting_to_reconnect()
            }
            AccountStatus::NeedsLogin => {
                crate::localization::title_bar::title_bar_account_button::login_expired()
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

        let trailing_gap = trailing_gap(self.os_family);
        if trailing_gap > 0.0 {
            content = content.push(iced::widget::Space::new().width(Length::Fixed(trailing_gap)));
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

        let exclude_right = match self.os_family {
            OsFamily::Windows => self.window_controls_inset,
            _ => 0.0,
        };

        TitleBarSurface::new(
            bar,
            WindowMessage::TitleBar(Message::DragWindow),
            WindowMessage::TitleBar(Message::MaximizeOrFullscreen),
        )
        .exclude_right(exclude_right)
        .into()
    }

    /// Settings and home, the two the bar always shows.
    fn left_actions(&self, tokens: Tokens) -> Element<'_, WindowMessage> {
        row![
            TitleBarActionButton::new(tokens, "settings")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.settings_open)
                .label(crate::localization::title_bar::title_bar::settings())
                .on_press(WindowMessage::TitleBar(Message::OpenSettings))
                .view(),
            iced::widget::Space::new().width(Length::Fixed(LEFT_ACTION_GAP)),
            TitleBarActionButton::new(tokens, "house")
                .stroke_width(STROKED_ICON_WIDTH)
                .label(crate::localization::title_bar::title_bar::home())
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
                .label(crate::localization::title_bar::title_bar::multiplayer())
                .on_press(WindowMessage::TitleBar(Message::OpenMultiplayer))
                .view(),
        );
        actions = actions.push(
            TitleBarActionButton::new(tokens, "newspaper")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.news_open)
                .label(crate::localization::title_bar::title_bar::news())
                .on_press(WindowMessage::TitleBar(Message::OpenNews))
                .view(),
        );

        if self.data.music_enabled {
            actions = actions.push(
                TitleBarActionButton::new(tokens, "musical-notes")
                    .stroke_width(STROKED_ICON_WIDTH)
                    .label(crate::localization::title_bar::title_bar::music())
                    .on_press(WindowMessage::TitleBar(Message::ToggleMusic))
                    .view(),
            );
        }

        actions = actions.push(
            TitleBarActionButton::new(tokens, "bell")
                .stroke_width(STROKED_ICON_WIDTH)
                .selected(self.data.notifications_open)
                .label(crate::localization::title_bar::title_bar::notifications())
                .on_press(WindowMessage::TitleBar(Message::OpenNotifications))
                .view(),
        );

        actions.into()
    }

    /// The platform's own controls at the right-hand end of the bar.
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
                        iced::widget::Space::new().width(Length::Fixed(LINUX_CONTROLS_BUTTON_GAP)),
                        button("M144 144H368V368H144Z", Message::ToggleMaximize),
                        iced::widget::Space::new().width(Length::Fixed(LINUX_CONTROLS_BUTTON_GAP)),
                        button("M160 160L352 352M352 160L160 352", Message::Close),
                        iced::widget::Space::new()
                            .width(Length::Fixed(LINUX_CONTROLS_RIGHT_PADDING)),
                    ]
                    .align_y(Vertical::Center)
                    .into(),
                )
            }
            // The system hit-tests these, so they are non-client area flush
            // against the right edge. Reserve their width even before the first
            // GDI render arrives so the action buttons never shift.
            OsFamily::Windows => Some(
                container(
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
                    .height(Length::Fill),
                )
                .width(Length::Fixed(self.window_controls_inset))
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

/// Space between `right_actions` and whatever sits at the right edge of the bar.
fn trailing_gap(os_family: OsFamily) -> f32 {
    match os_family {
        OsFamily::Linux => LINUX_CONTROLS_GAP,
        OsFamily::Macos | OsFamily::Windows => CONTROLS_GAP,
    }
}

/// Wraps the title bar to handle empty-space drag (single press) and
/// maximize/fullscreen (double click) without stealing events from child
/// buttons.
struct TitleBarSurface<'a, Message> {
    content: Element<'a, Message>,
    on_drag: Message,
    on_double_click: Message,
    /// Right-edge band owned by Windows non-client caption controls.
    exclude_right: f32,
}

impl<'a, Message> TitleBarSurface<'a, Message> {
    fn new(
        content: impl Into<Element<'a, Message>>,
        on_drag: Message,
        on_double_click: Message,
    ) -> Self {
        Self {
            content: content.into(),
            on_drag,
            on_double_click,
            exclude_right: 0.0,
        }
    }

    fn exclude_right(mut self, width: f32) -> Self {
        self.exclude_right = width;
        self
    }
}

#[derive(Default)]
struct SurfaceState {
    previous_click: Option<core_mouse::Click>,
}

impl<Message> Widget<Message, Theme, Renderer> for TitleBarSurface<'_, Message>
where
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SurfaceState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SurfaceState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        if shell.is_event_captured() {
            return;
        }

        let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return;
        };

        let bounds = layout.bounds();
        let Some(position) = cursor.position_over(bounds) else {
            return;
        };

        if self.exclude_right > 0.0 && position.x >= bounds.x + bounds.width - self.exclude_right {
            return;
        }

        let state = tree.state.downcast_mut::<SurfaceState>();
        let click = core_mouse::Click::new(position, mouse::Button::Left, state.previous_click);

        if click.kind() == core_mouse::click::Kind::Double {
            state.previous_click = None;
            shell.publish(self.on_double_click.clone());
        } else {
            state.previous_click = Some(click);
            shell.publish(self.on_drag.clone());
        }
        shell.capture_event();
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message> From<TitleBarSurface<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(surface: TitleBarSurface<'a, Message>) -> Self {
        Element::new(surface)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Linux reserves 86px from the right edge: 8px gap, three 18px buttons
    /// 6px apart (66px), and 12px right padding — matching `title-bar.slint`.
    #[test]
    fn linux_controls_total_inset_matches_slint() {
        let buttons_width = 18.0 * 3.0 + LINUX_CONTROLS_BUTTON_GAP * 2.0;
        let total = trailing_gap(OsFamily::Linux) + buttons_width + LINUX_CONTROLS_RIGHT_PADDING;

        assert_eq!(buttons_width, 66.0);
        assert_eq!(total, 86.0);
    }

    /// Windows and macOS put a 10px gap after the right-side action buttons.
    #[test]
    fn windows_and_macos_trailing_gap_matches_slint() {
        assert_eq!(trailing_gap(OsFamily::Macos), 10.0);
        assert_eq!(trailing_gap(OsFamily::Windows), 10.0);
    }
}
