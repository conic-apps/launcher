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

use iced::widget::{container, mouse_area, opaque};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use crate::iced_frontend::graphics::components::Scrim;
use crate::iced_frontend::graphics::theme::Tokens;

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

        // `visible: phase != "closed"` in the `.slint`, and its `scrim-touch` is
        // `enabled: root.visible`: a closed dialog draws nothing and takes no press.
        // An armed dismiss area here would swallow every click on the window below.
        if !self.dialog_visible {
            return Scrim::new().wanted(false).into();
        }

        // A shown dialog's scrim swallows presses meant for the screen beneath it;
        // with `dismissible` it reports them as the dismiss instead.
        let dim: Element<'a, Message> = match self.dismissed.filter(|_| self.dismissible) {
            Some(message) => mouse_area(Scrim::new().wanted(true))
                .on_press(message)
                .into(),
            None => opaque(Scrim::new().wanted(true)),
        };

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

        iced::widget::stack![
            dim,
            container(panel)
                .padding(MARGIN)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
        ]
        .into()
    }
}
