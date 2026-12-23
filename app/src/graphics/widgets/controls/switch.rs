// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/switch.slint`: the toggle every settings row ends with.
//!
//! A widget of its own rather than a styled [`iced::widget::toggler()`]: the track
//! animates its fill between three colours (the hover veil is a colour of its
//! own, not a lightened track), the thumb travels while it fades and scales by
//! the pointer's state, and the outline is a wider rectangle behind the track
//! whose 1px stroke falls outside the track's box. A `toggler::Style` carries
//! none of that: no animation, and its border belongs to the track itself.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::{Duration, Instant};
use iced::{
    Background, Border, Color, Element, Event, Length, Rectangle, Shadow, Size, Theme,
    Transformation, mouse, window,
};

use crate::graphics::theme::Tokens;

/// The root ends on the outline's right edge, so the painted control lines up
/// with the other trailing controls in a settings row; the space left of the
/// track keeps it apart from its label.
const WIDTH: f32 = 39.0;
const HEIGHT: f32 = 16.0;

const TRACK_X: f32 = 6.0;
const TRACK_WIDTH: f32 = 32.0;

/// The outline is a larger rectangle behind the track: the stroke is drawn
/// outside the 32x16 box without taking part in the layout.
const OUTLINE_X: f32 = 5.0;
const OUTLINE_Y: f32 = -1.0;
const OUTLINE_WIDTH: f32 = 34.0;
const OUTLINE_HEIGHT: f32 = 18.0;
const OUTLINE_RADIUS: f32 = 9.0;
const OUTLINE_STROKE: f32 = 1.0;

/// The thumb, and the two ends of its travel inside the track.
const THUMB_SIZE: f32 = 10.5;
const THUMB_OFF_X: f32 = 3.0;
const THUMB_ON_X: f32 = 19.0;

/// `border-radius: 200px` on a 10.5px square: a circle, which every renderer
/// clamps to half the shortest side.
const THUMB_RADIUS: f32 = 200.0;

const HOVER_SCALE: f32 = 1.1;
const PRESSED_SCALE: f32 = 0.85;
const RESTING_SCALE: f32 = 1.0;

/// `animate … { duration: 300ms; easing: cubic-bezier(0, 0.6, 0.32, 0.99) }`.
const DURATION: Duration = Duration::from_millis(300);
const EASING: Easing = Easing::Custom(ease);

/// `#ffffff14`: white at 8%, laid over the track while it is hovered. The
/// `.slint` file writes the literal rather than a `Theme` token.
const HOVER_VEIL: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 20.0 / 255.0,
};
/// `#ffffff`, the thumb of a checked switch, as a literal in the `.slint` file.
const THUMB_CHECKED: Color = Color::WHITE;

/// A toggle switch.
pub struct Switch<Message> {
    tokens: Tokens,
    checked: bool,
    on_toggle: Option<Message>,
}

impl<Message> Switch<Message> {
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            checked: false,
            on_toggle: None,
        }
    }

    /// `checked`. The `.slint` property is `in-out` and the switch flips it
    /// itself; the port reports `toggled` and takes the value back, the way
    /// [`iced::widget::toggler()`] does, so the caller stays the one that holds
    /// the setting.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// The message `toggled` reports. The `.slint` component also clears the
    /// focused text field here, which is the screen's `FocusManager` to own.
    pub fn on_toggle(mut self, message: Message) -> Self {
        self.on_toggle = Some(message);
        self
    }

    /// `background: root.checked ? toggle-switch-active : touch.has-hover ?
    /// #ffffff14 : toggle-switch-background`.
    fn track(&self, hovered: bool) -> Color {
        if self.checked {
            self.tokens.toggle_switch_active
        } else if hovered {
            HOVER_VEIL
        } else {
            self.tokens.toggle_switch_background
        }
    }

    /// `background: root.checked ? #ffffff : toggle-switch-button`.
    fn thumb(&self) -> Color {
        if self.checked {
            THUMB_CHECKED
        } else {
            self.tokens.toggle_switch_button
        }
    }

    fn thumb_x(&self) -> f32 {
        if self.checked {
            THUMB_ON_X
        } else {
            THUMB_OFF_X
        }
    }
}

