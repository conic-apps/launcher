// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The group header: the accent frame, chevron, title and count badge.

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg::{Renderer as _, Svg as SvgImage};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::font::Weight;
use iced::time::Instant;
use iced::widget::text::Wrapping;
use iced::widget::{Row, container, text};
use iced::{
    Alignment, Background, Border, Color, Element, Event, Font, Length, Padding, Pixels, Point,
    Radians, Rectangle, Shadow, Size, Theme, Vector, mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::icons;
use crate::graphics::motion::EASE as CSS_EASE;

use super::{
    CONTENT_ALPHA, CONTENT_HOVER_ALPHA, CONTENT_RADIUS, DETAILS_SPACING, FRAME_EDGE, FRAME_RADIUS,
    FRAME_RIGHT, GROUP_CHEVRON, GROUP_CHEVRON_LEFT, GROUP_FRAME_ALPHA, GROUP_HEIGHT, GROUP_LEFT,
    GROUP_TITLE_HEIGHT, GROUP_TITLE_LEFT, GROUP_TITLE_SIZE, LABEL_ALPHA, Message, ROW_WIDTH,
    TAG_HEIGHT, TAG_PADDING, TAG_RADIUS, TAG_SIZE, alpha, filled, mix_color, ring_handle,
};

/// A group header: the accent bar, the collapse chevron, the title and the count
/// badge.
pub struct InstanceGroupRow<'a> {
    title: &'a str,
    count: i32,
    accent: Color,
    collapsed: bool,
    locked_until: Option<Instant>,
    on_clicked: Option<Message>,
}

impl<'a> InstanceGroupRow<'a> {
    /// The defaults: an empty title and count, an expanded
    /// group and no accent.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            count: 0,
            accent: Color::TRANSPARENT,
            collapsed: false,
            locked_until: None,
            on_clicked: None,
        }
    }

    pub fn count(mut self, count: i32) -> Self {
        self.count = count;
        self
    }

    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// The global toggle lock: a second header press before the collapse/expand
    /// animation settles is ignored.
    pub fn locked_until(mut self, locked_until: Option<Instant>) -> Self {
        self.locked_until = locked_until;
        self
    }

    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        Element::new(GroupWidget {
            tokens,
            accent: self.accent,
            collapsed: self.collapsed,
            locked_until: self.locked_until,
            child: self.content(tokens),
            on_clicked: self.on_clicked.clone(),
        })
    }

    /// The card's title row, over the fill [`GroupWidget`] paints.
    fn content(&self, tokens: Tokens) -> Element<'a, Message> {
        let accent = self.accent;

        let badge = container(
            text(self.count.to_string())
                .size(Pixels(TAG_SIZE))
                .font(Font {
                    weight: Weight::Bold,
                    ..tokens.body_font()
                })
                .color(tokens.text_inverse),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: TAG_PADDING,
            bottom: 0.0,
            left: TAG_PADDING,
        })
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| filled(accent, TAG_RADIUS));

        let title = Row::new()
            .spacing(DETAILS_SPACING)
            .height(Length::Fixed(GROUP_TITLE_HEIGHT))
            .align_y(Alignment::Center)
            .push(
                text(self.title)
                    .size(Pixels(GROUP_TITLE_SIZE))
                    .font(tokens.body_font())
                    .color(alpha(tokens.default_text_color, LABEL_ALPHA))
                    .wrapping(Wrapping::None),
            )
            .push(badge);

        container(title)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: GROUP_TITLE_LEFT - GROUP_LEFT,
            })
            .align_y(iced::alignment::Vertical::Center)
            .into()
    }
}

/// The group row's box, its frame ring, its hover fill and its turning chevron.
struct GroupWidget<'a> {
    tokens: Tokens,
    accent: Color,
    collapsed: bool,
    locked_until: Option<Instant>,
    child: Element<'a, Message>,
    on_clicked: Option<Message>,
}

#[derive(Debug)]
pub(super) struct GroupState {
    hovered: bool,
    pressed: bool,
    hover: Animation<f32>,
    chevron: Animation<f32>,
    hover_value: f32,
    chevron_value: f32,
    hover_target: f32,
    chevron_target: f32,
}

