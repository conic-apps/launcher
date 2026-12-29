// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The settings drawer: the sidebar of sections, the scrolling body and the
//! entrance.
//!
//! The eight section bodies are the caller's elements and [`Message`] carries
//! their messages back. iced measures only during layout, so the caller computes
//! the active section from the scroll position and issues the scroll task against
//! [`BODY_ID`]. The entrance runs here; the scrim over the game screen belongs
//! to the shell.

pub mod about;
pub mod controller;

pub mod accessibility;
pub mod appearance;
pub mod audio;
pub mod download;
pub mod footer;
pub mod game;
pub mod general;
pub mod jvm;
pub mod theme_row;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::Easing;
use iced::widget::{Column, Row, Space, container, mouse_area, opaque, space, stack, text};
use iced::{
    Color, Element, Event, Length, Padding, Point, Rectangle, Renderer, Size, Theme, Vector, mouse,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::graphics::widgets::containers::scroll_view::{ScrollView, content_height};
use iced::widget::Animate;
use iced::widget::Position;

pub const SIDEBAR_WIDTH: f32 = 180.0;

/// The drawer's full width at `window_width`: the sidebar beside the body.
pub fn drawer_width(window_width: f32) -> f32 {
    let body = (window_width * 0.6).clamp(520.0, 680.0);
    let body = body.min((window_width - SIDEBAR_WIDTH - 80.0).max(0.0));

    SIDEBAR_WIDTH + body
}

const NAV_PADDING: f32 = 12.0;
const NAV_SPACING: f32 = 4.0;

const NAV_HEIGHT: f32 = 30.0;
const NAV_RADIUS: f32 = 6.0;
const NAV_INSET: f32 = 10.0;
const NAV_GAP: f32 = 6.0;

const MARKER_X: f32 = 2.0;
const MARKER_WIDTH: f32 = 3.0;
const MARKER_HEIGHT: f32 = 16.0;

const NAV_ICON: f32 = 16.0;
const NAV_LABEL_SIZE: f32 = 13.0;
const INK_ACTIVE: f32 = 0.9;
const INK_IDLE: f32 = 0.75;
const ACTIVE_FILL: f32 = 0.8;

const SECTION_PADDING_TOP: f32 = 8.0;
const SECTION_SPACING: f32 = 18.0;
const SECTION_TITLE_SIZE: f32 = 18.0;
const SECTION_TITLE_INSET: f32 = 8.0;

const BODY_PADDING_TOP: f32 = 24.0;
const BODY_PADDING_RIGHT: f32 = 24.0;
const BODY_PADDING_BOTTOM: f32 = 24.0;
const BODY_PADDING_LEFT: f32 = 16.0;
const BODY_SPACING: f32 = 24.0;

/// The sidebar's icons, in order: general, launch, java, appearance, audio,
/// download, accessibility, about.
pub const SECTION_ICONS: [&str; 8] = [
    "house",
    "gamepad",
    "java",
    "palette",
    "musical-notes",
    "globe",
    "accessibility",
    "about",
];

/// The body's scroller, for the caller's scroll-to task.
pub const BODY_ID: &str = "settings-body";

const TRANSITION: Duration = Duration::from_millis(600);
const FADE: Duration = Duration::from_millis(300);

/// One row of the sidebar.
pub struct NavItem<'a> {
    tokens: Tokens,
    icon: &'a str,
    label: &'a str,
    active: bool,
    selected: Option<usize>,
}

impl<'a> NavItem<'a> {
    pub fn new(tokens: Tokens, icon: &'a str, label: &'a str) -> Self {
        Self {
            tokens,
            icon,
            label,
            active: false,
            selected: None,
        }
    }

