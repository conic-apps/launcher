// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/slider-bar.slint`: a 3.5px track, a lavender fill and a 12px thumb
//! that scales on hover and while dragging.
//!
//! A widget of its own rather than a styled
//! [`iced::widget::slider`](fn@iced::widget::slider), because
//! four of the `.slint` component's behaviours have no place in a
//! [`slider::Style`](iced::widget::slider::Style): the thumb's 200ms
//! `transform-scale`, the glide that slides the thumb from the step it was on to
//! the one a move picked, the `value-label` the tooltip shows, and a thumb
//! centred on the value — iced's handle is inset by its own radius, so it never
//! reaches either end.
//!
//! What the port does keep from iced's slider are its rules for the pointer: a
//! press inside the bounds jumps the value and starts the drag, and the moves
//! that follow land on the value a pointer at that x picks out. That mapping is
//! the `.slint` file's own `value-at`, snapped to the step the same way.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::Instant;
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Shadow, Size,
    Theme, Vector, mouse, touch, window,
};

use crate::graphics::theme::Tokens;

/// `width: 300px`.
const WIDTH: f32 = 300.0;

/// `height: 20px`, the band a press anywhere in starts a drag.
const HEIGHT: f32 = 20.0;

/// The track's and the fill's `height: 3.5px`.
const RAIL_HEIGHT: f32 = 3.5;

/// The track's and the fill's `border-radius: 10px`.
const RAIL_RADIUS: f32 = 10.0;

/// `background: #00000045`, a literal in the `.slint` track.
const TRACK: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x45 as f32 / 255.0,
};

/// `width: 12px; height: 12px`.
const THUMB_SIZE: f32 = 12.0;
/// Half the thumb, the distance its centre stops short of either end so the
/// circle never paints outside the widget.
const THUMB_INSET: f32 = THUMB_SIZE / 2.0;

/// `border-radius: 100px` on a 12px square: a circle, which every renderer
/// clamps to half the shortest side.
const THUMB_RADIUS: f32 = 100.0;

/// `opacity: root.slider-enabled ? 1.0 : 0.6`.
const DISABLED: f32 = 0.6;

const HOVERED_SCALE: f32 = 1.1;
const DRAGGING_SCALE: f32 = 0.9;
const RESTING_SCALE: f32 = 1.0;

/// The thumb's `animate transform-scale-x, transform-scale-y { duration: 200ms;
/// easing: ease }`.
const SCALE_DURATION: Duration = Duration::from_millis(200);

/// CSS `ease`, which is what Slint's `easing: ease` means.
const CSS_EASE: Easing = Easing::Custom(css_ease);

/// `lerp: 0.45`: the share of the remaining distance the glide covers in one
/// 1/60s frame.
const LERP: f32 = 0.45;

/// `abs(percent - glide-percent) <= 0.0005` ends the glide.
const GLIDE_EPSILON: f32 = 0.0005;

/// The `clamp(…, 0.004, 0.05)` on the frame time the lerp is scaled by. The
/// lower bound keeps a burst of frames from stalling the glide; the upper one
/// guards a whole-event-loop stall.
const FRAME_MIN: f32 = 0.004;
const FRAME_MAX: f32 = 0.05;

/// The tooltip's delay, offsets, edge room, padding and shadow.
const TOOLTIP_DELAY: Duration = Duration::from_millis(400);
const TOOLTIP_OFFSET_X: f32 = 14.0;
const TOOLTIP_OFFSET_Y: f32 = 20.0;
const TOOLTIP_EDGE_MARGIN: f32 = 8.0;
const TOOLTIP_PADDING_H: f32 = 10.0;
const TOOLTIP_PADDING_V: f32 = 7.0;
const TOOLTIP_RADIUS: f32 = 8.0;
const TOOLTIP_FONT_SIZE: f32 = 12.0;
const TOOLTIP_PANEL_ALPHA: f32 = 0.8;
const TOOLTIP_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x59 as f32 / 255.0);
const TOOLTIP_SHADOW_BLUR: f32 = 12.0;

