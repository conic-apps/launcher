// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `shell/dialog.slint`: the modal shell every overlay draws its body in — a
//! full-window dim with a centred, bordered panel.
//!
//! The dim is [`Scrim`], which already plays the `.slint` 200ms/100ms fade. The
//! panel is one `container`, so it carries the background, the hairline, the
//! `dialog-border-radius` and the 50px drop shadow.
//!
//! Four parts of the `.slint` shell are the caller's here, because a `view` has
//! no timers and no window:
//!
//! * The `phase` track machine. `dialog-visible` is the shell's own
//!   [`Dialog::dialog_visible`]: the caller builds the dialog with it set and
//!   drops the element when the overlay closes, which is what the `.slint`
//!   `closed` phase does. The panel is therefore only drawn while visible; the
//!   scrim stays on show so its leave still plays.
//! * `content-alpha` and `content-scale`, the panel's 300ms spring entrance and
//!   180ms ease-out leave. iced has no per-element opacity, and scaling a
//!   subtree means the panel is its own render layer; the entrance is a gap.
//! * The eased `panel-height`, so a dialog that resizes between two contents
//!   snaps where the `.slint` eases over 300ms.
//! * The clamp to `window - 20px`. A `view` cannot measure the window, so a
//!   panel asks for its own size and the outer `10px` padding keeps the margin
//!   only while the window is wide enough.
//!
//! A press on the scrim reports `dismissed` when [`Dialog::dismissible`] is set.
//! The rest of what the `.slint` does there — clearing the focused field, and
//! starting a window drag when the press is not a dismissal — is the caller's:
//! iced focus is moved by an operation, and the drag belongs to the window chrome.

use std::time::Duration;

use iced::animation::Easing;
use iced::widget::{container, mouse_area, opaque, stack};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use crate::graphics::components::Scrim;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Animate;
use crate::graphics::widgets::ease::cubic_bezier;

/// The panel grows to the window minus this margin when `dialog-width` is 0.
const MARGIN: f32 = 10.0;

/// `border-width: 1px`.
const BORDER: f32 = 1.0;

/// The content slot is inset 15px inside the 1px border, so a body sees 16px
/// from the panel's edge on every side.
const PADDING: f32 = 15.0;

/// `drop-shadow-color: #00000071`, `drop-shadow-blur: 50px`.
const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 113.0 / 255.0);
const SHADOW_BLUR: f32 = 50.0;

/// `background: #000000.with-alpha(0.259 * scrim-alpha)`.
const SCRIM_DIM: f32 = 0.259;
const SCRIM_SHOW: Duration = Duration::from_millis(200);
const SCRIM_HIDE: Duration = Duration::from_millis(200);
const SCRIM_HIDE_DELAY: Duration = Duration::from_millis(100);
const PANEL_ENTER: Duration = Duration::from_millis(300);
const PANEL_LEAVE: Duration = Duration::from_millis(180);
const DIALOG_LEAVE: Duration = Duration::from_millis(300);

fn spring(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

/// The modal shell: a dim over the window with a panel in the middle.
pub struct Dialog<'a, Message> {
    tokens: Tokens,
    content: Element<'a, Message>,
    dialog_visible: bool,
    dialog_width: f32,
    dialog_height: f32,
    dismissible: bool,
    dismissed: Option<Message>,
}

impl<'a, Message> Dialog<'a, Message> {
    /// The `.slint` defaults: hidden, a panel fitted to the window, the body's
    /// height, and a press on the dim not closing it.
    pub fn new(tokens: Tokens, content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            tokens,
            content: content.into(),
            dialog_visible: false,
            dialog_width: 0.0,
            dialog_height: 0.0,
            dismissible: false,
            dismissed: None,
        }
    }

    /// `dialog-visible`.
    pub fn dialog_visible(mut self, visible: bool) -> Self {
        self.dialog_visible = visible;
        self
    }

    /// `dialog-width`: `0` fits the panel to the window.
    pub fn dialog_width(mut self, width: f32) -> Self {
        self.dialog_width = width;
        self
    }

    /// `dialog-height`: `0` takes the body's own height.
    pub fn dialog_height(mut self, height: f32) -> Self {
        self.dialog_height = height;
        self
    }

    /// `dismissible`.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// `dismissed`: the dim was pressed, with `dismissible` set.
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.dismissed = Some(message);
        self
    }

    /// `content-width`: what a body may ask the panel to be.
    pub fn content_width(&self) -> f32 {
        self.dialog_width - PADDING * 2.0 - BORDER * 2.0
    }

    /// `content-height`.
    pub fn content_height(&self) -> f32 {
        self.dialog_height - PADDING * 2.0 - BORDER * 2.0
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let visible = self.dialog_visible;

        // The dim is `Scrim`, but at the dialog shell's own 200ms/100ms timing
        // and 0.259 strength. It stays mounted through the leave.
        let scrim = Scrim::new()
            .wanted(visible)
            .dim(SCRIM_DIM)
            .show_duration(SCRIM_SHOW)
            .hide_duration(SCRIM_HIDE)
            .hide_delay(SCRIM_HIDE_DELAY);

        let dim: Element<'a, Message> = opaque(scrim);
        let dismiss: Option<Element<'a, Message>> =
            self.dismissed.filter(|_| self.dismissible).map(|message| {
                mouse_area(
                    iced::widget::space()
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .on_press(message)
                .into()
            });

        let panel = container(self.content)
            .padding(PADDING)
            .width(match self.dialog_width {
                0.0 => Length::Fill,
                width => Length::Fixed(width),
            })
            .height(match self.dialog_height {
                0.0 => Length::Shrink,
                height => Length::Fixed(height),
            })
            .style(move |_| container::Style {
                text_color: None,
                background: Some(Background::Color(tokens.dialog_background)),
                border: Border {
                    color: tokens.dialog_border,
                    width: BORDER,
                    radius: tokens.dialog_border_radius.into(),
                },
                shadow: Shadow {
                    color: SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: SHADOW_BLUR,
                },
                snap: true,
            });

        // `content-alpha` and `content-scale`: 0.9 -> 1 on the spring curve in,
        // 180ms ease-out on the way back.
        let panel: Element<'a, Message> = Animate::enter(opaque(panel), visible)
            .opacity(0.0, 1.0)
            .scale(0.9, 1.0)
            .enter_duration(PANEL_ENTER)
            .enter_easing(Easing::Custom(spring))
            .leave_duration(PANEL_LEAVE)
            .leave_easing(Easing::EaseOutQuad)
            .into();

        let centered = container(panel)
            .padding(MARGIN)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);

        let root: Element<'a, Message> = match dismiss {
            Some(dismiss) => stack![dim, dismiss, centered].into(),
            None => stack![dim, centered].into(),
        };
        let root: Element<'a, Message> = opaque(root);

        // Keeps the whole dialog active until the longest leave (the scrim's
        // 100ms delay plus 200ms fade) has finished.
        Animate::enter(root, visible)
            .opacity(1.0, 1.0)
            .enter_duration(DIALOG_LEAVE)
            .leave_duration(DIALOG_LEAVE)
            .gate(true)
            .into()
    }
}
