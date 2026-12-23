// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch screen's cancel button, which fills and scales like the `.slint`
//! `back-button` rather than the generic design-system button.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::alignment::{Horizontal, Vertical};
use iced::animation::{Animation, Easing};
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme,
    Transformation, mouse, window,
};

use super::{BEAT_TWO_DELAY, BEAT_TWO_DURATION, ENTRY_SINK, entry_curve};
use crate::graphics::Tokens;
use crate::graphics::motion::EASE;

/// `width: 240px` and `height: 30px`.
const WIDTH: f32 = 240.0;
const HEIGHT: f32 = 30.0;
/// The label's `font-size: 11px`.
const LABEL_SIZE: f32 = 11.0;
/// `animate background, transform-scale` and the label colour: 200ms `ease`.
const DURATION: Duration = Duration::from_millis(200);

/// A 240x30 cancel button: a `red` border on `surface-0`, filled with `red` and
/// scaled to 98% while pressed. Its entrance is in this widget rather than an
/// `Animate` wrapper so it is hittable from the moment the screen opens.
pub(super) struct CancelButton<'a, Message> {
    tokens: Tokens,
    label: Element<'a, Message>,
    on_press: Option<Message>,
}

impl<'a, Message: 'a> CancelButton<'a, Message> {
    pub(super) fn new(tokens: Tokens, text: impl Into<Cow<'a, str>>, on_press: Message) -> Self {
        let label = iced::widget::text(text.into().into_owned())
            .size(LABEL_SIZE)
            .font(tokens.body_font())
            .line_height(1.0)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into();

        Self {
            tokens,
            label,
            on_press: Some(on_press),
        }
    }
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    enter: Animation<f32>,
    enter_value: f32,
    enter_started: bool,
    progress: (f32, f32),
    pressed: bool,
    last: Option<(bool, bool)>,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0).duration(DURATION).easing(EASE),
            press: Animation::new(0.0).duration(DURATION).easing(EASE),
            enter: Animation::new(0.0)
                .duration(BEAT_TWO_DURATION)
                .easing(Easing::Custom(entry_curve))
                .delay(BEAT_TWO_DELAY),
            enter_value: 0.0,
            enter_started: false,
            progress: (0.0, 0.0),
            pressed: false,
            last: None,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for CancelButton<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fixed(HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.label));
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let bounds = Size::new(WIDTH, HEIGHT);
        let label_limits = layout::Limits::new(bounds, bounds);
        let label =
            self.label
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &label_limits);

        layout::Node::with_children(bounds, vec![label.move_to(Point::new(0.0, 0.0))])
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
            if let Some(child_layout) = layout.children().next() {
                self.label.as_widget_mut().operate(
                    &mut tree.children[0],
                    child_layout,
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
        let state = tree.state.downcast_mut::<State>();
        let enter_offset = (1.0 - state.enter_value) * ENTRY_SINK;
        let hovered = cursor.is_over(hit_bounds(bounds, enter_offset));

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed
                    && hovered
                    && let Some(message) = &self.on_press
                {
                    shell.publish(message.clone());
                }

                state.pressed = false;
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if !state.enter_started {
                    state.enter_started = true;
                    state.enter.go_mut(1.0, *now);
                }

                state.enter_value = state.enter.interpolate_with(|value| value, *now);
                if state.enter.is_animating(*now) {
                    shell.request_redraw();
                } else {
                    state.enter_value = 1.0;
                }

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

        if state.last != Some((hovered, state.pressed)) {
            shell.request_redraw();
        }

        let now = iced::time::Instant::now();
        state.progress = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );

        if let Some(child_layout) = layout.children().next() {
            self.label.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child_layout,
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
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let enter = tree.state.downcast_ref::<State>().enter_value;
        let enter_offset = (1.0 - enter) * ENTRY_SINK;

        if cursor.is_over(hit_bounds(layout.bounds(), enter_offset)) {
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
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;
        let enter = state.enter_value;
        let opacity = enter.clamp(0.0, 1.0);
        let offset_y = (1.0 - enter) * ENTRY_SINK;
        let fill = mix(self.tokens.surface_0, self.tokens.red, hover);
        let label_color = mix(self.tokens.red, self.tokens.text_inverse, hover);
        let scale = 1.0 - 0.02 * press;
        let center = bounds.center();
        let transformation = Transformation::translate(center.x, center.y + offset_y)
            * Transformation::scale(scale)
            * Transformation::translate(-center.x, -center.y);
        let style = renderer::Style {
            text_color: label_color,
        };

        let draw = |renderer: &mut iced::Renderer| {
            renderer.with_transformation(transformation, |renderer| {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: Border {
                            color: self.tokens.red,
                            width: 1.0,
                            radius: self.tokens.controllers_border_radius.into(),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Background::Color(fill),
                );

                if let Some(child_layout) = layout.children().next() {
                    self.label.as_widget().draw(
                        &tree.children[0],
                        renderer,
                        theme,
                        &style,
                        child_layout,
                        cursor,
                        viewport,
                    );
                }
            });
        };

        if opacity >= 0.999 {
            draw(renderer);
        } else {
            let margin =
                offset_y.abs() + bounds.width.max(bounds.height) * (scale - 1.0).abs() + 2.0;
            let group_bounds = Rectangle {
                x: bounds.x - margin,
                y: bounds.y - margin,
                width: bounds.width + margin * 2.0,
                height: bounds.height + margin * 2.0,
            };

            renderer.with_group(group_bounds, renderer::Group::opacity(opacity), draw);
        }
    }
}

impl<'a, Message: Clone + 'a> From<CancelButton<'a, Message>> for Element<'a, Message> {
    fn from(button: CancelButton<'a, Message>) -> Self {
        Self::new(button)
    }
}

/// The hit target follows the button's entrance travel and keeps the final
/// bounds in it as well, so a press is not lost while the button is arriving.
fn hit_bounds(bounds: Rectangle, offset_y: f32) -> Rectangle {
    let top = bounds.y + offset_y.min(0.0);
    let bottom = bounds.y + bounds.height + offset_y.max(0.0);

    Rectangle {
        x: bounds.x,
        y: top,
        width: bounds.width,
        height: bottom - top,
    }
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
    use super::hit_bounds;
    use iced::Rectangle;

    #[test]
    fn the_hit_target_covers_the_final_and_rising_button() {
        let bounds = Rectangle::new(iced::Point::new(300.0, 414.0), iced::Size::new(240.0, 30.0));
        let raised = hit_bounds(bounds, -24.0);

        assert_eq!(raised.y, 390.0);
        assert_eq!(raised.height, 54.0);
        assert!(raised.contains(iced::Point::new(420.0, 429.0)));
        assert!(raised.contains(iced::Point::new(420.0, 400.0)));
        assert_eq!(hit_bounds(bounds, 0.0), bounds);
    }
}
