// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! "Sign in with Microsoft", the add-account overlay's Microsoft screen.
//!
//! Selecting the account type opens the browser immediately; this screen waits
//! with a spinner and offers the device-code flow as the alternative. The
//! device-code, processing and error states follow the same out-in beat.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, container, rich_text, row, span, text};
use iced::{Border, Color, Element, Font, Length, Padding, alignment, font};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::slide_transition::{Direction, Phase, SlideTransition};
use crate::graphics::widgets::controls::loading::Loading;
use crate::graphics::widgets::controls::tooltip::TooltipArea;
use crate::overlays::account_add::action_button::{Action, action_button};
use crate::overlays::pressable_fill::PressableFill;

/// The paragraphs' `default-font-size` and the wait screen's label.
const PARAGRAPH_SIZE: f32 = 13.5;
/// `default-text-color.transparentize(0.1)`.
const PARAGRAPH_ALPHA: f32 = 0.9;
/// `link-margin`: the gap under a paragraph, above its box.
const LINK_MARGIN: f32 = 10.0;
/// `padding-top: max(root.link-margin, 16px)`, which is the 16px.
const BUTTON_TOP: f32 = 12.0;
/// The device-code box: 56px tall, a hairline, the corner radius, and a bold code.
const CODE_BOX_HEIGHT: f32 = 56.0;
const CODE_SIZE: f32 = 22.0;
const CODE_RADIUS: f32 = 10.0;
const CODE_WEIGHT: font::Weight = font::Weight::Bold;
const BORDER_WIDTH: f32 = 1.0;
/// The wait screen's box, spinner and label.
const PROCESSING_HEIGHT: f32 = 132.0;
const LOADING_SIZE: f32 = 42.0;
const LOADING_STROKE: f32 = 5.0;
const LOADING_GAP: f32 = 12.0;
const PROGRESS_SPACING: f32 = 10.0;
/// `animate background { duration: 100ms }`.
const FADE: std::time::Duration = std::time::Duration::from_millis(100);

/// A link in the device-code paragraph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// `conic:open-verification`: opens the verification page.
    OpenVerification,
    /// `conic:use-auth-code`: back to the browser flow.
    UseAuthCode,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// A link of the device-code paragraph was clicked.
    Link(Link),
    /// `copy-text`: the device code was clicked, so the code is on the clipboard.
    CopyCode,
    /// The waiting screen's device-code button.
    UseDeviceCode,
}

/// The direction the `.slint` derives for a swap to `view`: the later states
/// slide in from the left, and the first one slides back from the right.
pub fn direction_for(view: &str) -> Direction {
    match view {
        "processing" | "error" | "device-code" => Direction::Left,
        _ => Direction::Right,
    }
}

/// The progress step's label, named after its `LoginEvent`.
fn progress_text(job: &str) -> &'static str {
    match job {
        "prepare" => crate::i18n::account::account_add_microsoft::preparing_to_log_in(),
        "request-device-code" => {
            crate::i18n::account::account_add_microsoft::requesting_a_device_code()
        }
        "redeem-access-token" => {
            crate::i18n::account::account_add_microsoft::getting_the_access_token()
        }
        "xbox-authenticate" => crate::i18n::account::account_add_microsoft::signing_in_to_xbox(),
        "xsts-authenticate" => crate::i18n::account::account_add_microsoft::verifying_xsts(),
        "minecraft-authenticate" => {
            crate::i18n::account::account_add_microsoft::getting_the_minecraft_access_token()
        }
        "get-profile" => crate::i18n::account::account_add_microsoft::getting_the_game_profile(),
        "save-account" => crate::i18n::account::account_add_microsoft::saving_the_account(),
        _ => "",
    }
}

/// The countdown under the device code: `"{} sec"`, or `"{} min {} sec"` past a
/// minute.
fn countdown_text(seconds: i32) -> String {
    if seconds < 60 {
        crate::i18n::account::account_add_microsoft::seconds().replace("{}", &seconds.to_string())
    } else {
        crate::i18n::fill(
            crate::i18n::account::account_add_microsoft::minutes_seconds(),
            &[&(seconds / 60), &(seconds % 60)],
        )
    }
}

