// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The instance card: the frame, live state, name, loader tag and last-played line.

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg::{Renderer as _, Svg as SvgImage};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::text::Wrapping;
use iced::widget::{Animate, Column, Row, Stack, container, image, space, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Point, Rectangle, Shadow, Size, Theme, Transformation, Vector, mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::motion::EASE as CSS_EASE;
use crate::graphics::widgets::ModLoaderKind;

use super::{
    BACKGROUND_INSET, CARD_HEIGHT, CARD_LEFT, CONTENT_ALPHA, CONTENT_HOVER_ALPHA, CONTENT_RADIUS,
    CURRENT_SCALE, CURRENT_SHIFT, DETAILS_HEIGHT, DETAILS_SPACING, FRAME_ALPHA, FRAME_EDGE,
    FRAME_RADIUS, FRAME_RIGHT, LABEL_ALPHA, Message, NAME_SIZE, PRESSED_SCALE, ROW_WIDTH,
    TAG_HEIGHT, TAG_PADDING, TAG_RADIUS, TAG_SIZE, TEXT_INSET, TEXT_INSET_Y, TIME_LABEL_ALPHA,
    alpha, css_ease_out, detail_text, filled, ring_handle,
};

/// One instance card: the frame carrying the state colour, the content card
/// inset into it, the loader tag and the last-played line.
pub struct InstanceListCard<'a> {
    name: &'a str,
    loader: ModLoaderKind,
    accent: Color,
    last_played: &'a str,
    current: bool,
    background: Option<image::Handle>,
    on_clicked: Option<Message>,
    pub(super) on_right_clicked: Option<String>,
}

impl<'a> InstanceListCard<'a> {
    /// The defaults: an empty name and time, no accent, not current and no
    /// picture.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            loader: ModLoaderKind::Vanilla,
            accent: Color::TRANSPARENT,
            last_played: "",
            current: false,
            background: None,
            on_clicked: None,
            on_right_clicked: None,
        }
    }

    /// The instance's mod loader, which labels the tag.
    pub fn loader(mut self, loader: ModLoaderKind) -> Self {
        self.loader = loader;
        self
    }

    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }

    pub fn last_played(mut self, last_played: &'a str) -> Self {
        self.last_played = last_played;
        self
    }

    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub fn background(mut self, background: image::Handle) -> Self {
        self.background = Some(background);
        self
    }

    pub fn on_clicked(mut self, message: Message) -> Self {
        self.on_clicked = Some(message);
        self
    }

    /// The card was right-clicked at the pointer.
    pub fn on_right_clicked(mut self, key: impl Into<String>) -> Self {
        self.on_right_clicked = Some(key.into());
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        Element::new(CardWidget {
            tokens,
            current: self.current,
            child: self.content(tokens),
            on_clicked: self.on_clicked.clone(),
            on_right_clicked: self.on_right_clicked.clone(),
        })
    }

    /// The content card's children: the picture, the name and the details. The
    /// card's own fill and the punched-out frame are painted by [`CardWidget`],
    /// so a translucent content card lets the background through where the frame is
    /// punched out.
    fn content(&self, tokens: Tokens) -> Element<'a, Message> {
        let target = if self.background.is_some() { 1.0 } else { 0.0 };
        let picture: Element<'a, Message> = match &self.background {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                // iced's rounded clip is rectangular, so the picture carries the
                // corners the content card would have clipped it to.
                .border_radius(Radius {
                    top_right: CONTENT_RADIUS,
                    bottom_right: CONTENT_RADIUS,
                    ..Radius::default()
                })
                .into(),
            None => space().width(Length::Fill).height(Length::Fill).into(),
        };

        let picture = container(picture)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: BACKGROUND_INSET,
            });

        let picture = Animate::new(picture, target)
            .duration(std::time::Duration::from_millis(200))
            .easing(Easing::Custom(css_ease_out));

        Stack::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .push(picture)
            .push(self.labels(tokens))
            .into()
    }

    fn labels(&self, tokens: Tokens) -> Element<'a, Message> {
        let accent = self.accent;

        let tag = container(
            text(self.loader.name())
                .size(Pixels(TAG_SIZE))
                // 700 falls out of the merged face into the fallback family;
                // 600 stays on Comfortaa Nunito at the boldest usable weight.
                .font(Font {
                    weight: Weight::Semibold,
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

        let time = Row::new()
            .spacing(0.0)
            .align_y(Alignment::Center)
            .push(detail_text(
                tokens,
                crate::localization::game::instance_list_card::last_played(),
                Weight::Light,
                TIME_LABEL_ALPHA,
            ))
            .push(detail_text(
                tokens,
                self.last_played,
                Weight::Medium,
                LABEL_ALPHA,
            ));

        let details = Row::new()
            .spacing(DETAILS_SPACING)
            .height(Length::Fixed(DETAILS_HEIGHT))
            .align_y(Alignment::Center)
            .push(tag)
            .push(time);

        Column::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Start)
            .padding(Padding {
                top: TEXT_INSET_Y,
                right: TEXT_INSET,
                bottom: TEXT_INSET_Y,
                left: TEXT_INSET,
            })
            .push(
                text(self.name)
                    .size(Pixels(NAME_SIZE))
                    .font(tokens.body_font())
                    .color(alpha(tokens.default_text_color, LABEL_ALPHA))
                    .wrapping(Wrapping::None),
            )
            .push(space().height(Length::Fill))
            .push(details)
            .into()
    }
}