/// A range slider.
pub struct SliderBar<'a, Message> {
    tokens: Tokens,
    max: i32,
    min: i32,
    step: i32,
    slider_enabled: bool,
    value_label: Cow<'a, str>,
    value: i32,
    on_change: Box<dyn Fn(i32) -> Message + 'a>,
    on_edit: Option<Message>,
}

impl<'a, Message> SliderBar<'a, Message> {
    /// A slider reporting every value the drag picks through `on_change`, which
    /// is what the `.slint` `value` property, being `in-out`, writes back.
    pub fn new(tokens: Tokens, on_change: impl Fn(i32) -> Message + 'a) -> Self {
        Self {
            tokens,
            max: 100,
            min: 0,
            step: 1,
            slider_enabled: true,
            value_label: Cow::Borrowed(""),
            value: 0,
            on_change: Box::new(on_change),
            on_edit: None,
        }
    }

    /// `max`.
    pub fn max(mut self, max: i32) -> Self {
        self.max = max;
        self
    }

    /// `min`.
    pub fn min(mut self, min: i32) -> Self {
        self.min = min;
        self
    }

    /// `step`: the ladder `value` snaps to.
    pub fn step(mut self, step: i32) -> Self {
        self.step = step;
        self
    }

    /// `slider-enabled`.
    pub fn slider_enabled(mut self, slider_enabled: bool) -> Self {
        self.slider_enabled = slider_enabled;
        self
    }

    /// `value-label`: what the tooltip says instead of the percentage, for a
    /// slider whose positions stand for values that are not evenly spread.
    pub fn value_label(mut self, value_label: impl Into<Cow<'a, str>>) -> Self {
        self.value_label = value_label.into();
        self
    }

    /// `value`.
    pub fn value(mut self, value: i32) -> Self {
        self.value = value;
        self
    }

    /// The message `edited` reports, once the drag is over. A screen saves the
    /// setting here rather than on every step of the drag.
    pub fn on_edit(mut self, message: Message) -> Self {
        self.on_edit = Some(message);
        self
    }

