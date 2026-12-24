// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/notifications.slint`: the floating previews in the window's
//! top-right corner and the notification centre they belong to.
//!
//! The `.slint` file owns two state globals — `TaskState` and
//! `NotificationState` — and calls into them from every card. The port takes the
//! two lists as fields and reports each call as its own [`Message`], so nothing
//! here reads application state.
//!
//! # What is the caller's
//!
//! Every timer in the file, because a widget owns none:
//!
//! * the entrance phase (`starting` for one frame, then `shown`) and the leave
//!   (`leaving` for 220ms, then `finished` / `dismiss-requested`),
//! * `TaskToast`'s five-second deadline and the hover that pauses it (the
//!   [`Deadline`] widget owns both),
//! * the 160ms body fade before a preview's action runs,
//! * the `clear-index * 40ms` stagger of Clear all and the centre's slide.
//!
//! `NotificationRow`'s toss owns its 450ms parabola and slot collapse, and
//! reports [`Message::NotificationFallDone`] when it lands. The caller keeps a
//! card mounted while its leave plays and drops it when the animation ends. The
//! progress sweep, hover fills and stack layout match the `.slint`; the
//! remaining differences are:
//!
//! * The queued task's card dims its ink rather than the whole card; iced has no
//!   opacity on a plain container.
//! * `overflow: elide` clips, as everywhere else in the port: a task's detail is
//!   cut rather than ellipsized.
//! * The toast body fade runs as the normal 200ms leave, so the action waits for
//!   no separate beat.

use std::time::Duration;

use crate::graphics::motion::cubic_bezier;
use crate::overlays::pressable_fill::PressableFill;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::Instant;
use iced::widget::Animate;
use iced::widget::Deadline;
use iced::widget::Faded;
use iced::widget::{column, container, keyed_column, mouse_area, opaque, row, space, stack, text};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Point, Rectangle, Shadow,
    Size, Theme, Transformation, Vector, alignment, mouse, window,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::graphics::widgets::ScrollView;

/// osu's `NotificationOverlay.TRANSITION_LENGTH`: the centre slides.
const PANEL_TRANSITION: Duration = Duration::from_millis(600);
/// `TRANSITION_LENGTH / 2`: the centre fades.
const PANEL_FADE: Duration = Duration::from_millis(300);
const ROW_ENTER: Duration = Duration::from_millis(240);
const ROW_LEAVE: Duration = Duration::from_millis(200);
const ROW_FADE_LEAVE: Duration = Duration::from_millis(160);
const CLEAR_STAGGER: Duration = Duration::from_millis(40);
const PREVIEW_LIFETIME: Duration = Duration::from_secs(5);
const PREVIEW_LEAVE: Duration = Duration::from_millis(220);

/// `NotificationRow`'s `fall-timer`: how long the toast's toss runs.
const FALL_DURATION: Duration = Duration::from_millis(450);
/// `fall-ticking`'s `animation-tick() - fall-start` is divided by one second,
/// and the timer stops it at 0.45.
const FALL_SECONDS: f32 = 0.45;
/// `fall-dx: root.fall-t * -620px`.
const FALL_DX: f32 = -620.0;
/// `fall-dy: root.fall-t * -110px + root.fall-t * root.fall-t * 2400px`.
const FALL_DY_LIFT: f32 = -110.0;
const FALL_DY_GRAVITY: f32 = 2400.0;
/// `fall-rotation: root.fall-t * -50deg`.
const FALL_ROTATION: f32 = -50.0;
/// The slot's `animate height { delay: 250ms; duration: 200ms; easing:
/// cubic-bezier(0.33, 1, 0.68, 1); }` while falling.
const FALL_SLOT_DELAY: Duration = Duration::from_millis(250);
const FALL_SLOT_COLLAPSE: Duration = Duration::from_millis(200);
/// Room around the flying card in its opacity group, for the floating shadow.
const FALL_GROUP_MARGIN: f32 = 36.0;

fn fall_slot_easing(x: f32) -> f32 {
    cubic_bezier(0.33, 1.0, 0.68, 1.0, x)
}

/// The `.slint`'s `fall-dx`, `fall-dy`, `fall-rotation` and `fall-alpha` at a
/// time fraction.
fn fall_pose(progress: f32) -> (f32, f32, f32, f32) {
    let t = progress.clamp(0.0, 1.0) * FALL_SECONDS;
    let dx = t * FALL_DX;
    let dy = t * FALL_DY_LIFT + t * t * FALL_DY_GRAVITY;
    let rotation = (t * FALL_ROTATION).to_radians();
    let alpha = (1.0 - t / FALL_SECONDS).clamp(0.0, 1.0);

    (dx, dy, rotation, alpha)
}