/// "Sign in with Microsoft".
pub struct AccountAddMicrosoft<'a> {
    shown: &'a str,
    phase: Phase,
    direction: Direction,
    progress: &'a str,
    error: &'a str,
    user_code: &'a str,
    verification_uri: &'a str,
    expires_in: i32,
    copied_code: bool,
}

impl<'a> AccountAddMicrosoft<'a> {
    /// The component's defaults: the browser wait at rest, nothing fetched yet.
    pub fn new() -> Self {
        Self {
            shown: "waiting",
            phase: Phase::Shown,
            direction: Direction::Right,
            progress: "",
            error: "",
            user_code: "",
            verification_uri: "",
            expires_in: 0,
            copied_code: false,
        }
    }

    /// The mounted screen — `ms-view` through the swap — rather than the one the
    /// state asks for.
    pub fn shown(mut self, shown: &'a str) -> Self {
        self.shown = shown;
        self
    }

    /// `phase: leaving ? "leave" : arrive-phase`.
    pub fn phase(mut self, phase: Phase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`, fixed when the swap starts.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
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

    /// `ms-copied-code`: the device code's hint.
    pub fn copied_code(mut self, copied_code: bool) -> Self {
        self.copied_code = copied_code;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let body: Element<'a, Message> = match self.shown {
            "error" => self.error_view(tokens),
            "processing" => self.processing(tokens),
            "device-code" => self.device_code(tokens),
            _ => self.waiting(tokens),
        };

        let key = match self.shown {
            "auth-code" | "waiting" => 10,
            "processing" => 11,
            "device-code" => 12,
            "error" => 13,
            _ => 0,
        };

        SlideTransition::new(body)
            .phase(self.phase)
            .direction(self.direction)
            .key(key)
            .into()
    }

    fn error_view(&self, tokens: Tokens) -> Element<'a, Message> {
        container(
            text(
                crate::i18n::account::account_add_microsoft::login_failed()
                    .replace("{}", self.error),
            )
            .size(PARAGRAPH_SIZE)
            .font(tokens.body_font())
            .color(tokens.red)
            .wrapping(Wrapping::Word)
            .line_height(LineHeight::Relative(1.35))
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding(Padding::from(16))
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(fade(tokens.red, 0.08))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
    }

    fn waiting(&self, tokens: Tokens) -> Element<'a, Message> {
        let spinner = row![
            Loading::new(tokens)
                .size(LOADING_SIZE)
                .stroke_width(LOADING_STROKE)
                .gap(LOADING_GAP)
        ]
        .align_y(alignment::Vertical::Center)
        .padding(Padding::new(8.0));

        column![
            container(
                column![
                    container(spinner).center_x(Length::Fill),
                    text(crate::i18n::account::account_add_microsoft::complete_sign_in_in_the_opened_browser_window())
                        .size(PARAGRAPH_SIZE)
                        .font(tokens.body_font())
                        .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
                        .width(Length::Fill)
                        .align_x(alignment::Horizontal::Center)
                        .wrapping(Wrapping::Word)
                        .line_height(LineHeight::Relative(1.35)),
                ]
                .spacing(PROGRESS_SPACING)
                .align_x(alignment::Horizontal::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fixed(PROCESSING_HEIGHT))
            .padding(Padding::from(18))
            .align_y(alignment::Vertical::Center)
            .style(move |_| status_card(tokens)),
            column![action_button(
                tokens,
                crate::i18n::account::account_add_microsoft::sign_in_with_a_device_code(),
                Action::Secondary,
                None,
                true,
                Message::UseDeviceCode,
            )]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }

    fn processing(&self, tokens: Tokens) -> Element<'a, Message> {
        // An 8px padding around the arc; a single child gets no `spacing`.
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
                    .wrapping(Wrapping::Word)
                    .line_height(LineHeight::Relative(1.35)),
            ]
            .spacing(PROGRESS_SPACING)
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PROCESSING_HEIGHT))
        .padding(Padding::from(18))
        .align_y(alignment::Vertical::Center)
        .style(move |_| status_card(tokens))
        .into()
    }

    fn device_code(&self, tokens: Tokens) -> Element<'a, Message> {
        let paragraph = rich_text(vec![
            span(crate::i18n::account::account_add_microsoft::open_a_web_page_on_any_device()),
            span(self.verification_uri)
                .color(tokens.blue)
                .link(Link::OpenVerification),
            span(format!(
                "{} ",
                crate::i18n::fill(
                    crate::i18n::account::account_add_microsoft::enter_the_device_code_below_and_sign_in_it_expires_in(),
                    &[&countdown_text(self.expires_in)],
                )
            )),
            span(crate::i18n::account::account_add_microsoft::click_here())
                .color(tokens.blue)
                .link(Link::UseAuthCode),
            span(
                crate::i18n::account::account_add_microsoft::to_sign_in_with_your_browser_instead(),
            ),
        ])
        .size(PARAGRAPH_SIZE)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
        .wrapping(Wrapping::Word)
        .width(Length::Fill)
        .on_link_click(Message::Link);

        // `font-weight: 700`, since the code is meant to be read and retyped.
        let code = text(self.user_code)
            .size(CODE_SIZE)
            .font(Font {
                weight: CODE_WEIGHT,
                ..tokens.body_font()
            })
            .color(fade(tokens.default_text_color, 0.95))
            .align_x(alignment::Horizontal::Center);

        let code_box = PressableFill::new(code)
            .rest(fade(tokens.surface_0, 0.42))
            .hover(fade(tokens.surface_1, 0.72))
            .press(fade(tokens.surface_2, 0.82))
            .border(Border {
                color: tokens.controllers_border,
                width: BORDER_WIDTH,
                radius: CODE_RADIUS.into(),
            })
            .size(Length::Fill, CODE_BOX_HEIGHT)
            .padding(Padding::ZERO)
            .duration(FADE)
            .on_press(Message::CopyCode);

        column![
            paragraph,
            Space::new().height(Length::Fixed(LINK_MARGIN)),
            container(
                row![self.code_hint(tokens, self.copied_code, code_box)]
                    .width(Length::Fill)
                    .height(Length::Fixed(CODE_BOX_HEIGHT))
            ),
        ]
        .width(Length::Fill)
        .into()
    }

    /// A box with its `TooltipArea`: "Copied!" once the click has copied, "Click
    /// to copy" until then.
    fn code_hint<'b>(
        &self,
        tokens: Tokens,
        copied: bool,
        boxed: PressableFill<'b, Message>,
    ) -> Element<'b, Message> {
        TooltipArea::new(
            tokens,
            if copied {
                crate::i18n::account::account_add_microsoft::copied()
            } else {
                crate::i18n::account::account_add_microsoft::click_to_copy()
            },
        )
        .wrap(true)
        .show_on_press(false)
        .view(boxed)
    }
}

impl Default for AccountAddMicrosoft<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn status_card(tokens: Tokens) -> container::Style {
    container::Style {
        background: Some(iced::Background::Color(fade(tokens.surface_0, 0.28))),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 10.0.into(),
        },
        ..container::Style::default()
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::{countdown_text, direction_for};
    use crate::graphics::widgets::containers::slide_transition::Direction;

    /// Slint's `/` on integers is floating-point, so the minutes are floored
    /// rather than truncated differently from the remainder.
    #[test]
    fn the_countdown_reads_in_seconds_below_a_minute_and_in_both_above() {
        assert_eq!(countdown_text(0), "0 sec");
        assert_eq!(countdown_text(59), "59 sec");
        assert_eq!(countdown_text(60), "1 min 0 sec");
        assert_eq!(countdown_text(125), "2 min 5 sec");
    }

    /// The later states slide in from the left; the browser wait slides back
    /// from the right.
    #[test]
    fn the_later_states_come_from_the_left() {
        assert_eq!(direction_for("error"), Direction::Left);
        assert_eq!(direction_for("processing"), Direction::Left);
        assert_eq!(direction_for("device-code"), Direction::Left);
        assert_eq!(direction_for("waiting"), Direction::Right);
    }
}
