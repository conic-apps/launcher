// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `account-details/account-details-summary.slint`: the account's head band —
//! the avatar, the name with its switcher, and the auth details — edge to edge
//! under the title bar so the two read as one.
//!
//! two of the `.slint`'s jobs stay with the caller:
//!
//! * The shadow under the avatar. It is a bitmap `AvatarMask.drop-shadow` builds
//!   in the pixels, following the head's alpha; `drop-shadow-*` would cast a
//!   square from the box. iced has neither, and an `image` cannot carry a blurred
//!   alpha, so the head is drawn alone.
//! * The switcher's dropdown. The `.slint` writes eight `Dropdown` fields and then
//!   mirrors the choice back into `select-account`/`add-account`. A `view` neither
//!   writes global state nor owns a menu, so the 36×30 hit area reports
//!   [`Message::SwitchAccount`] and the caller opens its own account menu at the
//!   anchor and routes the choice.
//!
//! The switcher's 120ms `icon-color` fade and its 90% press scale are gone with
//! the other per-element animations: the glyph keeps its resting alpha, and the
//! hit area has no fill of its own to report the press.

use std::borrow::Cow;

use crate::iced_frontend::i18n::tr;

use iced::widget::{column, container, image, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Pixels};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

/// The band's `height: 108px` and its lavender mix.
const BAND_HEIGHT: f32 = 108.0;
const BAND_TINT: f32 = 0.93;

/// The band's `padding-left/right: 32px`, `padding-top/bottom: 18px`, spacing.
const BAND_PADDING: Padding = Padding {
    top: 18.0,
    right: 32.0,
    bottom: 18.0,
    left: 32.0,
};
const BAND_SPACING: f32 = 18.0;

/// `avatar-size: 64px`, drawn square.
const AVATAR_SIZE: f32 = 64.0;
/// The name column's `spacing: 10px`, and the two rows inside it.
const COLUMN_SPACING: f32 = 10.0;
const NAME_ROW_SPACING: f32 = 8.0;
const DETAIL_ROW_SPACING: f32 = 18.0;

/// The name, its switcher, and the detail rows.
const NAME_SIZE: f32 = 20.0;
const NAME_ALPHA: f32 = 0.95;
const SWITCH_SIZE: iced::Size = iced::Size::new(36.0, 30.0);
const SWITCH_ICON: f32 = 16.0;
const SWITCH_ALPHA: f32 = 0.9;
/// The detail rows' icon (16px, `with-alpha(0.509)`) and label (12px, alpha 0.65).
const DETAIL_ICON: f32 = 16.0;
const DETAIL_ICON_ALPHA: f32 = 0.509;
const DETAIL_ICON_SPACING: f32 = 6.0;
const DETAIL_SIZE: f32 = 12.0;
const DETAIL_ALPHA: f32 = 0.65;

/// `@tr("AccountDetails" => "Never")`.
const NEVER: &str = "Never";

/// One meta line of the head band: the glyph names the field and the value
/// elides rather than growing the band.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailItem<'a> {
    icon: &'a str,
    label: Cow<'a, str>,
    /// `flexible`: this pair takes the leftover width.
    flexible: bool,
}

impl<'a> DetailItem<'a> {
    /// The `.slint` defaults: `flexible: false`.
    pub fn new(icon: &'a str, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            icon,
            label: label.into(),
            flexible: false,
        }
    }

    /// `flexible`: the item takes the width left over and the label may elide.
    pub fn flexible(mut self, flexible: bool) -> Self {
        self.flexible = flexible;
        self
    }

    pub fn view<Message: 'a>(&self, tokens: Tokens) -> Element<'a, Message> {
        let mut label = text(self.label.clone())
            .size(Pixels(DETAIL_SIZE))
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, DETAIL_ALPHA))
            // `overflow: elide` has no iced counterpart: a value wider than the
            // column is clipped at the band's edge.
            .wrapping(iced::widget::text::Wrapping::None);

        if self.flexible {
            label = label.width(Length::Fill);
        }

        row![
            AppIcon::new(tokens, self.icon)
                .size(DETAIL_ICON)
                .color(fade(tokens.default_text_color, DETAIL_ICON_ALPHA)),
            label,
        ]
        .spacing(DETAIL_ICON_SPACING)
        .align_y(Alignment::Center)
        .into()
    }
}

