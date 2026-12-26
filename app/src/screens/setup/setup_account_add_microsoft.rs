// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! "Sign in with Microsoft", the add-account step's first screen, in its browser,
//! device-code, processing and error states.
//!
//! The swap state is [`StepSwap`], owned by the screen; [`direction_for`] decides
//! which way later states slide in. iced's text has no letter spacing and a `view`
//! cannot measure text, so the device code keeps the font's spacing and its box
//! fits the code.

use iced::advanced::text::Wrapping;
use iced::widget::{Space, column, container, rich_text, row, span, text};
use iced::{Color, Element, Length, Padding, alignment};

use crate::graphics::Tokens;
use crate::graphics::widgets::containers::slide_transition::{Direction, Phase};
use crate::graphics::widgets::{Button, Loading, SlideTransition, TooltipArea};
use crate::overlays::account_add::{LoginProgress, MicrosoftView};

use super::pointer_fill::{Durations, PointerFill};
use super::step_swap::StepSwap;

const PARAGRAPH_SIZE: f32 = 14.0;
const PARAGRAPH_ALPHA: f32 = 0.9;
const LINK_MARGIN: f32 = 36.0;
const CODE_BOX_HEIGHT: f32 = 48.0;
const CODE_SIZE: f32 = 20.0;
const CODE_WEIGHT: iced::font::Weight = iced::font::Weight::Bold;
const CODE_BORDER_WIDTH: f32 = 1.0;
const PROCESSING_HEIGHT: f32 = 120.0;
const LOADING_SIZE: f32 = 40.0;
const LOADING_STROKE: f32 = 5.0;
const LOADING_GAP: f32 = 12.0;
const PROGRESS_SPACING: f32 = 8.0;
const LINK_LABEL_SIZE: f32 = 14.0;
const LINK_BOX_HEIGHT: f32 = 30.0;
const LINK_BOX_INSET: f32 = 8.0;
const LINK_TEXT_SIZE: f32 = 12.5;
const DURATION: std::time::Duration = std::time::Duration::from_millis(100);

/// A link in one of the two paragraphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// Opens the verification page.
    OpenVerification,
    /// Back to the browser flow.
    UseAuthCode,
    /// Copies the login URL.
    Copy,
    /// The device-code flow instead.
    UseDeviceCode,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// A link of one of the two paragraphs was clicked.
    Link(Link),
    /// The device code was clicked.
    CopyCode,
    /// The `Log in` button: open the login URL.
    OpenLoginUrl,
    /// The device code lost a second.
    Countdown,
}

/// The direction a swap to `view` slides in from: later states enter from the
/// left, the browser screen from the right.
pub fn direction_for(view: MicrosoftView) -> Direction {
    match view {
        MicrosoftView::Processing | MicrosoftView::Error | MicrosoftView::DeviceCode => {
            Direction::Left
        }
        MicrosoftView::AuthCode | MicrosoftView::Waiting => Direction::Right,
    }
}

fn progress_text(progress: Option<LoginProgress>) -> &'static str {
    match progress {
        Some(LoginProgress::Prepare) => {
            crate::localization::account::account_add_microsoft::preparing_to_log_in()
        }
        Some(LoginProgress::RequestDeviceCode) => {
            crate::localization::account::account_add_microsoft::requesting_a_device_code()
        }
        Some(LoginProgress::RedeemAccessToken) => {
            crate::localization::account::account_add_microsoft::getting_the_access_token()
        }
        Some(LoginProgress::XboxAuthenticate) => {
            crate::localization::account::account_add_microsoft::signing_in_to_xbox()
        }
        Some(LoginProgress::XstsAuthenticate) => {
            crate::localization::account::account_add_microsoft::verifying_xsts()
        }
        Some(LoginProgress::MinecraftAuthenticate) => {
            crate::localization::account::account_add_microsoft::getting_the_minecraft_access_token(
            )
        }
        Some(LoginProgress::GetProfile) => {
            crate::localization::account::account_add_microsoft::getting_the_game_profile()
        }
        Some(LoginProgress::SaveAccount) => {
            crate::localization::account::account_add_microsoft::saving_the_account()
        }
        None => "",
    }
}

/// The countdown under the device code, in seconds under a minute and minutes
/// plus seconds above.
fn countdown_text(seconds: i32) -> String {
    if seconds < 60 {
        crate::localization::account::account_add_microsoft::seconds()
            .replace("{}", &seconds.to_string())
    } else {
        crate::localization::fill(
            crate::localization::account::account_add_microsoft::minutes_seconds(),
            &[&(seconds / 60), &(seconds % 60)],
        )
    }
}