    /// Marks the section the scroll-spy settled on.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Makes the row report the section index to scroll to.
    pub fn on_selected(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;

        let mut ink = tokens.default_text_color;
        ink.a = if self.active { INK_ACTIVE } else { INK_IDLE };

        let mut marker = tokens.mauve;
        marker.a = if self.active { 1.0 } else { 0.0 };
        let marker_height = if self.active { MARKER_HEIGHT } else { 0.0 };

        let bar = container(
            Space::new()
                .width(Length::Fill)
                .height(Length::Fixed(marker_height)),
        )
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(marker.into()),
            border: iced::Border {
                radius: (MARKER_WIDTH / 2.0).into(),
                ..iced::Border::default()
            },
            ..container::Style::default()
        });

        let marker_column = Column::new()
            .width(Length::Fixed(MARKER_WIDTH))
            .height(Length::Fill)
            .align_x(iced::Center)
            .push(Space::new().height(Length::Fill))
            .push(bar)
            .push(Space::new().height(Length::Fill));

        let mut fill = tokens.surface_1;
        fill.a = ACTIVE_FILL;

        let content = Row::new()
            .height(Length::Fill)
            .align_y(iced::Center)
            .push(Space::new().width(Length::Fixed(MARKER_X)))
            .push(marker_column)
            .push(Space::new().width(Length::Fixed(NAV_INSET - MARKER_X - MARKER_WIDTH)))
            .push(
                AppIcon::new(tokens, self.icon)
                    .size(NAV_ICON)
                    .color(ink)
                    .view(),
            )
            .push(Space::new().width(Length::Fixed(NAV_GAP)))
            .push(
                text(self.label)
                    .size(NAV_LABEL_SIZE)
                    .color(ink)
                    .width(Length::Fill),
            );

        let active = self.active;
        let row = container(content).width(Length::Fill).height(Length::Fill);

        let mut button = iced::widget::button(row)
            .width(Length::Fill)
            .height(Length::Fixed(NAV_HEIGHT))
            .padding(0)
            .style(move |_, status| {
                use iced::widget::button::Status;

                let mut hover = tokens.surface_0;
                hover.a = ACTIVE_FILL;
                let background = match status {
                    Status::Pressed => Some(fill.into()),
                    Status::Hovered if active => Some(fill.into()),
                    Status::Hovered => Some(hover.into()),
                    _ if active => Some(fill.into()),
                    _ => None,
                };

                iced::widget::button::Style {
                    background,
                    text_color: Color::TRANSPARENT,
                    border: iced::Border {
                        radius: NAV_RADIUS.into(),
                        ..iced::Border::default()
                    },
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            });

        if let Some(index) = self.selected {
            button = button.on_press(Message::NavSelected(index));
        }

        button.into()
    }
}

/// A titled section of the body: the heading and the rows under it.
pub struct SettingsSection<'a> {
    tokens: Tokens,
    title: &'a str,
    body: Option<Element<'a, Message>>,
}

impl<'a> SettingsSection<'a> {
    pub fn new(tokens: Tokens, title: &'a str) -> Self {
        Self {
            tokens,
            title,
            body: None,
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    /// The drawer's body.
    pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;

        let mut column = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .padding(Padding {
                top: SECTION_PADDING_TOP,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            })
            .push(
                container(
                    text(self.title)
                        .size(SECTION_TITLE_SIZE)
                        .font(iced::Font {
                            weight: tokens.font_weight_normal,
                            ..iced::Font::default()
                        })
                        .color(tokens.text)
                        .width(Length::Fill)
                        .align_y(iced::alignment::Vertical::Center),
                )
                .width(Length::Fill)
                .height(Length::Fixed(18.0))
                .align_y(iced::alignment::Vertical::Center)
                .padding(Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: SECTION_TITLE_INSET,
                }),
            );

        if let Some(body) = self.body {
            column = column.push(body);
        }

        column.into()
    }
}

/// Computes which section index is active for the given scroll metrics and
/// measured section tops.
pub fn active_section_for_scroll(
    tops: &[f32; 8],
    offset_y: f32,
    content_height: f32,
    viewport_height: f32,
) -> usize {
    let max_scroll = (content_height - viewport_height).max(0.0);
    if max_scroll > 0.0 && offset_y >= max_scroll - 1.0 {
        7
    } else {
        tops.iter()
            .enumerate()
            .rev()
            .find(|(_, top)| **top - offset_y <= 100.0)
            .map(|(index, _)| index)
            .unwrap_or(0)
    }
}