#[derive(Debug)]
struct State {
    track: Fade,
    thumb: Fade,
    /// The travel and the press/hover scale are their own axes: a thumb that is
    /// neither hovered nor pressed slides back to `x: 3` at 300ms.
    thumb_travel: Animation<f32>,
    thumb_scale: Animation<f32>,
    /// The last interpolated values, kept because `draw` has no `Instant` to
    /// interpolate with.
    painted: Painted,
    /// Latched between the press and the release, so a drag away from the track
    /// cancels the click the way `TouchArea` does.
    pressed: bool,
    last: Option<(bool, bool)>,
}

#[derive(Debug)]
struct Painted {
    track: Color,
    thumb: Color,
    thumb_x: f32,
    scale: f32,
}

impl State {
    fn new(track: Color, thumb: Color, thumb_x: f32) -> Self {
        Self {
            track: Fade::new(track),
            thumb: Fade::new(thumb),
            thumb_travel: Animation::new(thumb_x).duration(DURATION).easing(EASING),
            thumb_scale: Animation::new(RESTING_SCALE)
                .duration(DURATION)
                .easing(EASING),
            painted: Painted {
                track,
                thumb,
                thumb_x,
                scale: RESTING_SCALE,
            },
            pressed: false,
            last: None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Switch<Message>
where
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fixed(HEIGHT))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fixed(WIDTH),
            Length::Fixed(HEIGHT),
            Size::new(WIDTH, HEIGHT),
        ))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.track(false), self.thumb(), self.thumb_x()))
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
        let hovered = cursor.is_over(track_bounds(layout.bounds()));

        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;

                    if hovered && let Some(message) = self.on_toggle.take() {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.track.go(self.track(hovered), *now);
                state.thumb.go(self.thumb(), *now);
                state.thumb_travel.go_mut(self.thumb_x(), *now);
                state.thumb_scale.go_mut(
                    if state.pressed {
                        PRESSED_SCALE
                    } else if hovered {
                        HOVER_SCALE
                    } else {
                        RESTING_SCALE
                    },
                    *now,
                );
                state.last = Some((hovered, state.pressed));

                if state.track.is_animating(*now)
                    || state.thumb.is_animating(*now)
                    || state.thumb_travel.is_animating(*now)
                    || state.thumb_scale.is_animating(*now)
                {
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
            track: state.track.value(now),
            thumb: state.thumb.value(now),
            thumb_x: state.thumb_travel.interpolate_with(|value| value, now),
            scale: state.thumb_scale.interpolate_with(|value| value, now),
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
        if cursor.is_over(track_bounds(layout.bounds())) {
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
        let tokens = &self.tokens;

        // The outline comes first: it sits behind the track, and its stroke is
        // drawn from its own edge inwards.
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x + OUTLINE_X,
                    y: bounds.y + OUTLINE_Y,
                    width: OUTLINE_WIDTH,
                    height: OUTLINE_HEIGHT,
                },
                border: Border {
                    color: if self.checked {
                        tokens.toggle_switch_active
                    } else {
                        tokens.toggle_switch_outline
                    },
                    width: OUTLINE_STROKE,
                    radius: Radius::from(OUTLINE_RADIUS),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(Color::TRANSPARENT),
        );

        renderer.fill_quad(
            renderer::Quad {
                bounds: track_bounds(bounds),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius::from(HEIGHT / 2.0),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(state.painted.track),
        );

        let thumb = Rectangle {
            x: track_bounds(bounds).x + state.painted.thumb_x,
            y: bounds.y + (HEIGHT - THUMB_SIZE) / 2.0,
            width: THUMB_SIZE,
            height: THUMB_SIZE,
        };

        // `transform-origin` is the thumb's own centre, so the press and hover
        // scales grow it in place. The `.slint` file keeps them as a scale
        // rather than a width/height pair so the two sizes cannot drift apart.
        let center = thumb.center();
        let transformation = Transformation::translate(center.x, center.y)
            * Transformation::scale(state.painted.scale)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: thumb,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: Radius::from(THUMB_RADIUS),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(state.painted.thumb),
            );
        });
    }
}

