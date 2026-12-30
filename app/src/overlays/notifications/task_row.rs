// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Task progress bar, centre row, and floating task toast.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::widget::{Animate, Deadline, Faded, column, container, opaque, space, stack, text};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Point, Rectangle, Shadow,
    Size, Theme, Vector, alignment, mouse, window,
};

use crate::graphics::motion::cubic_bezier;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::PressableFill;

use super::{
    CARD_RADIUS, DISMISS_COLUMN, LABEL_SIZE, Message, PREVIEW_LEAVE, PREVIEW_LIFETIME, ROW_ENTER,
    ROW_LEAVE, TASK_HEIGHT, TEXT_INSET_LEFT, TEXT_INSET_RIGHT, TOAST_SHADOW, TOAST_SHADOW_BLUR,
    TOAST_SHADOW_OFFSET, TaskActionKind, TaskItem, dismiss_button, icon_column, row_enter_curve,
    row_leave_curve, transparentize,
};

const TASK_TITLE_TOP: f32 = 11.0;
const TASK_TITLE_HEIGHT: f32 = 16.0;
const TASK_DETAIL_TOP: f32 = 28.0;
const TASK_DETAIL_HEIGHT: f32 = 36.0;
const TASK_BAR: f32 = 4.0;
const SWEEP_START: f32 = -0.60;
const SWEEP_DISTANCE: f32 = 1.70;
const SWEEP_PERIOD: f64 = 1.25;
const BAR_ANIMATE: Duration = Duration::from_millis(300);

const BAR_FILL: Color = Color {
    r: 0xf0 as f32 / 255.0,
    g: 0xf0 as f32 / 255.0,
    b: 0xf0 as f32 / 255.0,
    a: 1.0,
};

const QUEUED_ALPHA: f32 = 0.75;
const TASK_DISMISS_ICON: &str = "xmark";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TaskBar {
    value: f32,
    max: f32,
    loading: bool,
}

impl TaskBar {
    /// The defaults: empty and not loading.
    pub fn new() -> Self {
        Self {
            value: 0.0,
            max: 0.0,
            loading: false,
        }
    }

    /// Against `max`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// The strip shows a sweep instead of a share. A widget cannot read an
    /// animation clock, so the bar holds a half-width fill.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The share of the width the fill takes.
    #[cfg(test)]
    pub fn fill(&self) -> f32 {
        if self.loading {
            0.5
        } else if self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        TaskBarWidget {
            tokens,
            value: self.value,
            max: self.max,
            loading: self.loading,
        }
        .into()
    }
}

struct TaskBarWidget {
    tokens: Tokens,
    value: f32,
    max: f32,
    loading: bool,
}

impl TaskBarWidget {
    fn fill(&self) -> f32 {
        if self.max > 0.0 {
            (self.value / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug)]
struct TaskBarState {
    phase: f32,
    tick: Option<Instant>,
    bar: Option<Animation<f32>>,
    bar_width: f32,
}

impl TaskBarState {
    fn new() -> Self {
        Self {
            phase: 0.0,
            tick: None,
            bar: None,
            bar_width: 0.0,
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for TaskBarWidget {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(TASK_BAR))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fixed(TASK_BAR))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TaskBarState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TaskBarState::new())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };

        let state = tree.state.downcast_mut::<TaskBarState>();
        let tick = *state.tick.get_or_insert(*now);
        state.phase = ((*now - tick).as_secs_f64() / SWEEP_PERIOD).fract() as f32;

        if self.loading {
            state.bar = None;
            shell.request_redraw();

            return;
        }

        let width = self.fill() * layout.bounds().width;
        match &mut state.bar {
            Some(bar) => bar.go_mut(width, *now),
            None => {
                state.bar = Some(
                    Animation::new(width)
                        .duration(BAR_ANIMATE)
                        .easing(Easing::Custom(css_ease)),
                );
            }
        }
        if let Some(bar) = &state.bar {
            state.bar_width = bar.interpolate_with(|width| width, *now);

            if bar.is_animating(*now) {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<TaskBarState>();

        renderer.with_layer(bounds, |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(self.tokens.surface_2),
            );

            if self.loading {
                let x = bounds.x
                    + bounds.width * (SWEEP_START + smoothstep(state.phase) * SWEEP_DISTANCE);
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle::new(
                            Point::new(x, bounds.y),
                            Size::new(bounds.width * 0.5, TASK_BAR),
                        ),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Background::Color(BAR_FILL),
                );
            } else if state.bar_width > 0.0 {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle::new(
                            Point::new(bounds.x, bounds.y),
                            Size::new(state.bar_width, TASK_BAR),
                        ),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Background::Color(BAR_FILL),
                );
            }
        });
    }
}

impl<'a> From<TaskBarWidget> for Element<'a, Message> {
    fn from(bar: TaskBarWidget) -> Self {
        Self::new(bar)
    }
}

fn smoothstep(phase: f32) -> f32 {
    phase * phase * (3.0 - 2.0 * phase)
}

fn css_ease(x: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1.0, x)
}

