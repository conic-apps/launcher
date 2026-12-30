// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Notice card rows and their floating toast wrappers.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::Easing;
use iced::widget::{Animate, Deadline, column, container, opaque, space, stack, text};
use iced::{
    Background, Border, Element, Event, Font, Length, Padding, Rectangle, Shadow, Size, Theme,
    Vector, alignment, mouse,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::PressableFill;

use super::toss::Toss;
use super::{
    CARD_RADIUS, CLEAR_STAGGER, DISMISS_COLUMN, LABEL_SIZE, Message, NotificationItem,
    PREVIEW_LEAVE, PREVIEW_LIFETIME, ROW_ENTER, ROW_FADE_LEAVE, ROW_LEAVE, TEXT_INSET_LEFT,
    TEXT_INSET_RIGHT, TOAST_SHADOW, TOAST_SHADOW_BLUR, TOAST_SHADOW_OFFSET, dismiss_button,
    icon_column, row_enter_curve, row_leave_curve,
};

const NOTICE_TITLE_TOP: f32 = 11.0;
const NOTICE_TITLE_HEIGHT: f32 = 16.0;
const NOTICE_BODY_TOP: f32 = 28.0;
const NOTICE_MIN_HEIGHT: f32 = 68.0;
const NOTICE_TITLE_CHROME: f32 = 38.0;
const NOTICE_BODY_CHROME: f32 = 20.0;

const NOTICE_DISMISS_ICON: &str = "checkmark-outline";

/// Applies a minimum height to a shrink-height child, letting the child's own
/// layout use that height to place and stretch its layers.
struct MinHeight<'a, Message> {
    child: Element<'a, Message>,
    min: f32,
}

impl<'a, Message> MinHeight<'a, Message> {
    fn new(child: impl Into<Element<'a, Message>>, min: f32) -> Self {
        Self {
            child: child.into(),
            min,
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for MinHeight<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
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
        let limits = limits.min_height(self.min).height(Length::Shrink);
        self.child
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &limits)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<()>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.child)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.child));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.child
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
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
        self.child.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.child.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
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
        self.child.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
}

impl<'a, Message: 'a> From<MinHeight<'a, Message>> for Element<'a, Message> {
    fn from(widget: MinHeight<'a, Message>) -> Self {
        Self::new(widget)
    }
}

/// One notification card, with builders for the animations on its row.
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationRow<'a> {
    item: &'a NotificationItem,
    slide_distance: f32,
    floating: bool,
    clearing: bool,
    clear_index: usize,
    fall_on_dismiss: bool,
    slide_on_exit: bool,
    fade_on_body_click: bool,
    play_entrance: bool,
}

impl<'a> NotificationRow<'a> {
    /// A centre row: flat and sliding on exit.
    pub fn new(item: &'a NotificationItem) -> Self {
        Self {
            item,
            slide_distance: 24.0,
            floating: false,
            clearing: false,
            clear_index: 0,
            fall_on_dismiss: false,
            slide_on_exit: true,
            fade_on_body_click: false,
            play_entrance: true,
        }
    }

    /// How far the card travels on its way out.
    pub fn slide_distance(mut self, slide_distance: f32) -> Self {
        self.slide_distance = slide_distance;
        self
    }