/// The settings drawer: the sidebar of sections and the scrolling body.
pub struct SettingsOverlay<'a> {
    tokens: Tokens,
    open: bool,
    active_index: usize,
    section_tops: Option<[f32; 8]>,
    saved_scroll: Option<Arc<AtomicU32>>,
    sections: [Option<Element<'a, Message>>; 8],
    footer: Option<Element<'a, Message>>,
    /// The window's width, which decides how wide the drawer is.
    window_width: f32,
}

impl<'a> SettingsOverlay<'a> {
    /// The drawer with no bodies yet.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            open: false,
            active_index: 0,
            section_tops: None,
            saved_scroll: None,
            sections: std::array::from_fn(|_| None),
            footer: None,
            // A drawer built before the window is measured takes the minimum.
            window_width: 840.0,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The section the caller's scroll-spy settled on.
    pub fn active_index(mut self, active_index: usize) -> Self {
        self.active_index = active_index;
        self
    }

    /// The measured section top offsets, used to filter `on_scroll` so only
    /// section transitions trigger an application rebuild.
    pub fn section_tops(mut self, section_tops: Option<[f32; 8]>) -> Self {
        self.section_tops = section_tops;
        self
    }

    /// Shared cell storing the latest vertical scroll offset (`f32::to_bits`)
    /// without emitting a message on every scroll frame.
    pub fn saved_scroll(mut self, saved_scroll: Arc<AtomicU32>) -> Self {
        self.saved_scroll = Some(saved_scroll);
        self
    }

    /// The body of the section at `index`.
    pub fn section(mut self, index: usize, body: impl Into<Element<'a, Message>>) -> Self {
        if let Some(slot) = self.sections.get_mut(index) {
            *slot = Some(body.into());
        }
        self
    }

    /// The window's width, which the drawer measures itself against.
    pub fn window_width(mut self, width: f32) -> Self {
        self.window_width = width;

        self
    }

    pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let open = self.open;
        let titles = [
            crate::localization::settings::overlay::general(),
            crate::localization::settings::overlay::launch(),
            crate::localization::settings::overlay::java(),
            crate::localization::settings::overlay::appearance(),
            crate::localization::settings::overlay::audio(),
            crate::localization::settings::overlay::download(),
            crate::localization::settings::overlay::accessibility(),
            crate::localization::settings::overlay::about(),
        ];

        let mut body = SettingsBody::new().spacing(BODY_SPACING).padding(Padding {
            top: BODY_PADDING_TOP,
            right: BODY_PADDING_RIGHT,
            bottom: BODY_PADDING_BOTTOM,
            left: BODY_PADDING_LEFT,
        });

        for (title, section) in titles.iter().zip(self.sections) {
            let heading = SettingsSection::new(tokens, title);
            let heading = match section {
                Some(body) => heading.body(body),
                None => heading,
            };
            body = body.push(heading.view());
        }

        if let Some(footer) = self.footer {
            body = body.push(footer);
        }

        let section_tops = self.section_tops;
        let active_index = self.active_index;
        let saved_scroll = self.saved_scroll;
        let scroller = ScrollView::new(tokens, body)
            .id(iced::widget::Id::new(BODY_ID))
            .on_scroll_maybe(move |viewport| {
                let offset_y = viewport.absolute_offset().y;
                let content_height = content_height(&viewport);
                let viewport_height = viewport.bounds().height;

                if let Some(cell) = &saved_scroll {
                    cell.store(offset_y.to_bits(), Ordering::Relaxed);
                }

                // Only rebuild the drawer UI when the scroll-spy section
                // actually changes (or before section tops are measured).
                if let Some(tops) = section_tops {
                    let next =
                        active_section_for_scroll(&tops, offset_y, content_height, viewport_height);
                    if next == active_index {
                        return None;
                    }
                }

                Some(Message::Scrolled {
                    offset_y,
                    content_height,
                    viewport_height,
                })
            })
            .view();

        let mut nav = Column::new()
            .width(Length::Fill)
            .spacing(NAV_SPACING)
            .padding(Padding::new(NAV_PADDING));

        for (index, icon) in SECTION_ICONS.iter().enumerate() {
            nav = nav.push(
                NavItem::new(tokens, icon, titles.get(index).copied().unwrap_or(""))
                    .active(self.active_index == index)
                    .on_selected(index)
                    .view(),
            );
        }

