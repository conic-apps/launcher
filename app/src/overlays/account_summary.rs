// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The panel the title bar's account chip opens: the current account, the other
//! stored accounts and the way into the add-account dialog.
//!
//! A `view` cannot run the panel's enter/leave timers or measure its content, so
//! the caller owns visibility ([`AccountSummary::visible`]), the panel caps its
//! height against the window, and a press on the backdrop closes it.

use std::time::Duration;

use iced::widget::{Space, column, container, mouse_area, opaque, space, stack, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Size, Vector,
};

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::PressableFill;
use crate::graphics::widgets::Reveal;
use crate::graphics::widgets::{AccountAvatar, AccountKind, AppIcon, ScrollView};
use crate::localization::account::account_summary;
use iced::widget::Animate;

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

const CONTENT_PADDING: f32 = 10.0;
const CONTENT_SPACING: f32 = 8.0;
const OTHER_ACCOUNTS_SPACING: f32 = 2.0;

/// The current account's card.
const CARD_RADIUS: f32 = 8.0;
const CARD_INSET: f32 = 12.0;
const CARD_SPACING: f32 = 10.0;
const CARD_HEAD_HEIGHT: f32 = 44.0;
const CARD_HEAD_SPACING: f32 = 10.0;
const CARD_AVATAR: f32 = 44.0;
const CARD_AVATAR_RADIUS: f32 = 9.0;
const CARD_NAME_SIZE: f32 = 15.0;
const CARD_KIND_SIZE: f32 = 11.0;
const CARD_CHEVRON: f32 = 14.0;

/// The other accounts' rows and the add-account row.
const ROW_HEIGHT: f32 = 36.0;
const ROW_RADIUS: f32 = 6.0;
const ROW_AVATAR: f32 = 24.0;
const ROW_AVATAR_RADIUS: f32 = 6.0;
const ROW_NAME_SIZE: f32 = 12.5;
const ROW_KIND_SIZE: f32 = 10.5;
const ADD_ICON: f32 = 16.0;

/// The meta lines.
const DETAIL_HEIGHT: f32 = 16.0;
const DETAIL_SPACING: f32 = 6.0;
const DETAIL_ICON: f32 = 13.0;
const DETAIL_ICON_ALPHA: f32 = 0.45;
const DETAIL_SIZE: f32 = 11.0;
const DETAIL_ALPHA: f32 = 0.75;

const SECTION_SIZE: f32 = 10.5;
const SECTION_ALPHA: f32 = 0.5;

/// The sentences the card and the rows share.
pub mod summary_text {
    #[cfg(test)]
    use super::year_month_day;
    use crate::graphics::widgets::AccountKind;
    #[cfg(test)]
    use crate::services::accounts::RefreshKind;

    /// A Yggdrasil account is named by its server once the API has answered,
    /// because that is what tells two of them apart.
    pub fn kind(kind: AccountKind, server: &str) -> String {
        match kind {
            AccountKind::Microsoft => {
                crate::localization::account::account_summary::microsoft_account().to_owned()
            }
            AccountKind::Yggdrasil if !server.is_empty() => server.to_owned(),
            AccountKind::Yggdrasil => {
                crate::localization::account::account_summary::yggdrasil_account().to_owned()
            }
            AccountKind::Offline => {
                crate::localization::account::account_summary::offline_account().to_owned()
            }
        }
    }

    /// The last token refresh sentence.
    #[cfg(test)]
    pub fn refreshed(kind: RefreshKind, year: i32, month: i32, day: i32) -> String {
        if kind == RefreshKind::YearMonthDay {
            crate::localization::fill(
                crate::localization::account::account_summary::refreshed(),
                &[&year_month_day(month, day, year)],
            )
        } else {
            crate::localization::account::account_summary::never_refreshed().to_owned()
        }
    }
}

