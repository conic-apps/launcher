// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The overlays' own pressable fill: a rectangle with a click area whose
//! `background` eases between a resting, a hovered and a pressed colour.
//!
//! Four places in the account-add family draw one — the selector's service
//! buttons, the device-code box, the login-link box and the Yggdrasil profile
//! rows — and they differ only in their colours, sizes and duration. They are
//! one widget here because a `.slint` `animate background` needs a `State` of its
//! own in iced, and four copies of that state machine is how the four fades would
//! drift apart.
//!
//! This is the wizard's `PointerFill` (`app/src/screens/setup/pointer_fill.rs`)
//! without the wash it layers over the import and footer buttons: `iced-ui` is a
//! frontend adapter and cannot name a type from the app crate, so the widget the
//! two frontends share is written once more rather than the port inventing a
//! different shape. Two consequences of that shape are kept:
//!
//! * It eases the *background colour*, not a hover factor, so a change no pointer
//!   makes — a profile row becoming selected — fades as well.
//! * There is no per-widget `opacity` in iced; [`PressableFill::opacity`]
//!   multiplies into the fill and the border, and the caller applies the same
//!   factor to the text or icon it puts inside.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::Animation;
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Point, Rectangle, Shadow, Size,
    Theme, alignment, mouse, window,
};

use crate::graphics::motion::EASE;

/// A pressable fill: the content it holds, the colours it eases between, and the
/// box it is drawn in.
pub struct PressableFill<'a, Message> {
    content: Element<'a, Message>,
    rest: Color,
    hover: Color,
    press: Color,
    border: Border,
    width: Length,
    height: Length,
    padding: Padding,
    hit_padding: Padding,
    content_align_y: alignment::Vertical,
    duration: Duration,
    opacity: f32,
    enabled: bool,
    on_press: Option<Message>,
}

impl<'a, Message> PressableFill<'a, Message> {
    /// A fill holding `content`: transparent in every state, 40×40, no border,
    /// enabled, a 100ms ease.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            rest: Color::TRANSPARENT,
            hover: Color::TRANSPARENT,
            press: Color::TRANSPARENT,
            border: Border::default(),
            width: Length::Fill,
            height: Length::Shrink,
            padding: Padding::ZERO,
            hit_padding: Padding::ZERO,
            content_align_y: alignment::Vertical::Center,
            duration: Duration::from_millis(100),
            opacity: 1.0,
            enabled: true,
            on_press: None,
        }
    }

    /// `background` while neither hovered nor pressed.
    pub fn rest(mut self, rest: Color) -> Self {
        self.rest = rest;
        self
    }

    /// `background` while hovered.
    pub fn hover(mut self, hover: Color) -> Self {
        self.hover = hover;
        self
    }

    /// `background` while pressed.
    pub fn press(mut self, press: Color) -> Self {
        self.press = press;
        self
    }

    /// The rectangle's `border`, as iced writes one: colour, width and radius.
    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    /// The box the fill is drawn in.
    pub fn size(mut self, width: impl Into<Length>, height: impl Into<Length>) -> Self {
        self.width = width.into();
        self.height = height.into();
        self
    }

    /// The space between the box's edge and its content.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Shrinks the pointer target inside the drawn box, keeping the fill full.
    pub fn hit_padding(mut self, padding: impl Into<Padding>) -> Self {
        self.hit_padding = padding.into();
        self
    }

    /// Where the content sits vertically when it is shorter than the box.
    pub fn content_align_y(mut self, align: alignment::Vertical) -> Self {
        self.content_align_y = align;
        self
    }

    /// `animate background { duration: … }`.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// `opacity: inactive ? 0.6 : 1.0`, multiplied into the fill and the border.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// A `TouchArea` that is not `enabled` takes no pointer at all.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// The fill at `hovered` / `pressed`, before the fade and the opacity.
    fn paint(&self, hovered: bool, pressed: bool) -> Paint {
        let fill = if pressed {
            self.press
        } else if hovered {
            self.hover
        } else {
            self.rest
        };

        Paint {
            fill: fade(fill, self.opacity),
            border: fade(self.border.color, self.opacity),
        }
    }
}

/// The one colour a [`PressableFill`] draws, resolved for a pointer state.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Paint {
    fill: Color,
    border: Color,
}

impl Paint {
    const CLEAR: Self = Self {
        fill: Color::TRANSPARENT,
        border: Color::TRANSPARENT,
    };

    fn mix(self, to: Self, fraction: f32) -> Self {
        Self {
            fill: mix(self.fill, to.fill, fraction),
            border: mix(self.border, to.border, fraction),
        }
    }
}

#[derive(Debug)]
struct State {
    /// The colour the running transition started at and the one it is heading
    /// for; once it has finished they are equal and `fraction` is 1.
    from: Paint,
    to: Paint,
    fraction: Animation<f32>,
    /// The colour `draw` should reach for, kept because `draw` has no `Instant`.
    current: Paint,
    /// Latched between the press and the release, so dragging off the control
    /// cancels the click the way a `TouchArea` does.
    pressed: bool,
    /// The pointer state the last transition was started for.
    last: Option<(bool, bool)>,
}