/// The `.slint`'s animated row height while the card tosses.
fn fall_slot(elapsed: Duration) -> f32 {
    let after_delay = elapsed.saturating_sub(FALL_SLOT_DELAY);
    let progress = (after_delay.as_secs_f32() / FALL_SLOT_COLLAPSE.as_secs_f32()).clamp(0.0, 1.0);

    if progress <= 0.0 {
        return 1.0;
    }
    if progress >= 1.0 {
        return 0.0;
    }

    1.0 - fall_slot_easing(progress)
}

fn row_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.0, 0.55, 0.35, 1.0, x)
}

fn row_leave_curve(x: f32) -> f32 {
    cubic_bezier(0.55, 0.0, 1.0, 0.45, x)
}

/// The toast column's `toast-width: 320px` and `toast-margin: 16px`.
const TOAST_WIDTH: f32 = 320.0;
const TOAST_MARGIN: f32 = 16.0;

/// `task-toast-pitch: 84px`, the 76px card plus its 8px gap.
const TASK_TOAST_PITCH: f32 = 84.0;

/// A task card's `height: 76px`.
const TASK_HEIGHT: f32 = 76.0;

/// A task card's and a notification card's `border-radius: 10px`.
const CARD_RADIUS: f32 = 10.0;

/// The `42px` icon column, the `32px` dismiss column, and the text's `x: 52px`
/// with a `root.width - 92px` width.
const ICON_COLUMN: f32 = 42.0;
const DISMISS_COLUMN: f32 = 32.0;
const TEXT_INSET_LEFT: f32 = 52.0;
const TEXT_INSET_RIGHT: f32 = 92.0;

/// `AppIcon`'s 20px in an icon column and its 16px in a dismiss column, plus the
/// 16px glyph on a notification's dismiss button.
const ICON_SIZE: f32 = 20.0;
const DISMISS_ICON: f32 = 16.0;

/// Both cards' 12px labels, with the title at weight 600.
const LABEL_SIZE: f32 = 12.0;

/// A task card's title's `y: 11px` / `height: 16px` and its detail's `y: 28px`
/// / `height: 36px`, and the 4px progress strip.
const TASK_TITLE_TOP: f32 = 11.0;
const TASK_TITLE_HEIGHT: f32 = 16.0;
const TASK_DETAIL_TOP: f32 = 28.0;
const TASK_DETAIL_HEIGHT: f32 = 36.0;
const TASK_BAR: f32 = 4.0;
/// The indeterminate strip's sweep: `width * 0.5`, from `-0.60` to `1.70`
/// across a 1.25s period.
const SWEEP_START: f32 = -0.60;
const SWEEP_DISTANCE: f32 = 1.70;
const SWEEP_PERIOD: f64 = 1.25;
const BAR_ANIMATE: Duration = Duration::from_millis(300);

/// A notification card's title at `y: 11px` and body starting at 28px, with the
/// `68px` floor and the `38px` / `20px` chrome above the body.
const NOTICE_TITLE_TOP: f32 = 11.0;
const NOTICE_TITLE_HEIGHT: f32 = 16.0;
const NOTICE_BODY_TOP: f32 = 28.0;
const NOTICE_MIN_HEIGHT: f32 = 68.0;
const NOTICE_TITLE_CHROME: f32 = 38.0;
const NOTICE_BODY_CHROME: f32 = 20.0;

/// The centre's `panel-width: 300px`, its `8px` scrollbar insets, `24px` side
/// padding and `8px` row spacing.
pub const PANEL_WIDTH: f32 = 300.0;
const PANEL_PADDING: f32 = 24.0;
const PANEL_SPACING: f32 = 8.0;

/// The two section headings, `height: 24px` at `font-size: 13px`.
const HEADING_HEIGHT: f32 = 24.0;
const HEADING_SIZE: f32 = 13.0;

/// A task row's `84px` pitch in the centre, and the `6px` / `8px` spacings.
const TASK_ROW_PITCH: f32 = 84.0;
const TASK_SPACING: f32 = 6.0;
const NOTICE_SPACING: f32 = 8.0;

/// `Clear all`: `font-size: 12px`.
const CLEAR_SIZE: f32 = 12.0;

/// The dismiss button's `Theme.surface-1.transparentize(0.82)`, and the
/// `transparentize(0.6)` its hover and press take.
const DISMISS_REST_ALPHA: f32 = 0.18;
const DISMISS_ACTIVE_ALPHA: f32 = 0.4;

/// `#f0f0f0`, the progress strip's fill.
const BAR_FILL: Color = Color {
    r: 0xf0 as f32 / 255.0,
    g: 0xf0 as f32 / 255.0,
    b: 0xf0 as f32 / 255.0,
    a: 1.0,
};

/// `drop-shadow-color: #00000073; drop-shadow-blur: 20px; drop-shadow-offset-y:
/// 6px`, the floating cards'.
const TOAST_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x73 as f32 / 255.0,
};
const TOAST_SHADOW_BLUR: f32 = 20.0;
const TOAST_SHADOW_OFFSET: f32 = 6.0;