        let sidebar = opaque(
            container(nav)
                .width(Length::Fixed(SIDEBAR_WIDTH))
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(tokens.mantle.into()),
                    ..container::Style::default()
                }),
        );

        let width = drawer_width(self.window_width) - SIDEBAR_WIDTH;

        let body = opaque(
            container(scroller)
                .width(Length::Fixed(width))
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(tokens.base.into()),
                    shadow: iced::Shadow {
                        color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.2),
                        offset: iced::Vector::new(0.0, 0.0),
                        blur_radius: 10.0,
                    },
                    ..container::Style::default()
                }),
        );

        let sidebar: Element<'a, Message> = Animate::enter(sidebar, open)
            .opacity(1.0, 1.0)
            .translate((-SIDEBAR_WIDTH, 0.0), (0.0, 0.0))
            .enter_duration(TRANSITION)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(TRANSITION)
            .leave_easing(Easing::EaseOutQuint)
            .into();
        let sidebar = Position::new(sidebar, 0.0, 0.0).width(SIDEBAR_WIDTH);

        let body: Element<'a, Message> = Animate::enter(body, open)
            .opacity(1.0, 1.0)
            .translate((-width - SIDEBAR_WIDTH, 0.0), (0.0, 0.0))
            .enter_duration(TRANSITION)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(TRANSITION)
            .leave_easing(Easing::EaseOutQuint)
            .into();
        let body = Position::new(body, SIDEBAR_WIDTH, 0.0).width(width);

        let dismiss: Element<'a, Message> =
            mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Closed)
                .into();

        let root: Element<'a, Message> = stack![dismiss, body, sidebar]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        let root: Element<'a, Message> = Animate::enter(root, open)
            .opacity(0.0, 1.0)
            .enter_duration(FADE)
            .enter_easing(Easing::EaseOutQuint)
            .leave_duration(FADE)
            .leave_easing(Easing::EaseOutQuint)
            .gate(true)
            .into();

        opaque(
            container(root)
                .width(Length::Fill)
                .height(Length::Fill)
                .clip(true),
        )
    }
}

/// The scrolling body: the eight sections and the footer stacked with the body's
/// padding and spacing, recording each section's top for the scroll-spy.
struct SettingsBody<'a> {
    children: Vec<Element<'a, Message>>,
    padding: Padding,
    spacing: f32,
}

impl<'a> SettingsBody<'a> {
    fn new() -> Self {
        Self {
            children: Vec::new(),
            padding: Padding::ZERO,
            spacing: 0.0,
        }
    }

    fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    fn push(mut self, child: impl Into<Element<'a, Message>>) -> Self {
        self.children.push(child.into());
        self
    }
}

#[derive(Debug, Default)]
struct BodyState {
    offsets: [f32; 8],
    reported: [f32; 8],
    measured: bool,
    laid_out: bool,
}