/// One stored account that is not the current one.
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryAccount {
    /// Stable account key (`microsoft-<uuid>` etc.); what a row reports back.
    pub key: String,
    pub name: String,
    /// The account kind.
    pub kind: AccountKind,
    /// The Yggdrasil server's own name once its API has answered.
    pub auth_server: String,
    /// The head the row's avatar shows.
    pub avatar: Option<iced::widget::image::Handle>,
}

/// One meta line of the card: the glyph names the field and the value stays on
/// one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryDetail {
    icon: String,
    value: String,
}

impl SummaryDetail {
    /// A detail row.
    pub fn new(icon: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            value: value.into(),
        }
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        iced::widget::row![
            AppIcon::new(tokens, self.icon.clone())
                .size(DETAIL_ICON)
                .color(fade(tokens.default_text_color, DETAIL_ICON_ALPHA)),
            text(self.value.clone())
                .size(Pixels(DETAIL_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, DETAIL_ALPHA))
                .wrapping(iced::widget::text::Wrapping::None)
                .width(Length::Fill),
        ]
        .height(Length::Fixed(DETAIL_HEIGHT))
        .spacing(DETAIL_SPACING)
        .align_y(Alignment::Center)
        .into()
    }
}

/// The current account: who is signed in, how, and whether the login still holds.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrentAccountCard {
    name: String,
    avatar: Option<iced::widget::image::Handle>,
    kind: AccountKind,
    auth_server: String,
    uuid: String,
}

impl CurrentAccountCard {
    /// The defaults: no name, no head, an offline login.
    pub fn new() -> Self {
        Self {
            name: String::new(),
            avatar: None,
            kind: AccountKind::default(),
            auth_server: String::new(),
            uuid: String::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn avatar(mut self, avatar: impl Into<Option<iced::widget::image::Handle>>) -> Self {
        self.avatar = avatar.into();
        self
    }

    pub fn kind(mut self, kind: AccountKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn auth_server(mut self, auth_server: impl Into<String>) -> Self {
        self.auth_server = auth_server.into();
        self
    }

    pub fn uuid(mut self, uuid: impl Into<String>) -> Self {
        self.uuid = uuid.into();
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let head = iced::widget::row![
            AccountAvatar::new(tokens)
                .size(CARD_AVATAR)
                .skin(self.avatar.clone())
                .kind(self.kind)
                .ring_width(0.0)
                .corner_radius(CARD_AVATAR_RADIUS)
                .view(),
            column![
                text(self.name.clone())
                    .size(Pixels(CARD_NAME_SIZE))
                    .font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..tokens.body_font()
                    })
                    .color(fade(tokens.default_text_color, 0.95))
                    .wrapping(iced::widget::text::Wrapping::None),
                kind_text(
                    tokens,
                    self.kind,
                    summary_text::kind(self.kind, &self.auth_server),
                    CARD_KIND_SIZE,
                ),
            ]
            .width(Length::Fill)
            .spacing(1.0),
            AppIcon::new(tokens, "chevron-forward")
                .size(CARD_CHEVRON)
                .color(fade(tokens.default_text_color, 0.4)),
        ]
        .height(Length::Fixed(CARD_HEAD_HEIGHT))
        .spacing(CARD_HEAD_SPACING)
        .align_y(Alignment::Center);

        let body = column![
            head,
            SummaryDetail::new("finger-print", &self.uuid).view(tokens)
        ]
        .spacing(CARD_SPACING)
        .padding(Padding::from(CARD_INSET));

        PressableFill::new(body)
            .rest(color_mix(tokens.mantle, tokens.lavender, 0.9))
            .hover(color_mix(tokens.mantle, tokens.lavender, 0.82))
            .press(color_mix(tokens.mantle, tokens.lavender, 0.78))
            .border(Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: CARD_RADIUS.into(),
            })
            .size(Length::Fill, Length::Shrink)
            .duration(Duration::from_millis(120))
            .on_press(Message::Details)
            .into()
    }
}

impl Default for CurrentAccountCard {
    fn default() -> Self {
        Self::new()
    }
}