/// `drop-shadow-color: #00000033; drop-shadow-blur: 10px`, the centre's panel.
const PANEL_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x33 as f32 / 255.0,
};
const PANEL_SHADOW_BLUR: f32 = 10.0;

/// A queued task's `opacity: 0.75`, carried by its colours.
const QUEUED_ALPHA: f32 = 0.75;

fn title() -> &'static str {
    crate::i18n::notifications::notification_overlay::notifications()
}
fn clear_all() -> &'static str {
    crate::i18n::notifications::notification_overlay::clear_all()
}
fn active_tasks() -> &'static str {
    crate::i18n::notifications::notification_overlay::active_tasks()
}

/// The two dismiss glyphs.
const TASK_DISMISS_ICON: &str = "xmark";
const NOTICE_DISMISS_ICON: &str = "checkmark-outline";

/// Slint's `Color.transparentize`.
fn transparentize(color: Color, amount: f32) -> Color {
    Color {
        a: color.a * (1.0 - amount),
        ..color
    }
}

/// The right half of a card's radius, which a dismiss column carries.
fn dismiss_radius() -> Radius {
    Radius {
        top_left: 0.0,
        bottom_left: 0.0,
        top_right: CARD_RADIUS,
        bottom_right: CARD_RADIUS,
    }
}

/// The dismiss column, easing between the Slint's three 120ms fills.
fn dismiss_button(
    tokens: Tokens,
    icon: &'static str,
    ink: Color,
    enabled: bool,
    message: Message,
) -> Element<'static, Message> {
    let content = container(AppIcon::new(tokens, icon).size(DISMISS_ICON).color(ink))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center);

    let mut dismiss = PressableFill::new(content)
        .rest(transparentize(tokens.surface_1, 1.0 - DISMISS_REST_ALPHA))
        .hover(transparentize(tokens.surface_1, 1.0 - DISMISS_ACTIVE_ALPHA))
        .press(transparentize(tokens.surface_2, 1.0 - DISMISS_ACTIVE_ALPHA))
        .border(Border {
            radius: dismiss_radius(),
            ..Border::default()
        })
        .size(Length::Fixed(DISMISS_COLUMN), Length::Fill)
        .duration(Duration::from_millis(120))
        .enabled(enabled);
    if enabled {
        dismiss = dismiss.on_press(message);
    }
    dismiss.into()
}

/// The 42px icon column over a card's left rounded corners.
fn icon_column(tokens: Tokens, icon: String, ink: Color) -> Element<'static, Message> {
    container(AppIcon::new(tokens, icon).size(ICON_SIZE).color(ink))
        .width(Length::Fixed(ICON_COLUMN))
        .height(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.mantle)),
            border: Border {
                radius: iced::border::Radius {
                    top_left: CARD_RADIUS,
                    bottom_left: CARD_RADIUS,
                    top_right: 0.0,
                    bottom_right: 0.0,
                },
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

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

/// Draws a dismissed toast along the `.slint`'s 450ms toss, fading it as it
/// goes and collapsing the slot it leaves behind.
struct Toss<'a, Message> {
    content: Element<'a, Message>,
    falling: bool,
    on_finish: Message,
}

impl<'a, Message> Toss<'a, Message> {
    fn new(content: impl Into<Element<'a, Message>>, falling: bool, on_finish: Message) -> Self {
        Self {
            content: content.into(),
            falling,
            on_finish,
        }
    }
}

struct TossState {
    active: bool,
    started: Option<Instant>,
    progress: f32,
    slot: f32,
    finished: bool,
}

