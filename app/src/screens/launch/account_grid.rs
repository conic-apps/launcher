// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch screen's two-column account summary.
//!
//! Slint's `GridLayout` measures both label cells and gives the first column the
//! widest label's width, so the second column starts at the same x in both rows
//! and the whole grid is as wide as its contents. An iced `row` cannot stretch a
//! cell to a sibling row's width, so the measurement lives here instead.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::alignment::Vertical;
use iced::{Color, Element, Length, Point, Size, Theme};

use crate::graphics::Tokens;

/// `font-size: 13px` and the 13px box every cell reserves.
const CELL_SIZE: f32 = 13.0;
/// `spacing-horizontal: 12px`.
const SPACING_X: f32 = 12.0;
/// `spacing-vertical: 6px`.
const SPACING_Y: f32 = 6.0;
/// `default-text-color.transparentize(0.1)`.
const TEXT_ALPHA: f32 = 0.9;
/// The labels' own `opacity: 0.8`.
const LABEL_ALPHA: f32 = 0.8;

/// Two rows of a right-aligned label and a left-aligned value.
pub(super) struct AccountGrid<'a, Message> {
    rows: [[Element<'a, Message>; 2]; 2],
}

impl<'a, Message: 'a> AccountGrid<'a, Message> {
    /// Builds the grid from its four strings: two labels and their two values.
    pub(super) fn new(
        tokens: Tokens,
        auth_label: String,
        auth_service: String,
        profile_label: String,
        profile_name: String,
    ) -> Self {
        let label_color = with_alpha(tokens.default_text_color, TEXT_ALPHA * LABEL_ALPHA);
        let value_color = with_alpha(tokens.default_text_color, TEXT_ALPHA);

        let cell = |value: String, color: Color| -> Element<'a, Message> {
            iced::widget::text(value)
                .size(CELL_SIZE)
                .font(tokens.body_font())
                .color(color)
                .line_height(1.0)
                .height(Length::Fixed(CELL_SIZE))
                .align_y(Vertical::Center)
                .into()
        };

        Self {
            rows: [
                [
                    cell(auth_label, label_color),
                    cell(auth_service, value_color),
                ],
                [
                    cell(profile_label, label_color),
                    cell(profile_name, value_color),
                ],
            ],
        }
    }
}

impl<Message> iced::advanced::Widget<Message, Theme, iced::Renderer> for AccountGrid<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        self.rows.iter().flatten().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children = [
            &self.rows[0][0],
            &self.rows[0][1],
            &self.rows[1][0],
            &self.rows[1][1],
        ];
        tree.diff_children(&children);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let cell_limits = layout::Limits::new(
            Size::new(0.0, CELL_SIZE),
            Size::new(limits.max().width, CELL_SIZE),
        );

        let auth_label =
            self.rows[0][0]
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &cell_limits);
        let auth_service =
            self.rows[0][1]
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &cell_limits);
        let profile_label =
            self.rows[1][0]
                .as_widget_mut()
                .layout(&mut tree.children[2], renderer, &cell_limits);
        let profile_name =
            self.rows[1][1]
                .as_widget_mut()
                .layout(&mut tree.children[3], renderer, &cell_limits);

        let label_width = auth_label.size().width.max(profile_label.size().width);
        let value_width = auth_service.size().width.max(profile_name.size().width);
        let width = label_width + SPACING_X + value_width;
        let height = CELL_SIZE * 2.0 + SPACING_Y;
        let value_x = label_width + SPACING_X;
        let second_row = CELL_SIZE + SPACING_Y;

        let auth_label_width = auth_label.size().width;
        let profile_label_width = profile_label.size().width;
        let auth_label = auth_label.move_to(Point::new(label_width - auth_label_width, 0.0));
        let auth_service = auth_service.move_to(Point::new(value_x, 0.0));
        let profile_label =
            profile_label.move_to(Point::new(label_width - profile_label_width, second_row));
        let profile_name = profile_name.move_to(Point::new(value_x, second_row));

        layout::Node::with_children(
            Size::new(width, height),
            vec![auth_label, auth_service, profile_label, profile_name],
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
            for ((child, state), child_layout) in self
                .rows
                .iter_mut()
                .flatten()
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(state, child_layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &iced::Rectangle,
    ) {
        for ((child, state), child_layout) in self
            .rows
            .iter_mut()
            .flatten()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                state,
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

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: iced::mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        for ((child, state), child_layout) in self
            .rows
            .iter()
            .flatten()
            .zip(tree.children.iter())
            .zip(layout.children())
        {
            child.as_widget().draw(
                state,
                renderer,
                theme,
                style,
                child_layout,
                cursor,
                viewport,
            );
        }
    }
}

impl<'a, Message> From<AccountGrid<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(grid: AccountGrid<'a, Message>) -> Self {
        Self::new(grid)
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