/// One stored account that is not the current one: a single 36px row.
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryAccountRow {
    account: SummaryAccount,
    /// The sentence beside the name.
    kind_text: String,
}

impl SummaryAccountRow {
    /// A row for `account`.
    pub fn new(account: SummaryAccount) -> Self {
        Self {
            account,
            kind_text: String::new(),
        }
    }

    pub fn kind_text(mut self, kind_text: impl Into<String>) -> Self {
        self.kind_text = kind_text.into();
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let body = iced::widget::row![
            AccountAvatar::new(tokens)
                .size(ROW_AVATAR)
                .skin(self.account.avatar.clone())
                .kind(self.account.kind)
                .ring_width(0.0)
                .corner_radius(ROW_AVATAR_RADIUS)
                .view(),
            text(self.account.name.clone())
                .size(Pixels(ROW_NAME_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, 0.9))
                .wrapping(iced::widget::text::Wrapping::None)
                .width(Length::Fill),
            kind_text(
                tokens,
                self.account.kind,
                self.kind_text.clone(),
                ROW_KIND_SIZE,
            ),
        ]
        .height(Length::Fill)
        .spacing(CARD_HEAD_SPACING)
        .padding(Padding {
            top: 0.0,
            right: CARD_INSET,
            bottom: 0.0,
            left: CARD_INSET,
        })
        .align_y(Alignment::Center);

        PressableFill::new(body)
            .rest(Color::TRANSPARENT)
            .hover(fade(tokens.surface_1, 0.5))
            .press(fade(tokens.surface_2, 0.55))
            .border(Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: ROW_RADIUS.into(),
            })
            .size(Length::Fill, Length::Fixed(ROW_HEIGHT))
            .duration(Duration::from_millis(100))
            .on_press(Message::SelectAccount(self.account.key.to_owned()))
            .into()
    }
}

/// The account summary panel.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountSummary {
    /// The height of the title bar the panel starts under.
    top: f32,
    visible: bool,
    /// The window the panel is capped against.
    window_size: Size,
    has_account: bool,
    card: CurrentAccountCard,
    others: Vec<SummaryAccount>,
}

impl AccountSummary {
    /// The defaults: no top inset, closed, no account.
    pub fn new() -> Self {
        Self {
            top: 0.0,
            visible: false,
            window_size: Size::ZERO,
            has_account: false,
            card: CurrentAccountCard::new(),
            others: Vec::new(),
        }
    }

    /// The title bar's height.
    pub fn top(mut self, top: f32) -> Self {
        self.top = top;
        self
    }

    /// Whether the panel is drawn at all.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The window's height, which the panel's cap is measured against.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    pub fn has_account(mut self, has_account: bool) -> Self {
        self.has_account = has_account;
        self
    }

    /// The current account's card.
    pub fn card(mut self, card: CurrentAccountCard) -> Self {
        self.card = card;
        self
    }

    pub fn others(mut self, others: Vec<SummaryAccount>) -> Self {
        self.others = others;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let visible = self.visible;

        let mut content = column![]
            .width(Length::Fill)
            .spacing(CONTENT_SPACING)
            .padding(Padding::from(CONTENT_PADDING));

        if self.has_account {
            content = content.push(self.card.view(tokens));
        }

        if !self.others.is_empty() {
            let mut rows = column![
                text(account_summary::other_accounts())
                    .size(Pixels(SECTION_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, SECTION_ALPHA))
                    .height(Length::Fixed(14.0)),
            ]
            .spacing(OTHER_ACCOUNTS_SPACING);

            for account in &self.others {
                rows = rows.push(
                    SummaryAccountRow::new(account.clone())
                        .kind_text(summary_text::kind(account.kind, &account.auth_server))
                        .view(tokens),
                );
            }

            content = content.push(rows);
        }

        // The 1px seam above the last row.
        content = content.push(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fixed(PANEL_BORDER))
                .style(move |_| container::Style {
                    background: Some(Background::Color(tokens.controllers_border)),
                    ..container::Style::default()
                }),
        );

        content = content.push(add_account_row(tokens));

        // The panel's cap is the window less the bar, the gap and the bottom
        // clearance, plus its two borders.
        let cap = (self.window_size.height - self.top - PANEL_GAP - BOTTOM_CLEARANCE).max(0.0)
            + NATURAL_EXTRA;

        // The panel grows to its content and scrolls once that passes the cap.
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

        let panel: Element<'static, Message> = Reveal::new(panel, visible)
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
            .align_x(iced::Alignment::End)
            .align_y(iced::Alignment::Start);

        let dismiss: Element<'static, Message> =
            mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Close)
                .into();

        let root: Element<'static, Message> = stack![dismiss, panel]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'static, Message> = opaque(root);

        Animate::enter(root, visible)
            .opacity(1.0, 1.0)
            .enter_duration(Duration::from_millis(200))
            .leave_duration(Duration::from_millis(200))
            .gate(true)
            .into()
    }
}

