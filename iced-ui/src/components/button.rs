// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/button.slint`: the small button every dialog and row uses.
//!
//! It is a widget of its own rather than a styled `iced::widget::button`
//! because the Slint one animates two things iced's button cannot: the fill
//! (150ms ease) and `transform-scale` (102% hovered, 97% pressed). Both need the
//! pointer's state at draw time, which only a widget that owns its own
//! [`State`] has — a style closure is handed a [`button::Status`] and nothing
//! else.
//!
//! The label is a child `text` widget, so shaping, wrapping and the fonts come
//! from iced rather than from this file.

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::alignment;
use iced::animation::{Animation, Easing};

/// CSS `ease`, which is what Slint's `easing: ease` means.
const CSS_EASE: Easing = Easing::Custom(css_ease);
use iced::border::Radius;
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Rectangle, Shadow, Size, Theme,
    Transformation, mouse, window,
};

use crate::theme::Tokens;

/// The height `controls/button.slint` gives every button.
const HEIGHT: f32 = 30.0;

/// The horizontal padding that is added to the label's width.
const PADDING: f32 = 16.0;

/// The label size the `.slint` component hard-codes.
const LABEL_SIZE: f32 = 11.0;

/// The `.slint` component's `animate … { duration: 150ms }`.
const DURATION: std::time::Duration = std::time::Duration::from_millis(150);

const HOVERED_SCALE: f32 = 1.02;
const PRESSED_SCALE: f32 = 0.97;

/// A small button.
pub struct Button<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    label: Element<'a, Message, Theme, Renderer>,
    tokens: Tokens,
    enabled: bool,
    width: Option<f32>,
    radius: Option<f32>,
    background: Option<Color>,
    border_color: Option<Color>,
    hover_background: Option<Color>,
    text_color: Option<Color>,
    hover_text_color: Option<Color>,
    on_press: Option<Message>,
}

impl<'a, Message, Renderer> Button<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    pub fn new(tokens: Tokens, text: impl Into<Cow<'a, str>>) -> Self {
        let text = text.into();