impl GroupState {
    fn new(collapsed: bool) -> Self {
        let chevron = if collapsed { 0.0 } else { 1.0 };

        Self {
            hovered: false,
            pressed: false,
            hover: Animation::new(0.0)
                .duration(std::time::Duration::from_millis(200))
                .easing(Easing::Linear),
            chevron: Animation::new(chevron)
                .duration(std::time::Duration::from_millis(200))
                .easing(CSS_EASE),
            hover_value: 0.0,
            chevron_value: chevron,
            hover_target: 0.0,
            chevron_target: chevron,
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for GroupWidget<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(GROUP_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<GroupState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(GroupState::new(self.collapsed))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.child));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(
            Length::Fill,
            Length::Fixed(GROUP_HEIGHT),
            Size::new(ROW_WIDTH, GROUP_HEIGHT),
        );
        let content = Size::new(
            (size.width - GROUP_LEFT - FRAME_RIGHT).max(0.0),
            GROUP_HEIGHT - 2.0 * FRAME_EDGE,
        );
        let child = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(content, content),
        );

        layout::Node::with_children(
            size,
            vec![child.move_to(Point::new(GROUP_LEFT, FRAME_EDGE))],
        )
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
            if let Some(child) = layout.children().next() {
                self.child.as_widget_mut().operate(
                    &mut tree.children[0],
                    child,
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
        let state = tree.state.downcast_mut::<GroupState>();
        let hovered = cursor.is_over(bounds);

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    shell.request_redraw();

                    let locked = self
                        .locked_until
                        .is_some_and(|until| Instant::now() < until);
                    if hovered
                        && !locked
                        && let Some(message) = self.on_clicked.clone()
                    {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let hover = f32::from(state.hovered);
                let chevron = if self.collapsed { 0.0 } else { 1.0 };
                let now = *now;

                if state.hover_target != hover {
                    state.hover_target = hover;
                    state.hover.go_mut(hover, now);
                }
                if state.chevron_target != chevron {
                    state.chevron_target = chevron;
                    state.chevron.go_mut(chevron, now);
                }

                state.hover_value = state.hover.interpolate_with(|value| value, now);
                state.chevron_value = state.chevron.interpolate_with(|value| value, now);

                if state.hover.is_animating(now) || state.chevron.is_animating(now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        if let Some(child) = layout.children().next() {
            self.child.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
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
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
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
        let state = tree.state.downcast_ref::<GroupState>();
        let tokens = self.tokens;

        let ring_color = alpha(self.accent, GROUP_FRAME_ALPHA);

        let rest = alpha(tokens.surface_0, CONTENT_ALPHA);
        let hover = alpha(tokens.surface_0, CONTENT_HOVER_ALPHA);
        let fill = mix_color(rest, hover, state.hover_value);

        let chevron_color = tokens.text_inverse;
        let chevron_angle = state.chevron_value * std::f32::consts::FRAC_PI_2;

        let inner_width = (bounds.width - GROUP_LEFT - FRAME_RIGHT).max(0.0);

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            let ring_size = bounds.size();
            let ring_bounds = Rectangle::new(Point::ORIGIN, ring_size);
            let ring = SvgImage::new(ring_handle(
                FRAME_RADIUS,
                Point::new(GROUP_LEFT, FRAME_EDGE),
                Size::new(inner_width, GROUP_HEIGHT - 2.0 * FRAME_EDGE),
                CONTENT_RADIUS,
                ring_size,
            ))
            .color(ring_color);
            renderer.draw_svg(ring, ring_bounds, ring_bounds);

            let content = Rectangle {
                x: GROUP_LEFT,
                y: FRAME_EDGE,
                width: inner_width,
                height: GROUP_HEIGHT - 2.0 * FRAME_EDGE,
            };

            renderer.fill_quad(
                renderer::Quad {
                    bounds: content,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: Radius::from(CONTENT_RADIUS),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(fill),
            );

            if let Some(handle) = icons::svg_handle("chevron-forward") {
                let chevron_bounds = Rectangle::new(
                    Point::new(GROUP_CHEVRON_LEFT, (GROUP_HEIGHT - GROUP_CHEVRON) / 2.0),
                    Size::new(GROUP_CHEVRON, GROUP_CHEVRON),
                );
                let chevron = SvgImage::new(handle)
                    .color(chevron_color)
                    .rotation(Radians(chevron_angle));
                renderer.draw_svg(chevron, chevron_bounds, chevron_bounds);
            }
        });

        if let Some(child) = layout.children().next() {
            self.child.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
    }
}
