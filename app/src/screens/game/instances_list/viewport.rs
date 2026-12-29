// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The custom list viewport: absolute row placement, per-row animation, smooth
//! scroll and the draggable scrollbar.

use std::collections::HashMap;
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::keyboard::{self, Modifiers};
use iced::time::Instant;
use iced::{
    Background, Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme,
    Vector, mouse, window,
};

use crate::graphics::Tokens;

use super::card::CardState;
use super::{
    APPEAR_DURATION, APPEAR_DX, COLLAPSE_DURATION, CONTENT_CARD_LEFT, FLIP_DURATION,
    GROUP_SCROLL_TOP, INTRO_CARD_DELAY, INTRO_DURATION, INTRO_DX, INTRO_ROW_PITCH, INTRO_STAGGER,
    Message, OVERHANG, RAIL_OFFSET, REVEAL_DELAY, ROOT_WIDTH, ROW_FADE_DURATION, ROW_TOP,
    ROW_WIDTH, SCROLL_LERP, SCROLLBAR_BOTTOM, SCROLLBAR_HOT_DURATION, SCROLLBAR_INTRO_DELAY,
    SCROLLBAR_INTRO_DURATION, SCROLLBAR_PRESS_DURATION, SCROLLBAR_RIGHT, SCROLLBAR_TOP,
    SCROLLBAR_WIDTH, THUMB_HOT, THUMB_MIN, THUMB_OPACITY_HOT, THUMB_OPACITY_REST, THUMB_REST,
    WHEEL_STEP, alpha,
};

pub(super) fn rail_x(viewport_center_y: f32, viewport_height: f32) -> f32 {
    if viewport_height <= 0.0 {
        return 0.0;
    }

    let t = ((viewport_center_y - viewport_height / 2.0) / viewport_height).clamp(-1.0, 1.0);

    -RAIL_OFFSET * (1.0 - t * t)
}

pub(super) struct ListRow<'a> {
    pub(super) row_y: f32,
    pub(super) height: f32,
    pub(super) opacity: f32,
    pub(super) flip: bool,
    pub(super) base_left: f32,
    pub(super) child_height: f32,
    pub(super) right_clicked: Option<String>,
    pub(super) content: Element<'a, Message>,
}

struct RowAnim {
    y: Animation<f32>,
    y_value: f32,
    y_target: f32,
    opacity: Animation<f32>,
    opacity_value: f32,
    opacity_target: f32,
    intro: Animation<f32>,
    intro_value: f32,
    intro_started: bool,
    intro_enabled: bool,
    appear: Animation<f32>,
    appear_value: f32,
    appear_started: bool,
    appear_enabled: bool,
}

impl RowAnim {
    fn new(row: &ListRow<'_>, list_intro: bool) -> Self {
        let (intro_value, intro_enabled, intro_started) = if list_intro {
            (0.0, true, false)
        } else {
            (1.0, false, true)
        };
        let (appear_value, appear_enabled, appear_started) = if list_intro {
            (1.0, false, true)
        } else {
            (0.0, true, false)
        };

        Self {
            y: Animation::new(row.row_y)
                .duration(Duration::from_millis(COLLAPSE_DURATION))
                .easing(Easing::EaseOutCubic),
            y_value: row.row_y,
            y_target: row.row_y,
            opacity: Animation::new(row.opacity)
                .duration(Duration::from_millis(ROW_FADE_DURATION))
                .easing(Easing::EaseOutCubic),
            opacity_value: row.opacity,
            opacity_target: row.opacity,
            intro: Animation::new(intro_value),
            intro_value,
            intro_started,
            intro_enabled,
            appear: Animation::new(appear_value),
            appear_value,
            appear_started,
            appear_enabled,
        }
    }
}

struct ScrollbarGeom {
    track: Rectangle,
    thumb_y: f32,
    thumb_height: f32,
}