impl<'a, Message, Renderer> From<Switch<Message>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(switch: Switch<Message>) -> Self {
        Self::new(switch)
    }
}

/// The track's box, which is also the switch's hit area; the space around it
/// in the root is inert.
fn track_bounds(bounds: Rectangle) -> Rectangle {
    Rectangle {
        x: bounds.x + TRACK_X,
        y: bounds.y,
        width: TRACK_WIDTH,
        height: HEIGHT,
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
            progress: Animation::new(0.0).duration(DURATION).easing(EASING),
        }
    }

    /// Starts a fade towards `color` unless it is already the destination.
    /// Slint restarts the 300ms from the colour on screen, so the interrupted
    /// value becomes the new start rather than the animation being resumed: a
    /// fresh [`Animation`] is what lets it run from `0` again.
    fn go(&mut self, color: Color, now: Instant) {
        if color == self.to {
            return;
        }

        self.from = self.value(now);
        self.to = color;
        self.progress = Animation::new(0.0).duration(DURATION).easing(EASING);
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

/// The colour `t` of the way from `from` to `to`, weighed by the alphas the way
/// Slint's `Color` interpolation is, so the translucent hover veil mixes with
/// the opaque track instead of swallowing it.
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

/// `cubic-bezier(0, 0.6, 0.32, 0.99)`, solved for a given time fraction the way
/// a browser does.
fn ease(x: f32) -> f32 {
    const X1: f32 = 0.0;
    const Y1: f32 = 0.6;
    const X2: f32 = 0.32;
    const Y2: f32 = 0.99;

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

    fn switch_with(checked: bool) -> Switch<()> {
        Switch::new(Tokens::default()).checked(checked)
    }

    /// The root ends at the outline's right edge but leaves the track inside
    /// it, and only the track reacts to the pointer.
    #[test]
    fn the_root_ends_on_the_outline() {
        assert_eq!((WIDTH, HEIGHT), (39.0, 16.0));
        assert_eq!((TRACK_X, TRACK_WIDTH), (6.0, 32.0));
        assert_eq!(OUTLINE_X + OUTLINE_WIDTH, WIDTH);
        assert_eq!(TRACK_X + TRACK_WIDTH, WIDTH - 1.0);
    }

    #[test]
    fn an_unchecked_track_shows_the_hover_veil_under_the_pointer() {
        let tokens = Tokens::default();
        let switch = switch_with(false);

        assert_eq!(switch.track(false), tokens.toggle_switch_background);
        assert_eq!(switch.track(true), HOVER_VEIL);
        assert_eq!(switch.thumb(), tokens.toggle_switch_button);
        assert_eq!(switch.thumb_x(), 3.0);
    }

    #[test]
    fn a_checked_track_is_the_active_colour_with_a_white_thumb_at_the_end() {
        let tokens = Tokens::default();
        let switch = switch_with(true);

        assert_eq!(switch.track(false), tokens.toggle_switch_active);
        assert_eq!(switch.track(true), tokens.toggle_switch_active);
        assert_eq!(switch.thumb(), THUMB_CHECKED);
        assert_eq!(switch.thumb_x(), 19.0);
    }

    /// `#ffffff14` is white at 8%: over the track it lightens it instead of
    /// replacing it, which is what the alpha weighed mix is for.
    #[test]
    fn the_veil_lays_white_over_the_track() {
        assert_eq!(HOVER_VEIL.a, 20.0 / 255.0);

        let track = Tokens::default().toggle_switch_background;
        let halfway = mix(track, HOVER_VEIL, 0.5);

        assert!(halfway.r > track.r && halfway.r < 1.0);
    }

    /// `cubic-bezier(0, 0.6, 0.32, 0.99)` is the `.slint` file's own curve: it
    /// leaves the origin fast and settles late, unlike `ease`.
    #[test]
    fn the_slide_eases_out() {
        assert!(ease(0.0).abs() < 1e-4);
        assert!((ease(1.0) - 1.0).abs() < 1e-4);
        assert!(ease(0.5) > 0.5);
    }
}
