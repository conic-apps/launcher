// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The panel the title bar's account chip opens
//! — the current account, the other stored ones and the way into the add-account
//! dialog.
//!
//! `AccountSummaryState` is not a type of its own: every field of it is a property
//! here, and its callbacks are [`Message`]'s variants.
//!
//! What iced cannot express here, and what stands in for it:
//!
//! * The phase machine (`closed`/`starting`/`shown`/`leaving`) with its two
//!   `Timer`s, and the panel's 190ms grow plus its 140ms collapse over
//!   `panel-height` and `panel-opacity`. A `view` owns neither timers nor
//!   animations: the caller keeps the phase, mounts the panel for as long as it
//!   should be there and says so with [`AccountSummary::visible`]. The panel
//!   appears at its resting size and full strength.
//! * `natural-height`'s `min(content, window - top - gap - 12)`: a `view` cannot
//!   measure its content, so the panel is capped at that height and shrink-wraps
//!   whatever it is given; the scroll area clips the rest and the bar appears once
//!   the content outgrows the cap.
//! * `drop-shadow-blur: 12px`: iced's `Shadow` has no blur radius to give a
//!   container, so the panel is drawn without its shadow.
//! * The 120ms card fill and the 100ms row fills. The resting and hovered colours
//!   are both here; the transition between them snaps.
//! * `scroll-event => { accept }` on the scrim. A press reaches it and closes the
//!   panel; the wheel is not taken, so it still reaches the screen behind.
//! * The `accessible-label`s. A hand-written widget reports nothing unless it
//!   implements iced's accessibility; the strings a caller would hand to a screen
//!   reader are `summary_text::kind`'s and the account's own name.

use std::time::Duration;

use iced::widget::{Space, column, container, mouse_area, opaque, space, stack, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Size, Vector,
};

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Reveal;
use crate::graphics::widgets::{AccountAvatar, AppIcon, ScrollView};
use crate::overlays::pressable_fill::PressableFill;
use iced::widget::Animate;

/// `panel-width: 320px`, `panel-gap: 6px`, `panel-inset: 8px`, and the 1px border
/// the content leaves on each side.
const PANEL_WIDTH: f32 = 320.0;
const PANEL_GAP: f32 = 6.0;
const PANEL_INSET: f32 = 8.0;
const PANEL_BORDER: f32 = 1.0;
/// `+ 2px` on the natural height for the two borders, and the 12px the cap keeps
/// clear of the window's bottom edge.
const NATURAL_EXTRA: f32 = 2.0;
const BOTTOM_CLEARANCE: f32 = 12.0;
const PANEL_TINT: f32 = 0.9;
/// `drop-shadow-color: #00000040`, `drop-shadow-blur: 12px`.
const PANEL_SHADOW: Shadow = Shadow {
    color: Color::from_rgba(0.0, 0.0, 0.0, 0x40 as f32 / 255.0),
    offset: Vector::ZERO,
    blur_radius: 12.0,
};

/// The content's `padding: 10px`, its `spacing: 8px`, and the 2px between the
/// section heading and its rows.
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

/// The meta lines: 16px tall, a 13px glyph and an 11px value.
const DETAIL_HEIGHT: f32 = 16.0;
const DETAIL_SPACING: f32 = 6.0;
const DETAIL_ICON: f32 = 13.0;
const DETAIL_ICON_ALPHA: f32 = 0.45;
const DETAIL_SIZE: f32 = 11.0;
const DETAIL_ALPHA: f32 = 0.75;

/// `Other accounts` and its 10.5px line.
fn other_accounts() -> &'static str {
    crate::i18n::account::account_summary::other_accounts()
}
const SECTION_SIZE: f32 = 10.5;
const SECTION_ALPHA: f32 = 0.5;

fn add_account() -> &'static str {
    crate::i18n::account::account_summary::add_account()
}

/// The sentences the card and the rows share.
pub mod summary_text {
    use super::year_month_day;

    /// `kind(kind, server)`: a Yggdrasil account is named by its server once the
    /// API has answered, because that is what tells two of them apart.
    pub fn kind(kind: &str, server: &str) -> String {
        match kind {
            "Microsoft" => crate::i18n::account::account_summary::microsoft_account().to_owned(),
            "Yggdrasil" if !server.is_empty() => server.to_owned(),
            "Yggdrasil" => crate::i18n::account::account_summary::yggdrasil_account().to_owned(),
            _ => crate::i18n::account::account_summary::offline_account().to_owned(),
        }
    }

    /// `refreshed(kind, year, month, day)`: the last token refresh.
    pub fn refreshed(kind: &str, year: i32, month: i32, day: i32) -> String {
        if kind == "year-month-day" {
            crate::i18n::account::account_summary::refreshed()
                .replace("{}", &year_month_day(month, day, year))
        } else {
            crate::i18n::account::account_summary::never_refreshed().to_owned()
        }
    }
}

/// One stored account that is not the current one.
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryAccount {
    /// Stable account key (`microsoft-<uuid>` etc.); what a row reports back.
    pub key: String,
    pub name: String,
    /// `"Microsoft"` | `"Offline"` | `"Yggdrasil"`.
    pub kind: String,
    /// The Yggdrasil server's own name once its API has answered.
    pub auth_server: String,
    /// The head the row's avatar shows, cropped by Rust.
    pub avatar: Option<iced::widget::image::Handle>,
}

/// One meta line of the card: the glyph names the field and the value elides.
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
    kind: String,
    auth_server: String,
    uuid: String,
}

impl CurrentAccountCard {
    /// The defaults: no name, no head, an offline login.
    pub fn new() -> Self {
        Self {
            name: String::new(),
            avatar: None,
            kind: String::new(),
            auth_server: String::new(),
            uuid: String::new(),
        }
    }