struct ListState {
    keys: Vec<String>,
    rows: Vec<RowAnim>,
    scroll_y: f32,
    target_y: f32,
    scrolling: bool,
    last_tick: Option<Instant>,
    width: f32,
    height: f32,
    content_height: f32,
    last_max_scroll: f32,
    last_selection_serial: u64,
    last_group_scroll_serial: u64,
    serials_initialized: bool,
    intro_top: Option<f32>,
    keyboard_modifiers: Modifiers,
    scrollbar_hovered: bool,
    scrollbar_dragging: bool,
    drag_anchor: f32,
    scrollbar_hot: Animation<f32>,
    scrollbar_hot_value: f32,
    scrollbar_hot_target: f32,
    scrollbar_press: Animation<f32>,
    scrollbar_press_value: f32,
    scrollbar_press_target: f32,
    scrollbar_intro: Animation<f32>,
    scrollbar_intro_value: f32,
    scrollbar_intro_started: bool,
    scrollbar_intro_enabled: bool,
    last_toggle_lock_until: Option<Instant>,
    toggle_clamp_done: bool,
    last_dropdown_open: bool,
}

impl ListState {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            rows: Vec::new(),
            scroll_y: 0.0,
            target_y: 0.0,
            scrolling: false,
            last_tick: None,
            width: ROOT_WIDTH,
            height: 0.0,
            content_height: 0.0,
            last_max_scroll: 0.0,
            last_selection_serial: 0,
            last_group_scroll_serial: 0,
            serials_initialized: false,
            intro_top: None,
            keyboard_modifiers: Modifiers::default(),
            scrollbar_hovered: false,
            scrollbar_dragging: false,
            drag_anchor: 0.0,
            scrollbar_hot: Animation::new(0.0)
                .duration(Duration::from_millis(SCROLLBAR_HOT_DURATION))
                .easing(Easing::Linear),
            scrollbar_hot_value: 0.0,
            scrollbar_hot_target: 0.0,
            scrollbar_press: Animation::new(0.0)
                .duration(Duration::from_millis(SCROLLBAR_PRESS_DURATION))
                .easing(Easing::Linear),
            scrollbar_press_value: 0.0,
            scrollbar_press_target: 0.0,
            scrollbar_intro: Animation::new(0.0),
            scrollbar_intro_value: 0.0,
            scrollbar_intro_started: true,
            scrollbar_intro_enabled: false,
            last_toggle_lock_until: None,
            toggle_clamp_done: true,
            last_dropdown_open: false,
        }
    }

    fn viewport_width(&self) -> f32 {
        (self.width - OVERHANG).max(0.0)
    }

    /// Card and group rows widen with the list while keeping their right edge
    /// aligned with the overhanging list box at the ends of the parabolic rail.
    fn row_width(&self) -> f32 {
        (self.width - CONTENT_CARD_LEFT).max(ROW_WIDTH)
    }

    fn max_scroll(&self) -> f32 {
        (self.content_height - self.height).max(0.0)
    }

    fn center_target(&self, row_y: f32, row_height: f32) -> f32 {
        let max = self.max_scroll();
        (row_y + row_height / 2.0 - self.height / 2.0).clamp(0.0, max)
    }

    fn scrollbar_geom(&self) -> Option<ScrollbarGeom> {
        let max = self.max_scroll();
        if max <= 0.5 || self.height <= 0.0 {
            return None;
        }

        let track = Rectangle {
            x: self.viewport_width() - SCROLLBAR_RIGHT - SCROLLBAR_WIDTH,
            y: SCROLLBAR_TOP,
            width: SCROLLBAR_WIDTH,
            height: (self.height - SCROLLBAR_TOP - SCROLLBAR_BOTTOM).max(0.0),
        };
        if track.height <= 0.0 {
            return None;
        }

        let thumb_height = (track.height * self.height / self.content_height.max(self.height))
            .max(THUMB_MIN)
            .min(track.height);
        let travel = (track.height - thumb_height).max(0.0);
        let thumb_y = if travel > 0.0 {
            (self.scroll_y / max).clamp(0.0, 1.0) * travel
        } else {
            0.0
        };

        Some(ScrollbarGeom {
            track,
            thumb_y,
            thumb_height,
        })
    }

    fn settling(&self, settle_until: Option<Instant>, now: Instant) -> bool {
        settle_until.is_some_and(|until| now < until)
    }
}