    /// `percent`.
    fn percent(&self) -> f32 {
        if self.max > self.min {
            ((self.value - self.min) as f32 / (self.max - self.min) as f32).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// `value-at`: the value a pointer `x` off the track's left edge picks out.
    /// A non-positive step holds the minimum, as does a degenerate range.
    fn value_at(&self, x: f32, width: f32) -> i32 {
        let travel = width - THUMB_SIZE;
        if self.max <= self.min || self.step <= 0 || travel <= 0.0 {
            return self.min;
        }

        let share = ((x - THUMB_INSET) / travel).clamp(0.0, 1.0);
        let steps = (share * (self.max - self.min) as f32 / self.step as f32).round();

        self.min + steps as i32 * self.step
    }

    /// `start-glide`: begins the slide from where the thumb is drawn, which is
    /// the step it is still resting on. A no-op while a glide is in flight.
    fn start_glide(state: &mut State, from: f32, now: Instant) {
        if !state.gliding {
            state.glide = from;
            state.last_tick = Some(now);
            state.gliding = true;
        }
    }

    /// Writes the value a pointer at `point` picks out, and reports it unless it
    /// is the one already held.
    fn pick(
        &mut self,
        state: &mut State,
        point: Point,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        // Before the write, so the new step slides from the previous one.
        Self::start_glide(state, self.percent(), Instant::now());

        let value = self.value_at(point.x - bounds.x, bounds.width);

        if value != self.value {
            self.value = value;
            shell.publish((self.on_change)(value));
        }
    }

    /// Ends a drag. The value the pointer reached still reports `edited`, the
    /// way a `cancel` does in the `.slint` area.
    fn end_drag(&mut self, state: &mut State, shell: &mut Shell<'_, Message>) {
        state.dragging = false;
        state.finger = None;
        shell.request_redraw();

        if let Some(message) = self.on_edit.take() {
            shell.publish(message);
        }
    }

    /// The tooltip's label: `value-label`, or the percentage rounded the way the
    /// `.slint` interpolation rounds it.
    fn label(&self) -> Cow<'a, str> {
        if self.value_label.is_empty() {
            Cow::Owned(format!("{}%", (self.percent() * 100.0).round() as i32))
        } else {
            self.value_label.clone()
        }
    }
}

#[derive(Debug)]
struct State {
    /// Whether a drag started on this slider is in progress. Only a press that
    /// landed on the control sets it, so a press elsewhere cannot drive it.
    dragging: bool,
    /// The finger that started the drag, so a second one cannot move it.
    finger: Option<touch::Finger>,
    /// `glide-percent`: where the thumb and the fill are drawn, between the step
    /// the value left and the one it is on.
    glide: f32,
    gliding: bool,
    /// When the glide last advanced. The lerp is scaled by the real elapsed time
    /// so the slide is framerate-independent.
    last_tick: Option<Instant>,
    scale: Animation<f32>,
    /// The scale the animation was last aimed at, so it is only re-aimed on a
    /// change.
    scale_target: f32,
    /// The last scale it projected, kept because `draw` has no `Instant` to
    /// interpolate with.
    scale_at: f32,
    /// Whether the pointer is over the slider, and when it arrived.
    hovering: bool,
    hovered_at: Option<Instant>,
    /// The pointer in the slider's layout coordinates, for the tooltip anchor.
    cursor: Option<Point>,
    /// Whether the tooltip is currently drawn.
    tooltip_shown: bool,
}

impl State {
    fn new() -> Self {
        Self {
            dragging: false,
            finger: None,
            glide: 0.0,
            gliding: false,
            last_tick: None,
            scale: Animation::new(RESTING_SCALE)
                .duration(SCALE_DURATION)
                .easing(CSS_EASE),
            scale_target: RESTING_SCALE,
            scale_at: RESTING_SCALE,
            hovering: false,
            hovered_at: None,
            cursor: None,
            tooltip_shown: false,
        }
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for SliderBar<'a, Message>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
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
        layout::atomic(limits, Length::Fixed(WIDTH), Length::Fixed(HEIGHT))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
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
        let state = tree.state.downcast_mut::<State>();

        // `slider-enabled` disables the `.slint` area, which cancels a drag in
        // flight rather than dropping the value it had reached.
        if !self.slider_enabled && state.dragging {
            self.end_drag(state, shell);
        }

        let hovered = self.slider_enabled && cursor.is_over(bounds);
        if let Some(point) = cursor.land().position() {
            state.cursor = Some(point);
        }

        if !self.slider_enabled {
            state.hovering = false;
            state.hovered_at = None;
            state.tooltip_shown = false;
        } else if hovered != state.hovering {
            state.hovering = hovered;
            if hovered {
                state.hovered_at = Some(Instant::now());
                state.tooltip_shown = false;
            } else {
                state.hovered_at = None;
                if !state.dragging {
                    state.tooltip_shown = false;
                }
            }
            shell.request_redraw();
        }

        match event {
            // The `on-track` test the `.slint` press makes is the whole 20px
            // band, so a press anywhere in the bounds starts the drag.
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if hovered && let Some(point) = cursor.position_over(bounds) {
                    state.dragging = true;
                    state.tooltip_shown = true;
                    state.cursor = Some(point);
                    shell.request_redraw();
                    shell.capture_event();
                    self.pick(state, point, bounds, shell);
                }
            }
            // `moved` follows the grabbed pointer past both ends, where the value
            // clamps to the range.
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.dragging
                    && let Some(point) = cursor.land().position()
                {
                    state.cursor = Some(point);
                    self.pick(state, point, bounds, shell);
                    shell.capture_event();
                }
                if state.tooltip_shown {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.dragging {
                    self.end_drag(state, shell);
                    if !hovered {
                        state.tooltip_shown = false;
                    }
                    shell.request_redraw();
                }
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                if self.slider_enabled && bounds.contains(*position) {
                    state.dragging = true;
                    state.finger = Some(*id);
                    shell.capture_event();
                    self.pick(state, *position, bounds, shell);
                }
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                if state.dragging && state.finger == Some(*id) {
                    self.pick(state, *position, bounds, shell);
                    shell.capture_event();
                }
            }
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => {
                if state.dragging && state.finger == Some(*id) {
                    self.end_drag(state, shell);
                }
            }
            // A drag whose release never arrives — the pointer left the window —
            // ends here, so the reached value still reports `edited`.
            Event::Window(window::Event::Unfocused) if state.dragging => {
                self.end_drag(state, shell);
            }
            _ => {}
        }

