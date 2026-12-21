// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `graphics/settings/setting-reveal.slint`: a group of settings rows revealed
//! by a switch elsewhere in the group.
//!
//! Unlike `SettingCollapse` this owns no open/closed state and draws no header:
//! the boolean comes from the caller, so a row above can drive the rows in the
//! slot.
//!
//! Neither obvious iced spelling of the `.slint` trick works either. The rows
//! cannot be left out of the tree — a `visible: false` element still occupies its
//! layout cell, so the rows below never move up — so the rows are always laid
//! out, and the reveal is the height they are drawn and measured at. iced cannot
//! animate a height: a widget's height is fixed once the tree is laid out, and a
//! layout is only recomputed when the element tree changes or a widget asks for
//! it. So the animated fraction lives in the widget's own state, and every frame
//! of the animation asks for both a redraw and a layout: the redraw moves the
//! clip, the layout moves the rows below.
//!
//! The `opacity` the `.slint` file animates alongside the height is the one part
//! that is not reproduced. iced has no per-element opacity — a layer clips but
//! does not fade, and the rows are the caller's elements, whose colours this
//! widget cannot reach. The fade is therefore dropped rather than approximated;
//! the rows appear as the clip opens.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::{Duration, Instant};
use iced::{
    Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse, window,
};

/// The `.slint` file's `duration: 200ms`.
const DURATION: Duration = Duration::from_millis(200);

/// The shortest gap between two relayouts while the height animates.
const LAYOUT_INTERVAL: Duration = Duration::from_millis(8);

/// `easing: cubic-bezier(0.215, 0.61, 0.355, 1)`, CSS `ease-out-cubic`.
const EASING: Easing = Easing::Custom(ease);

/// The `VerticalLayout`'s `spacing: 1px`.
const SPACING: f32 = 1.0;

/// `visible: … || self.height > 0.5px`: below this the wrapper draws nothing.
const CLOSED: f32 = 0.5;

/// A group of rows that opens and closes with an animated height.
pub struct SettingReveal<'a, Message> {
    rows: Vec<Element<'a, Message>>,
    shown: bool,
}

impl<'a, Message> SettingReveal<'a, Message> {
    /// A group with no rows, shown — the `.slint` `shown` default.
    ///
    /// Nothing paints here, so the constructor takes no [`Tokens`](crate::graphics::Tokens): the
    /// wrapper's background is transparent and its one animated property that
    /// survives the port is a height.
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            shown: true,
        }
    }

    /// One row of the slot; the caller passes them in the order they stack.
    pub fn push(mut self, row: impl Into<Element<'a, Message>>) -> Self {
        self.rows.push(row.into());
        self
    }

    /// `shown`: the switch the group is about. It may change at any time, and the
    /// height eases between the two states from wherever it is.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }
}

impl<Message> Default for SettingReveal<'_, Message> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
struct State {
    /// `0` folded away, `1` fully open.
    open: Animation<f32>,
    /// The last interpolated fraction, kept because `draw` and `layout` have no
    /// `Instant` to interpolate with.
    painted: f32,
    /// The `shown` the animation was last aimed at.
    target: bool,
    /// The last time the animated height was handed to a relayout.
    last_layout: Option<Instant>,
    /// The painted height moved since that relayout.
    layout_stale: bool,
}

