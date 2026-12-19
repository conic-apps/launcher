// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The confirmation dialog's modal shell and layout, modelled after osu's
//! `PopupDialog`.
//!
//! A popup dialog is a scrim over the window with a centred card: a badge whose
//! ring grows around the icon as the card springs in, a centred header and
//! body, an optional content slot, and a vertical stack of full-width action
//! buttons. The card scales and fades in with the spring curve and scales and
//! fades back out on the way out; the icon ring and glyph play their own
//! entrance on a delayed clock.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::LineHeight;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::Instant;
use iced::widget::{Animate, Column, container, opaque, stack, text};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Pixels, Point, Rectangle,
    Shadow, Size, Theme, Vector, alignment, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Scrim;
use crate::graphics::widgets::controls::dialog_button::DialogButton;

/// How long the card takes to leave; the shell keeps the layer mounted for this.
pub const EXIT_DURATION: Duration = Duration::from_millis(500);

const ENTER_FADE: Duration = Duration::from_millis(500);
const ENTER_SCALE: Duration = Duration::from_millis(750);
const LEAVE: Duration = Duration::from_millis(500);
const SCRIM_FADE: Duration = Duration::from_millis(500);
const SCRIM_DIM: f32 = 0.5;

const WIDTH: f32 = 460.0;
const MARGIN: f32 = 10.0;
const SHADOW_MARGIN: f32 = 60.0;
const PANEL_PADDING_TOP: f32 = 36.0;
const PANEL_PADDING_BOTTOM: f32 = 24.0;
const PANEL_PADDING_X: f32 = 24.0;
const ICON_GAP: f32 = 16.0;
const HEADER_GAP: f32 = 8.0;
const BODY_GAP: f32 = 6.0;
const CONTENT_GAP: f32 = 14.0;
const BUTTONS_GAP: f32 = 22.0;
const BUTTON_GAP: f32 = 6.0;

const HEADER_SIZE: f32 = 16.0;
const BODY_SIZE: f32 = 13.0;
const BODY_ALPHA: f32 = 0.78;
const BODY_LINE_HEIGHT: f32 = 1.35;

const RING_SIZE: f32 = 76.0;
const RING_MINIFIED: f32 = 20.0;
const RING_BORDER: f32 = 3.0;
const ICON_SIZE: f32 = 40.0;
const ICON_ENTER: Duration = Duration::from_millis(750);
const ICON_DELAY: Duration = Duration::from_millis(100);
const ICON_ALPHA: f32 = 0.9;

const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 113.0 / 255.0);
const SHADOW_BLUR: f32 = 50.0;

/// osu's `Easing.OutElasticHalf`, the curve its popup dialog springs in on.
fn out_elastic_half(x: f32) -> f32 {
    const ELASTIC_CONST: f64 = 2.0 * std::f64::consts::PI / 0.3;
    const ELASTIC_CONST2: f64 = 0.3 / 4.0;

    let t = f64::from(x).clamp(0.0, 1.0);
    let offset = 2.0_f64.powf(-10.0) * ((0.5 - ELASTIC_CONST2) * ELASTIC_CONST).sin();
    let value = 2.0_f64.powf(-10.0 * t) * ((0.5 * t - ELASTIC_CONST2) * ELASTIC_CONST).sin() + 1.0
        - offset * t;

    value as f32
}

/// The modal shell and layout of a confirmation dialog.
pub struct PopupDialog<'a, Message, Renderer = iced::Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = Font>,
{
    tokens: Tokens,
    visible: bool,
    icon: &'a str,
    header: Cow<'a, str>,
    body: Cow<'a, str>,
    content: Option<Element<'a, Message, Theme, Renderer>>,
    buttons: Vec<DialogButton<'a, Message, Renderer>>,
    width: f32,
}