impl TossState {
    fn new() -> Self {
        Self {
            active: false,
            started: None,
            progress: 0.0,
            slot: 1.0,
            finished: false,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Toss<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TossState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TossState::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let size = content.size();
        let slot = if self.falling {
            tree.state.downcast_ref::<TossState>().slot
        } else {
            1.0
        };

        layout::Node::with_children(Size::new(size.width, size.height * slot), vec![content])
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<TossState>();

            if self.falling {
                if !state.active {
                    state.active = true;
                    state.started = Some(*now);
                    state.progress = 0.0;
                    state.slot = 1.0;
                    state.finished = false;
                }

                let started = state.started.unwrap_or(*now);
                let elapsed = now.saturating_duration_since(started);
                let progress =
                    (elapsed.as_secs_f32() / FALL_DURATION.as_secs_f32()).clamp(0.0, 1.0);
                let slot = fall_slot(elapsed);

                if (slot - state.slot).abs() > f32::EPSILON {
                    state.slot = slot;
                    shell.invalidate_layout();
                }
                state.progress = progress;

                if progress < 1.0 {
                    shell.request_redraw();
                } else if !state.finished {
                    state.finished = true;
                    shell.publish(self.on_finish.clone());
                }
            } else if state.active {
                *state = TossState::new();
                shell.invalidate_layout();
                shell.request_redraw();
            }
        }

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
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.falling {
            return mouse::Interaction::default();
        }

        match layout.children().next() {
            Some(content) => self.content.as_widget().mouse_interaction(
                &tree.children[0],
                content,
                cursor,
                viewport,
                renderer,
            ),
            None => mouse::Interaction::default(),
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
        let Some(content) = layout.children().next() else {
            return;
        };
        let state = tree.state.downcast_ref::<TossState>();
        let progress = if self.falling { state.progress } else { 0.0 };

        if progress <= 0.0 {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                content,
                cursor,
                viewport,
            );

            return;
        }
        if progress >= 1.0 {
            return;
        }

        let (dx, dy, rotation, alpha) = fall_pose(progress);
        if alpha <= 0.0 {
            return;
        }

        let bounds = content.bounds();
        let center = bounds.center();
        let transformation = Transformation::translate(center.x + dx, center.y + dy)
            * Transformation::rotate(rotation)
            * Transformation::translate(-center.x, -center.y);
        let group_bounds = Rectangle {
            x: bounds.x - FALL_GROUP_MARGIN,
            y: bounds.y - FALL_GROUP_MARGIN,
            width: bounds.width + FALL_GROUP_MARGIN * 2.0,
            height: bounds.height + FALL_GROUP_MARGIN * 2.0,
        };

        renderer.with_group(
            group_bounds,
            renderer::Group::opacity(alpha).transformed(transformation),
            |renderer| {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    content,
                    cursor,
                    viewport,
                );
            },
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: Clone + 'a> From<Toss<'a, Message>> for Element<'a, Message> {
    fn from(toss: Toss<'a, Message>) -> Self {
        Self::new(toss)
    }
}

/// One running task: `TaskItem` in `globals/tasks.slint`, with the two
/// `TaskText` lookups resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaskItem {
    id: u64,
    icon: String,
    title: String,
    detail: String,
    value: f32,
    max: f32,
    indeterminate: bool,
    queued: bool,
    cancelling: bool,
    /// `action-kind`: what pressing the card runs, `"none"` when it runs
    /// nothing.
    action_kind: String,
    /// `closing`: the preview's deadline passed and it is leaving.
    closing: bool,
}

impl TaskItem {
    /// A task with the struct's defaults: nothing running, nothing to press.
    pub fn new(id: u64) -> Self {
        Self {
            id,
            icon: String::new(),
            title: String::new(),
            detail: String::new(),
            value: 0.0,
            max: 0.0,
            indeterminate: false,
            queued: false,
            cancelling: false,
            action_kind: String::new(),
            closing: false,
        }
    }

    /// `id`.
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// `icon`, an `AppIcon` name.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `TaskText.title(item)`, resolved.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `TaskText.detail(item)`, resolved.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    /// `value` and `max`, the progress strip's share.
    pub fn progress(mut self, value: f32, max: f32) -> Self {
        self.value = value;
        self.max = max;
        self
    }

    /// `indeterminate`: no measurable progress, so the strip does not fill.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// `queued`: the task has not written anything yet.
    pub fn queued(mut self, queued: bool) -> Self {
        self.queued = queued;
        self
    }

    /// `cancelling`: a stop was asked for and has not landed.
    pub fn cancelling(mut self, cancelling: bool) -> Self {
        self.cancelling = cancelling;
        self
    }

    /// `action-kind`, `"none"` when the card has nothing to press.
    pub fn action_kind(mut self, action_kind: impl Into<String>) -> Self {
        self.action_kind = action_kind.into();
        self
    }

    /// `closing`.
    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }
}

/// One notice: `NotificationItem` in `globals/notifications.slint`, with the two
/// `NotificationText` lookups resolved by the caller.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationItem {
    id: u64,
    icon: String,
    title: String,
    body: String,
    /// `has-action`: the notice runs something when its body is pressed.
    has_action: bool,
    /// `closing`.
    closing: bool,
    /// `falling`: a toast's toss is in flight.
    falling: bool,
}

impl NotificationItem {
    /// A notice with the struct's defaults.
    pub fn new(id: u64) -> Self {
        Self {
            id,
            icon: String::new(),
            title: String::new(),
            body: String::new(),
            has_action: false,
            closing: false,
            falling: false,
        }
    }

    /// `id`.
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// `icon`, an `AppIcon` name.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `NotificationText.notification-title(item)`, resolved; `""` for an
    /// untitled notice, whose body then centres in the floor's spare height.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `NotificationText.notification-body(item)`, resolved.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    /// `has-action`.
    pub fn has_action(mut self, has_action: bool) -> Self {
        self.has_action = has_action;
        self
    }

    /// `closing`.
    pub fn closing(mut self, closing: bool) -> Self {
        self.closing = closing;
        self
    }

    /// `falling`.
    pub fn falling(mut self, falling: bool) -> Self {
        self.falling = falling;
        self
    }
}