    /// `AccountSummaryState.name`.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// `AccountSummaryState.avatar`.
    pub fn avatar(mut self, avatar: impl Into<Option<iced::widget::image::Handle>>) -> Self {
        self.avatar = avatar.into();
        self
    }

    /// `AccountSummaryState.kind`.
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    /// `AccountSummaryState.auth-server`.
    pub fn auth_server(mut self, auth_server: impl Into<String>) -> Self {
        self.auth_server = auth_server.into();
        self
    }

    /// `AccountSummaryState.uuid`.
    pub fn uuid(mut self, uuid: impl Into<String>) -> Self {
        self.uuid = uuid.into();
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let head = iced::widget::row![
            AccountAvatar::new(tokens)
                .size(CARD_AVATAR)
                .skin(self.avatar.clone())
                .kind(self.kind.clone())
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
                    &self.kind,
                    summary_text::kind(&self.kind, &self.auth_server),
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
    /// `kind-text`: the sentence under the name in the card, here beside it.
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

    /// `kind-text`.
    pub fn kind_text(mut self, kind_text: impl Into<String>) -> Self {
        self.kind_text = kind_text.into();
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let body = iced::widget::row![
            AccountAvatar::new(tokens)
                .size(ROW_AVATAR)
                .skin(self.account.avatar.clone())
                .kind(self.account.kind.clone())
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
                &self.account.kind,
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
    /// `top`: the height of the title bar the panel starts under.
    top: f32,
    /// `AccountSummaryState.visible`.
    visible: bool,
    /// The window the panel is capped against.
    window_size: Size,
    /// `AccountSummaryState.has-account`.
    has_account: bool,
    card: CurrentAccountCard,
    /// `AccountSummaryState.others`.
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

    /// `top`: the title bar's height.
    pub fn top(mut self, top: f32) -> Self {
        self.top = top;
        self
    }

    /// `AccountSummaryState.visible`: the panel is drawn at all.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The window's height, which the panel's cap is measured against.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// `AccountSummaryState.has-account`.
    pub fn has_account(mut self, has_account: bool) -> Self {
        self.has_account = has_account;
        self
    }

    /// The current account's card.
    pub fn card(mut self, card: CurrentAccountCard) -> Self {
        self.card = card;
        self
    }

    /// `AccountSummaryState.others`.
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
                text(other_accounts())
                    .size(Pixels(SECTION_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, SECTION_ALPHA))
                    .height(Length::Fixed(14.0)),
            ]
            .spacing(OTHER_ACCOUNTS_SPACING);

            for account in &self.others {
                rows = rows.push(
                    SummaryAccountRow::new(account.clone())
                        .kind_text(summary_text::kind(&account.kind, &account.auth_server))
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

        // `width: max(graph-scroll.width, …)`'s twin: the panel's cap is the
        // window less the bar, the gap and 12px, plus its two borders.
        let cap = (self.window_size.height - self.top - PANEL_GAP - BOTTOM_CLEARANCE).max(0.0)
            + NATURAL_EXTRA;

        // `panel-height: min(content.preferred-height, …)`: the panel grows to its
        // content and scrolls once that passes the cap, which is what a shrink-
        // wrapped scroll area inside a capped box does.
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
            kind: other.kind.to_owned(),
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
    /// `close`: the backdrop was pressed.
    Close,
    /// `details`: the card opens the account details overlay.
    Details,
    /// `select-account(key)`: an "other accounts" row made that account current.
    SelectAccount(String),
    /// `add-account`: opens the add-account dialog.
    AddAccount,
}

/// The last row: the add-account dialog, not another account.
fn add_account_row(tokens: Tokens) -> Element<'static, Message> {
    let body = iced::widget::row![
        AppIcon::new(tokens, "user-add")
            .size(ADD_ICON)
            .color(fade(tokens.default_text_color, 0.85)),
        text(add_account())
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

/// The account-kind label, colored by kind and named without the "account" suffix.
fn kind_text(tokens: Tokens, kind: &str, label: String, size: f32) -> Element<'static, Message> {
    let color = match kind {
        "Microsoft" => tokens.green,
        "Yggdrasil" => tokens.yellow,
        "Offline" => tokens.red,
        _ => tokens.overlay_0,
    };

    text(label)
        .size(Pixels(size))
        .font(tokens.body_font())
        .color(color)
        .wrapping(iced::widget::text::Wrapping::None)
        .into()
}

/// `GameTime.year-month-day(month, day, year)`.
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
    /// The account chip's menu.
    ///
    /// Its four presses are navigation between the two account panels, a change of
    /// the current account — which is the accounts binding's — and the add-account
    /// overlay.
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
            kind: "Offline".to_owned(),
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
                    .kind("Microsoft")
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
            kind: "Offline".to_owned(),
            auth_server: String::new(),
            avatar: None,
        };
        let row = SummaryAccountRow::new(account.clone()).kind_text("Offline");
        let _: Element<'_, Message, Theme> = row.view(Tokens::default());
    }

    #[test]
    fn the_two_sentences() {
        assert_eq!(summary_text::kind("Microsoft", ""), "Microsoft");
        assert_eq!(
            summary_text::kind("Yggdrasil", "example.org"),
            "example.org"
        );
        assert_eq!(summary_text::kind("Yggdrasil", ""), "Yggdrasil");
        assert_eq!(summary_text::kind("Offline", ""), "Offline");
        assert_eq!(
            summary_text::refreshed("year-month-day", 2026, 5, 20),
            "Refreshed 5/20/2026"
        );
        assert_eq!(summary_text::refreshed("never", 0, 0, 0), "Never refreshed");
    }
}
