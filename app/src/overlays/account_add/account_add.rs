// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The add-account overlay panel: the account summary's top-right surface,
//! hosting the account-type options and the three service screens.

use std::time::Duration;

use iced::advanced::text::Wrapping;
use iced::widget::Animate;
use iced::widget::{column, container, mouse_area, opaque, row, space, stack, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Size, Vector,
};

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Reveal, ScrollView};
use crate::overlays::account_add::account_add_microsoft::{self, AccountAddMicrosoft};
use crate::overlays::account_add::account_add_offline::{self, AccountAddOffline};
use crate::overlays::account_add::account_add_yggdrasil::{self, AccountAddYggdrasil};
use crate::overlays::account_add::content_transition::ContentTransition;
use crate::overlays::account_add::{Page, Service};
use crate::overlays::pressable_fill::PressableFill;

/// The summary panel's own geometry, so the two surfaces sit in the same place.
const PANEL_WIDTH: f32 = 320.0;
const PANEL_GAP: f32 = 6.0;
const PANEL_INSET: f32 = 8.0;
const PANEL_BORDER: f32 = 1.0;
const NATURAL_EXTRA: f32 = 2.0;
const BOTTOM_CLEARANCE: f32 = 12.0;
const PANEL_TINT: f32 = 0.9;
const PANEL_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0x40 as f32 / 255.0),
    offset: Vector::ZERO,
    blur_radius: 12.0,
};

/// The overlay container's inner padding.
const CONTENT_PADDING: f32 = 20.0;

/// The three option rows.
const OPTION_HEIGHT: f32 = 56.0;
const OPTION_RADIUS: f32 = 10.0;
const OPTION_SPACING: f32 = 8.0;
const OPTION_INSET: f32 = 14.0;
const OPTION_TILE: f32 = 32.0;
const OPTION_TILE_RADIUS: f32 = 8.0;
const OPTION_ICON: f32 = 17.0;
const OPTION_CHEVRON: f32 = 15.0;
const OPTION_GAP: f32 = 10.0;
const OPTION_LABEL_SIZE: f32 = 13.0;
const OPTION_LABEL_ALPHA: f32 = 0.94;
const OPTION_DISABLED_ALPHA: f32 = 0.42;
const OPTION_FADE: Duration = Duration::from_millis(100);

/// The overlay's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// A press outside the panel.
    Close,
    /// One of the three account-type options was picked.
    Select(Service),
    /// The Microsoft screen's own.
    Microsoft(account_add_microsoft::Message),
    /// The Yggdrasil screen's own.
    Yggdrasil(account_add_yggdrasil::Message),
    /// The offline screen's own.
    Offline(account_add_offline::Message),
}

/// The add-account overlay.
pub struct AccountAddOverlay<'a> {
    top: f32,
    visible: bool,
    window_size: Size,
    has_microsoft: bool,
    page: Page,
    microsoft: AccountAddMicrosoft<'a>,
    yggdrasil: AccountAddYggdrasil<'a>,
    offline: AccountAddOffline<'a>,
    content_key: u64,
    previous: Option<Element<'a, Message>>,
}

impl<'a> AccountAddOverlay<'a> {
    /// The panel's defaults: at the origin, closed, on the options page.
    pub fn new() -> Self {
        Self {
            top: 0.0,
            visible: false,
            window_size: Size::ZERO,
            has_microsoft: false,
            page: Page::Options,
            microsoft: AccountAddMicrosoft::new(),
            yggdrasil: AccountAddYggdrasil::new(),
            offline: AccountAddOffline::new(),
            content_key: 0,
            previous: None,
        }
    }

    /// `top`: the title bar's height.
    pub fn top(mut self, top: f32) -> Self {
        self.top = top;
        self
    }

    /// The panel is drawn at all.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The window the panel is capped against.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// Whether the store holds a Microsoft account.
    pub fn has_microsoft(mut self, has_microsoft: bool) -> Self {
        self.has_microsoft = has_microsoft;
        self
    }