/// The 4px progress strip at the bottom of a task card: `TaskBar` in the
/// `.slint` file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TaskBar {
    value: f32,
    max: f32,
    loading: bool,
}

impl TaskBar {
    /// The `.slint` defaults: empty and not loading.
    pub fn new() -> Self {
        Self {
            value: 0.0,
            max: 0.0,
            loading: false,
        }
    }

    /// `value`, against `max`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// `max`.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// `loading`: the strip shows a sweep instead of a share. The sweep is an
    /// `animation-tick()` phase, which a widget cannot read, so the bar holds a
    /// half-width fill.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The share of the width the fill takes.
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

/// One running task: `TaskRow` in the `.slint` file.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskRow<'a> {
    item: &'a TaskItem,
}

impl<'a> TaskRow<'a> {
    /// A row over `item`.
    pub fn new(item: &'a TaskItem) -> Self {
        Self { item }
    }

    /// `item`.
    pub fn item(mut self, item: &'a TaskItem) -> Self {
        self.item = item;
        self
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

        let has_action = item.action_kind != "none";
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

        let strip = TaskBar::new()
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

/// One floating preview of a running task: `TaskToast` in the `.slint` file.
///
/// The card is [`TaskRow`]'s with a shadow; the entrance, the deadline and the
/// body fade are the caller's, as the module documentation says.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskToast<'a> {
    item: &'a TaskItem,
}

impl<'a> TaskToast<'a> {
    /// A toast over `item`.
    pub fn new(item: &'a TaskItem) -> Self {
        Self { item }
    }

    /// `item`.
    pub fn item(mut self, item: &'a TaskItem) -> Self {
        self.item = item;
        self
    }

    /// The 76px slot: the card floats on its own shadow, so the card is drawn
    /// inside a transparent slot rather than carrying it.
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

/// One notification card: `NotificationRow` in the `.slint` file.
///
/// The `.slint` component carries properties that steer its own animations;
/// they are kept as builders. `slide-distance`, `slide-on-exit`, `clearing` and
/// `clear-index` shape the slide and stagger the row wraps, `fall-on-dismiss`
/// turns its checkmark into the toss, `floating` draws this card's shadow and
/// `fade-on-body-click` names the 160ms body fade left to the caller.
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
    /// A centre row: 24px of travel, flat, sliding on exit.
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

    /// `item`.
    pub fn item(mut self, item: &'a NotificationItem) -> Self {
        self.item = item;
        self
    }

    /// `slide-distance`: how far the card travels on its way out.
    pub fn slide_distance(mut self, slide_distance: f32) -> Self {
        self.slide_distance = slide_distance;
        self
    }

    /// `floating`: a preview draws a shadow, the centre card stays flat.
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }

    /// `clearing`: the centre's Clear all is running.
    pub fn clearing(mut self, clearing: bool) -> Self {
        self.clearing = clearing;
        self
    }

    /// `clear-index`: the row's place in Clear all's 40ms stagger.
    pub fn clear_index(mut self, clear_index: usize) -> Self {
        self.clear_index = clear_index;
        self
    }

    /// `fall-on-dismiss`: a toast's toss drops the card instead of sliding it.
    pub fn fall_on_dismiss(mut self, fall_on_dismiss: bool) -> Self {
        self.fall_on_dismiss = fall_on_dismiss;
        self
    }

    /// `slide-on-exit`.
    pub fn slide_on_exit(mut self, slide_on_exit: bool) -> Self {
        self.slide_on_exit = slide_on_exit;
        self
    }

    /// `fade-on-body-click`.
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

    /// The slide distance's own property, which the caller's animation uses.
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

/// One floating preview: `NotificationToast` in the `.slint` file, a
/// [`NotificationRow`] with the toast's own configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct NotificationToast<'a> {
    item: &'a NotificationItem,
}

impl<'a> NotificationToast<'a> {
    /// A toast over `item`.
    pub fn new(item: &'a NotificationItem) -> Self {
        Self { item }
    }

    /// `item`.
    pub fn item(mut self, item: &'a NotificationItem) -> Self {
        self.item = item;
        self
    }

    /// `slide-distance: 48px`, floating, tossing on dismiss and fading before its
    /// action runs.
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

/// The floating previews in the window's top-right corner: `NotificationToasts`
/// in the `.slint` file. Expiry leaves the centre untouched.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationToasts {
    tasks: Vec<TaskItem>,
    notifications: Vec<NotificationItem>,
}

impl NotificationToasts {
    /// The `.slint` default: no previews.
    pub fn new() -> Self {
        Self::default()
    }

    /// `TaskState.toasts`: the running task previews, drawn first.
    pub fn tasks(mut self, tasks: Vec<TaskItem>) -> Self {
        self.tasks = tasks;
        self
    }