/// The account's head band.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountDetailsSummary<'a> {
    /// `AccountDetailsState.name`.
    name: Cow<'a, str>,
    /// `AccountDetailsState.kind`: `"Microsoft"`, `"Yggdrasil"` or `"Offline"`.
    kind: Cow<'a, str>,
    /// `AccountDetailsState.auth-server`: a third-party server's name, if any.
    auth_server: Cow<'a, str>,
    /// `AccountDetailsState.uuid`.
    uuid: Cow<'a, str>,
    /// `AccountDetailsState.refresh-kind` with its parts.
    refresh_kind: Cow<'a, str>,
    refresh_year: i32,
    refresh_month: i32,
    refresh_day: i32,
    /// `AccountDetailsState.avatar`: the 72px head the band draws at 64px.
    avatar: Option<image::Handle>,
}

impl<'a> AccountDetailsSummary<'a> {
    /// The `.slint` defaults: an offline account with nothing filled in.
    pub fn new() -> Self {
        Self {
            name: Cow::Borrowed(""),
            kind: Cow::Borrowed(""),
            auth_server: Cow::Borrowed(""),
            uuid: Cow::Borrowed(""),
            refresh_kind: Cow::Borrowed("never"),
            refresh_year: 0,
            refresh_month: 0,
            refresh_day: 0,
            avatar: None,
        }
    }

    /// `AccountDetailsState.name`.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// `AccountDetailsState.kind`.
    pub fn kind(mut self, kind: impl Into<Cow<'a, str>>) -> Self {
        self.kind = kind.into();
        self
    }

    /// `AccountDetailsState.auth-server`.
    pub fn auth_server(mut self, auth_server: impl Into<Cow<'a, str>>) -> Self {
        self.auth_server = auth_server.into();
        self
    }

    /// `AccountDetailsState.uuid`.
    pub fn uuid(mut self, uuid: impl Into<Cow<'a, str>>) -> Self {
        self.uuid = uuid.into();
        self
    }

    /// `AccountDetailsState.refresh-kind`, `-year`, `-month`, `-day`.
    pub fn refresh(
        mut self,
        kind: impl Into<Cow<'a, str>>,
        year: i32,
        month: i32,
        day: i32,
    ) -> Self {
        self.refresh_kind = kind.into();
        self.refresh_year = year;
        self.refresh_month = month;
        self.refresh_day = day;
        self
    }

    /// `AccountDetailsState.avatar`.
    pub fn avatar(mut self, avatar: impl Into<Option<image::Handle>>) -> Self {
        self.avatar = avatar.into();
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let head: Element<'_, Message> = match &self.avatar {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(iced::ContentFit::Fill)
                // `image-rendering: pixelated`: a head is 8x8 pixels of skin
                // blown up, and smoothing it would blur the face.
                .filter_method(image::FilterMethod::Nearest)
                .into(),
            None => container(iced::widget::space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(tokens.surface_1)),
                    ..container::Style::default()
                })
                .into(),
        };

        let head = container(head)
            .width(Length::Fixed(AVATAR_SIZE))
            .height(Length::Fixed(AVATAR_SIZE));

        let switcher = container(
            AppIcon::new(tokens, "swap-horizontal-outline")
                .size(SWITCH_ICON)
                .color(fade(tokens.default_text_color, SWITCH_ALPHA)),
        )
        .width(Length::Fixed(SWITCH_SIZE.width))
        .height(Length::Fixed(SWITCH_SIZE.height))
        .center_x(Length::Fixed(SWITCH_SIZE.width))
        .center_y(Length::Fixed(SWITCH_SIZE.height));

        let name_row = row![
            text(self.name.clone())
                .size(Pixels(NAME_SIZE))
                .font(iced::Font {
                    weight: tokens.font_weight_bold,
                    ..tokens.body_font()
                })
                .color(fade(tokens.default_text_color, NAME_ALPHA))
                .wrapping(iced::widget::text::Wrapping::None),
            mouse_area(switcher).on_release(Message::SwitchAccount),
        ]
        .spacing(NAME_ROW_SPACING)
        .align_y(Alignment::Center);

        let details = row![
            DetailItem::new(
                auth_icon(&self.kind),
                auth_text(&self.kind, &self.auth_server)
            )
            .view(tokens),
            DetailItem::new(
                "time",
                refresh_text(
                    &self.refresh_kind,
                    self.refresh_year,
                    self.refresh_month,
                    self.refresh_day,
                )
            )
            .view(tokens),
            DetailItem::new("finger-print", self.uuid.clone())
                .flexible(true)
                .view(tokens),
        ]
        .spacing(DETAIL_ROW_SPACING)
        .align_y(Alignment::Center);

        let column_body = column![name_row, details]
            .width(Length::Fill)
            .spacing(COLUMN_SPACING)
            .align_x(Alignment::Start);

        container(
            row![head, column_body]
                .width(Length::Fill)
                .height(Length::Fill)
                .spacing(BAND_SPACING)
                .padding(BAND_PADDING)
                .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(BAND_HEIGHT))
        .style(move |_| container::Style {
            background: Some(Background::Color(mix(
                tokens.mantle,
                tokens.lavender,
                BAND_TINT,
            ))),
            border: Border::default(),
            ..container::Style::default()
        })
        .into()
    }
}

