// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-account-add-microsoft.slint`: "Sign in with Microsoft",
//! the add-account step's first screen, in its four states — the browser flow, the
//! device code, the wait and the error.
//!
//! The two paragraphs that carry a link are `StyledText` in the `.slint`, the only
//! element that can hold a link inside a wrapping paragraph. iced's `rich_text`
//! is the same thing: spans, a link per span, and `on_link_click`, which underlines
//! the link while the pointer is on it. The link colour is `Theme.blue` on the
//! span, which is what the `.slint`'s `link-color` is.
//!
//! Three things do not survive, and what stands in for them:
//!
//! * `letter-spacing: 4px` on the device code. iced's `Text` has no letter
//!   spacing, so the code is drawn with the spacing the font gives it.
//! * The code box's `width: zero-glyph.preferred-width * 20`: the `.slint` measures
//!   a "0" to give the box a fixed twenty-character width and centres the code in
//!   it. Nothing can measure text while a `view` is being built, so the box fits
//!   the code it holds.
//! * The "Copied!" hints. The `.slint` flips one on a click and clears it when the
//!   pointer leaves the box; iced gives the hover to the widget and not to the
//!   screen, so the click sets the flag and the leaving does not clear it. The
//!   adapter is where the clear belongs: it sees the pointer leave as the next
//!   event elsewhere.
//!
//! The five properties that stage the swap — `shown`, `leaving`, `arrive-phase`,
//! `direction` and the two `Timer`s — are [`StepSwap`], which the screen owns;
//! [`SetupAccountAddMicrosoft::swap`] is what it hands in, and
//! [`direction_for`] is the rule the `.slint` states for later states sliding in
//! from the right and the first one sliding back from the left.
//!
//! Two of the `.slint`'s jobs are the adapter's, not a view's: it binds a loopback
//! listener while the browser flow is on show (`prepare-auth-code-flow`, released
//! again when the view leaves), and the device code counts down a second at a time.
//! Both key on the mounted view, which [`StepSwap::shown`] reports.

use crate::iced_frontend::i18n::tr;

use iced::advanced::text::Wrapping;
use iced::widget::{Space, column, container, rich_text, row, span, text};
use iced::{Color, Element, Length, Padding, alignment};

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::slide_transition::{Direction, Phase};
use crate::iced_frontend::graphics::components::{Button, Loading, SlideTransition, TooltipArea};

use super::pointer_fill::{Durations, PointerFill};
use super::step_swap::StepSwap;

/// The paragraphs' `default-font-size` and the wait screen's label.
const PARAGRAPH_SIZE: f32 = 14.0;
/// `default-text-color.transparentize(0.1)`.
const PARAGRAPH_ALPHA: f32 = 0.9;

/// `link-margin`: the gap under the paragraph, above its box — wider than the
/// dialog copy's 8px, because the step has no panel padding around it.
const LINK_MARGIN: f32 = 36.0;

/// The device-code box: 48px tall, a 1px `controllers-border` hairline, the
/// `controllers-border-radius` corner, and a 20px bold code.
const CODE_BOX_HEIGHT: f32 = 48.0;
const CODE_SIZE: f32 = 20.0;
const CODE_WEIGHT: iced::font::Weight = iced::font::Weight::Bold;
/// `font-size: Theme.font-size-base` of the invisible "0" glyph.
const CODE_BORDER_WIDTH: f32 = 1.0;

/// The wait screen's box, spinner and label.
const PROCESSING_HEIGHT: f32 = 120.0;
const LOADING_SIZE: f32 = 40.0;
const LOADING_STROKE: f32 = 5.0;
const LOADING_GAP: f32 = 12.0;
const PROGRESS_SPACING: f32 = 8.0;

/// The login link's row: its label, the box it sits in, and its inset.
const LINK_LABEL_SIZE: f32 = 14.0;
const LINK_BOX_HEIGHT: f32 = 30.0;
const LINK_BOX_INSET: f32 = 8.0;
const LINK_TEXT_SIZE: f32 = 12.5;

/// `animate background { duration: 100ms }`.
const DURATION: std::time::Duration = std::time::Duration::from_millis(100);

/// A link in one of the two paragraphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// `conic:open-verification`: opens the verification page.
    OpenVerification,
    /// `conic:use-auth-code`: back to the browser flow.
    UseAuthCode,
    /// `conic:copy-link`: copies the login URL.
    Copy,
    /// `conic:device-code`: the device-code flow instead.
    UseDeviceCode,
}

/// This screen's messages: what the `.slint` asks `AccountAddState` to do.
#[derive(Debug, Clone)]
pub enum Message {
    /// A link of one of the two paragraphs was clicked.
    Link(Link),
    /// `copy-text`: the device code was clicked.
    CopyCode,
    /// The `Log in` button: open the URL Rust put in `auth-code-login-url`.
    OpenLoginUrl,
    /// The device code lost a second.
    Countdown,
}

/// The direction the `.slint` derives for a swap to `view`: the later states
/// slide in from the right, and the first one slides back from the left.
pub fn direction_for(view: &str) -> Direction {
    match view {
        "processing" | "error" | "device-code" => Direction::Left,
        _ => Direction::Right,
    }
}

