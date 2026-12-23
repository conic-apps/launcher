// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/checkbox.slint`: the tick box of the add-account dialog's profile
//! list.
//!
//! A widget of its own rather than a styled [`iced::widget::checkbox()`]: the box
//! is an 18x18 square with a 1.5px hairline and a 4px corner, filled with the
//! pinned Latte lavender when checked, and it animates both its fill and its
//! hairline over 150ms. A `checkbox::Style` is handed the widget's status and
//! nothing to interpolate with, so the animation needs a widget that owns its
//! own `State`.
//!
//! The tick is drawn as geometry: it is an L of two 2px bars turned 45° inside
//! the box, which a quad cannot express.

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::{Duration, Instant};
use iced::{
    Background, Border, Color, Degrees, Element, Event, Length, Point, Rectangle, Shadow, Size,
    Theme, Vector, mouse, window,
};

use crate::graphics::theme::Tokens;

/// The box the `.slint` component hard-codes, and the area whose hover it
/// reports.
const SIZE: f32 = 18.0;

const RADIUS: f32 = 4.0;

/// The only 1.5px hairline among the controls; every other one is 1px.
const BORDER_WIDTH: f32 = 1.5;

/// `animate background, border-color { duration: 150ms; easing: ease; }`.
const DURATION: Duration = Duration::from_millis(150);

/// `opacity: root.checkbox-enabled ? 1.0 : 0.5`.
const DISABLED: f32 = 0.5;

/// The `.slint` file spells the tick as a 5x9 rectangle holding two 2px bars —
/// one down its right edge, one along its bottom — turned 45° about its centre.
const TICK_WIDTH: f32 = 5.0;
const TICK_HEIGHT: f32 = 9.0;
const TICK_BAR: f32 = 2.0;

/// `y: (parent.height - self.height) / 2 - 1px`. `x` is left unset in the
/// `.slint` file, which centres the tick horizontally.
const TICK_X: f32 = (SIZE - TICK_WIDTH) / 2.0;
const TICK_Y: f32 = (SIZE - TICK_HEIGHT) / 2.0 - 1.0;

/// The bars are `background: #fff` in the `.slint` file.
const TICK_COLOR: Color = Color::WHITE;

/// CSS `ease`, which is what Slint's `easing: ease` means.
const EASE: Easing = Easing::Custom(css_ease);

/// A tick box.
pub struct Checkbox<Message> {
    tokens: Tokens,
    checked: bool,
    checkbox_enabled: bool,
    on_toggle: Option<Message>,
}

impl<Message> Checkbox<Message> {
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            checked: false,
            checkbox_enabled: true,
            on_toggle: None,
        }
    }

    /// `checked`.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// `checkbox-enabled`: a disabled box keeps its 18x18 area but neither
    /// hovers nor reports a click, the way a disabled `TouchArea` behaves.
    pub fn checkbox_enabled(mut self, checkbox_enabled: bool) -> Self {
        self.checkbox_enabled = checkbox_enabled;
        self
    }

    /// The message `toggled` reports. The box never changes `checked` itself:
    /// the `.slint` property is an input, and its caller drives the selection
    /// from the whole row.
    pub fn on_toggle(mut self, message: Message) -> Self {
        self.on_toggle = Some(message);
        self
    }

    /// `background: root.checked ? Theme.latte-lavender : transparent`.
    fn fill(&self) -> Color {
        if self.checked {
            self.tokens.latte_lavender
        } else {
            Color::TRANSPARENT
        }
    }

    /// `border-color: root.checked ? latte-lavender : hover.has-hover ?
    /// subtext-0 : overlay-0`.
    fn border_color(&self, hovered: bool) -> Color {
        if self.checked {
            self.tokens.latte_lavender
        } else if hovered {
            self.tokens.subtext_0
        } else {
            self.tokens.overlay_0
        }
    }
}

#[derive(Debug)]
struct State {
    /// The two `animate`d properties reach different colours, so each fades on
    /// its own.
    background: Fade,
    border: Fade,
    /// The last interpolated colours, kept because `draw` has no `Instant` to
    /// interpolate with.
    painted: Painted,
    /// Latched between the press and the release, so a drag away from the box
    /// cancels the click the way `TouchArea` does.
    pressed: bool,
    last: Option<(bool, bool)>,
}

