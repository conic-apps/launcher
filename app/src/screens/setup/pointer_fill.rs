// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The wizard's own pressable fills: a `Rectangle` with a `TouchArea`, whose
//! `background` eases between a resting, a hovered and a pressed colour.
//!
//! The wizard draws seven of them — the language tiles, the import buttons, the
//! footer buttons, the header's close button, the service buttons of the
//! account-add selector, and that step's two copy boxes — and they differ only in
//! their colours, sizes and durations. They are one widget here because the
//! `.slint`'s `animate background` needs a `State` of its own in iced, and seven
//! copies of that state machine is how the seven fades would drift apart.
//!
//! The `.slint` eases the *background colour*, so the port animates one colour
//! rather than a hover factor: it keeps the pair it is moving between and the
//! fraction of the way across, which is what `ThemeProvider`
//! does for the whole palette. That also carries the changes no pointer makes —
//! the language tile that becomes selected keeps its 200ms fade — through
//! [`Durations::paint`].
//!
//! Two parts of the `.slint` are the caller's because they are its colours:
//!
//! * `opacity` has no iced counterpart, so [`PointerFill::opacity`] multiplies
//!   into the fills this file draws and the caller applies the same factor to the
//!   text or icon it puts inside.
//! * The white "wash" the import and footer buttons layer *over* their fill is
//!   [`PointerFill::wash`], drawn between the fill and the content — the same
//!   order the `.slint` has it in, so the `error` variant repaints underneath it.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::Animation;
use iced::widget::container;
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Point, Rectangle, Shadow, Size,
    Theme, mouse, window,
};

use crate::graphics::motion::EASE;

/// One pressable fill: the content it holds, the colours it eases between, and
/// the box it is drawn in.
pub(crate) struct PointerFill<'a, Message> {
    content: Element<'a, Message>,
    rest: Color,
    hover: Color,
    press: Color,
    wash: (Option<Color>, Option<Color>),
    border: Border,
    width: Length,
    height: Length,
    padding: Padding,
    durations: Durations,
    opacity: f32,
    enabled: bool,
    on_press: Option<Message>,
}

/// The four durations a transition can take, named after the change that starts
/// it — the `.slint` reads its own duration from the state it is moving to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Durations {
    /// The pointer arrived, and the fill it moves to is one of `rest` / `hover`
    /// while unpressed.
    pub hover_in: Duration,
    /// The pointer left without pressing.
    pub hover_out: Duration,
    /// A press started or ended.
    pub press: Duration,
    /// The colours themselves changed — a tile became selected, a view swapped —
    /// with the pointer where it was.
    pub paint: Duration,
}

impl Durations {
    /// A single duration for every transition, which is what the `.slint` files
    /// with a plain `animate background { duration: 100ms }` mean.
    pub const fn uniform(duration: Duration) -> Self {
        Self {
            hover_in: duration,
            hover_out: duration,
            press: duration,
            paint: duration,
        }
    }
}

impl<'a, Message> PointerFill<'a, Message> {
    /// A fill holding `content`, transparent at rest and 40×40 until a builder
    /// says otherwise.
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
            durations: Durations::uniform(Duration::from_millis(100)),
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

    /// The wash rectangle layered over the fill: hovered and pressed.
    pub fn wash(mut self, hover: Color, press: Color) -> Self {
        self.wash = (Some(hover), Some(press));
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

    /// The four fades.
    pub fn durations(mut self, durations: Durations) -> Self {
        self.durations = durations;
        self
    }

    /// `opacity: inactive ? 0.7 : 1.0`, multiplied into the fills and the wash.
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

    /// The fill and the wash at `hovered` / `pressed`, before the fade.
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
        }
    }
}

/// The two colours a [`PointerFill`] draws, resolved for one pointer state.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Paint {
    fill: Color,
    wash: Option<Color>,
}

impl Paint {
    const CLEAR: Self = Self {
        fill: Color::TRANSPARENT,
        wash: None,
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
        }
    }
}

#[derive(Debug)]
struct State {
    /// The colour the running transition started at and the one it is heading
    /// for; when it has finished they are equal and `fraction` is 1.
    from: Paint,
    to: Paint,
    fraction: Animation<f32>,
    /// The paint `draw` should reach for, kept because `draw` has no `Instant`.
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

    fn progress(&self, now: iced::time::Instant) -> f32 {
        self.fraction.interpolate_with(|fraction| fraction, now)
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for PointerFill<'_, Message>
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
        let content = content.move_to(Point::new(
            self.padding.left + (inner.width - content_size.width) / 2.0,
            self.padding.top + (inner.height - content_size.height) / 2.0,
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
            self.content.as_widget_mut().operate(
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
        renderer: &iced::Renderer,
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
                let target = self.paint(hovered, state.pressed);
                let pointer = (hovered, state.pressed);

                if target != state.to || state.last != Some(pointer) {
                    let duration = match state.last {
                        _ if target != state.to => self.durations.paint,
                        Some((_, was_pressed)) if was_pressed != state.pressed => {
                            self.durations.press
                        }
                        Some((was_hovered, _)) if !was_hovered && hovered => {
                            self.durations.hover_in
                        }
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
        state.current = state.from.mix(state.to, state.progress(now));

        self.content.as_widget_mut().update(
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
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.enabled && cursor.is_over(layout.bounds()) {
            mouse::Interaction::None
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let paint = tree.state.downcast_ref::<State>().current;

        if paint != Paint::CLEAR {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: self.border,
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
        } else if self.border.width > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: self.border,
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(Color::TRANSPARENT),
            );
        }

        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            _theme,
            style,
            layout.children().next().unwrap(),
            cursor,
            viewport,
        );
    }
}

impl<'a, Message> From<PointerFill<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(fill: PointerFill<'a, Message>) -> Self {
        Element::new(fill)
    }
}

/// A fill whose content is centred in the box, which is what every one of the
/// wizard's own buttons does with its label.
pub(super) fn centred<'a, Message>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message>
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
