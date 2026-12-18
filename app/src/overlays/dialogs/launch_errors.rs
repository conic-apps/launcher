// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/launch-errors.slint`: the four dialogs the launch screen raises when
//! it cannot start a game.
//!
//! Each is a warning icon, a message and a "Cancel launch" button that hides it
//! and goes back. The `.slint` reads the four visibility flags and the
//! `Navigation.back()` its button runs out of globals; the caller passes the flags
//! in through [`LaunchErrorDialogs::visible`] and answers [`Message::CancelLaunch`]
//! by hiding the flag and going back.
//!
//! The body is the shared dialog shell; see [`super::shell`] for what its enter
//! and leave cost the port.

use iced::advanced::text::Wrapping;
use iced::widget::{column, container, row, text};
use iced::{Element, Length, Pixels, alignment};

use super::Dialog;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Button};

/// The `dialog-width: 500px` of all four, and the heights they differ in.
const WIDTH: f32 = 500.0;
const HEIGHT: f32 = 146.0;
const HEIGHT_JAVA: f32 = 144.0;

/// The body's `padding: 8px; spacing: 16px`.
const PADDING: f32 = 8.0;
const SPACING: f32 = 16.0;

/// The header row: `height: 50px; spacing: 16px`, and the icon that fills it.
const HEADER_HEIGHT: f32 = 50.0;
const HEADER_SPACING: f32 = 16.0;
const ICON_SIZE: f32 = 50.0;
const ICON: &str = "warning";

/// `font-size: 16px` message, `transparentize(0.1)`.
const MESSAGE_SIZE: f32 = 16.0;
const MESSAGE_ALPHA: f32 = 0.9;

/// The Java dialog's two lines: 17px with an 8px gap, then a 12px hint.
const JAVA_TITLE_SIZE: f32 = 17.0;
const JAVA_HINT_SIZE: f32 = 12.0;
const JAVA_SPACING: f32 = 8.0;

/// The `.slint` strings, kept as written for an untranslated locale.
fn no_account() -> &'static str {
    crate::i18n::launch::launch_dialogs::to_launch_the_game_you_must_have_added_at_least_one_account(
    )
}
fn no_microsoft_account() -> &'static str {
    crate::i18n::launch::launch_dialogs::to_launch_the_game_you_must_have_added_at_least_one_microsoft_account()
}
fn refresh_failed() -> &'static str {
    crate::i18n::launch::launch_dialogs::failed_to_refresh_the_account_check_your_network_connection_and_try_again_or_log_in_to_the_account_again()
}
fn no_java() -> &'static str {
    crate::i18n::launch::launch_dialogs::could_not_find_a_suitable_java_runtime()
}
fn no_java_hint() -> &'static str {
    crate::i18n::launch::launch_dialogs::you_can_set_one_manually_in_the_instance_settings()
}
fn cancel_launch() -> &'static str {
    crate::i18n::launch::launch_dialogs::cancel_launch()
}

/// Which of the four launch errors a panel is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaunchError {
    /// `Dialogs.no-account-error-visible`.
    NoAccount,
    /// `Dialogs.no-microsoft-account-error-visible`.
    NoMicrosoftAccount,
    /// `Dialogs.account-refresh-failed-visible`.
    AccountRefreshFailed,
    /// `Dialogs.no-suitable-java-error-visible`.
    NoSuitableJava,
}

impl LaunchError {
    /// The message the panel draws, or the two lines the Java one splits into.
    fn message(self) -> &'static str {
        match self {
            Self::NoAccount => no_account(),
            Self::NoMicrosoftAccount => no_microsoft_account(),
            Self::AccountRefreshFailed => refresh_failed(),
            Self::NoSuitableJava => no_java(),
        }
    }

    /// `dialog-height`: the Java panel is two pixels shorter.
    const fn height(self) -> f32 {
        match self {
            Self::NoSuitableJava => HEIGHT_JAVA,
            _ => HEIGHT,
        }
    }
}

/// One launch error panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchErrorDialogs {
    error: LaunchError,
    visible: bool,
}

impl LaunchErrorDialogs {
    /// The `.slint` default for any of the four: closed.
    pub fn new(error: LaunchError) -> Self {
        Self {
            error,
            visible: false,
        }
    }

    /// The panel's `dialog-visible` flag.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Which error this panel is.
    pub fn error(&self) -> LaunchError {
        self.error
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let label = fade(tokens.default_text_color, MESSAGE_ALPHA);

        let message = match self.error {
            LaunchError::NoSuitableJava => column![
                text(no_java())
                    .size(Pixels(JAVA_TITLE_SIZE))
                    .font(tokens.body_font())
                    .color(label)
                    .wrapping(Wrapping::Word),
                text(no_java_hint())
                    .size(Pixels(JAVA_HINT_SIZE))
                    .font(tokens.body_font())
                    .color(label)
                    .wrapping(Wrapping::Word),
            ]
            .spacing(JAVA_SPACING),
            error => column![
                text(error.message())
                    .size(Pixels(MESSAGE_SIZE))
                    .font(tokens.body_font())
                    .color(label)
                    .wrapping(Wrapping::Word)
            ],
        };

        let header = row![
            AppIcon::new(tokens, ICON).size(ICON_SIZE),
            container(message)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(alignment::Vertical::Center),
        ]
        .spacing(HEADER_SPACING)
        .height(Length::Fixed(HEADER_HEIGHT))
        .align_y(alignment::Vertical::Center);

        // The Java panel's button takes the launch blue; the other three keep the
        // component's own fill.
        let mut button = Button::new(tokens, cancel_launch())
            .width(Some(WIDTH - PADDING * 4.0))
            .on_press(Message::CancelLaunch);
        if self.error == LaunchError::NoSuitableJava {
            button = button
                .background(tokens.blue)
                .text_color(tokens.text_inverse);
        }

        let body = column![header, button]
            .spacing(SPACING)
            .padding(PADDING)
            .width(Length::Fill)
            .height(Length::Fill);

        Dialog::new(tokens, body)
            .dialog_visible(self.visible)
            .dialog_width(WIDTH)
            .dialog_height(self.error.height())
            .view()
    }
}

/// `LaunchErrorDialogs`' one callback, shared by the four panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `clicked`: the flag goes down and the navigation stack goes back.
    CancelLaunch,
}

fn fade(mut color: iced::Color, factor: f32) -> iced::Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{LaunchError, LaunchErrorDialogs, Message};
    use crate::graphics::Tokens;

    #[test]
    fn a_closed_panel_stays_mounted_and_an_open_one_takes_the_panel_size() {
        let closed = LaunchErrorDialogs::new(LaunchError::NoAccount);
        let view: Element<'_, Message, Theme> = closed.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);

        let open = LaunchErrorDialogs::new(LaunchError::NoSuitableJava).visible(true);
        let view: Element<'_, Message, Theme> = open.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }

    #[test]
    fn the_java_panel_is_two_pixels_shorter() {
        assert_eq!(LaunchError::NoSuitableJava.height(), 144.0);
        assert_eq!(LaunchError::NoAccount.height(), 146.0);
    }
}