impl<'a, Message, Renderer> PopupDialog<'a, Message, Renderer>
where
    Renderer:
        iced::advanced::Renderer + iced::advanced::text::Renderer<Font = Font> + geometry::Renderer,
{
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            visible: false,
            icon: "warning",
            header: Cow::Borrowed(""),
            body: Cow::Borrowed(""),
            content: None,
            buttons: Vec::new(),
            width: WIDTH,
        }
    }

    /// Whether the dialog is on screen; dropping it to false plays the leave.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The icon inside the ring, named as an asset in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// The centred headline.
    pub fn header(mut self, header: impl Into<Cow<'a, str>>) -> Self {
        self.header = header.into();
        self
    }

    /// The explanatory line under the headline.
    pub fn body(mut self, body: impl Into<Cow<'a, str>>) -> Self {
        self.body = body.into();
        self
    }

    /// Extra content between the text and the buttons.
    pub fn content(mut self, content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// One of the vertically stacked action buttons.
    pub fn button(mut self, button: DialogButton<'a, Message, Renderer>) -> Self {
        self.buttons.push(button);
        self
    }

    /// The card's total width, padding included.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn view(self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: 'a,
    {
        let tokens = self.tokens;
        let visible = self.visible;

        let icon: Element<'a, Message, Theme, Renderer> =
            DialogIcon::new(tokens, self.icon, visible).into();

        let mut column = Column::new()
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .push(
                container(icon)
                    .width(Length::Fill)
                    .center_x(Length::Fill)
                    .padding(Padding {
                        bottom: ICON_GAP,
                        ..Padding::ZERO
                    }),
            );

        if !self.header.is_empty() {
            column = column.push(
                container(
                    text(self.header)
                        .size(Pixels(HEADER_SIZE))
                        .font(tokens.body_font())
                        .color(tokens.default_text_color)
                        .align_x(alignment::Horizontal::Center)
                        .wrapping(Wrapping::Word)
                        .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding(Padding {
                    bottom: HEADER_GAP,
                    ..Padding::ZERO
                }),
            );
        }

        if !self.body.is_empty() {
            let body_align = if self.body.contains('\n') {
                alignment::Horizontal::Left
            } else {
                alignment::Horizontal::Center
            };

            column = column.push(
                container(
                    text(self.body)
                        .size(Pixels(BODY_SIZE))
                        .font(tokens.body_font())
                        .color(alpha(tokens.default_text_color, BODY_ALPHA))
                        .line_height(LineHeight::Relative(BODY_LINE_HEIGHT))
                        .align_x(body_align)
                        .wrapping(Wrapping::Word)
                        .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding(Padding {
                    bottom: BODY_GAP,
                    ..Padding::ZERO
                }),
            );
        }

        if let Some(content) = self.content {
            column = column.push(container(content).width(Length::Fill).padding(Padding {
                top: CONTENT_GAP,
                ..Padding::ZERO
            }));
        }

        if !self.buttons.is_empty() {
            let mut buttons = Column::new()
                .width(Length::Fill)
                .spacing(BUTTON_GAP)
                .align_x(alignment::Horizontal::Center);

            for button in self.buttons {
                buttons = buttons.push(button);
            }

            column = column.push(container(buttons).width(Length::Fill).padding(Padding {
                top: BUTTONS_GAP,
                ..Padding::ZERO
            }));
        }

        let panel = container(column)
            .width(Length::Fixed(self.width))
            .padding(Padding {
                top: PANEL_PADDING_TOP,
                bottom: PANEL_PADDING_BOTTOM,
                left: PANEL_PADDING_X,
                right: PANEL_PADDING_X,
            })
            .style(move |_| container::Style {
                text_color: None,
                background: Some(Background::Color(tokens.dialog_background)),
                border: Border {
                    color: tokens.dialog_border,
                    width: 1.0,
                    radius: tokens.dialog_border_radius.into(),
                },
                shadow: Shadow {
                    color: SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: SHADOW_BLUR,
                },
                snap: true,
            });

        // The transparent margin gives the shadow room inside the render group
        // that the animated opacity builds.
        let panel: Element<'a, Message, Theme, Renderer> = container(opaque(panel))
            .padding(SHADOW_MARGIN)
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();

        let faded: Element<'a, Message, Theme, Renderer> = Animate::enter(panel, visible)
            .opacity(0.0, 1.0)
            .scale(1.0, 1.0)
            .enter_duration(ENTER_FADE)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(LEAVE)
            .leave_easing(Easing::EaseOutQuint)
            .into();

        let scaled: Element<'a, Message, Theme, Renderer> = Animate::enter(faded, visible)
            .opacity(1.0, 1.0)
            .scale(0.7, 1.0)
            .enter_duration(ENTER_SCALE)
            .enter_easing(Easing::Custom(out_elastic_half))
            .leave_duration(LEAVE)
            .leave_easing(Easing::EaseOutQuad)
            .into();

        let centered = container(scaled)
            .padding(MARGIN)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);

        let scrim = Scrim::new()
            .wanted(visible)
            .dim(SCRIM_DIM)
            .show_duration(SCRIM_FADE)
            .hide_duration(SCRIM_FADE)
            .hide_delay(Duration::ZERO)
            .easing(Easing::EaseOutQuint);

        let root: Element<'a, Message, Theme, Renderer> = stack![opaque(scrim), centered]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        Animate::enter(opaque(root), visible)
            .opacity(1.0, 1.0)
            .enter_duration(LEAVE)
            .leave_duration(LEAVE)
            .gate(true)
            .into()
    }
}

/// The ring and glyph at the top of a popup dialog, entering with the card's
/// spring.
struct DialogIcon<'a> {
    tokens: Tokens,
    name: &'a str,
    visible: bool,
}