/// The progress step's label.
fn progress_text(job: &str) -> &'static str {
    match job {
        "prepare" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Preparing to log in"),
        ),
        "request-device-code" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Requesting a device code"),
        ),
        "redeem-access-token" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Getting the access token"),
        ),
        "xbox-authenticate" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Signing in to Xbox"),
        ),
        "xsts-authenticate" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Verifying XSTS"),
        ),
        "minecraft-authenticate" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Getting the Minecraft access token"),
        ),
        "get-profile" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Getting the game profile"),
        ),
        "save-account" => tr(
            "AccountAddMicrosoft",
            tr("AccountAddMicrosoft", "Saving the account"),
        ),
        _ => "",
    }
}

/// The countdown under the device code: `"{} sec"`, or `"{} min {} sec"` past a
/// minute.
fn countdown_text(seconds: i32) -> String {
    if seconds < 60 {
        tr("AccountAddMicrosoft", "{} sec").replace("{}", &seconds.to_string())
    } else {
        crate::iced_frontend::i18n::tr_args(
            "AccountAddMicrosoft",
            "{} min {} sec",
            &[&(seconds / 60), &(seconds % 60)],
        )
    }
}

/// "Sign in with Microsoft".
pub struct SetupAccountAddMicrosoft<'a> {
    view: &'a str,
    progress: &'a str,
    error: &'a str,
    user_code: &'a str,
    verification_uri: &'a str,
    expires_in: i32,
    copied: bool,
    copied_code: bool,
    auth_code_login_url: &'a str,
    swap: Option<&'a StepSwap>,
}

impl<'a> SetupAccountAddMicrosoft<'a> {
    pub fn new(view: &'a str) -> Self {
        Self {
            view,
            progress: "",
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

    /// `ms-view`: `"auth-code"`, `"processing"`, `"device-code"` or `"error"`.
    pub fn view_name(mut self, view: &'a str) -> Self {
        self.view = view;
        self
    }

    /// `ms-progress`: the running login step, named after its `LoginEvent`.
    pub fn progress(mut self, progress: &'a str) -> Self {
        self.progress = progress;
        self
    }

    /// `ms-error`.
    pub fn error(mut self, error: &'a str) -> Self {
        self.error = error;
        self
    }

    /// `ms-user-code`.
    pub fn user_code(mut self, user_code: &'a str) -> Self {
        self.user_code = user_code;
        self
    }

    /// `ms-verification-uri`.
    pub fn verification_uri(mut self, verification_uri: &'a str) -> Self {
        self.verification_uri = verification_uri;
        self
    }

    /// `ms-expires-in`: the seconds left on the device code.
    pub fn expires_in(mut self, expires_in: i32) -> Self {
        self.expires_in = expires_in;
        self
    }

    /// `ms-copied`: the login link's hint.
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// `ms-copied-code`: the device code's hint.
    pub fn copied_code(mut self, copied_code: bool) -> Self {
        self.copied_code = copied_code;
        self
    }

    /// `auth-code-login-url`: the URL Rust filled in when it bound the loopback
    /// listener.
    pub fn auth_code_login_url(mut self, url: &'a str) -> Self {
        self.auth_code_login_url = url;
        self
    }

    /// The mounted view and the half of the slide it plays.
    pub fn swap(mut self, swap: &'a StepSwap) -> Self {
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
            "error" => text(format!("Login failed: {}", self.error))
                .size(PARAGRAPH_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
                .wrapping(Wrapping::Word)
                .width(Length::Fill)
                .into(),
            "processing" => self.processing(tokens),
            "device-code" => self.device_code(tokens),
            _ => self.auth_code(tokens),
        };

        SlideTransition::new(body)
            .phase(phase)
            .direction(direction)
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
            span(tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", "Open a web page on any device — "),
            )),
            span(self.verification_uri)
                .color(tokens.blue)
                .link(Link::OpenVerification),
            span(format!(
                ", enter the device code below and sign in. It expires in {}. ",
                countdown_text(self.expires_in)
            )),
            span(tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", "Click here"),
            ))
            .color(tokens.blue)
            .link(Link::UseAuthCode),
            span(tr(
                "AccountAddMicrosoft",
                tr(
                    "AccountAddMicrosoft",
                    " to sign in with your browser instead.",
                ),
            )),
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
            tr("AccountAddMicrosoft", "Copied!")
        } else {
            tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", "Click to copy"),
            )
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
            span(tr(
                "AccountAddMicrosoft",
                "Clicking \"Log in\" opens your browser to sign in. You can also ",
            )),
            span(tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", "click to copy the link below"),
            ))
            .color(tokens.blue)
            .link(Link::Copy),
            span(tr(
                "AccountAddMicrosoft",
                tr(
                    "AccountAddMicrosoft",
                    ". To finish signing in on another device, ",
                ),
            )),
            span(tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", "use a device code"),
            ))
            .color(tokens.blue)
            .link(Link::UseDeviceCode),
            span(tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", " instead."),
            )),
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
            tr("AccountAddMicrosoft", "Copied!")
        } else {
            tr(
                "AccountAddMicrosoft",
                tr("AccountAddMicrosoft", "Click to copy"),
            )
        };

        column![
            paragraph,
            row![
                text(tr(
                    "AccountAddMicrosoft",
                    tr("AccountAddMicrosoft", "Login link:")
                ))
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
                    tr("AccountAddMicrosoft", tr("AccountAddMicrosoft", "Log in"))
                )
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