/// A custom list viewport: absolute row placement, per-row glide/fade tracks,
/// the list's own smooth scroll and its draggable scrollbar.
pub(super) struct ListWidget<'a> {
    pub(super) tokens: Tokens,
    pub(super) keys: Vec<String>,
    pub(super) rows: Vec<ListRow<'a>>,
    pub(super) content_height: f32,
    pub(super) current_row: Option<(f32, f32)>,
    pub(super) intro_played: bool,
    pub(super) list_intro: bool,
    pub(super) selection_serial: u64,
    pub(super) group_scroll_y: f32,
    pub(super) group_scroll_serial: u64,
    pub(super) settle_until: Option<Instant>,
    pub(super) toggle_lock_until: Option<Instant>,
    pub(super) dropdown_open: bool,
}

impl<'a> ListWidget<'a> {
    fn row_translation(
        &self,
        row: &ListRow<'_>,
        anim: &RowAnim,
        state: &ListState,
    ) -> (f32, f32, f32) {
        let center_y = anim.y_value + row.height / 2.0 - state.scroll_y;
        let rail = rail_x(center_y, state.height);
        let intro_dx = INTRO_DX * (1.0 - anim.intro_value);
        let appear_dx = APPEAR_DX * (1.0 - anim.appear_value);
        let x = intro_dx + appear_dx + row.base_left + rail;
        let y = anim.y_value - state.scroll_y + ROW_TOP;
        let opacity = (anim.intro_value * anim.appear_value * anim.opacity_value).clamp(0.0, 1.0);
        (x, y, opacity)
    }