impl State {
    fn new(shown: bool) -> Self {
        let open = if shown { 1.0 } else { 0.0 };

        Self {
            open: Animation::new(open).duration(DURATION).easing(EASING),
            painted: open,
            target: shown,
            last_layout: None,
            layout_stale: false,
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for SettingReveal<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let row_limits =
            layout::Limits::new(Size::new(width, 0.0), Size::new(width, limits.max().height));

        let mut children = Vec::with_capacity(self.rows.len());
        let mut y = 0.0;

        for (row, child) in self.rows.iter_mut().zip(tree.children.iter_mut()) {
            let node = row.as_widget_mut().layout(child, renderer, &row_limits);
            let height = node.size().height;

            children.push(node.move_to(Point::new(0.0, y)));
            y += height + SPACING;
        }

        // The rows are laid out whole and the wrapper is the fraction of that:
        // the clip in `draw` is what hides the rest.
        let natural = (y - SPACING).max(0.0);
        let open = tree.state.downcast_ref::<State>().painted;

        layout::Node::with_children(Size::new(width, natural * open), children)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.shown))
    }

    fn children(&self) -> Vec<Tree> {
        self.rows.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.rows);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let clip = layout.bounds();

            for ((row, child), child_layout) in self
                .rows
                .iter_mut()
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
                if !child_layout.bounds().intersects(&clip) {
                    continue;
                }

                row.as_widget_mut()
                    .operate(child, child_layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            if state.target != self.shown {
                state.target = self.shown;
                state.open.go_mut(if self.shown { 1.0 } else { 0.0 }, *now);
            }

            let moving = state.open.is_animating(*now);
            let painted = if moving {
                state.open.interpolate_with(|value| value, *now)
            } else if self.shown {
                1.0
            } else {
                0.0
            };
            let changed = state.painted != painted;
            state.painted = painted;
            state.layout_stale |= changed;

            if moving || changed {
                // A redraw moves the clip; a layout moves the rows below it.
                shell.request_redraw();
            }

            if moving || state.layout_stale {
                let due = !moving
                    || state
                        .last_layout
                        .is_none_or(|last| now.duration_since(last) >= LAYOUT_INTERVAL);

                if due {
                    state.last_layout = Some(*now);
                    state.layout_stale = false;
                    shell.invalidate_layout();
                }
            }
        }

        let clip = layout.bounds();

        for ((row, child), child_layout) in self
            .rows
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            // `clip: true` hides the rows below the fold from the pointer too.
            if !child_layout.bounds().intersects(&clip) {
                continue;
            }

            row.as_widget_mut().update(
                child,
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
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let clip = layout.bounds();

        for ((row, child), child_layout) in self
            .rows
            .iter()
            .zip(tree.children.iter())
            .zip(layout.children())
        {
            if !child_layout.bounds().intersects(&clip) {
                continue;
            }

            let interaction =
                row.as_widget()
                    .mouse_interaction(child, child_layout, cursor, viewport, renderer);

            if interaction != mouse::Interaction::default() {
                return interaction;
            }
        }

        mouse::Interaction::default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let clip = layout.bounds();
        let painted = tree.state.downcast_ref::<State>().painted;

        if painted <= 0.0 || clip.height <= CLOSED {
            return;
        }

        renderer.with_layer(clip, |renderer| {
            for ((row, child), child_layout) in self
                .rows
                .iter()
                .zip(tree.children.iter())
                .zip(layout.children())
            {
                row.as_widget().draw(
                    child,
                    renderer,
                    theme,
                    style,
                    child_layout,
                    cursor,
                    viewport,
                );
            }
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let clip = layout.bounds();
        let mut overlays = Vec::new();

        for (row, child_tree, child_layout) in self
            .rows
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
            .map(|((row, child_tree), child_layout)| (row, child_tree, child_layout))
        {
            if !child_layout.bounds().intersects(&clip) {
                continue;
            }

            if let Some(overlay) = row.as_widget_mut().overlay(
                child_tree,
                child_layout,
                renderer,
                viewport,
                translation,
            ) {
                overlays.push(overlay);
            }
        }

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

impl<'a, Message> From<SettingReveal<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(reveal: SettingReveal<'a, Message>) -> Self {
        Self::new(reveal)
    }
}

/// `cubic-bezier(0.215, 0.61, 0.355, 1)`, solved for a given time fraction the
/// way a browser does: invert `x(t)` by bisection, then read `y(t)`.
fn ease(x: f32) -> f32 {
    const X1: f32 = 0.215;
    const Y1: f32 = 0.61;
    const X2: f32 = 0.355;
    const Y2: f32 = 1.0;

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

    #[test]
    fn a_reveal_starts_shown_with_nothing_in_it() {
        let reveal: SettingReveal<'_, ()> = SettingReveal::new();

        assert!(reveal.shown);
        assert!(reveal.rows.is_empty());
        assert_eq!(State::new(true).painted, 1.0);
        assert_eq!(State::new(false).painted, 0.0);
        assert!(!State::new(false).open.is_animating(Instant::now()));
    }

    #[test]
    fn the_reveal_is_sized_by_its_rows() {
        let reveal: SettingReveal<'_, ()> = SettingReveal::new().shown(false);

        assert_eq!(reveal.size().width, Length::Fill);
        assert_eq!(reveal.size().height, Length::Shrink);
    }

    /// `cubic-bezier(0.215, 0.61, 0.355, 1)` is CSS `ease-out-cubic`: fast off
    /// the mark and settling slowly, not the symmetric `ease-in-out` of the
    /// chevron in `SettingCollapse`.
    #[test]
    fn the_height_eases_out() {
        assert!(ease(0.0).abs() < 1e-4);
        assert!((ease(1.0) - 1.0).abs() < 1e-4);
        assert!(ease(0.25) > 0.5);
    }
}
