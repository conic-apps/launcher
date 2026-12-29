// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Responsive horizontal geometry for the game screen.
//!
//! Layout runs directly against iced's layout limits so column widths, the
//! overhanging instance list, and the footer track a live window resize in the
//! same frame without waiting on asynchronous window-size events.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse};

/// Minimum and baseline window width.
pub const BASE_WIDTH: f32 = 840.0;
/// End of stage 1, where both columns reach their base caps.
const STAGE1_END: f32 = 990.0;
/// End of stage 2, where the middle gap opens before ultrawide expansion begins.
const STAGE2_END: f32 = 1040.0;

pub const LEFT_MIN: f32 = 388.0;
const LEFT_BASE_MAX: f32 = 488.0;
const LEFT_ULTRA_SLOPE: f32 = 0.18;
const LEFT_ULTRA_MAX: f32 = 740.0;

pub const RIGHT_MIN: f32 = 400.0;
const RIGHT_BASE_MAX: f32 = 446.0;
const RIGHT_ULTRA_SLOPE: f32 = 0.12;
const RIGHT_ULTRA_MAX: f32 = 620.0;

/// How far the toolbar extends left of the list viewport's nominal left edge.
pub const TOOLBAR_OVERHANG: f32 = 40.0;
/// Extra list width extending past the window's right edge so rows along the
/// parabolic rail stay anchored off-screen on the right.
pub const LIST_OVERHANG: f32 = 320.0;
/// Base card and group row width at [`RIGHT_MIN`].
pub const BASE_ROW_WIDTH: f32 = 480.0;

pub const FOOTER_TILE_WIDTH: f32 = 108.0;
pub const FOOTER_TILES_SPACING: f32 = 12.0;
const FOOTER_TILES_SPAN: f32 = FOOTER_TILE_WIDTH * 3.0 + FOOTER_TILES_SPACING * 2.0;
pub const FOOTER_BUTTONS_RIGHT_MIN: f32 = 52.0;
const FOOTER_BUTTONS_RIGHT_MAX: f32 = 60.0;

/// Derived horizontal widths for the game screen's left and right columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameLayoutMetrics {
    /// Width of the left column (`InstanceSummary` and `QuickJoinPanel`).
    pub left_width: f32,
    /// Width of the right toolbar (`InstancesListToolBar`).
    pub right_width: f32,
    /// Visible slice of `InstancesList` inside the window (`right_width - 40`).
    pub list_viewport_width: f32,
    /// Total laid-out width of `InstancesList` (`list_viewport_width + LIST_OVERHANG`).
    pub list_total_width: f32,
    /// Width of each instance card and group row.
    pub row_width: f32,
}

/// Computes the three-stage column widths for `window_width`:
/// 1. `840..=990`: both columns grow smoothly from baseline to base caps (left wider than right).
/// 2. `990..=1040`: columns hold steady while the center gap opens to reveal the background.
/// 3. `> 1040`: both columns widen gently again (left faster than right) up to ultrawide caps.
pub fn game_layout_metrics(window_width: f32) -> GameLayoutMetrics {
    let w = window_width.max(BASE_WIDTH);

    let (left_width, right_width) = if w <= STAGE1_END {
        let t = (w - BASE_WIDTH) / (STAGE1_END - BASE_WIDTH);
        (
            LEFT_MIN + (LEFT_BASE_MAX - LEFT_MIN) * t,
            RIGHT_MIN + (RIGHT_BASE_MAX - RIGHT_MIN) * t,
        )
    } else if w <= STAGE2_END {
        (LEFT_BASE_MAX, RIGHT_BASE_MAX)
    } else {
        let extra = w - STAGE2_END;
        (
            (LEFT_BASE_MAX + extra * LEFT_ULTRA_SLOPE).min(LEFT_ULTRA_MAX),
            (RIGHT_BASE_MAX + extra * RIGHT_ULTRA_SLOPE).min(RIGHT_ULTRA_MAX),
        )
    };

    // Snap to whole pixels so card rings and borders do not shimmer while resizing.
    let left_width = left_width.round();
    let right_width = right_width.round();
    let delta = right_width - RIGHT_MIN;
    let list_viewport_width = (RIGHT_MIN - TOOLBAR_OVERHANG) + delta;
    let list_total_width = list_viewport_width + LIST_OVERHANG;
    let row_width = BASE_ROW_WIDTH + delta;

    GameLayoutMetrics {
        left_width,
        right_width,
        list_viewport_width,
        list_total_width,
        row_width,
    }
}