/// "Sign in with Microsoft".
pub struct SetupAccountAddMicrosoft<'a> {
    view: MicrosoftView,
    progress: Option<LoginProgress>,
    error: &'a str,
    user_code: &'a str,
    verification_uri: &'a str,
    expires_in: i32,
    copied: bool,
    copied_code: bool,
    auth_code_login_url: &'a str,
    swap: Option<&'a StepSwap<MicrosoftView>>,
}

impl<'a> SetupAccountAddMicrosoft<'a> {
    pub fn new(view: MicrosoftView) -> Self {
        Self {
            view,
            progress: None,
            error: "",
            user_code: "",
            verification_uri: "",
            expires_in: 0,
            copied: false,
            copied_code: false,
            auth_code_login_url: "",
            swap: None,
        }
    }

    /// Which screen is shown.
    pub fn view_state(mut self, view: MicrosoftView) -> Self {
        self.view = view;
        self
    }

    /// The running login step.
    pub fn progress(mut self, progress: Option<LoginProgress>) -> Self {
        self.progress = progress;
        self
    }

    pub fn error(mut self, error: &'a str) -> Self {
        self.error = error;
        self
    }

    pub fn user_code(mut self, user_code: &'a str) -> Self {
        self.user_code = user_code;
        self
    }

    pub fn verification_uri(mut self, verification_uri: &'a str) -> Self {
        self.verification_uri = verification_uri;
        self
    }

    /// The seconds left on the device code.
    pub fn expires_in(mut self, expires_in: i32) -> Self {
        self.expires_in = expires_in;
        self
    }

    /// The login link's copy hint.
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// The device code's copy hint.
    pub fn copied_code(mut self, copied_code: bool) -> Self {
        self.copied_code = copied_code;
        self
    }

    /// The login URL filled in when the loopback listener was bound.
    pub fn auth_code_login_url(mut self, url: &'a str) -> Self {
        self.auth_code_login_url = url;
        self
    }

    /// The mounted view and the half of the slide it plays.
    pub fn swap(mut self, swap: &'a StepSwap<MicrosoftView>) -> Self {
        self.swap = Some(swap);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        // No swap state means the caller draws the requested view at rest, which
        // is what the screen does before the first change.
        let resting = self.swap.is_none().then(|| StepSwap::new(self.view));
        let swap = self.swap.or(resting.as_ref());

        let (shown, phase, direction) = match swap {
            Some(swap) => (swap.shown(), swap.phase(), swap.direction()),
            None => (self.view, Phase::Shown, Direction::Left),
        };

        let body: Element<'a, Message> = match shown {
            MicrosoftView::Error => text(
                crate::localization::account::account_add_microsoft::login_failed()
                    .replace("{}", self.error),
            )
            .size(PARAGRAPH_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
            .wrapping(Wrapping::Word)
            .width(Length::Fill)
            .into(),
            MicrosoftView::Processing => self.processing(tokens),
            MicrosoftView::DeviceCode => self.device_code(tokens),
            MicrosoftView::AuthCode | MicrosoftView::Waiting => self.auth_code(tokens),
        };

        let key = match shown {
            MicrosoftView::AuthCode | MicrosoftView::Waiting => 10,
            MicrosoftView::Processing => 11,
            MicrosoftView::DeviceCode => 12,
            MicrosoftView::Error => 13,
        };

        SlideTransition::new(body)
            .phase(phase)
            .direction(direction)
            .key(key)
            .into()
    }

    fn processing(&self, tokens: Tokens) -> Element<'a, Message> {
        let spinner = row![
            Loading::new(tokens)
                .size(LOADING_SIZE)
                .stroke_width(LOADING_STROKE)
                .gap(LOADING_GAP)
        ]
        .align_y(alignment::Vertical::Center)
        .padding(Padding::new(8.0));