    fn tick(&self, state: &mut ListState, now: Instant, shell: &mut Shell<'_, Message>) {
        let max = state.max_scroll();
        let settling = state.settling(self.settle_until, now);

        if (max - state.last_max_scroll).abs() > 0.001 {
            state.last_max_scroll = max;
            if !settling {
                state.target_y = state.target_y.clamp(0.0, max);
            }
        }

        if self.toggle_lock_until != state.last_toggle_lock_until {
            state.last_toggle_lock_until = self.toggle_lock_until;
            state.toggle_clamp_done = false;
        }
        if let Some(until) = self.toggle_lock_until
            && !state.toggle_clamp_done
            && now >= until
        {
            state.target_y = state.target_y.clamp(0.0, max);
            state.toggle_clamp_done = true;
        }

        if self.dropdown_open && !state.last_dropdown_open {
            state.target_y = state.scroll_y;
            state.scrolling = false;
        }
        state.last_dropdown_open = self.dropdown_open;

        if self.selection_serial != state.last_selection_serial {
            state.last_selection_serial = self.selection_serial;
            if let Some((row_y, row_height)) = self.current_row {
                state.target_y = state.center_target(row_y, row_height);
            }
        }
        if self.group_scroll_serial != state.last_group_scroll_serial {
            state.last_group_scroll_serial = self.group_scroll_serial;
            state.target_y = (self.group_scroll_y - GROUP_SCROLL_TOP).clamp(0.0, max);
        }

        // The intro waits for the list to be measured: jump to the current row
        // first, capture that top, then start the stagger from it.
        if state.intro_top.is_none() && self.intro_played {
            if let Some((row_y, row_height)) = self.current_row {
                let target = state.center_target(row_y, row_height);
                state.scroll_y = target;
                state.target_y = target;
            }
            state.intro_top = Some(state.scroll_y);
            state.scrollbar_intro_enabled = true;
            state.scrollbar_intro_started = false;
            state.scrollbar_intro_value = 0.0;
            state.scrollbar_intro = Animation::new(0.0)
                .duration(Duration::from_millis(SCROLLBAR_INTRO_DURATION))
                .delay(Duration::from_millis(SCROLLBAR_INTRO_DELAY))
                .easing(Easing::EaseOutQuart);
        }

        // The smooth scroll: 16% of the remaining distance per 60Hz frame, scaled
        // by the real elapsed time.
        let clamped_target = if settling {
            state.target_y
        } else {
            state.target_y.clamp(0.0, max)
        };
        let remaining = clamped_target - state.scroll_y;
        if remaining.abs() > 0.5 {
            if !state.scrolling {
                state.scrolling = true;
                state.last_tick = Some(now);
            } else {
                let last = state.last_tick.unwrap_or(now);
                let dt = now.duration_since(last).as_secs_f32().clamp(0.004, 0.05);
                let factor = 1.0 - (1.0 - SCROLL_LERP).powf(dt * 60.0);
                state.scroll_y += remaining * factor;
                state.last_tick = Some(now);
            }
            shell.request_redraw();
        } else {
            state.scrolling = false;
            state.scroll_y = clamped_target;
        }

        // Scrollbar hover and press fades.
        let hot_target = f32::from(state.scrollbar_hovered || state.scrollbar_dragging);
        if state.scrollbar_hot_target != hot_target {
            state.scrollbar_hot_target = hot_target;
            state.scrollbar_hot.go_mut(hot_target, now);
        }
        state.scrollbar_hot_value = state.scrollbar_hot.interpolate_with(|value| value, now);
        let press_target = f32::from(state.scrollbar_dragging);
        if state.scrollbar_press_target != press_target {
            state.scrollbar_press_target = press_target;
            state.scrollbar_press.go_mut(press_target, now);
        }
        state.scrollbar_press_value = state.scrollbar_press.interpolate_with(|value| value, now);
        if state.scrollbar_hot.is_animating(now) || state.scrollbar_press.is_animating(now) {
            shell.request_redraw();
        }

        if state.scrollbar_intro_enabled && !state.scrollbar_intro_started && self.intro_played {
            state.scrollbar_intro_started = true;
            state.scrollbar_intro.go_mut(1.0, now);
        }
        if state.scrollbar_intro_enabled && state.scrollbar_intro_started {
            state.scrollbar_intro_value =
                state.scrollbar_intro.interpolate_with(|value| value, now);
            if state.scrollbar_intro.is_animating(now) {
                shell.request_redraw();
            } else {
                state.scrollbar_intro_value = 1.0;
            }
        } else if !state.scrollbar_intro_enabled {
            state.scrollbar_intro_value = 1.0;
        }

        let intro_steps = (state.height / INTRO_ROW_PITCH).max(1.0);
        for (row, anim) in self.rows.iter().zip(&mut state.rows) {
            if anim.opacity_target != row.opacity {
                anim.opacity_target = row.opacity;
                anim.opacity.go_mut(row.opacity, now);
            }
            if anim.y_target != row.row_y {
                let current = anim.y.interpolate_with(|value| value, now);
                let (duration, easing) = if row.flip {
                    (FLIP_DURATION, Easing::EaseOutQuint)
                } else {
                    (COLLAPSE_DURATION, Easing::EaseOutCubic)
                };
                anim.y = Animation::new(current)
                    .duration(Duration::from_millis(duration))
                    .easing(easing);
                anim.y.go_mut(row.row_y, now);
                anim.y_target = row.row_y;
            }

            if anim.intro_enabled && !anim.intro_started && self.intro_played {
                let intro_top = state.intro_top.unwrap_or(state.scroll_y);
                let rank = ((row.row_y - intro_top) / INTRO_ROW_PITCH).clamp(0.0, intro_steps);
                let delay = Duration::from_secs_f32(
                    (INTRO_CARD_DELAY as f32 + rank * INTRO_STAGGER as f32) / 1000.0,
                );
                anim.intro = Animation::new(0.0)
                    .duration(Duration::from_millis(INTRO_DURATION))
                    .delay(delay)
                    .easing(Easing::EaseOutQuart);
                anim.intro.go_mut(1.0, now);
                anim.intro_started = true;
            }
            if anim.appear_enabled && !anim.appear_started {
                anim.appear = Animation::new(0.0)
                    .duration(Duration::from_millis(APPEAR_DURATION))
                    .delay(Duration::from_millis(REVEAL_DELAY))
                    .easing(Easing::EaseOutQuint);
                anim.appear.go_mut(1.0, now);
                anim.appear_started = true;
            }

            anim.y_value = anim.y.interpolate_with(|value| value, now);
            anim.opacity_value = anim.opacity.interpolate_with(|value| value, now);
            if anim.intro_started {
                anim.intro_value = anim.intro.interpolate_with(|value| value, now);
            }
            if anim.appear_started {
                anim.appear_value = anim.appear.interpolate_with(|value| value, now);
            }

            let animating = anim.y.is_animating(now)
                || anim.opacity.is_animating(now)
                || (anim.intro_started && anim.intro.is_animating(now))
                || (anim.appear_started && anim.appear.is_animating(now));
            if animating {
                shell.request_redraw();
            } else {
                anim.y_value = row.row_y;
                anim.opacity_value = row.opacity;
                if anim.intro_started {
                    anim.intro_value = 1.0;
                }
                if anim.appear_started {
                    anim.appear_value = 1.0;
                }
            }
        }

        let mut deadline: Option<Instant> = None;
        if let Some(until) = self.toggle_lock_until
            && now < until
            && !state.toggle_clamp_done
        {
            deadline = Some(deadline.map_or(until, |current| current.min(until)));
        }
        if let Some(until) = self.settle_until
            && now < until
        {
            deadline = Some(deadline.map_or(until, |current| current.min(until)));
        }
        if let Some(deadline) = deadline {
            shell.request_redraw_at(deadline);
        }
    }

