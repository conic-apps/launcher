// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The modal shell every overlay draws its body in — a full-window dim with a
//! centred, bordered panel.
//!
//! Visibility is the caller's: it builds the dialog with [`Dialog::dialog_visible`]
//! set and drops the element when the overlay closes, while the scrim stays
//! mounted so its leave plays. A press on the scrim reports a dismissal when
//! [`Dialog::dismissible`] is set; clearing focus and draining window drags
//! belong to the caller, since iced moves focus by operation and the drag belongs
//! to the window chrome.
//!
//! The panel's entrance runs on a spring; its leave and resizes snap because a
//! `view` has no timers. A `view` also cannot measure the window, so the outer
//! padding keeps the 10px margin only while the window is wide enough.

use std::time::Duration;

use iced::animation::Easing;
use iced::widget::{container, mouse_area, opaque, stack};
use iced::{Background, Border, Color, Element, Length, Shadow, Vector};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Scrim;
use iced::widget::Animate;

const MARGIN: f32 = 10.0;

const BORDER: f32 = 1.0;

const PADDING: f32 = 15.0;

const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 113.0 / 255.0);
const SHADOW_BLUR: f32 = 50.0;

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
    /// Hidden, a panel fitted to the window, the body's height, and a press on
    /// the dim not closing it.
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

    pub fn dialog_visible(mut self, visible: bool) -> Self {
        self.dialog_visible = visible;
        self
    }

    /// `0` fits the panel to the window.
    pub fn dialog_width(mut self, width: f32) -> Self {
        self.dialog_width = width;
        self
    }

    /// `0` takes the body's own height.
    pub fn dialog_height(mut self, height: f32) -> Self {
        self.dialog_height = height;
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// The dim was pressed, with [`Dialog::dismissible`] set.
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.dismissed = Some(message);
        self
    }

    /// What a body may ask the panel to be.
    pub fn content_width(&self) -> f32 {
        self.dialog_width - PADDING * 2.0 - BORDER * 2.0
    }

    pub fn content_height(&self) -> f32 {
        self.dialog_height - PADDING * 2.0 - BORDER * 2.0
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let visible = self.dialog_visible;

        // The dim uses the dialog shell's own timing and stays mounted through
        // the leave.
        let scrim = Scrim::new()
            .wanted(visible)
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

        // The panel springs in and eases out on its way back.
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
