// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/launch-errors.slint`: the four dialogs the launch screen raises when
//! it cannot start a game.
//!
//! Each is built on the same [`PopupDialog`] shell as the confirmations: a
//! warning badge, a centred message, and one "Cancel launch" button that hides
//! it and goes back. The caller passes the visibility flag in through
//! [`LaunchErrorDialogs::visible`] and answers [`Message::CancelLaunch`] by
//! hiding the flag and going back.

use iced::Element;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{DialogButton, DialogButtonKind, PopupDialog};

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
    /// The headline the panel draws.
    fn header(self) -> &'static str {
        match self {
            Self::NoAccount => no_account(),
            Self::NoMicrosoftAccount => no_microsoft_account(),
            Self::AccountRefreshFailed => refresh_failed(),
            Self::NoSuitableJava => no_java(),
        }
    }

    /// The explanatory line under the headline, when the error has one.
    fn body(self) -> &'static str {
        match self {
            Self::NoSuitableJava => no_java_hint(),
            _ => "",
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
        PopupDialog::new(tokens)
            .visible(self.visible)
            .icon("warning")
            .header(self.error.header())
            .body(self.error.body())
            .button(
                DialogButton::new(tokens, cancel_launch())
                    .kind(DialogButtonKind::Cancel)
                    .on_press(Message::CancelLaunch),
            )
            .view()
    }
}

/// `LaunchErrorDialogs`' one callback, shared by the four panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `clicked`: the flag goes down and the navigation stack goes back.
    CancelLaunch,
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{LaunchError, LaunchErrorDialogs, Message};
    use crate::graphics::Tokens;

    const ERRORS: [LaunchError; 4] = [
        LaunchError::NoAccount,
        LaunchError::NoMicrosoftAccount,
        LaunchError::AccountRefreshFailed,
        LaunchError::NoSuitableJava,
    ];

    #[test]
    fn every_error_mounts_on_the_popup_dialog_shell() {
        for error in ERRORS {
            let open = LaunchErrorDialogs::new(error).visible(true);
            let view: Element<'_, Message, Theme> = open.view(Tokens::default());
            assert_eq!(view.as_widget().size_hint().width, Length::Fill);
            assert_eq!(view.as_widget().size_hint().height, Length::Fill);

            let closed = LaunchErrorDialogs::new(error);
            let view: Element<'_, Message, Theme> = closed.view(Tokens::default());
            assert_eq!(view.as_widget().size_hint().width, Length::Fill);
            assert_eq!(view.as_widget().size_hint().height, Length::Fill);
        }
    }

    #[test]
    fn only_the_java_error_has_a_body() {
        for error in ERRORS {
            assert_eq!(
                error.body().is_empty(),
                error != LaunchError::NoSuitableJava
            );
        }
    }
}