        // The hover and the drag change on the events above and neither
        // publishes a message of its own, so the scale is aimed here and
        // advanced on the frames the aim asks for.
        aim(state, hovered, shell);

        if !state.tooltip_shown
            && state.hovering
            && !state.dragging
            && let Some(hovered_at) = state.hovered_at
        {
            let now = Instant::now();
            if now.duration_since(hovered_at) >= TOOLTIP_DELAY {
                state.tooltip_shown = true;
                shell.request_redraw();
            } else {
                shell.request_redraw_at(hovered_at + TOOLTIP_DELAY);
            }
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            self.advance(state, *now, shell);
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.slider_enabled && cursor.is_over(layout.bounds()) {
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
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let tokens = &self.tokens;

        // `shown-percent`.
        let shown = if state.gliding {
            state.glide
        } else {
            self.percent()
        };
        let travel = (bounds.width - THUMB_SIZE).max(0.0);
        let thumb_x = bounds.x + THUMB_INSET + shown * travel;
        let fill = if shown > 0.0 { thumb_x - bounds.x } else { 0.0 };
        let opacity = if self.slider_enabled { 1.0 } else { DISABLED };

        // Slint's default `y` centres an element in its parent: the rail sits in
        // the middle of the 20px band and the thumb is centred on it.
        let rail_y = bounds.y + (bounds.height - RAIL_HEIGHT) / 2.0;

        renderer.fill_quad(
            quad(bounds.x, rail_y, bounds.width, RAIL_HEIGHT, RAIL_RADIUS),
            fade(TRACK, opacity),
        );

        if fill > 0.0 {
            renderer.fill_quad(
                quad(bounds.x, rail_y, fill, RAIL_HEIGHT, RAIL_RADIUS),
                fade(tokens.lavender, opacity),
            );
        }

        // The thumb's centre travels inside the rail, keeping the circle inside
        // the widget at both ends. Its scale is about that centre: animating
        // its size instead would re-target the height from the width every
        // frame and make the dot grow wide before it grows tall.
        let size = THUMB_SIZE * state.scale_at;
        let center = Point::new(thumb_x, bounds.y + bounds.height / 2.0);

        renderer.fill_quad(
            quad(
                center.x - size / 2.0,
                center.y - size / 2.0,
                size,
                size,
                THUMB_RADIUS,
            ),
            fade(tokens.lavender, opacity),
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        _layout: Layout<'b>,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = tree.state.downcast_ref::<State>();
        if !self.slider_enabled || !state.tooltip_shown {
            return None;
        }
        let cursor = state.cursor? + translation;
        let label: Element<'b, Message, Theme, Renderer> = iced::widget::text(self.label())
            .size(Pixels(TOOLTIP_FONT_SIZE))
            .font(self.tokens.body_font())
            .color(self.tokens.default_text_color)
            .wrapping(Wrapping::None)
            .into();
        let label_tree = Tree::new(&label);

        Some(overlay::Element::new(Box::new(SliderTooltip {
            tokens: self.tokens,
            label,
            label_tree,
            cursor,
            panel: Rectangle::default(),
        })))
    }
}

/// The value tooltip, anchored to the pointer the way `TooltipOverlay` is.
struct SliderTooltip<'a, Message, Renderer> {
    tokens: Tokens,
    label: Element<'a, Message, Theme, Renderer>,
    label_tree: Tree,
    cursor: Point,
    panel: Rectangle,
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer>
    for SliderTooltip<'_, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let label = self.label.as_widget_mut().layout(
            &mut self.label_tree,
            renderer,
            &layout::Limits::new(Size::ZERO, Size::INFINITE),
        );
        let label_size = label.size();
        let panel_width = label_size.width + 2.0 * TOOLTIP_PADDING_H;
        let panel_height = label_size.height + 2.0 * TOOLTIP_PADDING_V;

