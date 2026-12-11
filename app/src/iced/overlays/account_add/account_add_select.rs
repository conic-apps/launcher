// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/account-add-select.slint`: the auth-service
//! selector — "Microsoft | External | Offline" — and the button it is made of.
//!
//! This is the wizard's selector too: `setup-account-add-select.slint` is the
//! same component, and `app/src/iced/screens/setup/setup_account_add_select.rs`
//! is the same port. Both homes are real — the modal and the wizard's step are
//! free to diverge in styling — so this module is the copy the dialog owns, and
//! it is the one the wizard's screen should import rather than keep.
//!
//! A selected button ignores the pointer: the `.slint` checks `active` before
//! `pressed` and `has-hover`, so hovering the selected service changes nothing.
//! `ServiceButton` hands the same three fills over, and the icon and the label
//! take their alpha from `active` rather than from the pointer.
//!
//! `select-enabled` freezes the selector while a Microsoft login runs, so its
//! progress cannot be lost by switching away: 60% opacity and no pointer. iced
//! has no per-element opacity, so the factor multiplies into the fills and into
//! the colours of the icon and the label — exact here, because every colour in
//! this file is one of them — and the buttons are built disabled, which is the
//! pointer half of the cover.

use crate::iced_frontend::i18n::tr;

use iced::widget::{row, text};
use iced::{Border, Color, Element, Length, Padding};

use crate::iced_frontend::graphics::components::app_icon::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::pressable_fill::PressableFill;

/// `height: 32px`, on the button and on the row.
const HEIGHT: f32 = 32.0;
/// `border-radius: 4px`.
const RADIUS: f32 = 4.0;
/// `padding-left: 12px` and `padding-right: 12px`.
const BUTTON_PADDING: f32 = 12.0;
/// The button's `HorizontalLayout`'s `spacing`.
const BUTTON_SPACING: f32 = 4.0;
/// The `AppIcon`'s `size`.
const ICON_SIZE: f32 = 15.0;
/// The label's `font-size`.
const LABEL_SIZE: f32 = 13.0;
/// `Theme.text.with-alpha(active ? 1.0 : 0.7)`.
const ACTIVE_ALPHA: f32 = 1.0;
const INACTIVE_ALPHA: f32 = 0.7;
/// The row's `spacing` between two buttons.
const SELECT_SPACING: f32 = 4.0;
/// `opacity: select-enabled ? 1.0 : 0.6`.
const DISABLED_ALPHA: f32 = 0.6;
/// `animate background { duration: 100ms }`.
const FADE: std::time::Duration = std::time::Duration::from_millis(100);

/// This selector's message.
#[derive(Debug, Clone)]
pub enum Message {
    /// `selected`: which auth service the user picked.
    Selected(&'static str),
}

/// One service button: a glyph, a label, and the fill that answers the pointer.
struct ServiceButton<'a> {
    service: &'static str,
    label: &'a str,
    icon: &'a str,
    active: bool,
    enabled: bool,
}

impl<'a> ServiceButton<'a> {
    fn new(service: &'static str, label: &'a str, icon: &'a str) -> Self {
        Self {
            service,
            label,
            icon,
            active: false,
            enabled: true,
        }
    }

    /// `active`: the selected service.
    fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The `select-enabled` half of the selector's freeze.
    fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// `background`, then `clicked`.
    fn view(&self, tokens: Tokens, opacity: f32) -> Element<'a, Message> {
        let alpha = if self.active {
            ACTIVE_ALPHA
        } else {
            INACTIVE_ALPHA
        };
        let color = fade(fade(tokens.text, alpha), opacity);

        let content = row![
            AppIcon::new(tokens, self.icon)
                .size(ICON_SIZE)
                .color(color)
                .view(),
            text(self.label)
                .size(LABEL_SIZE)
                .font(tokens.body_font())
                .color(color),
        ]
        .spacing(BUTTON_SPACING)
        .align_y(iced::alignment::Vertical::Center)
        .width(Length::Shrink);

        // Selected is checked first, so a selected button ignores the pointer.
        PressableFill::new(content)
            .rest(if self.active {
                tokens.surface_2
            } else {
                Color::TRANSPARENT
            })
            .hover(if self.active {
                tokens.surface_2
            } else {
                tokens.surface_0
            })
            .press(if self.active {
                tokens.surface_2
            } else {
                tokens.surface_1
            })
            .border(Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS.into(),
            })
            .size(Length::Shrink, HEIGHT)
            .padding(Padding::ZERO.horizontal(BUTTON_PADDING))
            .opacity(opacity)
            .duration(FADE)
            .enabled(self.enabled)
            .on_press(Message::Selected(self.service))
            .into()
    }
}

/// The auth-service selector.
pub struct AccountAddSelect<'a> {
    value: &'a str,
    select_enabled: bool,
}

impl<'a> AccountAddSelect<'a> {
    /// The `.slint` component's defaults: `"microsoft"`, enabled.
    pub fn new() -> Self {
        Self {
            value: "microsoft",
            select_enabled: true,
        }
    }

    /// `value`: `"microsoft"`, `"yggdrasil"` or `"offline"`.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// `select-enabled`: frozen while a screen is mid-flow.
    pub fn select_enabled(mut self, select_enabled: bool) -> Self {
        self.select_enabled = select_enabled;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let opacity = if self.select_enabled {
            1.0
        } else {
            DISABLED_ALPHA
        };

        let button = |service: &'static str, label: &'static str, icon: &'static str| {
            ServiceButton::new(service, label, icon)
                .active(self.value == service)
                .enabled(self.select_enabled)
                .view(tokens, opacity)
        };

        row![
            button(
                "microsoft",
                tr("AccountAddSelect", "Microsoft"),
                "logo-microsoft"
            ),
            button(
                "yggdrasil",
                tr("AccountAddSelect", "External"),
                "extension-puzzle-outline"
            ),
            button(
                "offline",
                tr("AccountAddSelect", "Offline"),
                "cloud-offline-outline"
            ),
        ]
        .spacing(SELECT_SPACING)
        .align_y(iced::alignment::Vertical::Center)
        .width(Length::Shrink)
        .height(Length::Fixed(HEIGHT))
        .into()
    }
}

impl Default for AccountAddSelect<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::AccountAddSelect;
    use crate::iced_frontend::graphics::theme::Tokens;

    #[test]
    fn the_selector_is_a_32px_row() {
        let element: Element<'_, _, iced::Theme, iced::Renderer> =
            AccountAddSelect::new().view(Tokens::default());

        assert_eq!(
            element.as_widget().size_hint().height,
            Length::Fixed(super::HEIGHT)
        );
    }
}