    /// `NotificationState.toasts`: the notice previews, below the task ones.
    pub fn notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.notifications = notifications;
        self
    }

    /// The bottom of the task stack, and so the top of the notice stack.
    pub fn notice_offset(&self) -> f32 {
        if self.tasks.is_empty() {
            TOAST_MARGIN
        } else {
            TOAST_MARGIN + self.tasks.len() as f32 * TASK_TOAST_PITCH - 8.0 + 8.0
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut stack = column![]
            .width(Length::Fixed(TOAST_WIDTH))
            .spacing(NOTICE_SPACING);

        if !self.tasks.is_empty() {
            let tasks = keyed_column(self.tasks.iter().map(|item| {
                (
                    item.id,
                    container(TaskToast::new(item).view(tokens))
                        .width(Length::Fill)
                        .height(Length::Fixed(TASK_HEIGHT))
                        .into(),
                )
            }))
            .width(Length::Fill)
            .spacing(NOTICE_SPACING);
            stack = stack.push(tasks);
        }

        if !self.notifications.is_empty() {
            let notices = keyed_column(self.notifications.iter().map(|item| {
                (
                    item.id,
                    container(NotificationToast::new(item).view(tokens))
                        .width(Length::Fill)
                        .into(),
                )
            }))
            .width(Length::Fill)
            .spacing(NOTICE_SPACING);
            stack = stack.push(notices);
        }

        container(stack)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: TOAST_MARGIN,
                right: TOAST_MARGIN,
                ..Padding::ZERO
            })
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Top)
            .into()
    }
}

/// The notification centre: `NotificationOverlay` in the `.slint` file, a
/// right-side panel like the news surface, over the shared scrim.
///
/// The panel's 600ms `ease-out-quint` slide, its 300ms fade and the
/// `clear-index * 40ms` stagger of Clear all are the caller's; so is keeping the
/// rows mounted while they leave.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NotificationOverlay {
    visible: bool,
    clearing: bool,
    tasks: Vec<TaskItem>,
    notifications: Vec<NotificationItem>,
}

impl NotificationOverlay {
    /// The `.slint` default: closed.
    pub fn new() -> Self {
        Self::default()
    }

    /// `NotificationState.visible`, and with it whether the panel is drawn.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// The centre's `clearing`: Clear all has started and the rows are leaving.
    pub fn clearing(mut self, clearing: bool) -> Self {
        self.clearing = clearing;
        self
    }

    /// `TaskState.tasks`, drawn above the notices.
    pub fn tasks(mut self, tasks: Vec<TaskItem>) -> Self {
        self.tasks = tasks;
        self
    }