/// The account summary layer as the shell mounts it, from the shared account
/// projection.
pub fn from_shared(
    shared: &crate::shared::Shared,
    open: bool,
    tokens: Tokens,
) -> Element<'static, Message> {
    let accounts = &shared.accounts;

    let card = accounts
        .current
        .as_ref()
        .map_or_else(CurrentAccountCard::new, |current| {
            CurrentAccountCard::new()
                .name(current.name.clone())
                .avatar(current.heads.card.clone())
                .kind(current.kind)
                .auth_server(current.auth_server.clone())
                .uuid(current.uuid.clone())
        });

    let others: Vec<SummaryAccount> = accounts
        .others
        .iter()
        .map(|other| SummaryAccount {
            key: other.id.to_string(),
            name: other.name.clone(),
            kind: other.kind,
            auth_server: other.auth_server.clone(),
            avatar: other.avatar.clone(),
        })
        .collect();

    AccountSummary::new()
        .top(crate::screens::game::TITLE_BAR_HEIGHT)
        .window_size(shared.window_size)
        .visible(open)
        .has_account(accounts.has_account())
        .card(card)
        .others(others)
        .view(tokens)
}

impl Default for AccountSummary {
    fn default() -> Self {
        Self::new()
    }
}

/// The panel's callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The backdrop was pressed.
    Close,
    /// The card opens the account details overlay.
    Details,
    /// An "other accounts" row made that account current.
    SelectAccount(String),
    /// Opens the add-account dialog.
    AddAccount,
}

/// The last row: the add-account dialog, not another account.
fn add_account_row(tokens: Tokens) -> Element<'static, Message> {
    let body = iced::widget::row![
        AppIcon::new(tokens, "user-add")
            .size(ADD_ICON)
            .color(fade(tokens.default_text_color, 0.85)),
        text(account_summary::add_account())
            .size(Pixels(ROW_NAME_SIZE))
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, 0.9))
            .width(Length::Fill),
    ]
    .height(Length::Fill)
    .spacing(CARD_HEAD_SPACING)
    .padding(Padding {
        top: 0.0,
        right: CARD_INSET,
        bottom: 0.0,
        left: CARD_INSET,
    })
    .align_y(Alignment::Center);

    PressableFill::new(body)
        .rest(Color::TRANSPARENT)
        .hover(fade(tokens.surface_1, 0.5))
        .press(fade(tokens.surface_2, 0.55))
        .border(Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: ROW_RADIUS.into(),
        })
        .size(Length::Fill, Length::Fixed(ROW_HEIGHT))
        .duration(Duration::from_millis(100))
        .on_press(Message::AddAccount)
        .into()
}

/// The account-kind label, colored by kind.
fn kind_text(
    tokens: Tokens,
    kind: AccountKind,
    label: String,
    size: f32,
) -> Element<'static, Message> {
    let color = match kind {
        AccountKind::Microsoft => tokens.green,
        AccountKind::Yggdrasil => tokens.yellow,
        AccountKind::Offline => tokens.red,
    };

    text(label)
        .size(Pixels(size))
        .font(tokens.body_font())
        .color(color)
        .wrapping(iced::widget::text::Wrapping::None)
        .into()
}