impl Default for AccountDetailsSummary<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `AccountDetailsSummary`'s one callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The switcher was clicked: open the account menu under it. The `.slint`
    /// also clears the focus manager, which iced does not have.
    SwitchAccount,
}

/// `auth-icon()`.
fn auth_icon(kind: &str) -> &'static str {
    match kind {
        "Microsoft" => "logo-microsoft",
        "Yggdrasil" => "server",
        _ => "cloud-offline-outline",
    }
}

/// `auth-text()`.
fn auth_text(kind: &str, auth_server: &str) -> String {
    match kind {
        "Microsoft" => tr("AccountDetails", "Microsoft (auth service)").to_owned(),
        "Yggdrasil" => {
            tr("AccountDetails", "{} (third-party Yggdrasil)").replace("{}", auth_server)
        }
        _ => tr("AccountDetails", "No auth service (offline account)").to_owned(),
    }
}

/// `refresh-text()`, i.e. `GameTime.year-month-day(month, day, year)`.
fn refresh_text(kind: &str, year: i32, month: i32, day: i32) -> String {
    if kind == "year-month-day" {
        format!("{month}/{day}/{year}")
    } else {
        tr("AccountDetails", "Never").to_owned()
    }
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{AccountDetailsSummary, DetailItem, Message, auth_icon, auth_text, refresh_text};
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn the_head_band_builds_for_every_kind() {
        for kind in ["Microsoft", "Yggdrasil", "Offline"] {
            let summary = AccountDetailsSummary::new()
                .name("Conic")
                .kind(kind)
                .auth_server("example.org")
                .uuid("0000")
                .refresh("year-month-day", 2026, 5, 20);

            let element: Element<'_, Message, Theme> = summary.view(Tokens::default());
            assert_eq!(element.as_widget().size_hint().width, Length::Fill);
        }
    }

    #[test]
    fn a_flexible_detail_item_takes_the_slack() {
        let item = DetailItem::new("finger-print", "0000").flexible(true);
        let element: Element<'_, Message, Theme> = item.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);

        let plain = DetailItem::new("time", "Never");
        let element: Element<'_, Message, Theme> = plain.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Shrink);
    }

    #[test]
    fn the_three_sentences_are_the_slints() {
        assert_eq!(auth_icon("Microsoft"), "logo-microsoft");
        assert_eq!(auth_icon("Yggdrasil"), "server");
        assert_eq!(auth_icon("Offline"), "cloud-offline-outline");

        assert_eq!(auth_text("Microsoft", ""), "Microsoft (auth service)");
        assert_eq!(
            auth_text("Yggdrasil", "example.org"),
            "example.org (third-party Yggdrasil)"
        );
        assert_eq!(
            auth_text("Offline", ""),
            "No auth service (offline account)"
        );

        assert_eq!(refresh_text("year-month-day", 2026, 5, 20), "5/20/2026");
        assert_eq!(refresh_text("never", 0, 0, 0), "Never");
    }
}
