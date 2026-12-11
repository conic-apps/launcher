// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/account-add-dialog.slint`: the add-account
//! dialog — the [`AccountAdd`] body inside a modal panel.
//!
//! The `.slint` component is the `Dialog` shell with the body written between its
//! braces, so what this module draws is the panel and its 16px of padding, and
//! what the shell owns stays with it: the full-window scrim and its 200ms fade,
//! the panel's entrance (`content-alpha` over `content-scale`), the 300ms eased
//! height, the click-outside dismissal that only a `dismissible` dialog gets, and
//! the clamp that keeps 20px of the panel inside the window.
//! `ui/overlays/shell/dialog.slint` has no port yet, so a caller centres this
//! panel itself and hands its size to the shell when that lands.
//!
//! Two of the `.slint`'s jobs are the caller's here. `Dialog.account-add-visible`
//! arrived as a `changed` handler and an `init` that both call
//! `AccountAddState.reset()`, and a `view` has neither: the caller resets the
//! state when it opens the dialog. And `dialog-height: body.preferred-height +
//! 32px` cannot be measured while a `view` is being built, so the panel
//! shrink-wraps its body by default — which is the same height, since the padding
//! is the 32px — and [`AccountAddDialog::height`] pins it when a caller wants the
//! shell's eased height instead.
//!
//! The `.slint`'s 572px panel is the body's 540px plus 32px, so
//! [`AccountAddDialog::content_width`] is the width to set: the panel follows it.

use iced::widget::{Space, container};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::account_add::account_add::{self, AccountAdd};

/// The `.slint`'s 540px `content-width`, which the 572px panel is 32px wider
/// than.
const CONTENT_WIDTH: f32 = 540.0;
/// The panel's padding, which is the dialog's content inset.
const PANEL_PADDING: f32 = 16.0;
/// `panel.drop-shadow-color: #00000071` and `panel.drop-shadow-blur: 50px`.
const PANEL_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x71 as f32 / 255.0);
const PANEL_SHADOW_BLUR: f32 = 50.0;

/// The dialog's messages: its body's, mapped through.
#[derive(Debug, Clone)]
pub enum Message {
    /// The body's own.
    AccountAdd(account_add::Message),
}

/// The add-account dialog's panel.
pub struct AccountAddDialog<'a> {
    open: bool,
    content_width: f32,
    height: Length,
    body: AccountAdd<'a>,
}

impl<'a> AccountAddDialog<'a> {
    /// A closed dialog holding a fresh body.
    pub fn new() -> Self {
        Self {
            open: false,
            content_width: CONTENT_WIDTH,
            height: Length::Shrink,
            body: AccountAdd::new().content_width(CONTENT_WIDTH),
        }
    }

    /// `Dialogs.account-add-visible`: a closed dialog draws nothing, because the
    /// shell owns the leave that keeps the panel on screen for its fade.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `content-width`: the body's width, which the panel follows 32px wider.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self.body = self.body.content_width(content_width);
        self
    }

    /// `dialog-height`: unset shrink-wraps the body, which is the `.slint`'s
    /// measured `body.preferred-height + 32px`.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// The body's properties. The panel's width is the dialog's, so a body that
    /// carries its own `content-width` is given the dialog's over it.
    pub fn body(mut self, body: AccountAdd<'a>) -> Self {
        self.body = body.content_width(self.content_width);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        if !self.open {
            return Space::new().into();
        }

        let body = self.body.view(tokens).map(Message::AccountAdd);

        container(body)
            .padding(PANEL_PADDING)
            .width(Length::Fixed(self.content_width + PANEL_PADDING * 2.0))
            .height(self.height)
            .style(move |_| container::Style {
                text_color: None,
                background: Some(Background::Color(tokens.dialog_background)),
                border: Border {
                    color: tokens.dialog_border,
                    width: 1.0,
                    radius: tokens.dialog_border_radius.into(),
                },
                shadow: Shadow {
                    color: PANEL_SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: PANEL_SHADOW_BLUR,
                },
                snap: true,
            })
            .into()
    }
}

impl Default for AccountAddDialog<'_> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{AccountAddDialog, CONTENT_WIDTH, PANEL_PADDING};
    use crate::iced_frontend::graphics::theme::Tokens;

    /// The shell's 572px panel is the body's 540px plus 16px of padding each
    /// side.
    #[test]
    fn the_panel_is_the_body_plus_its_padding() {
        let element: Element<'_, _, iced::Theme, iced::Renderer> =
            AccountAddDialog::new().open(true).view(Tokens::default());

        assert_eq!(
            element.as_widget().size_hint().width,
            Length::Fixed(CONTENT_WIDTH + PANEL_PADDING * 2.0)
        );
        assert!((CONTENT_WIDTH + PANEL_PADDING * 2.0 - 572.0).abs() < 0.001);
    }

    /// A closed dialog draws nothing: the shell keeps the panel on screen for its
    /// leave, so this one is not the place for a fade.
    #[test]
    fn a_closed_dialog_draws_nothing() {
        let element: Element<'_, _, iced::Theme, iced::Renderer> =
            AccountAddDialog::new().view(Tokens::default());

        assert_eq!(element.as_widget().size_hint().width, Length::Shrink);
    }
}