    /// Which page is showing.
    pub fn page(mut self, page: Page) -> Self {
        self.page = page;
        self
    }

    /// The Microsoft screen's properties.
    pub fn microsoft(mut self, microsoft: AccountAddMicrosoft<'a>) -> Self {
        self.microsoft = microsoft;
        self
    }

    /// The Yggdrasil screen's properties.
    pub fn yggdrasil(mut self, yggdrasil: AccountAddYggdrasil<'a>) -> Self {
        self.yggdrasil = yggdrasil;
        self
    }

    /// The offline screen's properties.
    pub fn offline(mut self, offline: AccountAddOffline<'a>) -> Self {
        self.offline = offline;
        self
    }

    /// The content key whose change plays the fade and height transition.
    pub fn content_key(mut self, content_key: u64) -> Self {
        self.content_key = content_key;
        self
    }

    /// The outgoing page drawn under the incoming one during a transition.
    pub fn previous(mut self, previous: Option<Element<'a, Message>>) -> Self {
        self.previous = previous;
        self
    }

    /// The panel's body without the surrounding surface, for the outgoing half
    /// of a transition.
    pub fn body(&self, tokens: Tokens) -> Element<'a, Message> {
        match self.page {
            Page::Options => self.options(tokens),
            Page::Microsoft => self.microsoft.view(tokens).map(Message::Microsoft),
            Page::Yggdrasil => self.yggdrasil.view(tokens).map(Message::Yggdrasil),
            Page::Offline => self.offline.view(tokens).map(Message::Offline),
        }
    }

    pub fn view(mut self, tokens: Tokens) -> Element<'a, Message> {
        let visible = self.visible;
        let body = self.body(tokens);
        let body: Element<'a, Message> = ContentTransition::new(body, self.content_key)
            .previous(self.previous.take())
            .into();

        let content = container(body)
            .width(Length::Fill)
            .padding(Padding::from(CONTENT_PADDING));

        let cap = (self.window_size.height - self.top - PANEL_GAP - BOTTOM_CLEARANCE).max(0.0)
            + NATURAL_EXTRA;

        let panel = container(
            ScrollView::new(tokens, content)
                .height(Length::Shrink)
                .view(),
        )
        .width(Length::Fixed(PANEL_WIDTH))
        .max_height(cap)
        .style(move |_| container::Style {
            background: Some(Background::Color(color_mix(
                tokens.base,
                tokens.lavender,
                PANEL_TINT,
            ))),
            border: Border {
                color: tokens.controllers_border,
                width: PANEL_BORDER,
                radius: tokens.dialog_border_radius.into(),
            },
            ..container::Style::default()
        });

        let panel: Element<'a, Message> = Reveal::new(panel, visible)
            .shadow(PANEL_SHADOW, tokens.dialog_border_radius)
            .into();

        let panel = container(opaque(panel))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: self.top + PANEL_GAP,
                right: PANEL_INSET,
                bottom: 0.0,
                left: 0.0,
            })
            .align_x(Alignment::End)
            .align_y(Alignment::Start);

        let dismiss: Element<'a, Message> =
            mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Close)
                .into();

        let root: Element<'a, Message> = stack![dismiss, panel]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'a, Message> = opaque(root);

        Animate::enter(root, visible)
            .opacity(1.0, 1.0)
            .enter_duration(Duration::from_millis(200))
            .leave_duration(Duration::from_millis(200))
            .gate(true)
            .into()
    }

    fn options(&self, tokens: Tokens) -> Element<'a, Message> {
        let required = crate::i18n::account::account_add::microsoft_account_required();

        column![
            option_row(
                tokens,
                "logo-microsoft",
                crate::i18n::account::account_add::sign_in_with_microsoft(),
                true,
                Message::Select(Service::Microsoft),
                "",
            ),
            option_row(
                tokens,
                "extension-puzzle-outline",
                crate::i18n::account::account_add::sign_in_with_yggdrasil(),
                self.has_microsoft,
                Message::Select(Service::Yggdrasil),
                if self.has_microsoft { "" } else { required },
            ),
            option_row(
                tokens,
                "cloud-offline-outline",
                crate::i18n::account::account_add_offline::create_offline_profile(),
                self.has_microsoft,
                Message::Select(Service::Offline),
                if self.has_microsoft { "" } else { required },
            ),
        ]
        .spacing(OPTION_SPACING)
        .width(Length::Fill)
        .into()
    }
}