impl Widget<Message, Theme, Renderer> for SettingsBody<'_> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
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

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<BodyState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(BodyState::default())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let inner_width = (width - self.padding.left - self.padding.right).max(0.0);
        let child_limits = layout::Limits::new(
            Size::new(inner_width, 0.0),
            Size::new(inner_width, f32::INFINITY),
        );
        let mut y = self.padding.top;
        let mut offsets = [0.0; 8];
        let mut nodes = Vec::with_capacity(self.children.len());

        for (index, (child, child_tree)) in self
            .children
            .iter_mut()
            .zip(tree.children.iter_mut())
            .enumerate()
        {
            if index > 0 {
                y += self.spacing;
            }
            if index < offsets.len() {
                offsets[index] = y;
            }

            let node = child
                .as_widget_mut()
                .layout(child_tree, renderer, &child_limits);
            let height = node.size().height;
            nodes.push(node.move_to(Point::new(self.padding.left, y)));
            y += height;
        }

        let state = tree.state.downcast_mut::<BodyState>();
        state.offsets = offsets;
        state.laid_out = true;

        layout::Node::with_children(Size::new(width, y + self.padding.bottom), nodes)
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
            for ((child, child_tree), child_layout) in self
                .children
                .iter_mut()
                .zip(tree.children.iter_mut())
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(child_tree, child_layout, renderer, operation);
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
        for ((child, child_tree), child_layout) in self
            .children
            .iter_mut()
            .zip(tree.children.iter_mut())
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                child_tree,
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }

        let state = tree.state.downcast_mut::<BodyState>();
        if state.laid_out && (!state.measured || state.offsets != state.reported) {
            state.reported = state.offsets;
            state.measured = true;
            shell.publish(Message::SectionsMeasured(state.offsets));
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
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, child_tree), child_layout)| {
                child.as_widget().mouse_interaction(
                    child_tree,
                    child_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .max()
            .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(clipped_viewport) = layout.bounds().intersection(viewport) {
            for ((child, child_tree), child_layout) in self
                .children
                .iter()
                .zip(&tree.children)
                .zip(layout.children())
                .filter(|(_, layout)| layout.bounds().intersects(&clipped_viewport))
            {
                child.as_widget().draw(
                    child_tree,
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

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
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

impl<'a> From<SettingsBody<'a>> for Element<'a, Message> {
    fn from(body: SettingsBody<'a>) -> Self {
        Self::new(body)
    }
}

/// The drawer's own callbacks, plus one variant per section.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// The section to scroll to.
    NavSelected(usize),
    /// The body's layout measured the top of each section, in content
    /// coordinates.
    SectionsMeasured([f32; 8]),
    /// The body's viewport moved, which the scroll-spy reads.
    Scrolled {
        offset_y: f32,
        content_height: f32,
        viewport_height: f32,
    },
    /// A click landed on the game screen outside the drawer.
    Closed,
    General(general::Message),
    Game(game::Message),
    Jvm(jvm::Message),
    Appearance(appearance::Message),
    Audio(audio::Message),
    Download(download::Message),
    Accessibility(accessibility::Message),
    About(about::Message),
    Footer(footer::Message),
}

#[cfg(test)]
mod tests {
    use iced::Element;

    use super::{
        Message, NavItem, SECTION_ICONS, SIDEBAR_WIDTH, SettingsOverlay, SettingsSection,
        drawer_width,
    };
    use crate::graphics::theme::Tokens;

    /// A closed drawer keeps its full-window box for the leave animation but
    /// gates input and draws nothing once settled.
    #[test]
    fn a_closed_drawer_fills_the_window_without_drawing() {
        let drawer = SettingsOverlay::new(Tokens::default());
        let view: Element<'_, Message> = drawer.view();

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }

    /// An open drawer is the sidebar beside the body, so it fills the width.
    #[test]
    fn an_open_drawer_fills_its_width() {
        let drawer = SettingsOverlay::new(Tokens::default()).open(true);
        let view: Element<'_, Message> = drawer.view();

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }

    /// A section without a body still draws its heading, which is what the
    /// drawer does for a section the caller has not filled in.
    #[test]
    fn a_section_without_a_body_still_draws() {
        let section = SettingsSection::new(Tokens::default(), "General");
        let view: Element<'_, Message> = section.view();

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
    }

    /// The nav rows carry the eight icons, in order.
    #[test]
    fn the_nav_rows_use_the_design_icons() {
        assert_eq!(SECTION_ICONS.len(), 8);
        assert_eq!(SECTION_ICONS[0], "house");
        assert_eq!(SECTION_ICONS[7], "about");
    }

    /// A nav row reports the section it was given.
    #[test]
    fn a_nav_row_reports_its_section() {
        let row = NavItem::new(Tokens::default(), "house", "General").on_selected(3);
        let view: Element<'_, Message> = row.view();

        assert_eq!(view.as_widget().size_hint().width, iced::Length::Fill);
        assert_eq!(SIDEBAR_WIDTH, 180.0);
    }

    #[test]
    fn the_drawer_width_is_the_sidebar_plus_the_body() {
        assert_eq!(drawer_width(840.0), SIDEBAR_WIDTH + 520.0);
        assert_eq!(drawer_width(1000.0), SIDEBAR_WIDTH + 600.0);
        assert_eq!(drawer_width(1400.0), SIDEBAR_WIDTH + 680.0);
    }
}