    fn drag_scrollbar(&self, state: &mut ListState, mouse_y: f32) {
        let Some(geom) = state.scrollbar_geom() else {
            return;
        };
        let max = state.max_scroll();
        let travel = geom.track.height - geom.thumb_height;
        if max <= 0.0 || travel <= 0.0 {
            return;
        }
        let relative = mouse_y - geom.track.y;
        let ratio = ((relative - state.drag_anchor) / travel).clamp(0.0, 1.0);
        state.target_y = ratio * max;
        state.scroll_y = state.target_y;
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for ListWidget<'a> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ListState>()
    }

    fn state(&self) -> tree::State {
        let mut state = ListState::new();
        state.keys = self.keys.clone();
        state.rows = self
            .rows
            .iter()
            .map(|row| RowAnim::new(row, self.list_intro))
            .collect();
        state.serials_initialized = true;
        state.last_selection_serial = self.selection_serial;
        state.last_group_scroll_serial = self.group_scroll_serial;
        tree::State::new(state)
    }

    fn children(&self) -> Vec<Tree> {
        self.rows
            .iter()
            .map(|row| Tree::new(&row.content))
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<ListState>();
        let old_keys = std::mem::replace(&mut state.keys, self.keys.clone());
        let old_rows = std::mem::take(&mut state.rows);
        let mut old: HashMap<String, (Tree, RowAnim)> = old_keys
            .into_iter()
            .zip(children.drain(..).zip(old_rows))
            .collect();
        let mut new_children = Vec::with_capacity(self.rows.len());
        let mut new_rows = Vec::with_capacity(self.rows.len());

        for (index, row) in self.rows.iter().enumerate() {
            let key = &self.keys[index];
            if let Some((mut old_tree, old_anim)) = old.remove(key) {
                old_tree.diff(&row.content);
                new_children.push(old_tree);
                new_rows.push(old_anim);
            } else {
                new_children.push(Tree::new(&row.content));
                new_rows.push(RowAnim::new(row, self.list_intro));
            }
        }

        *children = new_children;
        state.rows = new_rows;

        if !state.serials_initialized {
            state.serials_initialized = true;
            state.last_selection_serial = self.selection_serial;
            state.last_group_scroll_serial = self.group_scroll_serial;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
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
        let size = limits.resolve(Length::Fill, Length::Fill, Size::new(ROOT_WIDTH, 0.0));
        let state = tree.state.downcast_mut::<ListState>();
        state.width = size.width;
        state.height = size.height;
        state.content_height = self.content_height;

        let row_width = state.row_width();
        let mut nodes = Vec::with_capacity(self.rows.len());
        for (row, child_tree) in self.rows.iter_mut().zip(tree.children.iter_mut()) {
            let size = Size::new(row_width, row.child_height);
            let limits = layout::Limits::new(size, size);
            let mut node = row
                .content
                .as_widget_mut()
                .layout(child_tree, renderer, &limits);
            node.move_to_mut(Point::ORIGIN);
            nodes.push(node);
        }

        layout::Node::with_children(size, nodes)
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
            self.rows
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((row, state), layout)| {
                    row.content
                        .as_widget_mut()
                        .operate(state, layout, renderer, operation);
                });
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
        let Tree {
            state, children, ..
        } = tree;
        let state = state.downcast_mut::<ListState>();

        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.keyboard_modifiers = *modifiers;
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            self.tick(state, *now, shell);
        }