    /// `NotificationState.notifications`.
    pub fn notifications(mut self, notifications: Vec<NotificationItem>) -> Self {
        self.notifications = notifications;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let visible = self.visible;

        let mut panel = column![self.heading(tokens)]
            .spacing(PANEL_SPACING)
            .push(self.task_section(tokens, visible));

        if !self.notifications.is_empty() {
            panel = panel.push(self.notice_section(tokens, visible));
        }

        let panel = opaque(
            container(self.scroll(tokens, panel))
                .width(Length::Fixed(PANEL_WIDTH))
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(tokens.base)),
                    shadow: Shadow {
                        color: PANEL_SHADOW,
                        offset: Vector::ZERO,
                        blur_radius: PANEL_SHADOW_BLUR,
                    },
                    ..container::Style::default()
                }),
        );

        let panel: Element<'static, Message> = Animate::enter(panel, visible)
            .opacity(1.0, 1.0)
            .translate((PANEL_WIDTH, 0.0), (0.0, 0.0))
            .enter_duration(PANEL_TRANSITION)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(PANEL_TRANSITION)
            .leave_easing(Easing::EaseOutQuint)
            .into();

        let panel = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .align_y(alignment::Vertical::Top);

        let dismiss: Element<'static, Message> =
            mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Close)
                .into();

        let root: Element<'static, Message> = stack![dismiss, panel]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'static, Message> = opaque(root);

        let root: Element<'static, Message> = Animate::enter(root, visible)
            .opacity(0.0, 1.0)
            .enter_duration(PANEL_FADE)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(PANEL_FADE)
            .leave_easing(Easing::EaseOutQuint)
            .gate(true)
            .into();

        container(root)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }

    /// The panel's `ScrollView`, 8px inset top and bottom.
    fn scroll(
        &self,
        tokens: Tokens,
        content: impl Into<Element<'static, Message>>,
    ) -> Element<'static, Message> {
        container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 16.0,
                bottom: 16.0,
                ..Padding::ZERO
            })
            .into()
    }

    /// The heading row: the title, the count in `mauve`, the slack, Clear all.
    fn heading(&self, tokens: Tokens) -> Element<'static, Message> {
        let bold = Font {
            weight: iced::font::Weight::Bold,
            ..tokens.body_font()
        };

        let clear: Element<'static, Message> = if self.clearing || self.notifications.is_empty() {
            text(clear_all()).size(CLEAR_SIZE).color(tokens.text).into()
        } else {
            mouse_area(text(clear_all()).size(CLEAR_SIZE).color(tokens.text))
                .on_press(Message::ClearAll)
                .into()
        };

        container(
            row![
                text(title())
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.text),
                text(format!("{}", self.notifications.len()))
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.mauve),
                space().width(Length::Fill),
                Element::from(clear),
            ]
            .spacing(PANEL_SPACING)
            .align_y(alignment::Vertical::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(HEADING_HEIGHT))
        .padding(Padding::ZERO.horizontal(PANEL_PADDING))
        .into()
    }

    /// "Active tasks" and the rows under it, each at its own 84px pitch.
    fn task_section(&self, tokens: Tokens, visible: bool) -> Element<'static, Message> {
        let bold = Font {
            weight: iced::font::Weight::Bold,
            ..tokens.body_font()
        };

        let header = container(
            row![
                text(active_tasks())
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.text),
                text(format!("{}", self.tasks.len()))
                    .size(HEADING_SIZE)
                    .font(bold)
                    .color(tokens.mauve),
            ]
            .spacing(PANEL_SPACING),
        )
        .width(Length::Fill)
        .height(Length::Fixed(HEADING_HEIGHT));

        let rows = column![header].spacing(TASK_SPACING).push(
            keyed_column(self.tasks.iter().map(|item| {
                let content = container(self.task_row(tokens, item))
                    .width(Length::Fill)
                    .height(Length::Fixed(TASK_ROW_PITCH - 8.0));
                let animate = if visible {
                    Animate::enter(content, true)
                } else {
                    Animate::new(content, 1.0)
                };
                let row: Element<'static, Message> = animate
                    .opacity(0.0, 1.0)
                    .translate((24.0, 0.0), (0.0, 0.0))
                    .enter_duration(ROW_ENTER)
                    .enter_easing(Easing::Custom(row_enter_curve))
                    .into();
                (item.id, row)
            }))
            .width(Length::Fill)
            .spacing(NOTICE_SPACING),
        );

        container(rows)
            .width(Length::Fill)
            .padding(Padding::ZERO.horizontal(PANEL_PADDING))
            .into()
    }

    fn task_row(&self, tokens: Tokens, item: &TaskItem) -> Element<'static, Message> {
        TaskRow::new(item).view(tokens)
    }

    /// The notices, each in its own slot: a card's height follows its text, so
    /// they stack in a column rather than at a pitch.
    fn notice_section(&self, tokens: Tokens, visible: bool) -> Element<'static, Message> {
        let rows = keyed_column(self.notifications.iter().enumerate().map(|(index, item)| {
            let row: Element<'static, Message> = NotificationRow::new(item)
                .clearing(self.clearing)
                .clear_index(index)
                .slide_on_exit(false)
                .play_entrance(visible)
                .view(tokens);
            (item.id, row)
        }))
        .spacing(NOTICE_SPACING)
        .width(Length::Fill);

        container(rows)
            .width(Length::Fill)
            .padding(Padding::ZERO.horizontal(PANEL_PADDING))
            .into()
    }
}

/// The notification card for one projected centre entry.
pub fn notification_item(
    card: &crate::services::notifications::NotificationCard,
) -> NotificationItem {
    NotificationItem::new(card.id)
        .icon(card.icon.as_str())
        .title(card.title.as_str())
        .body(card.body.as_str())
        .has_action(card.has_action)
        .closing(card.closing)
        .falling(card.falling)
}

/// The task card for one shared task row.
pub fn task_item(item: &crate::shared::TaskItem) -> TaskItem {
    TaskItem::new(item.id)
        .icon(item.icon)
        .title(item.title.clone())
        .detail(item.detail.clone())
        .progress(item.value, item.max)
        .indeterminate(item.indeterminate)
        .queued(item.queued)
        .cancelling(item.cancelling)
        .action_kind(if item.failed {
            "none"
        } else if item.running {
            "cancel"
        } else {
            "none"
        })
        .closing(item.closing)
}

/// The notification centre layer from the shared controllers' state.
pub fn overlay_layer(
    notifications: &crate::services::notifications::Notifications,
    tasks: &crate::shared::TaskState,
    tokens: Tokens,
) -> Element<'static, Message> {
    NotificationOverlay::new()
        .visible(notifications.visible())
        .clearing(notifications.clearing())
        .notifications(
            notifications
                .items()
                .iter()
                .map(notification_item)
                .collect(),
        )
        .tasks(tasks.items.iter().map(task_item).collect())
        .view(tokens)
}