        container(
            column![
                container(spinner).center_x(Length::Fill),
                text(progress_text(self.progress))
                    .size(PARAGRAPH_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center)
                    .wrapping(Wrapping::Word),
            ]
            .spacing(PROGRESS_SPACING)
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PROCESSING_HEIGHT))
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn device_code(&self, tokens: Tokens) -> Element<'a, Message> {
        let paragraph = rich_text(vec![
            span(crate::localization::account::account_add_microsoft::open_a_web_page_on_any_device()),
            span(self.verification_uri)
                .color(tokens.blue)
                .link(Link::OpenVerification),
            span(format!(
                ", enter the device code below and sign in. It expires in {}. ",
                countdown_text(self.expires_in)
            )),
            span(crate::localization::account::account_add_microsoft::click_here())
                .color(tokens.blue)
                .link(Link::UseAuthCode),
            span(
                crate::localization::account::account_add_microsoft::to_sign_in_with_your_browser_instead(),
            ),
        ])
        .size(PARAGRAPH_SIZE)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
        .wrapping(Wrapping::Word)
        .width(Length::Fill)
        .on_link_click(Message::Link);

        let code = text(self.user_code)
            .size(CODE_SIZE)
            .font(iced::Font {
                weight: CODE_WEIGHT,
                ..tokens.body_font()
            })
            .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
            .align_x(alignment::Horizontal::Center);

        let box_fill = PointerFill::new(code)
            .rest(Color::TRANSPARENT)
            .hover(tokens.surface_0)
            .press(tokens.surface_1)
            .border(iced::Border {
                color: tokens.controllers_border,
                width: CODE_BORDER_WIDTH,
                radius: tokens.controllers_border_radius.into(),
            })
            .size(Length::Shrink, CODE_BOX_HEIGHT)
            .padding(Padding::ZERO.horizontal(16.0))
            .durations(Durations::uniform(DURATION))
            .on_press(Message::CopyCode);

        let hint = if self.copied_code {
            crate::localization::account::account_add_microsoft::copied()
        } else {
            crate::localization::account::account_add_microsoft::click_to_copy()
        };

        let box_with_tooltip = TooltipArea::new(tokens, hint)
            .wrap(true)
            .show_on_press(false)
            .view(box_fill);

        column![
            paragraph,
            Space::new().height(Length::Fixed(LINK_MARGIN)),
            container(
                row![box_with_tooltip]
                    .width(Length::Fill)
                    .height(Length::Fixed(CODE_BOX_HEIGHT))
            ),
            Space::new().height(Length::Fixed(LINK_MARGIN)),
        ]
        .width(Length::Fill)
        .into()
    }

    fn auth_code(&self, tokens: Tokens) -> Element<'a, Message> {
        let paragraph = rich_text(vec![
            span(crate::localization::account::account_add_microsoft::clicking_log_in_opens_your_browser_to_sign_in_you_can_also()),
            span(crate::localization::account::account_add_microsoft::click_to_copy_the_link_below())
            .color(tokens.blue)
            .link(Link::Copy),
            span(crate::localization::account::account_add_microsoft::to_finish_signing_in_on_another_device()),
            span(crate::localization::account::account_add_microsoft::use_a_device_code())
            .color(tokens.blue)
            .link(Link::UseDeviceCode),
            span(crate::localization::account::account_add_microsoft::instead()),
        ])
        .size(PARAGRAPH_SIZE)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
        .wrapping(Wrapping::Word)
        .width(Length::Fill)
        .on_link_click(Message::Link);

        let url = text(self.auth_code_login_url)
            .size(LINK_TEXT_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
            .wrapping(Wrapping::None)
            .width(Length::Fill);

        let link_box = PointerFill::new(
            container(url)
                .padding(Padding::ZERO.horizontal(LINK_BOX_INSET))
                .width(Length::Fill),
        )
        .rest(tokens.controllers_background)
        .hover(tokens.controllers_background_hover)
        .press(tokens.controllers_background_focus)
        .border(iced::Border {
            color: tokens.controllers_border,
            width: CODE_BORDER_WIDTH,
            radius: tokens.controllers_border_radius.into(),
        })
        .size(Length::Fill, LINK_BOX_HEIGHT)
        .durations(Durations::uniform(DURATION))
        .on_press(Message::Link(Link::Copy));

        let hint = if self.copied {
            crate::localization::account::account_add_microsoft::copied()
        } else {
            crate::localization::account::account_add_microsoft::click_to_copy()
        };

        column![
            paragraph,
            row![
                text(crate::localization::account::account_add_microsoft::login_link())
                    .size(LINK_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA)),
                Space::new().width(Length::Fixed(8.0)),
                TooltipArea::new(tokens, hint)
                    .wrap(true)
                    .show_on_press(false)
                    .view(link_box),
            ]
            .padding(Padding {
                top: LINK_MARGIN,
                ..Padding::ZERO
            })
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                Button::new(
                    tokens,
                    crate::localization::account::account_add_microsoft::log_in()
                )
                .fill_width()
                .background(tokens.blue)
                .text_color(tokens.text_inverse)
                .on_press(Message::OpenLoginUrl)
            ]
            .padding(Padding {
                top: LINK_MARGIN,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
