// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/account-add-microsoft.slint`: "Sign in with
//! Microsoft", the add-account dialog's first screen, in its four states — the
//! browser flow, the device code, the wait and the error.
//!
//! The wizard's step carries the same screen:
//! `app/src/screens/setup/setup_account_add_microsoft.rs` is the other port,
//! and this one differs from it in exactly two places, both of them the panel's:
//! `link-margin` is the `.slint`'s 8px here and the wizard's 36px, because the
//! dialog already pads its body, and the button rows carry a `Cancel` beside the
//! action. The two `.slint` files are otherwise line for line the same, so the
//! wizard's copy is the one to retire when its screen can name this module.
//!
//! The two paragraphs that carry a link are `StyledText` in the `.slint`, the only
//! element that can hold a link inside a wrapping paragraph. iced's `rich_text` is
//! the same thing: spans, a link per span, and `on_link_click`, which touches the
//! link while the pointer is on it. The link colour is `Theme.blue` on the span,
//! which is what the `.slint`'s `link-color` is.
//!
//! Three things do not survive, and what stands in for them:
//!
//! * `letter-spacing: 4px` on the device code. iced's `Text` has no letter
//!   spacing, so the code is drawn with the spacing the font gives it.
//! * The code box's `width: zero-glyph.preferred-width * 20`: the `.slint` measures
//!   a "0" to give the box a fixed twenty-character width and centres the code in
//!   it. Nothing can measure text while a `view` is being built, so the box fits
//!   the code it holds, around 16px of padding a side.
//! * `spacing` on the login-link row: the `.slint` leaves its `HorizontalLayout`
//!   at the default 0, which puts the box against the label, so the 8px the
//!   button rows use separates them here.
//! * The "Copied!" hints. The `.slint` flips one on a click and clears it when the
//!   pointer leaves the box; iced gives the hover to a widget and not to the
//!   screen, so the click sets the flag and the leaving does not clear it. The
//!   caller is where the clear belongs: it sees the pointer leave as the next
//!   event elsewhere.
//!
//! The five properties and two `Timer`s that stage the swap — `shown`, `leaving`,
//! `arrive-phase`, `direction` and the rest — are the caller's: it hands in the
//! mounted view ([`AccountAddMicrosoft::shown`]), the half of the slide it plays
//! and its direction, and [`direction_for`] is the rule the `.slint` states for
//! the later states sliding in from the left and the first one from the right.
//! The wizard's `StepSwap` is already exactly that value.
//!
//! Two of the `.slint`'s jobs are the caller's too, for the same reason: it binds
//! a loopback listener while the browser flow is on show (`prepare-auth-code-flow`,
//! released again when the view leaves), and the device code counts down a second
//! at a time. Both key on the mounted view, which is the `shown` this component
//! is given.

use iced::advanced::text::Wrapping;
use iced::widget::{Space, column, container, rich_text, row, span, text};
use iced::{Border, Color, Element, Font, Length, Padding, alignment, font};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::slide_transition::{Direction, Phase, SlideTransition};
use crate::graphics::widgets::controls::button::Button;
use crate::graphics::widgets::controls::loading::Loading;
use crate::graphics::widgets::controls::tooltip::TooltipArea;
use crate::overlays::pressable_fill::PressableFill;

/// The paragraphs' `default-font-size` and the wait screen's label.
const PARAGRAPH_SIZE: f32 = 14.0;
/// `default-text-color.transparentize(0.1)`.
const PARAGRAPH_ALPHA: f32 = 0.9;
/// `link-margin`: the 8px gap under a paragraph, above its box.
const LINK_MARGIN: f32 = 8.0;
/// `padding-top: max(root.link-margin, 16px)`, which is the 16px.
const BUTTON_TOP: f32 = 16.0;
/// The gap the button rows leave between two buttons.
const BUTTON_GAP: f32 = 8.0;
/// The device-code box: 48px tall, a 1px `controllers-border` hairline, the
/// `controllers-border-radius` corner, and a 20px bold code.
const CODE_BOX_HEIGHT: f32 = 48.0;
const CODE_SIZE: f32 = 20.0;
const CODE_WEIGHT: font::Weight = font::Weight::Bold;
const BORDER_WIDTH: f32 = 1.0;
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
const FADE: std::time::Duration = std::time::Duration::from_millis(100);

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
    /// `copy-text`: the device code was clicked, so the code is on the clipboard.
    CopyCode,
    /// The `Log in` button: open the URL the caller put in `auth-code-login-url`.
    OpenLoginUrl,
    /// `cancel-microsoft-login`.
    Cancel,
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
    copied: bool,
    copied_code: bool,
    auth_code_login_url: &'a str,
}