        state.content_height = self.content_height;
        let local = cursor.position_in(bounds);
        let geom = state.scrollbar_geom();
        let track_hit = geom.as_ref().is_some_and(|geom| {
            local.is_some_and(|point| {
                let hit = Rectangle {
                    x: geom.track.x - 2.0,
                    y: geom.track.y,
                    width: geom.track.width + 4.0,
                    height: geom.track.height,
                };
                hit.contains(point)
            })
        });
        if state.scrollbar_hovered != track_hit {
            state.scrollbar_hovered = track_hit;
            shell.request_redraw();
        }

        let now = Instant::now();
        let settling = state.settling(self.settle_until, now);
        let max_scroll = state.max_scroll();

        // The scrollbar sits above the rows: a press on the track starts a drag
        // before any row can take the click.
        if state.scrollbar_dragging {
            match event {
                Event::Mouse(mouse::Event::ButtonReleased(_)) => {
                    state.scrollbar_dragging = false;
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                    if let Some(point) = local {
                        self.drag_scrollbar(state, point.y);
                        shell.request_redraw();
                    }
                    shell.capture_event();
                    return;
                }
                _ => {}
            }
        } else if track_hit
            && let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
        {
            if settling || max_scroll <= 0.0 {
                return;
            }
            let Some(geom) = geom.as_ref() else {
                return;
            };
            let Some(point) = local else {
                return;
            };
            let relative = point.y - geom.track.y;
            state.drag_anchor =
                if relative >= geom.thumb_y && relative <= geom.thumb_y + geom.thumb_height {
                    relative - geom.thumb_y
                } else {
                    geom.thumb_height / 2.0
                };
            state.scrollbar_dragging = true;
            self.drag_scrollbar(state, point.y);
            shell.publish(Message::FocusCleared);
            shell.request_redraw();
            shell.capture_event();
            return;
        }

        if let Event::Mouse(mouse::Event::WheelScrolled { delta }) = event
            && cursor.is_over(bounds)
            && !state.scrollbar_dragging
        {
            if self.dropdown_open {
                shell.capture_event();
                return;
            }
            if !settling {
                if state.keyboard_modifiers.alt()
                    && let mouse::ScrollDelta::Lines { y, .. } = *delta
                    && y != 0.0
                {
                    shell.publish(Message::MoveSelection(if y > 0.0 { -1 } else { 1 }));
                    shell.capture_event();
                    return;
                }
                if max_scroll > 0.0 {
                    match *delta {
                        mouse::ScrollDelta::Lines { y, .. } => {
                            state.target_y =
                                (state.target_y - y * 60.0 * WHEEL_STEP).clamp(0.0, max_scroll);
                        }
                        mouse::ScrollDelta::Pixels { y, .. } => {
                            state.scroll_y = (state.scroll_y - y).clamp(0.0, max_scroll);
                            state.target_y = state.scroll_y;
                        }
                    }
                    shell.request_redraw();
                    shell.capture_event();
                    return;
                }
            }
        }

        // A card reports the context-menu anchor in window coordinates; doing
        // the hit test here keeps the reported position unshifted while the rows
        // draw at their animated offsets.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event
            && let Some(position) = cursor.position()
        {
            let origin = bounds;
            for index in (0..self.rows.len()).rev() {
                let row = &self.rows[index];
                let anim = &state.rows[index];
                let (tx, ty, opacity) = self.row_translation(row, anim, state);
                if opacity <= 0.01 {
                    continue;
                }
                let shift = if children[index].tag == tree::Tag::of::<CardState>() {
                    children[index]
                        .state
                        .downcast_ref::<CardState>()
                        .shift_value
                } else {
                    0.0
                };
                let hit = Rectangle {
                    x: origin.x + tx + shift,
                    y: origin.y + ty,
                    width: state.row_width(),
                    height: row.child_height,
                };
                if hit.contains(position) {
                    if let Some(key) = row.right_clicked.clone() {
                        shell.publish(Message::CardRightClicked {
                            key,
                            x: position.x,
                            y: position.y,
                        });
                    }
                    shell.capture_event();
                    return;
                }
            }
        }