#[cfg(test)]
fn year_month_day(month: i32, day: i32, year: i32) -> String {
    format!("{month}/{day}/{year}")
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;
use iced::Task;

impl Overlays {
    /// The account chip's menu: navigation between the account panels, choosing
    /// another current account, and the add-account overlay.
    pub(crate) fn account_summary(
        &mut self,
        message: crate::overlays::account_summary::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::account_summary::Message as Menu;

        match message {
            Menu::Close => {
                self.account_panels.summary_open = false;

                Task::none()
            }
            Menu::Details => {
                self.account_panels.summary_open = false;
                self.account_panels.details_open = true;

                let task = self.account_panels.details.open(&mut *cx.shared);

                task.map(|inner| ShellMessage::Overlays(OverlayMessage::Details(inner)))
            }
            Menu::SelectAccount(key) => {
                self.account_panels.summary_open = false;
                self.account_panels.pending_selection = Some(key);

                Task::none()
            }
            Menu::AddAccount => self.open_account_add(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size, Theme};

    use super::{
        AccountSummary, CurrentAccountCard, Message, SummaryAccount, SummaryAccountRow,
        SummaryDetail, summary_text,
    };
    use crate::graphics::Tokens;
    use crate::graphics::widgets::AccountKind;
    use crate::services::accounts::RefreshKind;

    #[test]
    fn a_closed_panel_stays_mounted_for_its_leave() {
        let closed = AccountSummary::new();
        let element: Element<'_, Message, Theme> = closed.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);
    }

    #[test]
    fn an_open_panel_builds_with_a_card_and_other_accounts() {
        let others = [SummaryAccount {
            key: "offline-2".to_owned(),
            name: "Second".to_owned(),
            kind: AccountKind::Offline,
            auth_server: String::new(),
            avatar: None,
        }];

        let panel = AccountSummary::new()
            .top(36.0)
            .visible(true)
            .window_size(Size::new(1280.0, 720.0))
            .has_account(true)
            .card(
                CurrentAccountCard::new()
                    .name("Conic")
                    .kind(AccountKind::Microsoft)
                    .uuid("0000"),
            )
            .others(others.to_vec());

        let element: Element<'_, Message, Theme> = panel.view(Tokens::default());
        assert_eq!(element.as_widget().size_hint().width, Length::Fill);
    }

    #[test]
    fn the_parts_build_on_their_own() {
        let detail: Element<'_, Message, Theme> =
            SummaryDetail::new("time", "5/20/2026").view(Tokens::default());
        assert_eq!(detail.as_widget().size_hint().height, Length::Fixed(16.0));

        let account = SummaryAccount {
            key: "offline-2".to_owned(),
            name: "Second".to_owned(),
            kind: AccountKind::Offline,
            auth_server: String::new(),
            avatar: None,
        };
        let row = SummaryAccountRow::new(account.clone()).kind_text("Offline");
        let _: Element<'_, Message, Theme> = row.view(Tokens::default());
    }

    #[test]
    fn the_two_sentences() {
        assert_eq!(summary_text::kind(AccountKind::Microsoft, ""), "Microsoft");
        assert_eq!(
            summary_text::kind(AccountKind::Yggdrasil, "example.org"),
            "example.org"
        );
        assert_eq!(summary_text::kind(AccountKind::Yggdrasil, ""), "Yggdrasil");
        assert_eq!(summary_text::kind(AccountKind::Offline, ""), "Offline");
        assert_eq!(
            summary_text::refreshed(RefreshKind::YearMonthDay, 2026, 5, 20),
            "Refreshed 5/20/2026"
        );
        assert_eq!(
            summary_text::refreshed(RefreshKind::Never, 0, 0, 0),
            "Never refreshed"
        );
    }
}