        let flip_x =
            self.cursor.x + TOOLTIP_OFFSET_X + panel_width > bounds.width - TOOLTIP_EDGE_MARGIN;
        let flip_y =
            self.cursor.y + TOOLTIP_OFFSET_Y + panel_height > bounds.height - TOOLTIP_EDGE_MARGIN;

        let max_x = (bounds.width - panel_width - TOOLTIP_EDGE_MARGIN).max(TOOLTIP_EDGE_MARGIN);
        let max_y = (bounds.height - panel_height - TOOLTIP_EDGE_MARGIN).max(TOOLTIP_EDGE_MARGIN);

        let x = if flip_x {
            self.cursor.x - TOOLTIP_OFFSET_X - panel_width
        } else {
            self.cursor.x + TOOLTIP_OFFSET_X
        }
        .clamp(TOOLTIP_EDGE_MARGIN, max_x);
        let y = if flip_y {
            self.cursor.y - TOOLTIP_OFFSET_Y - panel_height
        } else {
            self.cursor.y + TOOLTIP_OFFSET_Y
        }
        .clamp(TOOLTIP_EDGE_MARGIN, max_y);

        let panel = Rectangle::new(Point::new(x, y), Size::new(panel_width, panel_height));
        self.panel = panel;

        let label = label.move_to(Point::new(
            panel.x + TOOLTIP_PADDING_H,
            panel.y + TOOLTIP_PADDING_V,
        ));

        layout::Node::with_children(bounds, vec![label])
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let mut background = self.tokens.surface_2;
        background.a = TOOLTIP_PANEL_ALPHA;
        renderer.fill_quad(
            renderer::Quad {
                bounds: self.panel,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: TOOLTIP_RADIUS.into(),
                },
                shadow: Shadow {
                    color: TOOLTIP_SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: TOOLTIP_SHADOW_BLUR,
                },
                snap: true,
            },
            Background::Color(background),
        );

        if let Some(child) = layout.children().next() {
            self.label.as_widget().draw(
                &self.label_tree,
                renderer,
                theme,
                style,
                child,
                cursor,
                &self.panel,
            );
        }
    }
}

/// `transform-scale: dragging ? 0.9 : has-hover ? 1.1 : 1.0`.
fn aim<Message>(state: &mut State, hovered: bool, shell: &mut Shell<'_, Message>) {
    let target = if state.dragging {
        DRAGGING_SCALE
    } else if hovered {
        HOVERED_SCALE
    } else {
        RESTING_SCALE
    };

    if target != state.scale_target {
        state.scale.go_mut(target, Instant::now());
        state.scale_target = target;
        shell.request_redraw();
    }
}