        // Rows draw later rows on top, so intercept the pointer from the back.
        for index in (0..self.rows.len()).rev() {
            let (tx, ty, opacity) =
                self.row_translation(&self.rows[index], &state.rows[index], state);
            if opacity <= 0.01 {
                continue;
            }

            let child_cursor = cursor - Vector::new(tx, ty);
            let child_layout = layout.child(index);
            self.rows[index].content.as_widget_mut().update(
                &mut children[index],
                event,
                child_layout,
                child_cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );

            if shell.is_event_captured() {
                return;
            }
        }

        // A press no row took clears focus.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && cursor.is_over(bounds)
            && !shell.is_event_captured()
        {
            shell.publish(Message::FocusCleared);
            shell.capture_event();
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
        let Some(visible_bounds) = layout.bounds().intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<ListState>();

        renderer.with_layer(visible_bounds, |renderer| {
            for index in 0..self.rows.len() {
                let row = &self.rows[index];
                let anim = &state.rows[index];
                let (tx, ty, opacity) = self.row_translation(row, anim, state);
                if opacity <= 0.01 {
                    continue;
                }

                let child_layout = layout.child(index);
                let bounds = child_layout.bounds();
                let top = bounds.y + ty;
                let bottom = top + bounds.height;
                if bottom < visible_bounds.y - 40.0
                    || top > visible_bounds.y + visible_bounds.height + 40.0
                {
                    continue;
                }

                let child_state = &tree.children[index];
                let draw = |renderer: &mut iced::Renderer| {
                    renderer.with_translation(Vector::new(tx, ty), |renderer| {
                        row.content.as_widget().draw(
                            child_state,
                            renderer,
                            theme,
                            style,
                            child_layout,
                            cursor,
                            viewport,
                        );
                    });
                };

                if opacity >= 0.999 {
                    draw(renderer);
                } else {
                    let bounds = child_layout.bounds();
                    let margin = 32.0;
                    let bounds = Rectangle {
                        x: bounds.x + tx - margin,
                        y: bounds.y + ty - margin,
                        width: bounds.width + margin * 2.0,
                        height: bounds.height + margin * 2.0,
                    };
                    renderer.with_group(bounds, renderer::Group::opacity(opacity), draw);
                }
            }

            self.draw_scrollbar(renderer, state, layout.bounds());
        });
    }
}

impl ListWidget<'_> {
    fn draw_scrollbar(&self, renderer: &mut iced::Renderer, state: &ListState, origin: Rectangle) {
        let Some(geom) = state.scrollbar_geom() else {
            return;
        };
        let intro = state.scrollbar_intro_value.clamp(0.0, 1.0);
        if intro <= 0.01 {
            return;
        }

        let hot = state.scrollbar_hot_value.clamp(0.0, 1.0);
        let press = state.scrollbar_press_value.clamp(0.0, 1.0);
        let intro_dx = (SCROLLBAR_WIDTH + SCROLLBAR_RIGHT) * (1.0 - intro);
        let width = THUMB_REST + (THUMB_HOT - THUMB_REST) * hot;
        let x = geom.track.x + intro_dx - 2.0 * hot;
        let opacity = THUMB_OPACITY_REST + (THUMB_OPACITY_HOT - THUMB_OPACITY_REST) * hot;
        let scale = 1.0 - 0.1 * press;
        let thumb_height = geom.thumb_height * scale;
        let thumb_width = width * scale;
        let center_x = x + width / 2.0;
        let center_y = geom.track.y + geom.thumb_y + geom.thumb_height / 2.0;
        let thumb = Rectangle {
            x: origin.x + center_x - thumb_width / 2.0,
            y: origin.y + center_y - thumb_height / 2.0,
            width: thumb_width,
            height: thumb_height,
        };

        renderer.fill_quad(
            renderer::Quad {
                bounds: thumb,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: (thumb_width.min(thumb_height) / 2.0).into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(alpha(self.tokens.text, opacity * intro)),
        );
    }
}