impl<'a> DialogIcon<'a> {
    fn new(tokens: Tokens, name: &'a str, visible: bool) -> Self {
        Self {
            tokens,
            name,
            visible,
        }
    }
}

struct IconState {
    ring: Animation<f32>,
    glyph: Animation<f32>,
    ring_value: f32,
    glyph_value: f32,
    shown: bool,
    started: bool,
}

impl IconState {
    fn new() -> Self {
        Self {
            ring: Animation::new(0.0),
            glyph: Animation::new(0.0),
            ring_value: 0.0,
            glyph_value: 0.0,
            shown: false,
            started: false,
        }
    }

    fn start(&mut self, now: Instant) {
        self.started = true;
        self.shown = true;
        self.ring_value = 0.0;
        self.glyph_value = 0.0;
        self.ring = Animation::new(0.0)
            .duration(ICON_ENTER)
            .easing(Easing::EaseOutQuint)
            .go(1.0, now);
        self.glyph = Animation::new(0.0)
            .duration(ICON_ENTER)
            .delay(ICON_DELAY)
            .easing(Easing::EaseOutQuint)
            .go(1.0, now);
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for DialogIcon<'_>
where
    Renderer: geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(RING_SIZE), Length::Fixed(RING_SIZE))
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(Length::Fixed(RING_SIZE), Length::Fixed(RING_SIZE))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(RING_SIZE), Length::Fixed(RING_SIZE))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<IconState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(IconState::new())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let redraw_now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => Some(*now),
            _ => None,
        };
        let state = tree.state.downcast_mut::<IconState>();

        if state.shown != self.visible || !state.started {
            let now = redraw_now.unwrap_or_else(Instant::now);

            if self.visible {
                state.start(now);
                shell.request_redraw();
            } else {
                state.shown = false;
                state.started = true;
            }
        }

        if let Some(now) = redraw_now
            && state.shown
        {
            state.ring_value = state.ring.interpolate_with(|value| value, now);
            state.glyph_value = state.glyph.interpolate_with(|value| value, now);

            if state.ring.is_animating(now) || state.glyph.is_animating(now) {
                shell.request_redraw();
            } else {
                state.ring_value = 1.0;
                state.glyph_value = 1.0;
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<IconState>();
        let bounds = layout.bounds();
        let center = bounds.center();
        let color = alpha(self.tokens.default_text_color, ICON_ALPHA);

        let ring_progress = state.ring_value.clamp(0.0, 1.0);
        let diameter = RING_MINIFIED + (RING_SIZE - RING_MINIFIED) * ring_progress;

        if diameter > 0.5 {
            let ring = Rectangle::new(
                Point::new(center.x - diameter / 2.0, center.y - diameter / 2.0),
                Size::new(diameter, diameter),
            );

            renderer.fill_quad(
                renderer::Quad {
                    bounds: ring,
                    border: Border {
                        color,
                        width: RING_BORDER,
                        radius: Radius::from(diameter / 2.0),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(Color::TRANSPARENT),
            );
        }

        let glyph_progress = state.glyph_value.clamp(0.0, 1.0);
        let glyph_size = ICON_SIZE * glyph_progress;

        if glyph_size > 0.5 {
            let glyph = Rectangle::new(
                Point::new(center.x - glyph_size / 2.0, center.y - glyph_size / 2.0),
                Size::new(glyph_size, glyph_size),
            );
            icons::draw_glyph(renderer, glyph, self.name, glyph_size, color, false);
        }
    }
}

impl<'a, Message, Renderer> From<DialogIcon<'a>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: geometry::Renderer + 'a,
{
    fn from(icon: DialogIcon<'a>) -> Self {
        Self::new(icon)
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
