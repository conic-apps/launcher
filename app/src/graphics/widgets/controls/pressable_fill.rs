// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A pressable fill: a rectangle with a click area whose background, border and
//! optional hover/press wash ease smoothly between resting, hovered and pressed
//! states (and across colour changes not driven by the pointer).
//!
//! iced has no per-widget opacity; [`PressableFill::opacity`] multiplies into
//! the fill, wash and border, and the caller applies the same factor to the
//! content it puts inside.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::Animation;
use iced::widget::container;
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Point, Rectangle, Shadow, Size,
    Theme, alignment, mouse, window,
};

use crate::graphics::motion::EASE;

/// The four durations a [`PressableFill`] transition can take, named after the
/// change that starts it.
#[derive(Debug, Clone, Copy)]
pub struct FillDurations {
    /// The pointer entered while unpressed.
    pub hover_in: Duration,
    /// The pointer left without pressing.
    pub hover_out: Duration,
    /// A press started or ended.
    pub press: Duration,
    /// The colours themselves changed (for example, a tile became selected).
    pub paint: Duration,
}

impl FillDurations {
    /// A single duration for every transition.
    pub const fn uniform(duration: Duration) -> Self {
        Self {
            hover_in: duration,
            hover_out: duration,
            press: duration,
            paint: duration,
        }
    }
}

/// A pressable fill: the content it holds, the colours it eases between, and
/// the box it is drawn in.
pub struct PressableFill<'a, Message> {
    content: Element<'a, Message>,
    rest: Color,
    hover: Color,
    press: Color,
    wash: (Option<Color>, Option<Color>),
    border: Border,
    width: Length,
    height: Length,
    padding: Padding,
    hit_padding: Padding,
    content_align_y: alignment::Vertical,
    durations: FillDurations,
    opacity: f32,
    enabled: bool,
    on_press: Option<Message>,
}

impl<'a, Message> PressableFill<'a, Message> {
    /// A fill holding `content`: transparent in every state, no border,
    /// enabled, a 100ms ease.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            rest: Color::TRANSPARENT,
            hover: Color::TRANSPARENT,
            press: Color::TRANSPARENT,
            wash: (None, None),
            border: Border::default(),
            width: Length::Fill,
            height: Length::Shrink,
            padding: Padding::ZERO,
            hit_padding: Padding::ZERO,
            content_align_y: alignment::Vertical::Center,
            durations: FillDurations::uniform(Duration::from_millis(100)),
            opacity: 1.0,
            enabled: true,
            on_press: None,
        }
    }

    /// The fill colour while neither hovered nor pressed.
    pub fn rest(mut self, rest: Color) -> Self {
        self.rest = rest;
        self
    }

    /// The fill colour while hovered.
    pub fn hover(mut self, hover: Color) -> Self {
        self.hover = hover;
        self
    }

    /// The fill colour while pressed.
    pub fn press(mut self, press: Color) -> Self {
        self.press = press;
        self
    }

    /// Optional wash rectangle layered over the fill for hovered and pressed states.
    pub fn wash(mut self, hover: Color, press: Color) -> Self {
        self.wash = (Some(hover), Some(press));
        self
    }

    /// The border colour, width and radius.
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

    /// How long every colour transition takes.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.durations = FillDurations::uniform(duration);
        self
    }

    /// Separate durations for hover-in, hover-out, press and paint transitions.
    pub fn durations(mut self, durations: FillDurations) -> Self {
        self.durations = durations;
        self
    }

    /// The opacity multiplier applied to the fill, wash and border.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Whether the control takes pointer input at all.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The message published on a click.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    fn hit_bounds(&self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            x: bounds.x + self.hit_padding.left,
            y: bounds.y + self.hit_padding.top,
            width: (bounds.width - self.hit_padding.x()).max(0.0),
            height: (bounds.height - self.hit_padding.y()).max(0.0),
        }
    }

    /// The fill, wash and border at `hovered` / `pressed`, before the fade.
    fn paint(&self, hovered: bool, pressed: bool) -> Paint {
        let fill = if pressed {
            self.press
        } else if hovered {
            self.hover
        } else {
            self.rest
        };

        let wash = if pressed {
            self.wash.1
        } else if hovered {
            self.wash.0
        } else {
            None
        };

        Paint {
            fill: fade(fill, self.opacity),
            wash: wash.map(|wash| fade(wash, self.opacity)),
            border: fade(self.border.color, self.opacity),
        }
    }
}

/// The resolved colours a [`PressableFill`] draws for one pointer state.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Paint {
    fill: Color,
    wash: Option<Color>,
    border: Color,
}

impl Paint {
    const CLEAR: Self = Self {
        fill: Color::TRANSPARENT,
        wash: None,
        border: Color::TRANSPARENT,
    };

    fn mix(self, to: Self, fraction: f32) -> Self {
        Self {
            fill: mix(self.fill, to.fill, fraction),
            wash: match (self.wash, to.wash) {
                (Some(from), Some(to)) => Some(mix(from, to, fraction)),
                (Some(from), None) => Some(fade(from, 1.0 - fraction)),
                (None, Some(to)) => Some(fade(to, fraction)),
                (None, None) => None,
            },
            border: mix(self.border, to.border, fraction),
        }
    }
}

#[derive(Debug)]
struct State {
    from: Paint,
    to: Paint,
    fraction: Animation<f32>,
    current: Paint,
    pressed: bool,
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
        let hit = self.hit_bounds(layout.bounds());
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
                    let duration = match state.last {
                        Some(last) if last == pointer && target != state.to => self.durations.paint,
                        Some((_, was_pressed)) if was_pressed != state.pressed => {
                            self.durations.press
                        }
                        Some((was_hovered, _)) if !was_hovered && hovered => {
                            self.durations.hover_in
                        }
                        _ if target != state.to => self.durations.paint,
                        _ => self.durations.hover_out,
                    };

                    state.from = state.current;
                    state.to = target;
                    state.fraction = Animation::new(0.0)
                        .duration(duration)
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
        if self.enabled && cursor.is_over(self.hit_bounds(layout.bounds())) {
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

            if let Some(wash) = paint.wash {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: Border {
                            radius: self.border.radius,
                            ..Border::default()
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Background::Color(wash),
                );
            }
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

/// Centres `content` horizontally inside a full-width container.
pub fn centred<'a, Message>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message>
where
    Message: 'a,
{
    container(content).center_x(Length::Fill).into()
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

    #[test]
    fn a_press_outranks_a_hover_which_outranks_the_rest() {
        let fill = fill();

        assert_eq!(fill.paint(false, false).fill, REST);
        assert_eq!(fill.paint(true, false).fill, HOVER);
        assert_eq!(fill.paint(true, true).fill, PRESS);
        assert_eq!(fill.paint(false, true).fill, PRESS);
    }

    #[test]
    fn the_opacity_multiplies_into_the_fill() {
        let fill = fill().opacity(0.6);

        assert!((fill.paint(false, false).fill.a - 0.6).abs() < 0.001);
    }

    #[test]
    fn wash_tracks_hover_and_press_with_opacity() {
        let fill = fill().wash(HOVER, PRESS).opacity(0.5);

        assert!(fill.paint(false, false).wash.is_none());
        let hover = fill.paint(true, false).wash.expect("hover wash");
        assert!((hover.a - 0.5).abs() < 0.001);
        let press = fill.paint(true, true).wash.expect("press wash");
        assert!((press.a - 0.5).abs() < 0.001);
    }
}