impl<Message> SliderBar<'_, Message> {
    /// Advances the thumb's scale and the glide by the frame that just elapsed.
    fn advance(&self, state: &mut State, now: Instant, shell: &mut Shell<'_, Message>) {
        state.scale_at = state.scale.interpolate_with(|scale| scale, now);

        if state.scale.is_animating(now) {
            shell.request_redraw();
        }

        if !state.gliding {
            return;
        }

        let target = self.percent();
        let elapsed = state.last_tick.map_or(FRAME_MIN, |last| {
            (now - last).as_secs_f32().clamp(FRAME_MIN, FRAME_MAX)
        });

        state.glide += (target - state.glide) * (1.0 - (1.0 - LERP).powf(elapsed * 60.0));
        state.last_tick = Some(now);

        if (target - state.glide).abs() <= GLIDE_EPSILON {
            state.glide = target;
            state.gliding = false;
        } else {
            shell.request_redraw();
        }
    }
}

impl<'a, Message, Renderer> From<SliderBar<'a, Message>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(slider: SliderBar<'a, Message>) -> Self {
        Element::new(slider)
    }
}

fn quad(x: f32, y: f32, width: f32, height: f32, radius: f32) -> renderer::Quad {
    renderer::Quad {
        bounds: Rectangle::new(Point::new(x, y), Size::new(width, height)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(radius),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// `opacity`, which iced has no per-widget counterpart for: the colors carry it.
fn fade(mut color: Color, opacity: f32) -> Color {
    color.a *= opacity;
    color
}

/// CSS `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`, solved for a given time
/// fraction the way a browser does.
///
/// `widgets/controls/button.rs` and `widgets/controls/progress.rs` carry the same curve; it
/// is private there, and `widgets/` is where a third copy would go instead.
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

#[cfg(test)]
mod tests {
    use super::*;

    fn slider(min: i32, max: i32, step: i32, value: i32) -> SliderBar<'static, i32> {
        SliderBar::new(Tokens::default(), |value| value)
            .min(min)
            .max(max)
            .step(step)
            .value(value)
    }

    /// `value-at` snaps to the step, so the thumb rests exactly on one however
    /// the pointer places it between two.
    #[test]
    fn a_pointer_snaps_to_the_nearest_step() {
        let slider = slider(0, 100, 5, 0);
        let width = 300.0;

        assert_eq!(slider.value_at(0.0, width), 0);
        assert_eq!(slider.value_at(150.0, width), 50);
        assert_eq!(slider.value_at(157.0, width), 50);
        assert_eq!(slider.value_at(160.0, width), 55);
        assert_eq!(slider.value_at(width, width), 100);
    }

    /// A move past either end clamps to the range: `moved` keeps following the
    /// grabbed pointer once the drag has left the band.
    #[test]
    fn a_pointer_past_an_end_clamps_to_it() {
        let slider = slider(0, 100, 5, 0);

        assert_eq!(slider.value_at(-40.0, 300.0), 0);
        assert_eq!(slider.value_at(340.0, 300.0), 100);
    }

    /// A non-positive step, and a range with nothing in it, both hold the
    /// minimum rather than dividing by zero.
    #[test]
    fn a_degenerate_ladder_holds_the_minimum() {
        assert_eq!(slider(0, 100, 0, 0).value_at(150.0, 300.0), 0);
        assert_eq!(slider(40, 40, 1, 40).value_at(150.0, 300.0), 40);
    }

    /// `percent` is what the fill and the thumb are placed with.
    #[test]
    fn percent_stays_between_zero_and_one() {
        assert_eq!(slider(0, 100, 1, 25).percent(), 0.25);
        assert_eq!(slider(0, 100, 1, 250).percent(), 1.0);
        assert_eq!(slider(0, 100, 1, -5).percent(), 0.0);
        assert_eq!(slider(0, 0, 1, 0).percent(), 0.0);
    }

    /// The tooltip says the percentage unless its owner hands it a label, which
    /// is how a slider over a ladder of rates reads out the rate.
    #[test]
    fn the_label_is_the_percentage_unless_one_is_given() {
        assert_eq!(slider(0, 100, 1, 42).label(), "42%");
        assert_eq!(
            slider(0, 100, 1, 42).value_label("1.5 MiB/s").label(),
            "1.5 MiB/s"
        );
    }
}