/// The card's box, its frame ring and its interaction state.
struct CardWidget<'a> {
    tokens: Tokens,
    current: bool,
    child: Element<'a, Message>,
    on_clicked: Option<Message>,
    on_right_clicked: Option<String>,
}

#[derive(Debug)]
pub(super) struct CardState {
    hovered: bool,
    pressed: bool,
    scale: Animation<f32>,
    shift: Animation<f32>,
    scale_value: f32,
    pub(super) shift_value: f32,
    scale_target: f32,
    shift_target: f32,
}

impl CardState {
    pub(super) fn new(current: bool) -> Self {
        let scale = if current { CURRENT_SCALE } else { 1.0 };
        let shift = if current { CURRENT_SHIFT } else { 0.0 };

        Self {
            hovered: false,
            pressed: false,
            scale: Animation::new(scale)
                .duration(std::time::Duration::from_millis(100))
                .easing(Easing::Linear),
            shift: Animation::new(shift)
                .duration(std::time::Duration::from_millis(200))
                .easing(CSS_EASE),
            scale_value: scale,
            shift_value: shift,
            scale_target: scale,
            shift_target: shift,
        }
    }

    fn hit_bounds(&self, bounds: Rectangle) -> Rectangle {
        Rectangle {
            x: bounds.x + self.shift_value,
            y: bounds.y,
            ..bounds
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for CardWidget<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(ROW_WIDTH), Length::Fixed(CARD_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<CardState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(CardState::new(self.current))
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
        _limits: &layout::Limits,
    ) -> layout::Node {
        let size = Size::new(ROW_WIDTH, CARD_HEIGHT);
        let content = Size::new(
            ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
            CARD_HEIGHT - 2.0 * FRAME_EDGE,
        );
        let child = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(content, content),
        );

        layout::Node::with_children(size, vec![child.move_to(Point::new(CARD_LEFT, FRAME_EDGE))])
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
        let state = tree.state.downcast_mut::<CardState>();
        let hit = state.hit_bounds(bounds);
        let hovered = cursor.is_over(hit);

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

                    if hovered && let Some(message) = self.on_clicked.clone() {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) if hovered => {
                if let Some(key) = self.on_right_clicked.clone()
                    && let Some(position) = cursor.position()
                {
                    shell.publish(Message::CardRightClicked {
                        key,
                        x: position.x,
                        y: position.y,
                    });
                }

                shell.capture_event();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let scale = if state.pressed && !self.current {
                    PRESSED_SCALE
                } else if self.current {
                    CURRENT_SCALE
                } else {
                    1.0
                };
                let shift = if self.current { CURRENT_SHIFT } else { 0.0 };
                let now = *now;

                if state.scale_target != scale {
                    state.scale_target = scale;
                    state.scale.go_mut(scale, now);
                }
                if state.shift_target != shift {
                    state.shift_target = shift;
                    state.shift.go_mut(shift, now);
                }

                state.scale_value = state.scale.interpolate_with(|value| value, now);
                state.shift_value = state.shift.interpolate_with(|value| value, now);

                if state.scale.is_animating(now) || state.shift.is_animating(now) {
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
        let state = tree.state.downcast_ref::<CardState>();
        let tokens = self.tokens;

        let frame_color = if self.current {
            alpha(tokens.lavender, FRAME_ALPHA)
        } else {
            alpha(tokens.surface_1, FRAME_ALPHA)
        };
        let content_color = if state.pressed && !self.current {
            tokens.surface_0
        } else if state.hovered && !self.current {
            alpha(tokens.surface_0, CONTENT_HOVER_ALPHA)
        } else {
            alpha(tokens.surface_0, CONTENT_ALPHA)
        };

        let center = bounds.center();
        let transformation = Transformation::translate(center.x + state.shift_value, center.y)
            * Transformation::scale(state.scale_value)
            * Transformation::translate(-center.x, -center.y);

        renderer.with_transformation(transformation, |renderer| {
            renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
                let ring_size = bounds.size();
                let ring_bounds = Rectangle::new(Point::ORIGIN, ring_size);
                let ring = SvgImage::new(ring_handle(
                    FRAME_RADIUS,
                    Point::new(CARD_LEFT, FRAME_EDGE),
                    Size::new(
                        ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
                        CARD_HEIGHT - 2.0 * FRAME_EDGE,
                    ),
                    CONTENT_RADIUS,
                    ring_size,
                ))
                .color(frame_color);
                renderer.draw_svg(ring, ring_bounds, ring_bounds);
            });

            let content = Rectangle {
                x: bounds.x + CARD_LEFT,
                y: bounds.y + FRAME_EDGE,
                width: ROW_WIDTH - CARD_LEFT - FRAME_RIGHT,
                height: CARD_HEIGHT - 2.0 * FRAME_EDGE,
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
                Background::Color(content_color),
            );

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
        });
    }
}
