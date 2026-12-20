// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/input.slint`: the text and number field.
//!
//! The field is iced's `text_input`, styled from [`Tokens`]: its style carries
//! the background, the border and the focus/error colors, the value, the
//! placeholder and the selection. iced has no fixed height for it — the height
//! is the line height plus the padding — so the vertical padding is derived from
//! the component's 30px instead of being written down as the `.slint` component
//! writes it.
//!
//! `number-only` fields get the component's stacked step buttons: two `button`s
//! over the field's right edge, which is why the field and the buttons sit in a
//! `stack` and not in a `row` — the field has to keep its own border underneath
//! them. Their chevrons are iced's icon font, the closest glyph this crate can
//! reach without the icon component.
//!
//! `input-type: number` has no `text_input` counterpart, so the port filters
//! instead: an edit that would leave a non-digit is answered with the value the
//! field already had and the field snaps back.
//!
//! The `.slint` component commits on `edited` and leaves the debounce of the
//! disk write to Rust, which is what makes it behave as committing on blur.
//! iced reports no blur, so every change goes out through `on_input` and the
//! caller owns the debounce; `on_edited` is iced's `on_submit`, i.e. Enter.

use std::rc::Rc;

use std::borrow::Cow;

use iced::advanced::text::{LineHeight, Shaping};
use iced::border::Radius;
use iced::widget::button;
use iced::widget::{Stack, column, container, text, text_input};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Theme, alignment};

use crate::graphics::theme::Tokens;

/// `height: 30px`.
const HEIGHT: f32 = 30.0;

/// `font-size: 13px`, on both the field and the placeholder.
const TEXT_SIZE: f32 = 13.0;

/// The line height iced's `text_input` defaults to, taken as the text box's
/// height so that [`PADDING_Y`] can produce [`HEIGHT`].
const LINE_HEIGHT: f32 = 1.3;

/// `x: 8px`.
const TEXT_INSET: f32 = 8.0;

/// `spinner-width: root.number-only ? 17px : 0px`.
const SPINNER_WIDTH: f32 = 17.0;

/// The spinner is `parent.height - 2px` tall and holds two buttons.
const STEPPER_HEIGHT: f32 = (HEIGHT - 2.0) / 2.0;

/// `border-top-right-radius: 5px`, and the same on the bottom for the down step.
const STEPPER_RADIUS: f32 = 5.0;

/// `AppIcon { size: 9px }` on both step buttons.
const CHEVRON_SIZE: f32 = 9.0;

/// The padding that makes iced's `text_input` [`HEIGHT`] tall with the text
/// vertically centered, as the `.slint` component's `y: 2px` and
/// `height: parent.height - 4px` leave it.
const PADDING_Y: f32 = (HEIGHT - TEXT_SIZE * LINE_HEIGHT) / 2.0;

/// `Theme.default-text-color.transparentize(0.1)`, the field's text.
const LABEL: f32 = 0.9;

/// `Theme.default-text-color.transparentize(0.2)`, the placeholder.
const PLACEHOLDER: f32 = 0.8;

/// `Theme.default-text-color.with-alpha(0.3)`, the selection background.
const SELECTION: f32 = 0.3;

/// `Theme.default-text-color.transparentize(0.25)`, the step buttons' chevrons.
const CHEVRON: f32 = 0.75;

/// `opacity: root.input-enabled ? 1.0 : 0.6`. There is no per-widget opacity, so
/// the disabled control's colors carry the alpha the `.slint` opacity would have
/// applied.
const DISABLED: f32 = 0.6;

/// A text or number field.
pub struct Input<'a, Message> {
    tokens: Tokens,
    placeholder: &'a str,
    input_width: Length,
    number_only: bool,
    input_enabled: bool,
    secure: bool,
    error: bool,
    value: Cow<'a, str>,
    on_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_edited: Option<Message>,
}