    /// A preview draws a shadow, the centre card stays flat.
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }

    /// The centre's Clear all is running.
    pub fn clearing(mut self, clearing: bool) -> Self {
        self.clearing = clearing;
        self
    }

    /// The row's place in Clear all's 40ms stagger.
    pub fn clear_index(mut self, clear_index: usize) -> Self {
        self.clear_index = clear_index;
        self
    }

    /// A toast's toss drops the card instead of sliding it.
    pub fn fall_on_dismiss(mut self, fall_on_dismiss: bool) -> Self {
        self.fall_on_dismiss = fall_on_dismiss;
        self
    }

    pub fn slide_on_exit(mut self, slide_on_exit: bool) -> Self {
        self.slide_on_exit = slide_on_exit;
        self
    }

    pub fn fade_on_body_click(mut self, fade_on_body_click: bool) -> Self {
        self.fade_on_body_click = fade_on_body_click;
        self
    }

    /// Whether a row mounted now replays its entrance. Rows already in the
    /// centre settle while it is closed, so opening the centre does not animate
    /// them apart from the panel.
    pub fn play_entrance(mut self, play_entrance: bool) -> Self {
        self.play_entrance = play_entrance;
        self
    }

    /// The distance the caller's animation uses.
    #[cfg(test)]
    pub fn travel(&self) -> f32 {
        if self.slide_on_exit || self.clearing {
            self.slide_distance
        } else {
            0.0
        }
    }

    /// The body's press runs the notice's action; the dismiss's press drops the
    /// notice (the caller decides whether only the preview goes).
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let floating = self.floating;
        let leaving = item.closing || self.clearing;
        let falling = self.fall_on_dismiss && item.falling;
        let closing = leaving || falling;
        let text_right = TEXT_INSET_RIGHT - TEXT_INSET_LEFT;

        let body_text = text(item.body.clone())
            .size(LABEL_SIZE)
            .font(tokens.body_font())
            .color(tokens.text)
            .wrapping(Wrapping::Word)
            .width(Length::Fill);

        let text_content: Element<'static, Message> = if item.title.is_empty() {
            let inset = NOTICE_BODY_CHROME / 2.0;
            container(body_text)
                .width(Length::Fill)
                .padding(Padding {
                    top: inset,
                    left: TEXT_INSET_LEFT,
                    right: text_right,
                    bottom: inset,
                })
                .into()
        } else {
            let title = container(
                text(item.title.clone())
                    .size(LABEL_SIZE)
                    .font(Font {
                        weight: iced::font::Weight::Semibold,
                        ..tokens.body_font()
                    })
                    .color(tokens.text)
                    .wrapping(Wrapping::None)
                    .width(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fixed(NOTICE_TITLE_HEIGHT))
            .align_y(alignment::Vertical::Center);

            container(
                column![
                    space().height(Length::Fixed(NOTICE_TITLE_TOP)),
                    title,
                    space().height(Length::Fixed(
                        NOTICE_BODY_TOP - NOTICE_TITLE_TOP - NOTICE_TITLE_HEIGHT
                    )),
                    body_text,
                ]
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding(Padding {
                left: TEXT_INSET_LEFT,
                right: text_right,
                bottom: NOTICE_TITLE_CHROME - NOTICE_BODY_TOP,
                ..Padding::ZERO
            })
            .align_y(alignment::Vertical::Top)
            .into()
        };

        let actionable = item.has_action && !closing;
        let hover = if item.has_action {
            tokens.surface_1
        } else {
            tokens.surface_0
        };
        let press = if item.has_action {
            tokens.surface_2
        } else {
            tokens.surface_0
        };
        let mut body = PressableFill::new(text_content)
            .rest(tokens.surface_0)
            .hover(hover)
            .press(press)
            .border(Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            })
            .size(Length::Fill, Length::Fill)
            .content_align_y(if item.title.is_empty() {
                alignment::Vertical::Center
            } else {
                alignment::Vertical::Top
            })
            .hit_padding(Padding::ZERO.right(DISMISS_COLUMN))
            .duration(Duration::from_millis(120))
            .enabled(!closing);
        if actionable {
            body = body.on_press(Message::NotificationActivate(item.id));
        }

        let icon = icon_column(tokens, item.icon.clone(), tokens.text);
        let dismiss_message = if self.fall_on_dismiss {
            Message::NotificationFall(item.id)
        } else {
            Message::NotificationDismiss(item.id)
        };
        let dismiss = dismiss_button(
            tokens,
            NOTICE_DISMISS_ICON,
            tokens.text,
            !closing,
            dismiss_message,
        );
        let dismiss = container(dismiss)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Top);

        let stack = stack![body, icon, dismiss]
            .width(Length::Fill)
            .height(Length::Shrink);
        let card = container(MinHeight::new(stack, NOTICE_MIN_HEIGHT))
            .width(Length::Fill)
            .height(Length::Shrink)
            .clip(true)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    radius: CARD_RADIUS.into(),
                    ..Border::default()
                },
                shadow: if floating {
                    Shadow {
                        color: TOAST_SHADOW,
                        offset: Vector::new(0.0, TOAST_SHADOW_OFFSET),
                        blur_radius: TOAST_SHADOW_BLUR,
                    }
                } else {
                    Shadow::default()
                },
                ..container::Style::default()
            });

        let content: Element<'static, Message> = if self.fall_on_dismiss {
            Toss::new(
                opaque(card),
                falling,
                Message::NotificationFallDone(item.id),
            )
            .into()
        } else {
            opaque(card)
        };

        let fading_only = !self.slide_on_exit;
        let leave = if self.clearing || fading_only {
            ROW_FADE_LEAVE
        } else {
            ROW_LEAVE
        };
        let delay = if self.clearing {
            CLEAR_STAGGER * self.clear_index as u32
        } else {
            Duration::ZERO
        };
        let easing = if self.clearing || fading_only {
            Easing::EaseOutQuad
        } else {
            Easing::Custom(row_leave_curve)
        };

        let animate = if self.play_entrance {
            Animate::enter(content, !leaving)
        } else {
            Animate::new(content, if leaving { 0.0 } else { 1.0 })
        };
        let mut animate = animate
            .opacity(0.0, 1.0)
            .enter_duration(ROW_ENTER)
            .enter_easing(Easing::Custom(row_enter_curve))
            .leave_duration(leave)
            .leave_easing(easing)
            .leave_delay(delay)
            .gate(true);

        if self.slide_on_exit {
            animate = animate.translate((self.slide_distance, 0.0), (0.0, 0.0));
        }

        animate.into()
    }
}

/// One floating preview: a [`NotificationRow`] with the toast's own
/// configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationToast<'a> {
    item: &'a NotificationItem,
}

impl<'a> NotificationToast<'a> {
    /// A toast over `item`.
    pub fn new(item: &'a NotificationItem) -> Self {
        Self { item }
    }

    /// Floating, tossing on dismiss and fading before its action runs.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let content: Element<'static, Message> = NotificationRow::new(item)
            .slide_distance(48.0)
            .floating(true)
            .fall_on_dismiss(true)
            .fade_on_body_click(true)
            .view(tokens);

        Deadline::new(
            content,
            PREVIEW_LIFETIME,
            Message::NotificationDeadline(item.id),
        )
        .closing(item.closing)
        .leave(PREVIEW_LEAVE, Message::NotificationExpire(item.id))
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_centre_row_does_not_slide_but_a_toast_does() {
        let item = NotificationItem::new(1);
        let row = NotificationRow::new(&item).slide_on_exit(false);
        let toast = NotificationRow::new(&item);

        assert_eq!(row.travel(), 0.0);
        assert_eq!(toast.travel(), 24.0);
    }
}