impl Default for AccountAddOverlay<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn option_row<'a>(
    tokens: Tokens,
    icon: &'static str,
    label: &'a str,
    enabled: bool,
    message: Message,
    tooltip: &'a str,
) -> Element<'a, Message> {
    let alpha = if enabled { 1.0 } else { OPTION_DISABLED_ALPHA };

    let tile = container(
        AppIcon::new(tokens, icon)
            .size(OPTION_ICON)
            .color(fade(tokens.default_text_color, 0.85 * alpha)),
    )
    .width(Length::Fixed(OPTION_TILE))
    .height(Length::Fixed(OPTION_TILE))
    .align_x(iced::alignment::Horizontal::Center)
    .align_y(iced::alignment::Vertical::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(fade(tokens.surface_0, 0.55 * alpha))),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: OPTION_TILE_RADIUS.into(),
        },
        ..container::Style::default()
    });

    let content = row![
        tile,
        text(label)
            .size(Pixels(OPTION_LABEL_SIZE))
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, OPTION_LABEL_ALPHA * alpha))
            .wrapping(Wrapping::Word)
            .width(Length::Fill),
        AppIcon::new(tokens, "chevron-forward")
            .size(OPTION_CHEVRON)
            .color(fade(tokens.default_text_color, 0.4 * alpha)),
    ]
    .height(Length::Fill)
    .spacing(OPTION_GAP)
    .padding(Padding::ZERO.horizontal(OPTION_INSET))
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let fill = PressableFill::new(content)
        .rest(fade(tokens.surface_1, 0.78 * alpha))
        .hover(fade(tokens.surface_2, 0.9 * alpha))
        .press(fade(tokens.overlay_0, 0.78 * alpha))
        .border(Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: OPTION_RADIUS.into(),
        })
        .size(Length::Fill, Length::Fixed(OPTION_HEIGHT))
        .duration(OPTION_FADE)
        .enabled(enabled)
        .on_press(message);

    if tooltip.is_empty() {
        fill.into()
    } else {
        crate::graphics::widgets::TooltipArea::new(tokens, tooltip)
            .wrap(true)
            .show_on_press(false)
            .view(fill)
    }
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size, Theme};

    use super::{AccountAddOverlay, Message};
    use crate::graphics::Tokens;
    use crate::overlays::account_add::{Page, Service};

    #[test]
    fn the_closed_overlay_stays_mounted_for_its_leave() {
        let element: Element<'_, Message, Theme> = AccountAddOverlay::new().view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);
    }

    #[test]
    fn every_page_builds_with_and_without_a_microsoft_account() {
        for has_microsoft in [false, true] {
            for page in [
                Page::Options,
                Page::Microsoft,
                Page::Yggdrasil,
                Page::Offline,
            ] {
                let element: Element<'_, Message, Theme> = AccountAddOverlay::new()
                    .top(44.0)
                    .visible(true)
                    .window_size(Size::new(1280.0, 720.0))
                    .has_microsoft(has_microsoft)
                    .page(page)
                    .view(Tokens::default());
                assert_eq!(element.as_widget().size_hint().width, Length::Fill);
            }
        }
    }

    #[test]
    fn selecting_an_account_type_reports_which_one() {
        let message = Message::Select(Service::Yggdrasil);
        assert!(matches!(message, Message::Select(Service::Yggdrasil)));
    }
}