        Self {
            label: iced::widget::text(text)
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .into(),
            tokens,
            enabled: true,
            width: None,
            radius: None,
            background: None,
            border_color: None,
            hover_background: None,
            text_color: None,
            hover_text_color: None,
            on_press: None,
        }
    }

    /// `button-width`: `Some` pins the width, `None` shrink-wraps the label.
    pub fn width(mut self, width: impl Into<Option<f32>>) -> Self {
        self.width = width.into();
        self
    }

    /// `button-radius`.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// `button-background`: paints the fill in every state.
    pub fn background(mut self, background: Color) -> Self {
        self.background = Some(background);
        self
    }

    /// `button-border-color`.
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    /// `hover-background`.
    pub fn hover_background(mut self, color: Color) -> Self {
        self.hover_background = Some(color);
        self
    }

    /// `text-color`.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// `hover-text-color`.
    pub fn hover_text_color(mut self, color: Color) -> Self {
        self.hover_text_color = Some(color);
        self
    }

    /// `button-enabled`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    /// The last interpolated `(hover, press)` progress, kept because `draw` has
    /// no `Instant` to interpolate with.
    progress: (f32, f32),
    /// Latched between the press and the release, so a drag away from the button
    /// cancels the click the way `TouchArea` does.
    pressed: bool,
    last: Option<(bool, bool)>,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0).duration(DURATION).easing(CSS_EASE),
            press: Animation::new(0.0).duration(DURATION).easing(CSS_EASE),
            progress: (0.0, 0.0),
            pressed: false,
            last: None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Button<'_, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    fn size(&self) -> Size<Length> {
        Size::new(
            match self.width {
                Some(width) => Length::Fixed(width),
                None => Length::Shrink,
            },
            Length::Fixed(HEIGHT),
        )
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let padding = PADDING;
        let label_limits = layout::Limits::new(
            Size::ZERO,
            Size::new(
                limits.max().width - padding,
                limits.max().height.min(HEIGHT),
            ),
        );

        let label =
            self.label
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &label_limits);

        // `min-width: button-width > 0px ? button-width : label.preferred-width + 32px`
        let label_size = label.size();
        let width = match self.width {
            Some(width) => width,
            None => (label_size.width + padding).clamp(limits.min().width, limits.max().width),
        };

        let size = Size::new(width, HEIGHT);
        let label = label.move_to(iced::Point::new(
            padding / 2.0,
            (HEIGHT - label_size.height) / 2.0,
        ));

        layout::Node::with_children(size, vec![label])
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.label.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.label.as_widget()]);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.label.as_widget_mut().operate(
                &mut tree.children[0],
                layout.children().next().unwrap(),
                renderer,
                operation,
            );
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = self.enabled && cursor.is_over(bounds);

        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed
                    && hovered
                    && let Some(message) = self.on_press.take()
                {
                    shell.publish(message);
                }

                state.pressed = false;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = (hovered as u8 as f32, state.pressed as u8 as f32);

                if state.last != Some((hovered, state.pressed)) {
                    state.hover.go_mut(target.0, *now);
                    state.press.go_mut(target.1, *now);
                    state.last = Some((hovered, state.pressed));
                }

                if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        let now = iced::time::Instant::now();

        state.progress = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );

        self.label.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout.children().next().unwrap(),
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;
        let tokens = &self.tokens;

        // `background: button-background != transparent ? button-background
        //   : pressed ? surface-2
        //   : hovered ? (hover-background != transparent ? hover-background : surface-2 85%)
        //   : controllers-background`
        let rest = self.background.unwrap_or(tokens.controllers_background);
        let hover_color = self.background.unwrap_or_else(|| {
            self.hover_background
                .unwrap_or_else(|| alpha(tokens.surface_2, 0.85))
        });
        let press_color = self.background.unwrap_or(tokens.surface_2);

        let fill = press_color;
        let fill = mix(hover_color, fill, press);
        let fill = mix(rest, fill, hover);

        let border_color = self.border_color.unwrap_or(tokens.controllers_border);
        let radius = self.radius.unwrap_or(tokens.controllers_border_radius);

        let opacity = if self.enabled { 1.0 } else { 0.5 };

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: alpha(border_color, opacity),
                    width: 1.0,
                    radius: Radius::from(radius),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(alpha(fill, opacity)),
        );

        // `transform-scale: pressed ? 97% : hovered ? 102% : 100%`
        let scale = PRESSED_SCALE + (HOVERED_SCALE - PRESSED_SCALE) * (1.0 - press);
        let scale = 1.0 + (scale - 1.0) * hover;

        let center = bounds.center();
        let transformation = Transformation::translate(center.x, center.y)
            * Transformation::scale(scale)
            * Transformation::translate(-center.x, -center.y);

        let label_color = {
            let rest = self
                .text_color
                .unwrap_or_else(|| alpha(tokens.default_text_color, 0.9));
            let highlighted = self.hover_text_color.unwrap_or(rest);

            alpha(mix(rest, highlighted, hover), opacity)
        };

        let style = renderer::Style {
            text_color: label_color,
        };

        renderer.with_transformation(transformation, |renderer| {
            self.label.as_widget().draw(
                &tree.children[0],
                renderer,
                _theme,
                &style,
                layout.children().next().unwrap(),
                cursor,
                viewport,
            );
        });

        let _ = alignment::Horizontal::Center;
    }
}

impl<'a, Message, Renderer> From<Button<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(button: Button<'a, Message, Renderer>) -> Self {
        Self::new(button)
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

/// CSS `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`, solved for a given time
/// fraction the way a browser does.
fn css_ease(x: f32) -> f32 {
    const X1: f32 = 0.25;
    const Y1: f32 = 0.1;
    const X2: f32 = 0.25;
    const Y2: f32 = 1.0;

    // The curve is parametric: `(x(t), y(t))` with `t` in `[0, 1]`. Invert
    // `x(t) = x` by bisection, then read `y(t)`.
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        let value = bezier(mid, X1, X2);

        if value < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, Y1, Y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}