/// Derived horizontal positions for `GameFooterBar`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FooterLayoutMetrics {
    pub tiles_left: f32,
    pub buttons_right: f32,
}

/// Computes the footer's horizontal placement: the three fixed-width tiles stay
/// centred beneath the left column while the right buttons keep their side inset.
pub fn footer_layout_metrics(window_width: f32) -> FooterLayoutMetrics {
    let left_width = game_layout_metrics(window_width).left_width;
    let t = ((window_width - BASE_WIDTH) / (STAGE1_END - BASE_WIDTH)).clamp(0.0, 1.0);

    FooterLayoutMetrics {
        tiles_left: ((left_width - FOOTER_TILES_SPAN) / 2.0).max(0.0).round(),
        buttons_right: (FOOTER_BUTTONS_RIGHT_MIN
            + (FOOTER_BUTTONS_RIGHT_MAX - FOOTER_BUTTONS_RIGHT_MIN) * t)
            .round(),
    }
}

/// Lays out the game screen's left column and overhanging right list against
/// the viewport's actual width on every layout pass.
pub struct GameBody<'a, Message> {
    children: [Element<'a, Message>; 2],
}

impl<'a, Message> GameBody<'a, Message> {
    /// Places `left` on the left edge and `right` anchored `LIST_OVERHANG` past
    /// the right edge, clipped to this widget's bounds.
    pub fn new(left: Element<'a, Message>, right: Element<'a, Message>) -> Self {
        Self {
            children: [left, right],
        }
    }
}