#[derive(Debug)]
struct Painted {
    background: Color,
    border: Color,
}

impl State {
    fn new(fill: Color, border: Color) -> Self {
        Self {
            background: Fade::new(fill),
            border: Fade::new(border),
            painted: Painted {
                background: fill,
                border,
            },
            pressed: false,
            last: None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Checkbox<Message>
where
    Renderer: geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(SIZE), Length::Fixed(SIZE))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fixed(SIZE),
            Length::Fixed(SIZE),
            Size::new(SIZE, SIZE),
        ))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.fill(), self.border_color(false)))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = self.checkbox_enabled && cursor.is_over(bounds);

        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed
                    && hovered
                    && let Some(message) = self.on_toggle.take()
                {
                    shell.publish(message);
                }

                state.pressed = false;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.background.go(self.fill(), *now);
                state.border.go(self.border_color(hovered), *now);
                state.last = Some((hovered, state.pressed));

                if state.background.is_animating(*now) || state.border.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        if state.last != Some((hovered, state.pressed)) {
            shell.request_redraw();
        }

        let now = Instant::now();

        state.painted = Painted {
            background: state.background.value(now),
            border: state.border.value(now),
        };
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.checkbox_enabled && cursor.is_over(layout.bounds()) {
            mouse::Interaction::None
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
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let opacity = if self.checkbox_enabled { 1.0 } else { DISABLED };

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: alpha(state.painted.border, opacity),
                    width: BORDER_WIDTH,
                    radius: Radius::from(RADIUS),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(alpha(state.painted.background, opacity)),
        );

        if self.checked {
            draw_tick(renderer, bounds, alpha(TICK_COLOR, opacity));
        }
    }
}

/// `if root.checked: glyph := Rectangle { … transform-rotation: 45deg }`.
fn draw_tick<Renderer>(renderer: &mut Renderer, bounds: Rectangle, color: Color)
where
    Renderer: geometry::Renderer,
{
    // A frame's coordinates are the renderer's, so the box's origin is carried
    // in by hand; the glyph then sits at its own centre inside it.
    let mut frame = geometry::Frame::new(renderer, bounds.size());
    frame.translate(Vector::new(
        TICK_X + TICK_WIDTH / 2.0,
        TICK_Y + TICK_HEIGHT / 2.0,
    ));
    frame.rotate(Degrees(45.0));

    let half = Vector::new(TICK_WIDTH / 2.0, TICK_HEIGHT / 2.0);

    frame.fill_rectangle(
        Point::new(half.x - TICK_BAR, -half.y),
        Size::new(TICK_BAR, TICK_HEIGHT),
        color,
    );
    frame.fill_rectangle(
        Point::new(-half.x, half.y - TICK_BAR),
        Size::new(TICK_WIDTH, TICK_BAR),
        color,
    );

    let geometry = frame.into_geometry();
    renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
        renderer.draw_geometry(geometry);
    });
}

impl<'a, Message, Renderer> From<Checkbox<Message>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: geometry::Renderer + 'a,
{
    fn from(checkbox: Checkbox<Message>) -> Self {
        Self::new(checkbox)
    }
}

/// One property the `.slint` file `animate`s between colours.
#[derive(Debug)]
struct Fade {
    from: Color,
    to: Color,
    /// `0` at `from`, `1` at `to`.
    progress: Animation<f32>,
}

impl Fade {
    fn new(color: Color) -> Self {
        Self {
            from: color,
            to: color,
            progress: Animation::new(0.0).duration(DURATION).easing(EASE),
        }
    }

    /// Starts a fade towards `color` unless it is already the destination.
    /// Slint restarts the 150ms from the colour on screen, so the interrupted
    /// value becomes the new start rather than the animation being resumed: a
    /// fresh [`Animation`] is what lets it run from `0` again.
    fn go(&mut self, color: Color, now: Instant) {
        if color == self.to {
            return;
        }

        self.from = self.value(now);
        self.to = color;
        self.progress = Animation::new(0.0).duration(DURATION).easing(EASE);
        self.progress.go_mut(1.0, now);
    }