impl Default for TaskBar {
    fn default() -> Self {
        Self::new()
    }
}

/// One running task.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskRow<'a> {
    item: &'a TaskItem,
}

impl<'a> TaskRow<'a> {
    /// A row over `item`.
    pub fn new(item: &'a TaskItem) -> Self {
        Self { item }
    }

    /// The card's body and its dismiss button carry their own presses.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        Self::card(self.item, tokens, false)
    }

    /// The card itself: icon column, two lines of text, the dismiss column and
    /// the progress strip.
    fn card(item: &TaskItem, tokens: Tokens, floating: bool) -> Element<'static, Message> {
        let ink = if item.queued {
            transparentize(tokens.text, 1.0 - QUEUED_ALPHA)
        } else {
            tokens.text
        };

        let title = container(
            text(item.title.clone())
                .size(LABEL_SIZE)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..tokens.body_font()
                })
                .color(ink)
                .wrapping(Wrapping::None)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(TASK_TITLE_HEIGHT))
        .align_y(alignment::Vertical::Center);

        let detail = container(
            text(item.detail.clone())
                .size(LABEL_SIZE)
                .font(tokens.body_font())
                .color(ink)
                .wrapping(Wrapping::Word)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(TASK_DETAIL_HEIGHT))
        .align_y(alignment::Vertical::Top);

        let text_content = container(
            column![title, detail]
                .spacing(TASK_DETAIL_TOP - TASK_TITLE_TOP - TASK_TITLE_HEIGHT)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: TASK_TITLE_TOP,
            left: TEXT_INSET_LEFT,
            right: TEXT_INSET_RIGHT - TEXT_INSET_LEFT,
            bottom: 0.0,
        })
        .align_y(alignment::Vertical::Top);

        let has_action = item.action_kind != TaskActionKind::None;
        let actionable = has_action && !item.cancelling;
        let hover = if has_action {
            tokens.surface_1
        } else {
            tokens.surface_0
        };
        let press = if has_action {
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
            .hit_padding(Padding::ZERO.right(DISMISS_COLUMN))
            .duration(Duration::from_millis(120))
            .enabled(!item.cancelling);
        if actionable {
            body = body.on_press(Message::TaskActivate(item.id));
        }

        let icon = icon_column(tokens, item.icon.clone(), ink);

        let dismiss_ink = if item.cancelling {
            tokens.subtext_0
        } else {
            tokens.text
        };
        let dismiss = dismiss_button(
            tokens,
            TASK_DISMISS_ICON,
            dismiss_ink,
            !item.cancelling,
            Message::TaskCancel(item.id),
        );
        let dismiss = container(dismiss)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Top);

        let strip = super::TaskBar::new()
            .value(item.value)
            .max(item.max)
            .loading(item.indeterminate || item.queued)
            .view(tokens);
        let bar = column![space().height(Length::Fill), strip]
            .width(Length::Fill)
            .height(Length::Fill);

        let stack = stack![body, icon, dismiss, bar]
            .width(Length::Fill)
            .height(Length::Fill);
        let clipped = Faded::new(stack, 1.0).radius(CARD_RADIUS);

        let card = container(clipped)
            .width(Length::Fill)
            .height(Length::Fixed(TASK_HEIGHT))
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
        opaque(card)
    }
}

/// One floating preview of a running task.
///
/// The card is [`TaskRow`]'s with a shadow; the entrance, deadline and body fade
/// are the caller's.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskToast<'a> {
    item: &'a TaskItem,
}

impl<'a> TaskToast<'a> {
    /// A toast over `item`.
    pub fn new(item: &'a TaskItem) -> Self {
        Self { item }
    }

    /// The card floats on its own shadow, so it is drawn inside a transparent
    /// slot rather than carrying the shadow itself.
    pub fn view(self, tokens: Tokens) -> Element<'static, Message> {
        let item = self.item;
        let card = TaskRow::card(item, tokens, true);

        let slot: Element<'static, Message> = container(card)
            .width(Length::Fill)
            .height(Length::Fixed(TASK_HEIGHT))
            .into();

        let animated: Element<'static, Message> = Animate::enter(slot, !item.closing)
            .opacity(0.0, 1.0)
            .translate((48.0, 0.0), (0.0, 0.0))
            .enter_duration(ROW_ENTER)
            .enter_easing(Easing::Custom(row_enter_curve))
            .leave_duration(ROW_LEAVE)
            .leave_easing(Easing::Custom(row_leave_curve))
            .gate(true)
            .into();

        Deadline::new(animated, PREVIEW_LIFETIME, Message::TaskDeadline(item.id))
            .closing(item.closing)
            .leave(PREVIEW_LEAVE, Message::TaskExpireToast(item.id))
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_fills_by_its_share() {
        assert_eq!(TaskBar::new().max(10.0).value(5.0).fill(), 0.5);
        assert_eq!(TaskBar::new().max(10.0).value(20.0).fill(), 1.0);
        assert_eq!(TaskBar::new().max(0.0).value(3.0).fill(), 0.0);
        assert_eq!(TaskBar::new().loading(true).fill(), 0.5);
    }
}