impl<'a, Message> Input<'a, Message> {
    /// The `.slint` component's defaults: no placeholder, 400px wide, no step
    /// buttons, enabled, no error and an empty value.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            placeholder: "",
            input_width: Length::Fixed(400.0),
            number_only: false,
            input_enabled: true,
            secure: false,
            error: false,
            value: Cow::Borrowed(""),
            on_input: None,
            on_edited: None,
        }
    }

    /// `placeholder`.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// `input-width`. The `.slint` component spans the pair of
    /// `min-width`/`preferred-width` with no stretch, because an explicit
    /// `width` there cannot grow — iced has no such pair, so a field that has to
    /// stretch next to a fit-content button asks for [`Length::Fill`].
    pub fn input_width(mut self, width: impl Into<Length>) -> Self {
        self.input_width = width.into();
        self
    }

    /// `number-only`: adds the step buttons and keeps the value to digits.
    pub fn number_only(mut self, number_only: bool) -> Self {
        self.number_only = number_only;
        self
    }

    /// `input-enabled`.
    pub fn input_enabled(mut self, enabled: bool) -> Self {
        self.input_enabled = enabled;
        self
    }

    /// Draws the value as password dots.
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self
    }

    /// `error`: a red border, which outranks the focus outline.
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// `value`: the field's text, owned by the caller and handed in per frame.
    pub fn value(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value = value.into();
        self
    }

    /// The in-out property's write-back: every keystroke and every step.
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Rc::new(on_input));
        self
    }

    /// `edited`, as far as iced can report it: the field was submitted.
    pub fn on_edited(mut self, message: Message) -> Self {
        self.on_edited = Some(message);
        self
    }

    pub fn view<Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
    {
        let tokens = self.tokens;
        let error = self.error;
        let enabled = self.input_enabled;
        let number_only = self.number_only;
        let on_input = self.on_input.clone();
        let current = self.value.clone().into_owned();

        let field: Element<'a, Message, Theme, Renderer> =
            text_input(self.placeholder, self.value.as_ref())
                .padding(Padding {
                    top: PADDING_Y,
                    right: if number_only {
                        TEXT_INSET + SPINNER_WIDTH
                    } else {
                        TEXT_INSET
                    },
                    bottom: PADDING_Y,
                    left: TEXT_INSET,
                })
                .line_height(LineHeight::Relative(LINE_HEIGHT))
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .secure(self.secure)
                .width(self.input_width)
                .style(move |_, status| field_style(tokens, error, enabled, status))
                .on_input_maybe(enabled.then_some(on_input).flatten().map(|on_input| {
                    move |text: String| on_input(accepted_text(number_only, &current, text))
                }))
                .on_submit_maybe(enabled.then(|| self.on_edited.clone()).flatten())
                .into();

        if !number_only {
            return field;
        }

        let up = if enabled {
            self.on_input
                .clone()
                .and_then(|on_input| step_message(&*on_input, self.value.as_ref(), 1))
        } else {
            None
        };
        let down = if enabled {
            self.on_input
                .clone()
                .and_then(|on_input| step_message(&*on_input, self.value.as_ref(), -1))
        } else {
            None
        };
        let stepper = column![
            stepper_button::<Message, Renderer>(tokens, true, enabled, up),
            stepper_button::<Message, Renderer>(tokens, false, enabled, down),
        ];

        // A `Stack` announces the width it was given, not the one it lays its
        // base layer out at, so the field's width is set again here.
        Stack::new()
            .width(self.input_width)
            .push(field)
            .push(
                container(stepper)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(alignment::Horizontal::Right)
                    .align_y(alignment::Vertical::Center),
            )
            .into()
    }
}

/// `input-type: number` takes digits only, so text that is not all digits
/// leaves the field on the value it had.
fn accepted_text(number_only: bool, current: &str, next: String) -> String {
    if number_only && !next.chars().all(|c| c.is_ascii_digit()) {
        current.to_owned()
    } else {
        next
    }
}

/// `step`: a number-only field steps only when its text reads as a number, and
/// `round` drops the fraction, which is why the stepped value has no decimals.
fn step_message<Message>(
    on_input: &dyn Fn(String) -> Message,
    value: &str,
    delta: i32,
) -> Option<Message> {
    let current = value.parse::<f32>().ok()?;

    Some(on_input(format!(
        "{}",
        (current + delta as f32).round() as i64
    )))
}