    fn value(&self, now: Instant) -> Color {
        let progress = self.progress.interpolate_with(|value| value, now);

        mix(self.from, self.to, progress)
    }

    fn is_animating(&self, now: Instant) -> bool {
        self.progress.is_animating(now)
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

/// The colour `t` of the way from `from` to `to`, weighed by the alphas the way
/// Slint's `Color` interpolation is: fading to `transparent` keeps the hue and
/// ramps the alpha instead of darkening through black.
fn mix(from: Color, to: Color, t: f32) -> Color {
    let normal_weight = 2.0 * t - 1.0;
    let alpha_distance = to.a - from.a;
    let weight_by_distance = normal_weight * alpha_distance;

    let combined_weight = if weight_by_distance == -1.0 {
        normal_weight
    } else {
        (normal_weight + alpha_distance) / (1.0 + weight_by_distance)
    };
    let channels = (combined_weight + 1.0) / 2.0;

    Color {
        r: lerp(to.r, from.r, channels),
        g: lerp(to.g, from.g, channels),
        b: lerp(to.b, from.b, channels),
        a: lerp(to.a, from.a, t),
    }
}

/// `first` at `t == 1`, `second` at `t == 0`, the factor order Sass's `mix`
/// lerps its channels with.
fn lerp(first: f32, second: f32, t: f32) -> f32 {
    (first * t + second * (1.0 - t)).clamp(0.0, 1.0)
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

        if bezier(mid, X1, X2) < x {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn box_with(checked: bool, enabled: bool) -> Checkbox<()> {
        Checkbox::new(Tokens::default())
            .checked(checked)
            .checkbox_enabled(enabled)
    }

    /// The `.slint` component hard-codes 18x18 — both the box and the area its
    /// `TouchArea` covers — with a 4px corner under a 1.5px hairline.
    #[test]
    fn the_box_keeps_its_measured_geometry() {
        assert_eq!(SIZE, 18.0);
        assert_eq!(RADIUS, 4.0);
        assert_eq!(BORDER_WIDTH, 1.5);
    }

    #[test]
    fn an_unchecked_box_is_empty_with_a_hairline_that_lights_up_on_hover() {
        let tokens = Tokens::default();
        let checkbox = box_with(false, true);

        assert_eq!(checkbox.fill(), Color::TRANSPARENT);
        assert_eq!(checkbox.border_color(false), tokens.overlay_0);
        assert_eq!(checkbox.border_color(true), tokens.subtext_0);
    }

    #[test]
    fn a_checked_box_is_filled_with_the_pinned_latte_lavender() {
        let tokens = Tokens::default();
        let checkbox = box_with(true, true);

        assert_eq!(checkbox.fill(), tokens.latte_lavender);
        assert_eq!(checkbox.border_color(false), tokens.latte_lavender);
        assert_eq!(checkbox.border_color(true), tokens.latte_lavender);
    }

    #[test]
    fn a_fade_lands_on_its_colour_after_150ms() {
        let start = Instant::now();
        let target = Tokens::default().latte_lavender;

        let mut fade = Fade::new(Color::TRANSPARENT);
        fade.go(target, start);

        assert!(fade.is_animating(start));
        assert_eq!(fade.value(start + DURATION), target);
        assert!(!fade.is_animating(start + DURATION));
    }

    /// Slint interpolates colours the way Sass's `mix` does, so the fill fades
    /// out as lavender thinning to nothing rather than darkening through black.
    #[test]
    fn fading_out_keeps_the_hue_instead_of_darkening() {
        let lavender = Tokens::default().latte_lavender;
        let halfway = mix(lavender, Color::TRANSPARENT, 0.5);

        assert_eq!(halfway.r, lavender.r);
        assert_eq!(halfway.g, lavender.g);
        assert_eq!(halfway.b, lavender.b);
        assert_eq!(halfway.a, 0.5);
    }

    /// The tick sits 6.5px from the left because the `.slint` file leaves its
    /// `x` unset, which centres it, and one pixel above the middle.
    #[test]
    fn the_tick_sits_where_the_slint_geometry_puts_it() {
        assert_eq!(TICK_X, 6.5);
        assert_eq!(TICK_Y, 3.5);
    }
}