impl<'a> AccountAddMicrosoft<'a> {
    /// The `.slint` component's defaults: the browser flow at rest, nothing
    /// typed or fetched yet.
    pub fn new() -> Self {
        Self {
            shown: "auth-code",
            phase: Phase::Shown,
            direction: Direction::Right,
            progress: "",
            error: "",
            user_code: "",
            verification_uri: "",
            expires_in: 0,
            copied: false,
            copied_code: false,
            auth_code_login_url: "",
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

    /// `auth-code-login-url`: the URL the caller filled in when it bound the
    /// loopback listener.
    pub fn auth_code_login_url(mut self, auth_code_login_url: &'a str) -> Self {
        self.auth_code_login_url = auth_code_login_url;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let body: Element<'a, Message> = match self.shown {
            "error" => text(
                crate::i18n::account::account_add_microsoft::login_failed()
                    .replace("{}", self.error),
            )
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
            .phase(self.phase)
            .direction(self.direction)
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
        // `StyledText` is the only Slint element that can hold a link inside a
        // wrapping paragraph; `rich_text` is iced's.
        let paragraph = rich_text(vec![
            span(crate::i18n::account::account_add_microsoft::open_a_web_page_on_any_device()),
            span(self.verification_uri)
                .color(tokens.blue)
                .link(Link::OpenVerification),
            span(format!(
                ", enter the device code below and sign in. It expires in {}. ",
                countdown_text(self.expires_in)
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
            .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA))
            .align_x(alignment::Horizontal::Center);

        let code_box = PressableFill::new(code)
            .rest(Color::TRANSPARENT)
            .hover(tokens.surface_0)
            .press(tokens.surface_1)
            .border(Border {
                color: tokens.controllers_border,
                width: BORDER_WIDTH,
                radius: tokens.controllers_border_radius.into(),
            })
            .size(Length::Shrink, CODE_BOX_HEIGHT)
            .padding(Padding::ZERO.horizontal(16.0))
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
            // A row of its own so the 16px stays a floor under the link box.
            row![super::stretched(
                Button::new(tokens, "Cancel")
                    .on_press(Message::Cancel)
                    .into()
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

    fn auth_code(&self, tokens: Tokens) -> Element<'a, Message> {
        let paragraph = rich_text(vec![
            span(crate::i18n::account::account_add_microsoft::clicking_log_in_opens_your_browser_to_sign_in_you_can_also()),
            span(crate::i18n::account::account_add_microsoft::click_to_copy_the_link_below())
                .color(tokens.blue)
                .link(Link::Copy),
            span(crate::i18n::account::account_add_microsoft::to_finish_signing_in_on_another_device()),
            span(crate::i18n::account::account_add_microsoft::use_a_device_code())
                .color(tokens.blue)
                .link(Link::UseDeviceCode),
            span(crate::i18n::account::account_add_microsoft::instead()),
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
            // `overflow: elide` has no iced counterpart, so a URL too long for
            // the box is clipped rather than elided.
            .wrapping(Wrapping::None)
            .width(Length::Fill);

        let link_box = PressableFill::new(
            container(url)
                .padding(Padding::ZERO.horizontal(LINK_BOX_INSET))
                .width(Length::Fill),
        )
        .rest(tokens.controllers_background)
        .hover(tokens.controllers_background_hover)
        .press(tokens.controllers_background_focus)
        .border(Border {
            color: tokens.controllers_border,
            width: BORDER_WIDTH,
            radius: tokens.controllers_border_radius.into(),
        })
        .size(Length::Fill, LINK_BOX_HEIGHT)
        .duration(FADE)
        .on_press(Message::Link(Link::Copy));

        column![
            paragraph,
            row![
                text(crate::i18n::account::account_add_microsoft::login_link())
                    .size(LINK_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, PARAGRAPH_ALPHA)),
                Space::new().width(Length::Fixed(BUTTON_GAP)),
                self.code_hint(tokens, self.copied, link_box),
            ]
            .padding(Padding {
                top: LINK_MARGIN,
                ..Padding::ZERO
            })
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                super::stretched(
                    Button::new(tokens, "Cancel")
                        .on_press(Message::Cancel)
                        .into()
                ),
                Space::new().width(Length::Fixed(BUTTON_GAP)),
                super::stretched(
                    Button::new(
                        tokens,
                        crate::i18n::account::account_add_microsoft::log_in()
                    )
                    .background(tokens.blue)
                    .text_color(tokens.text_inverse)
                    .on_press(Message::OpenLoginUrl)
                    .into()
                ),
            ]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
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
                "Copied!"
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

    /// The later states slide in from the left; the browser flow slides back
    /// from the right.
    #[test]
    fn the_later_states_come_from_the_left() {
        assert_eq!(direction_for("error"), Direction::Left);
        assert_eq!(direction_for("processing"), Direction::Left);
        assert_eq!(direction_for("device-code"), Direction::Left);
        assert_eq!(direction_for("auth-code"), Direction::Right);
    }
}