fn stepper_button<'a, Message, Renderer>(
    tokens: Tokens,
    up: bool,
    enabled: bool,
    on_press: Option<Message>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    let (glyph, radius) = if up {
        (
            Renderer::SCROLL_UP_ICON,
            Radius {
                top_right: STEPPER_RADIUS,
                ..Radius::default()
            },
        )
    } else {
        (
            Renderer::SCROLL_DOWN_ICON,
            Radius {
                bottom_right: STEPPER_RADIUS,
                ..Radius::default()
            },
        )
    };

    let opacity = if enabled { 1.0 } else { DISABLED };

    button(
        container(
            text(glyph)
                .size(Pixels(CHEVRON_SIZE))
                .font(Renderer::ICON_FONT)
                .shaping(Shaping::Basic)
                .color(alpha(tokens.default_text_color, CHEVRON * opacity)),
        )
        .center(Length::Fill),
    )
    .padding(Padding::ZERO)
    .width(Length::Fixed(SPINNER_WIDTH))
    .height(Length::Fixed(STEPPER_HEIGHT))
    .style(move |_, status| stepper_style(tokens, radius, enabled, status))
    .on_press_maybe(on_press)
    .into()
}

fn stepper_style(
    tokens: Tokens,
    radius: Radius,
    enabled: bool,
    status: button::Status,
) -> button::Style {
    let pressed = matches!(status, button::Status::Pressed);
    let hovered = matches!(status, button::Status::Hovered);

    let background = if !enabled {
        Color::TRANSPARENT
    } else if pressed {
        tokens.controllers_background_focus
    } else if hovered {
        tokens.controllers_background_hover
    } else {
        Color::TRANSPARENT
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: Color::TRANSPARENT,
        border: Border {
            radius,
            ..Border::default()
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

fn field_style(
    tokens: Tokens,
    error: bool,
    enabled: bool,
    status: text_input::Status,
) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    let hovered = matches!(
        status,
        text_input::Status::Hovered | text_input::Status::Focused { is_hovered: true }
    );

    let opacity = if enabled { 1.0 } else { DISABLED };

    let background = if focused {
        tokens.controllers_background_focus
    } else if hovered {
        tokens.controllers_background_hover
    } else {
        tokens.controllers_background
    };

    // `error` is checked ahead of the focus test: it outranks the focus outline.
    let border = if error {
        tokens.red
    } else if focused {
        tokens.controllers_outline_focus
    } else {
        tokens.controllers_border
    };

    let value = alpha(tokens.default_text_color, LABEL * opacity);

    text_input::Style {
        background: Background::Color(alpha(background, opacity)),
        border: Border {
            color: alpha(border, opacity),
            width: 1.0,
            radius: tokens.controllers_border_radius.into(),
        },
        icon: value,
        placeholder: alpha(tokens.default_text_color, PLACEHOLDER * opacity),
        value,
        selection: alpha(tokens.default_text_color, SELECTION * opacity),
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{HEIGHT, Input, LINE_HEIGHT, PADDING_Y, TEXT_SIZE, accepted_text, step_message};
    use crate::graphics::Tokens;

    /// iced reports no height for a `text_input`: it is the line height plus the
    /// padding, so the padding is what keeps the field the `.slint` height.
    #[test]
    fn the_padding_feeds_the_fields_height() {
        let height = TEXT_SIZE * LINE_HEIGHT + PADDING_Y * 2.0;

        assert!(
            (height - HEIGHT).abs() < 0.001,
            "the field is {height} tall"
        );
    }

    #[test]
    fn the_field_is_as_wide_as_its_property_asks() {
        let element: Element<'_, (), Theme, iced::Renderer> = Input::new(Tokens::default())
            .number_only(true)
            .on_input(|_| ())
            .on_edited(())
            .view();

        assert_eq!(element.as_widget().size_hint().width, Length::Fixed(400.0));
    }

    #[test]
    fn a_number_only_field_takes_digits_only() {
        assert_eq!(accepted_text(true, "12", "123".to_owned()), "123");
        assert_eq!(accepted_text(true, "12", "12a".to_owned()), "12");
        assert_eq!(accepted_text(true, "12", String::new()), "");
        assert_eq!(accepted_text(false, "12", "12a".to_owned()), "12a");
    }

    #[test]
    fn stepping_rounds_and_ignores_text_that_is_not_a_number() {
        let echo = |text: String| text;

        assert_eq!(step_message(&echo, "12", 1).as_deref(), Some("13"));
        assert_eq!(step_message(&echo, "12.6", 1).as_deref(), Some("14"));
        assert_eq!(step_message(&echo, "12", -1).as_deref(), Some("11"));
        assert_eq!(step_message(&echo, "", 1), None);
        assert_eq!(step_message(&echo, "abc", 1), None);
    }
}