impl State {
    fn new() -> Self {
        Self {
            from: Paint::CLEAR,
            to: Paint::CLEAR,
            fraction: Animation::new(1.0),
            current: Paint::CLEAR,
            pressed: false,
            last: None,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for PressableFill<'_, Message>
where
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.width(self.width).height(self.height);
        let padding = Size::new(self.padding.x(), self.padding.y());

        let content = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &limits.shrink(padding).loose(),
        );

        let content_size = content.size();
        let outer = limits.resolve(
            self.width,
            self.height,
            Size::new(
                content_size.width + padding.width,
                content_size.height + padding.height,
            ),
        );
        let inner = Size::new(
            (outer.width - padding.width).max(0.0),
            (outer.height - padding.height).max(0.0),
        );
        let content_y = match self.content_align_y {
            alignment::Vertical::Top => 0.0,
            alignment::Vertical::Center => (inner.height - content_size.height) / 2.0,
            alignment::Vertical::Bottom => inner.height - content_size.height,
        };
        let content = content.move_to(Point::new(
            self.padding.left + (inner.width - content_size.width) / 2.0,
            self.padding.top + content_y,
        ));

        layout::Node::with_children(outer, vec![content])
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            if let Some(content) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    content,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hit = Rectangle {
            x: bounds.x + self.hit_padding.left,
            y: bounds.y + self.hit_padding.top,
            width: (bounds.width - self.hit_padding.x()).max(0.0),
            height: (bounds.height - self.hit_padding.y()).max(0.0),
        };
        let hovered = self.enabled && cursor.is_over(hit);
        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let pressed = state.pressed;
                if pressed
                    && hovered
                    && let Some(message) = self.on_press.take()
                {
                    shell.publish(message);
                }
                if pressed {
                    shell.capture_event();
                }

                state.pressed = false;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = self.paint(hovered, state.pressed);
                let pointer = (hovered, state.pressed);

                if target != state.to || state.last != Some(pointer) {
                    state.from = state.current;
                    state.to = target;
                    state.fraction = Animation::new(0.0)
                        .duration(self.duration)
                        .easing(EASE)
                        .go(1.0, *now);
                    state.last = Some(pointer);
                }

                if state.fraction.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        if state.last != Some((hovered, state.pressed)) {
            shell.request_redraw();
        }

        let now = iced::time::Instant::now();
        let progress = state.fraction.interpolate_with(|fraction| fraction, now);
        state.current = state.from.mix(state.to, progress);

        if let Some(content) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                content,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let hit = Rectangle {
            x: bounds.x + self.hit_padding.left,
            y: bounds.y + self.hit_padding.top,
            width: (bounds.width - self.hit_padding.x()).max(0.0),
            height: (bounds.height - self.hit_padding.y()).max(0.0),
        };
        if self.enabled && cursor.is_over(hit) {
            mouse::Interaction::None
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let paint = tree.state.downcast_ref::<State>().current;

        // A fill and a border of their own rather than nothing: the `.slint`
        // rectangle keeps its 1px hairline while its background is transparent.
        if paint != Paint::CLEAR || self.border.width > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: paint.border,
                        ..self.border
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(paint.fill),
            );
        }

        if let Some(content) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content,
                cursor,
                viewport,
            );
        }
    }
}

impl<'a, Message> From<PressableFill<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(fill: PressableFill<'a, Message>) -> Self {
        Element::new(fill)
    }
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

fn mix(from: Color, to: Color, fraction: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * fraction,
        g: from.g + (to.g - from.g) * fraction,
        b: from.b + (to.b - from.b) * fraction,
        a: from.a + (to.a - from.a) * fraction,
    }
}

#[cfg(test)]
mod tests {
    use iced::{Color, widget::Space};

    use super::PressableFill;

    const REST: Color = Color::from_rgb(0.1, 0.1, 0.1);
    const HOVER: Color = Color::from_rgb(0.2, 0.2, 0.2);
    const PRESS: Color = Color::from_rgb(0.3, 0.3, 0.3);

    fn fill() -> PressableFill<'static, ()> {
        PressableFill::new(Space::new())
            .rest(REST)
            .hover(HOVER)
            .press(PRESS)
    }

    /// `background: active ? surface-2 : pressed ? … : hovered ? … : transparent`
    /// resolves one state at a time, and a press outranks the hover.
    #[test]
    fn a_press_outranks_a_hover_which_outranks_the_rest() {
        let fill = fill();

        assert_eq!(fill.paint(false, false).fill, REST);
        assert_eq!(fill.paint(true, false).fill, HOVER);
        assert_eq!(fill.paint(true, true).fill, PRESS);
        assert_eq!(fill.paint(false, true).fill, PRESS);
    }

    /// There is no per-widget opacity, so the factor goes into the colours the
    /// fill paints.
    #[test]
    fn the_opacity_multiplies_into_the_fill() {
        let fill = fill().opacity(0.6);

        assert!((fill.paint(false, false).fill.a - 0.6).abs() < 0.001);
    }
}