impl<'a, Message> Widget<Message, Theme, iced::Renderer> for GameBody<'a, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let metrics = game_layout_metrics(size.width);

        let left_size = Size::new(metrics.left_width, size.height);
        let left_node = self.children[0].as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(left_size, left_size),
        );

        let right_size = Size::new(metrics.list_total_width, size.height);
        let right_x = size.width - metrics.list_total_width + LIST_OVERHANG;
        let right_node = self.children[1]
            .as_widget_mut()
            .layout(
                &mut tree.children[1],
                renderer,
                &layout::Limits::new(right_size, right_size),
            )
            .move_to(Point::new(right_x, 0.0));

        layout::Node::with_children(size, vec![left_node, right_node])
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
            self.children
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
                .for_each(|((child, state), layout)| {
                    child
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
        mut cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let is_over = cursor.is_over(layout.bounds());
        let end = self.children.len() - 1;

        for (i, ((child, tree), child_layout)) in self
            .children
            .iter_mut()
            .rev()
            .zip(tree.children.iter_mut().rev())
            .zip(layout.children().rev())
            .enumerate()
        {
            child.as_widget_mut().update(
                tree,
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );

            if shell.is_event_captured() {
                return;
            }

            if i < end && is_over && !cursor.is_levitating() {
                let interaction = child.as_widget().mouse_interaction(
                    tree,
                    child_layout,
                    cursor,
                    viewport,
                    renderer,
                );
                if interaction != mouse::Interaction::None {
                    cursor = cursor.levitate();
                }
            }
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
        self.children
            .iter()
            .rev()
            .zip(tree.children.iter().rev())
            .zip(layout.children().rev())
            .map(|((child, tree), child_layout)| {
                child
                    .as_widget()
                    .mouse_interaction(tree, child_layout, cursor, viewport, renderer)
            })
            .find(|&interaction| interaction != mouse::Interaction::None)
            .unwrap_or_default()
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
        let Some(clipped_viewport) = bounds.intersection(viewport) else {
            return;
        };

        let left_layout = layout.child(0);
        let right_layout = layout.child(1);

        let right_blocks_cursor = cursor.is_over(bounds)
            && self.children[1].as_widget().mouse_interaction(
                &tree.children[1],
                right_layout,
                cursor,
                viewport,
                renderer,
            ) != mouse::Interaction::None;
        let left_cursor = if right_blocks_cursor {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };

        self.children[0].as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            left_layout,
            left_cursor,
            viewport,
        );

        // Clip the overhanging list to the screen bounds while allowing its
        // toolbar (which sits left of the list box) to draw inside the screen.
        renderer.with_layer(clipped_viewport, |renderer| {
            self.children[1].as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                right_layout,
                cursor,
                &clipped_viewport,
            );
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.children,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<GameBody<'a, Message>> for Element<'a, Message> {
    fn from(body: GameBody<'a, Message>) -> Self {
        Self::new(body)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BASE_ROW_WIDTH, BASE_WIDTH, FOOTER_BUTTONS_RIGHT_MAX, FOOTER_BUTTONS_RIGHT_MIN,
        FOOTER_TILES_SPAN, LEFT_BASE_MAX, LEFT_MIN, LEFT_ULTRA_MAX, LIST_OVERHANG, RIGHT_BASE_MAX,
        RIGHT_MIN, RIGHT_ULTRA_MAX, STAGE1_END, STAGE2_END, TOOLBAR_OVERHANG,
        footer_layout_metrics, game_layout_metrics,
    };

    #[test]
    fn baseline_width_matches_existing_layout() {
        let m = game_layout_metrics(BASE_WIDTH);

        assert_eq!(m.left_width, LEFT_MIN);
        assert_eq!(m.right_width, RIGHT_MIN);
        assert_eq!(m.list_viewport_width, RIGHT_MIN - TOOLBAR_OVERHANG);
        assert_eq!(m.list_total_width, 680.0);
        assert_eq!(m.row_width, BASE_ROW_WIDTH);
    }

    #[test]
    fn stage_two_holds_base_caps_and_opens_middle_gap() {
        let at_stage1 = game_layout_metrics(STAGE1_END);
        let mid_stage2 = game_layout_metrics(1015.0);
        let at_stage2 = game_layout_metrics(STAGE2_END);

        for m in [at_stage1, mid_stage2, at_stage2] {
            assert_eq!(m.left_width, LEFT_BASE_MAX);
            assert_eq!(m.right_width, RIGHT_BASE_MAX);
            assert!(
                m.left_width > m.right_width,
                "left column should be wider than right once expanded"
            );
            assert_eq!(m.list_viewport_width, RIGHT_BASE_MAX - TOOLBAR_OVERHANG);
            assert_eq!(m.list_total_width, m.list_viewport_width + LIST_OVERHANG);
            assert_eq!(m.row_width, BASE_ROW_WIDTH + (RIGHT_BASE_MAX - RIGHT_MIN));
        }
    }

    #[test]
    fn stage_three_grows_left_faster_than_right_up_to_caps() {
        let w1920 = game_layout_metrics(1920.0);
        let w2560 = game_layout_metrics(2560.0);
        let w4000 = game_layout_metrics(4000.0);

        assert!(w1920.left_width > LEFT_BASE_MAX);
        assert!(w1920.right_width > RIGHT_BASE_MAX);
        assert!(
            (w1920.left_width - LEFT_BASE_MAX) > (w1920.right_width - RIGHT_BASE_MAX),
            "left column should expand faster than right on ultrawide screens"
        );

        assert!(w2560.left_width >= w1920.left_width);
        assert!(w2560.right_width >= w1920.right_width);

        assert_eq!(w4000.left_width, LEFT_ULTRA_MAX);
        assert_eq!(w4000.right_width, RIGHT_ULTRA_MAX);
    }

    #[test]
    fn columns_are_monotonic_and_never_overlap() {
        let mut prev = game_layout_metrics(BASE_WIDTH);

        for width in (840..=3840).step_by(20) {
            let w = width as f32;
            let curr = game_layout_metrics(w);
            assert!(curr.left_width >= prev.left_width);
            assert!(curr.right_width >= prev.right_width);
            assert!(
                curr.left_width + curr.right_width < w,
                "columns must preserve a middle gap at width {w}"
            );
            prev = curr;
        }
    }

    #[test]
    fn footer_tiles_stay_centred_under_left_column() {
        for width in [BASE_WIDTH, STAGE1_END, 1440.0, 2560.0] {
            let left = game_layout_metrics(width).left_width;
            let footer = footer_layout_metrics(width);
            assert_eq!(
                footer.tiles_left,
                ((left - FOOTER_TILES_SPAN) / 2.0).round()
            );
        }

        assert_eq!(
            footer_layout_metrics(BASE_WIDTH).buttons_right,
            FOOTER_BUTTONS_RIGHT_MIN
        );
        assert_eq!(
            footer_layout_metrics(STAGE1_END).buttons_right,
            FOOTER_BUTTONS_RIGHT_MAX
        );
        assert_eq!(
            footer_layout_metrics(2560.0).buttons_right,
            FOOTER_BUTTONS_RIGHT_MAX
        );
    }
}