/// The floating notification previews from the shared controllers' state.
pub fn toasts_layer(
    notifications: &crate::services::notifications::Notifications,
    tasks: &crate::shared::TaskState,
    tokens: Tokens,
) -> Element<'static, Message> {
    NotificationToasts::new()
        .notifications(
            notifications
                .previews()
                .iter()
                .map(notification_item)
                .collect(),
        )
        .tasks(tasks.previews.iter().map(task_item).collect())
        .view(tokens)
}

/// The two lists' calls, one variant per `TaskState` / `NotificationState` call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `NotificationState.close`, from the scrim.
    Close,
    /// `NotificationState.clear`, once Clear all's stagger ended.
    ClearAll,
    /// `TaskState.activate`: the task's card was pressed.
    TaskActivate(u64),
    /// `TaskState.request-cancel`: the task's X was pressed.
    TaskCancel(u64),
    /// A task preview's five seconds ran out with the pointer away.
    TaskDeadline(u64),
    /// `TaskState.expire-toast`: the preview's deadline passed or it was
    /// dismissed.
    TaskExpireToast(u64),
    /// A notice preview's five seconds ran out with the pointer away.
    NotificationDeadline(u64),
    /// `NotificationState.activate`: the notice's action runs.
    NotificationActivate(u64),
    /// `NotificationState.dismiss`: the notice itself goes.
    NotificationDismiss(u64),
    /// `NotificationRow`'s checkmark on a toast: the preview starts its toss.
    NotificationFall(u64),
    /// The toss landed: the notice and its preview are dropped.
    NotificationFallDone(u64),
    /// `NotificationState.expire`: only the preview goes.
    NotificationExpire(u64),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn tokens() -> Tokens {
        Tokens::new(Flavor::Mocha, false)
    }

    #[test]
    fn the_bar_fills_by_its_share() {
        assert_eq!(TaskBar::new().max(10.0).value(5.0).fill(), 0.5);
        assert_eq!(TaskBar::new().max(10.0).value(20.0).fill(), 1.0);
        assert_eq!(TaskBar::new().max(0.0).value(3.0).fill(), 0.0);
        assert_eq!(TaskBar::new().loading(true).fill(), 0.5);
    }

    #[test]
    fn a_closed_centre_draws_nothing() {
        let centre = NotificationOverlay::new();

        assert!(!centre.visible);
        let _: Element<'_, Message> = centre.view(tokens());
    }

    #[test]
    fn the_centre_draws_both_lists() {
        let centre = NotificationOverlay::new()
            .visible(true)
            .tasks(vec![
                TaskItem::new(1)
                    .icon("download")
                    .title("Downloading")
                    .detail("assets")
                    .progress(1.0, 4.0),
            ])
            .notifications(vec![
                NotificationItem::new(2).icon("checkmark").body("Done"),
                NotificationItem::new(3)
                    .icon("alert")
                    .title("Heads up")
                    .body("Something happened")
                    .has_action(true),
            ]);

        let _: Element<'_, Message> = centre.view(tokens());
    }

    #[test]
    fn the_previews_stack_tasks_first() {
        let toasts = NotificationToasts::new()
            .tasks(vec![TaskItem::new(1), TaskItem::new(2)])
            .notifications(vec![NotificationItem::new(3).body("Done")]);

        assert_eq!(
            toasts.notice_offset(),
            TOAST_MARGIN + 2.0 * TASK_TOAST_PITCH - 8.0 + 8.0
        );
        let view: Element<'_, Message> = toasts.view(tokens());
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }

    #[test]
    fn a_centre_row_does_not_slide_but_a_toast_does() {
        let item = NotificationItem::new(1);
        let row = NotificationRow::new(&item).slide_on_exit(false);
        let toast = NotificationRow::new(&item);

        assert_eq!(row.travel(), 0.0);
        assert_eq!(toast.travel(), 24.0);
    }

    #[test]
    fn the_toss_follows_the_slint_parabola() {
        let (dx, dy, rotation, alpha) = fall_pose(1.0);
        assert!((dx + 279.0).abs() < 0.01);
        assert!((dy - 436.5).abs() < 0.01);
        assert!((rotation.to_degrees() + 22.5).abs() < 0.01);
        assert!(alpha.abs() < 1e-6);

        let (_, rising, turn, half) = fall_pose(0.5);
        assert!(half > 0.0 && half < 1.0);
        assert!((half - 0.5).abs() < 1e-6);
        assert!(rising > 0.0);
        assert!((turn.to_degrees() + 11.25).abs() < 0.01);

        // The toss lifts a little before gravity takes it down.
        let (_, lift, _, _) = fall_pose(0.05);
        assert!(lift < 0.0);
    }

    #[test]
    fn the_toss_slot_holds_then_collapses() {
        assert_eq!(fall_slot(Duration::ZERO), 1.0);
        assert_eq!(fall_slot(Duration::from_millis(250)), 1.0);
        assert_eq!(fall_slot(Duration::from_millis(450)), 0.0);
        assert!(fall_slot(Duration::from_millis(350)) > 0.0);
    }
}
