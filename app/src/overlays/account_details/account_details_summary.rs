// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `account-details/account-details-summary.slint`: the account's head band —
//! the avatar, the name and the auth details — edge to edge under the title bar
//! so the two read as one.
//!
//! The shadow under the avatar stays with the caller: it is a bitmap built from
//! the head's alpha, which iced's square drop shadow cannot express.

use std::borrow::Cow;

use iced::widget::{column, container, image, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Pixels};

use crate::graphics::slint_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;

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
const DETAIL_ROW_SPACING: f32 = 18.0;

/// The name and the detail rows.
const NAME_SIZE: f32 = 20.0;
const NAME_ALPHA: f32 = 0.95;
/// The detail rows' icon (16px, `with-alpha(0.509)`) and label (12px, alpha 0.65).
const DETAIL_ICON: f32 = 16.0;
const DETAIL_ICON_ALPHA: f32 = 0.509;
const DETAIL_ICON_SPACING: f32 = 6.0;
const DETAIL_SIZE: f32 = 12.0;
const DETAIL_ALPHA: f32 = 0.65;

fn never() -> &'static str {
    crate::i18n::account::account_details::never()
}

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

    pub fn view<Message: 'static>(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut label = text(self.label.as_ref().to_owned())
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
            AppIcon::new(tokens, self.icon.to_owned())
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

    pub fn view<Message: 'static>(&self, tokens: Tokens) -> Element<'static, Message> {
        let head: Element<'static, Message> = match &self.avatar {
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

        let name_row = text(self.name.as_ref().to_owned())
            .size(Pixels(NAME_SIZE))
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..tokens.body_font()
            })
            .color(fade(tokens.default_text_color, NAME_ALPHA))
            .wrapping(iced::widget::text::Wrapping::None);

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
            DetailItem::new("finger-print", self.uuid.as_ref().to_owned())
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
            background: Some(Background::Color(slint_mix(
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
        "Microsoft" => crate::i18n::account::account_details::microsoft_auth_service().to_owned(),
        "Yggdrasil" => crate::i18n::account::account_details::third_party_yggdrasil()
            .replace("{}", auth_server),
        _ => crate::i18n::account::account_details::no_auth_service_offline_account().to_owned(),
    }
}

/// `refresh-text()`, i.e. `GameTime.year-month-day(month, day, year)`.
fn refresh_text(kind: &str, year: i32, month: i32, day: i32) -> String {
    if kind == "year-month-day" {
        format!("{month}/{day}/{year}")
    } else {
        crate::i18n::account::account_details::never().to_owned()
    }
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{AccountDetailsSummary, DetailItem, auth_icon, auth_text, refresh_text};
    use crate::graphics::Tokens;

    #[test]
    fn the_head_band_builds_for_every_kind() {
        for kind in ["Microsoft", "Yggdrasil", "Offline"] {
            let summary = AccountDetailsSummary::new()
                .name("Conic")
                .kind(kind)
                .auth_server("example.org")
                .uuid("0000")
                .refresh("year-month-day", 2026, 5, 20);

            let element: Element<'_, (), Theme> = summary.view(Tokens::default());
            assert_eq!(element.as_widget().size_hint().width, Length::Fill);
        }
    }

    #[test]
    fn a_flexible_detail_item_takes_the_slack() {
        let item = DetailItem::new("finger-print", "0000").flexible(true);
        let element: Element<'_, (), Theme> = item.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);

        let plain = DetailItem::new("time", "Never");
        let element: Element<'_, (), Theme> = plain.view(Tokens::default());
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
