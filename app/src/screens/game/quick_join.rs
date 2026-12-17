// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/quick-join.slint`: the worlds and servers the current instance
//! can start into, one list at a time behind two tabs.
//!
//! The capability comes from the version, which Rust resolves, so the panel only
//! chooses between three states: a server-only version shows the servers and no
//! worlds tab, a version with neither shows the placeholder, and a 1.20+ version
//! shows both lists behind the toggle.
//!
//! What the port carries, and what stands in:
//!
//! * The tabs: one underline slides and stretches between them over 220ms
//!   `ease-out-quart`, and the labels ease their colour over 160ms.
//! * A row eases its background through rest, hover and press over 120ms
//!   `ease-out-quad`; its disabled 55% is a renderer group over the whole row.
//! * `overflow: elide` on the name and the description: a line too long is
//!   clipped rather than ended in an ellipsis.
//! * `item.icon` with `image-fit: cover` clips square in iced, where the `.slint`
//!   file's rounded `clip: true` keeps the box's 6px corners.

use crate::graphics::Tokens;
use crate::graphics::components::{AppIcon, Loading, ScrollView};

use std::time::Duration;

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::widget::text::Wrapping;
use iced::widget::{Column, column, container, image, row, space, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Length, Padding, Point,
    Rectangle, Shadow, Size, Theme, alignment, mouse, window,
};

use crate::graphics::widgets::Faded;

/// The panel's `padding` and `spacing`.
const PANEL_PADDING: f32 = 14.0;
const PANEL_TOP_PADDING: f32 = 6.0;
const PANEL_SPACING: f32 = 6.0;

/// The tabs' `height`, their `spacing` in the header and the underline's own.
const TAB_HEIGHT: f32 = 20.0;
const TAB_GAP: f32 = 16.0;
const TAB_SPACING: f32 = 2.0;
const TAB_SIZE: f32 = 11.0;

/// `underline`: a 2px rule with a 1px radius, so it reads as a rounded line.
const UNDERLINE_HEIGHT: f32 = 2.0;
const UNDERLINE_RADIUS: f32 = 1.0;

/// A row's `height`, `border-radius` and its `padding-left`/`padding-right`.
const ROW_HEIGHT: f32 = 48.0;
const ROW_RADIUS: f32 = 8.0;
const ROW_LEFT: f32 = 8.0;
const ROW_RIGHT: f32 = 10.0;

/// A row's `spacing`, and the two label lines' own.
const ROW_SPACING: f32 = 10.0;
const LABEL_SPACING: f32 = 2.0;

/// The glyph box beside a row's labels: `28px`, its `border-radius` and the
/// glyph inside it.
const THUMB: f32 = 28.0;
const THUMB_RADIUS: f32 = 6.0;
const THUMB_GLYPH: f32 = 16.0;

/// The name's and the description's `font-size`.
const NAME_SIZE: f32 = 13.0;
const DESCRIPTION_SIZE: f32 = 11.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const NAME_ALPHA: f32 = 0.9;

/// `opacity: root.can-launch ? 1.0 : 0.55`.
const ROW_DISABLED_FADE: f32 = 0.55;

/// The three fills a row takes: `border-radius: 8px` over `surface-2` while
/// pressed, `surface-1` while hovered, `surface-0` at rest.
const ROW_PRESSED_ALPHA: f32 = 0.8;
const ROW_HOVERED_ALPHA: f32 = 0.7;
const ROW_REST_ALPHA: f32 = 0.35;

/// The list's `padding` and `spacing`.
const LIST_PADDING: f32 = 4.0;
const LIST_SPACING: f32 = 4.0;

/// `Loading { size: 28px }`.
const SPINNER: f32 = 28.0;

/// The placeholder's glyph and the gap under it.
const WARNING_GLYPH: f32 = 22.0;
const WARNING_SPACING: f32 = 10.0;

/// `Text { width: 260px }` in the placeholder, and its `font-size`.
const WARNING_TEXT_WIDTH: f32 = 260.0;
const PLACEHOLDER_SIZE: f32 = 12.0;

const ICON_SERVER: &str = "server";
const ICON_SAVE: &str = "save";
const ICON_WARNING: &str = "warning";

/// `@tr("Recent worlds")` and `@tr("Recent servers")`. The iced frontend has no
/// message catalogue yet, so the source strings stand in for the translations.
fn tab_worlds() -> &'static str {
    crate::i18n::game::quick_join_panel::recent_worlds()
}
fn tab_servers() -> &'static str {
    crate::i18n::game::quick_join_panel::recent_servers()
}

/// `@tr("No worlds yet")` and `@tr("No servers yet")`.
fn no_worlds() -> &'static str {
    crate::i18n::game::quick_join_panel::no_worlds_yet()
}
fn no_servers() -> &'static str {
    crate::i18n::game::quick_join_panel::no_servers_yet()
}

/// `@tr("Quick join is not available for this version")`.
fn unavailable() -> &'static str {
    crate::i18n::game::quick_join_panel::quick_join_is_not_available_for_this_version()
}

/// This panel's messages. Both are `GameState` writes the `.slint` file makes
/// from its own areas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `GameState.quick-join-mode`: the list on show.
    SelectTab(Kind),
    /// `GameState.quick-join(kind, id)`. The index is into the list on show, since
    /// that is the one the panel drew.
    Join { kind: Kind, index: usize },
}

/// What a row is, and which of the two tabs is on show: `"world"` or `"server"`
/// in the `.slint` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    World,
    Server,
}

/// `GameState.quick-join-support`: what the version's capability allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// Both lists, behind the two tabs.
    Both,
    /// Servers only, with no worlds tab to switch to.
    Servers,
    /// Neither: the panel shows the placeholder.
    Unsupported,
}

/// One world or server the panel lists — `QuickJoinItem` in `globals/game.slint`.
#[derive(Debug, Clone)]
pub struct QuickJoinItem<'a> {
    /// `kind`, which picks the glyph, the play time and what a click launches.
    pub kind: Kind,
    /// `name`: the world's folder name or the server's label.
    pub name: &'a str,
    /// `description`: the world's last-saved version or the server's address.
    pub description: &'a str,
    /// `icon`: the world's or server's own picture, when it has one.
    pub icon: Option<iced::widget::image::Handle>,
    /// `GameTime.last-played(...)`, drawn for a world only.
    pub last_played: &'a str,
}

/// One world or server the current instance can start into.
pub struct QuickJoinRow<'a> {
    item: Option<QuickJoinItem<'a>>,
    can_launch: bool,
    on_press: Option<Message>,
}

impl<'a> QuickJoinRow<'a> {
    pub fn new() -> Self {
        Self {
            item: None,
            can_launch: true,
            on_press: None,
        }
    }

    /// `item`.
    pub fn item(mut self, item: QuickJoinItem<'a>) -> Self {
        self.item = Some(item);
        self
    }

    /// `can-launch`: a launch is the one action the panel offers, so it follows
    /// the summary's own rules — installed, idle and not already running.
    pub fn can_launch(mut self, can_launch: bool) -> Self {
        self.can_launch = can_launch;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let Some(item) = &self.item else {
            return space().into();
        };

        let fade = if self.can_launch {
            1.0
        } else {
            ROW_DISABLED_FADE
        };

        let thumb: Element<'a, Message> = match &item.icon {
            Some(handle) => image(handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .into(),
            None => {
                let glyph = if item.kind == Kind::Server {
                    ICON_SERVER
                } else {
                    ICON_SAVE
                };

                AppIcon::new(tokens, glyph)
                    .size(THUMB_GLYPH)
                    .color(tokens.subtext_0)
                    .view()
            }
        };

        let thumb = container(thumb)
            .width(Length::Fixed(THUMB))
            .height(Length::Fixed(THUMB))
            .clip(true)
            .style(move |_| filled(tokens.surface_1, THUMB_RADIUS));

        let mut labels = column![
            text(item.name)
                .width(Length::Fill)
                .size(NAME_SIZE)
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, NAME_ALPHA))
                .wrapping(Wrapping::None)
                .align_y(alignment::Vertical::Center)
        ]
        .spacing(LABEL_SPACING)
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Left);

        if !item.description.is_empty() {
            labels = labels.push(
                text(item.description)
                    .width(Length::Fill)
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.subtext_0)
                    .wrapping(Wrapping::None)
                    .align_y(alignment::Vertical::Center),
            );
        }

        let labels = container(labels)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center);

        let mut content = row![thumb, labels]
            .spacing(ROW_SPACING)
            .padding(Padding {
                top: 0.0,
                right: ROW_RIGHT,
                bottom: 0.0,
                left: ROW_LEFT,
            })
            .align_y(Alignment::Center);

        // A server has no stored play time, so only a world gets one.
        if item.kind == Kind::World {
            content = content.push(
                text(item.last_played)
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.subtext_0),
            );
        }

        let row: Element<'a, Message> = Element::new(RowButton {
            tokens,
            child: content.into(),
            on_press: if self.can_launch { self.on_press } else { None },
        });

        Faded::new(row, fade).into()
    }
}

/// The row's background, hover and press fill, animated over 120ms
/// `ease-out-quad`.
struct RowButton<'a> {
    tokens: Tokens,
    child: Element<'a, Message>,
    on_press: Option<Message>,
}

#[derive(Debug)]
struct RowState {
    hovered: bool,
    pressed: bool,
    hover: Animation<f32>,
    press: Animation<f32>,
    hover_value: f32,
    press_value: f32,
    hover_target: f32,
    press_target: f32,
}

impl RowState {
    fn new() -> Self {
        Self {
            hovered: false,
            pressed: false,
            hover: Animation::new(0.0)
                .duration(Duration::from_millis(120))
                .easing(Easing::EaseOutQuad),
            press: Animation::new(0.0)
                .duration(Duration::from_millis(120))
                .easing(Easing::EaseOutQuad),
            hover_value: 0.0,
            press_value: 0.0,
            hover_target: 0.0,
            press_target: 0.0,
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for RowButton<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(ROW_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowState::new())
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
        let size = limits
            .width(Length::Fill)
            .height(Length::Fixed(ROW_HEIGHT))
            .resolve(Length::Fill, Length::Fixed(ROW_HEIGHT), Size::ZERO);
        let child = self.child.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(size, size),
        );

        layout::Node::with_children(size, vec![child])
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
        let hovered = cursor.is_over(bounds) && self.on_press.is_some();
        let state = tree.state.downcast_mut::<RowState>();

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if hovered && self.on_press.is_some() =>
            {
                state.pressed = true;
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    shell.request_redraw();

                    if hovered && let Some(message) = self.on_press {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let hover = f32::from(state.hovered);
                let press = f32::from(state.pressed);
                let now = *now;

                if state.hover_target != hover {
                    state.hover_target = hover;
                    state.hover.go_mut(hover, now);
                }
                if state.press_target != press {
                    state.press_target = press;
                    state.press.go_mut(press, now);
                }

                state.hover_value = state.hover.interpolate_with(|value| value, now);
                state.press_value = state.press.interpolate_with(|value| value, now);

                if state.hover.is_animating(now) || state.press.is_animating(now) {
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
        let state = tree.state.downcast_ref::<RowState>();
        let tokens = self.tokens;
        let bounds = layout.bounds();

        let rest = with_alpha(tokens.surface_0, ROW_REST_ALPHA);
        let hover = with_alpha(tokens.surface_1, ROW_HOVERED_ALPHA);
        let press = with_alpha(tokens.surface_2, ROW_PRESSED_ALPHA);

        let hovered = mix_color(rest, hover, state.hover_value);
        let fill = mix_color(hovered, press, state.press_value);

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: ROW_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fill),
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
    }
}

impl Default for QuickJoinRow<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The quick-join panel under the current instance: worlds or servers of that
/// instance, one list at a time. It fills the column it is given, so the list
/// under the tabs is as tall as the window leaves room for.
pub struct QuickJoinPanel<'a> {
    support: Support,
    mode: Kind,
    worlds: Vec<QuickJoinItem<'a>>,
    servers: Vec<QuickJoinItem<'a>>,
    loading: bool,
    installed: bool,
    running: bool,
    task_active: bool,
}

impl<'a> QuickJoinPanel<'a> {
    /// The `.slint` component's defaults: both lists behind the worlds tab,
    /// nothing loaded and an instance that cannot launch yet.
    pub fn new() -> Self {
        Self {
            support: Support::Both,
            mode: Kind::World,
            worlds: Vec::new(),
            servers: Vec::new(),
            loading: false,
            installed: false,
            running: false,
            task_active: false,
        }
    }

    /// `GameState.quick-join-support`.
    pub fn support(mut self, support: Support) -> Self {
        self.support = support;
        self
    }

    /// `GameState.quick-join-mode`.
    pub fn mode(mut self, mode: Kind) -> Self {
        self.mode = mode;
        self
    }

    /// `GameState.quick-join-worlds`.
    pub fn worlds(mut self, worlds: Vec<QuickJoinItem<'a>>) -> Self {
        self.worlds = worlds;
        self
    }

    /// `GameState.quick-join-servers`.
    pub fn servers(mut self, servers: Vec<QuickJoinItem<'a>>) -> Self {
        self.servers = servers;
        self
    }

    /// `GameState.quick-join-loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `GameState.current-installed`.
    pub fn installed(mut self, installed: bool) -> Self {
        self.installed = installed;
        self
    }

    /// `GameState.current-running`.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// `GameState.current-task != "idle"`.
    pub fn task_active(mut self, task_active: bool) -> Self {
        self.task_active = task_active;
        self
    }

    /// The list the mode names.
    fn items(&self) -> &[QuickJoinItem<'a>] {
        if self.mode == Kind::Server {
            &self.servers
        } else {
            &self.worlds
        }
    }

    /// A launch is the one action this panel offers, so it follows the summary's
    /// own rules: installed, idle, and not already running.
    fn can_launch(&self) -> bool {
        self.installed && !self.running && !self.task_active
    }

    /// Two tabs, not a title and a switch: the list below is one of the two recent
    /// lists, and the underline is what says which one.
    fn header(&self, tokens: Tokens) -> Element<'a, Message> {
        let worlds: Element<'a, Message> = text(tab_worlds())
            .size(TAB_SIZE)
            .font(tokens.body_font())
            .wrapping(Wrapping::None)
            .into();
        let servers: Element<'a, Message> = text(tab_servers())
            .size(TAB_SIZE)
            .font(tokens.body_font())
            .wrapping(Wrapping::None)
            .into();

        let tabs: Element<'a, Message> = Element::new(TabBar {
            tokens,
            support: self.support,
            mode: self.mode,
            worlds,
            servers,
        });

        // The tabs keep their height; the list below takes the rest.
        container(tabs)
            .width(Length::Fill)
            .height(Length::Fixed(TAB_HEIGHT + TAB_SPACING + UNDERLINE_HEIGHT))
            .align_y(alignment::Vertical::Top)
            .into()
    }

    /// The rest of the column under the tabs, rather than a height of its own: the
    /// list reaches the panel's bottom edge.
    fn list(&self, tokens: Tokens) -> Element<'a, Message> {
        let items = self.items();

        let body: Element<'a, Message> = if self.loading {
            container(Loading::new(tokens).size(SPINNER))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center)
                .into()
        } else if self.support == Support::Unsupported {
            let glyph = AppIcon::new(tokens, ICON_WARNING)
                .size(WARNING_GLYPH)
                .color(tokens.overlay_1)
                .view();

            let message = text(unavailable())
                .size(PLACEHOLDER_SIZE)
                .width(Length::Fixed(WARNING_TEXT_WIDTH))
                .font(tokens.body_font())
                .color(tokens.subtext_0)
                .align_x(alignment::Horizontal::Center)
                .wrapping(Wrapping::Word);

            container(
                column![glyph, message]
                    .spacing(WARNING_SPACING)
                    .align_x(alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into()
        } else if items.is_empty() {
            let message = if self.mode == Kind::Server {
                no_servers()
            } else {
                no_worlds()
            };

            container(
                text(message)
                    .size(PLACEHOLDER_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.subtext_0),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into()
        } else {
            let mut list = Column::new()
                .width(Length::Fill)
                .padding(LIST_PADDING)
                .spacing(LIST_SPACING);

            let can_launch = self.can_launch();

            for (index, item) in items.iter().enumerate() {
                list = list.push(
                    QuickJoinRow::new()
                        .item(item.clone())
                        .can_launch(can_launch)
                        .on_press(Message::Join {
                            kind: item.kind,
                            index,
                        })
                        .view(tokens),
                );
            }

            ScrollView::new(tokens, list).view()
        };

        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .into()
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        container(
            column![self.header(tokens), self.list(tokens)]
                .width(Length::Fill)
                .height(Length::Fill)
                .spacing(PANEL_SPACING),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: PANEL_TOP_PADDING,
            right: PANEL_PADDING,
            bottom: PANEL_TOP_PADDING,
            left: PANEL_PADDING,
        })
        .into()
    }
}

/// The two switchable tabs, with the underline sliding and stretching between
/// them over 220ms `ease-out-quart` and the label colours easing over 160ms.
struct TabBar<'a> {
    tokens: Tokens,
    support: Support,
    mode: Kind,
    worlds: Element<'a, Message>,
    servers: Element<'a, Message>,
}

#[derive(Debug)]
struct TabState {
    mode: Animation<f32>,
    color: Animation<f32>,
    mode_value: f32,
    color_value: f32,
    mode_target: f32,
    color_target: f32,
    rectangles: [Rectangle; 2],
    pressed: Option<Kind>,
}

impl TabState {
    fn new(mode: Kind) -> Self {
        let target = match mode {
            Kind::World => 0.0,
            Kind::Server => 1.0,
        };

        Self {
            mode: Animation::new(target)
                .duration(Duration::from_millis(220))
                .easing(Easing::EaseOutQuart),
            color: Animation::new(target)
                .duration(Duration::from_millis(160))
                .easing(Easing::Linear),
            mode_value: target,
            color_value: target,
            mode_target: target,
            color_target: target,
            rectangles: [Rectangle::default(); 2],
            pressed: None,
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for TabBar<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fill,
            Length::Fixed(TAB_HEIGHT + TAB_SPACING + UNDERLINE_HEIGHT),
        )
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<TabState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TabState::new(self.mode))
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.worlds), Tree::new(&self.servers)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.worlds.as_widget(), self.servers.as_widget()]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = Size::new(
            limits.max().width,
            TAB_HEIGHT + TAB_SPACING + UNDERLINE_HEIGHT,
        );
        let loose = layout::Limits::new(Size::ZERO, Size::new(size.width, TAB_HEIGHT));
        let mut worlds =
            self.worlds
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &loose);
        let mut servers =
            self.servers
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &loose);

        let ww = worlds.size().width;
        let sw = servers.size().width;
        let server_x = if self.support == Support::Both {
            ww + TAB_GAP
        } else {
            0.0
        };

        let world_height = worlds.size().height;
        let server_height = servers.size().height;
        worlds = worlds.move_to(Point::new(0.0, (TAB_HEIGHT - world_height) / 2.0));
        servers = servers.move_to(Point::new(server_x, (TAB_HEIGHT - server_height) / 2.0));

        let state = tree.state.downcast_mut::<TabState>();
        state.rectangles = [
            Rectangle::new(Point::new(0.0, 0.0), Size::new(ww, TAB_HEIGHT)),
            Rectangle::new(Point::new(server_x, 0.0), Size::new(sw, TAB_HEIGHT)),
        ];

        layout::Node::with_children(size, vec![worlds, servers])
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
            let mut children = layout.children();
            if let Some(child) = children.next() {
                self.worlds.as_widget_mut().operate(
                    &mut tree.children[0],
                    child,
                    renderer,
                    operation,
                );
            }
            if let Some(child) = children.next() {
                self.servers.as_widget_mut().operate(
                    &mut tree.children[1],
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
        let state = tree.state.downcast_mut::<TabState>();
        let world_rect = Rectangle {
            x: bounds.x + state.rectangles[0].x,
            y: bounds.y,
            ..state.rectangles[0]
        };
        let server_rect = Rectangle {
            x: bounds.x + state.rectangles[1].x,
            y: bounds.y,
            ..state.rectangles[1]
        };

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if self.support == Support::Both && cursor.is_over(world_rect) {
                    state.pressed = Some(Kind::World);
                    shell.capture_event();
                } else if self.support != Support::Unsupported && cursor.is_over(server_rect) {
                    state.pressed = Some(Kind::Server);
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if let Some(kind) = state.pressed.take() {
                    let hit = match kind {
                        Kind::World => cursor.is_over(world_rect),
                        Kind::Server => cursor.is_over(server_rect),
                    };
                    if hit {
                        shell.publish(Message::SelectTab(kind));
                    }
                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = match self.mode {
                    Kind::World => 0.0,
                    Kind::Server => 1.0,
                };
                let now = *now;

                if state.mode_target != target {
                    state.mode_target = target;
                    state.color_target = target;
                    state.mode.go_mut(target, now);
                    state.color.go_mut(target, now);
                }

                state.mode_value = state.mode.interpolate_with(|value| value, now);
                state.color_value = state.color.interpolate_with(|value| value, now);

                if state.mode.is_animating(now) || state.color.is_animating(now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        let mut children = layout.children();
        if let Some(child) = children.next() {
            self.worlds.as_widget_mut().update(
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
        if let Some(child) = children.next() {
            self.servers.as_widget_mut().update(
                &mut tree.children[1],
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
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<TabState>();
        let bounds = layout.bounds();
        let tokens = self.tokens;

        let mut children = layout.children();
        let worlds = children.next();
        let servers = children.next();

        if self.support == Support::Both
            && let Some(child) = worlds
        {
            let color = mix_color(
                tokens.default_text_color,
                tokens.subtext_0,
                state.color_value,
            );
            let style = renderer::Style { text_color: color };
            self.worlds.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &style,
                child,
                cursor,
                viewport,
            );
        }

        if self.support != Support::Unsupported
            && let Some(child) = servers
        {
            let color = mix_color(
                tokens.subtext_0,
                tokens.default_text_color,
                state.color_value,
            );
            let style = renderer::Style { text_color: color };
            self.servers.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                &style,
                child,
                cursor,
                viewport,
            );
        }

        if self.support == Support::Unsupported {
            return;
        }

        let world = state.rectangles[0];
        let server = state.rectangles[1];
        let x = world.x + (server.x - world.x) * state.mode_value;
        let width = world.width + (server.width - world.width) * state.mode_value;

        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x + x,
                    y: bounds.y + TAB_HEIGHT + TAB_SPACING,
                    width,
                    height: UNDERLINE_HEIGHT,
                },
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: UNDERLINE_RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(tokens.blue),
        );
    }
}

impl Default for QuickJoinPanel<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `from` mixed towards `to` by `value`.
fn mix_color(from: Color, to: Color, value: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * value,
        g: from.g + (to.g - from.g) * value,
        b: from.b + (to.b - from.b) * value,
        a: from.a + (to.a - from.a) * value,
    }
}

fn filled(background: Color, radius: f32) -> container::Style {
    container::Style {
        text_color: None,
        background: Some(Background::Color(background)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// `.with-alpha(...)`, which sets the alpha rather than scaling it.
fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::{Kind, QuickJoinItem, QuickJoinPanel, Support};
    use crate::graphics::Tokens;
    use iced::Theme;

    fn items(kind: Kind) -> Vec<QuickJoinItem<'static>> {
        vec![QuickJoinItem {
            kind,
            name: "world",
            description: "",
            icon: None,
            last_played: "Just now",
        }]
    }

    /// The list on show is the mode's, and a launch needs the instance installed,
    /// idle and not already running.
    #[test]
    fn the_mode_picks_the_list_and_the_rules_pick_the_launch() {
        let worlds = items(Kind::World);
        let servers = items(Kind::Server);

        let mut panel = QuickJoinPanel::new()
            .worlds(worlds)
            .servers(servers)
            .installed(true);

        assert_eq!(
            panel.items().first().map(|item| item.kind),
            Some(Kind::World)
        );
        assert!(panel.can_launch());

        panel = panel.task_active(true);
        assert!(!panel.can_launch());

        panel = panel.task_active(false).running(true);
        assert!(!panel.can_launch());

        panel = panel.running(false).mode(Kind::Server);
        assert_eq!(
            panel.items().first().map(|item| item.kind),
            Some(Kind::Server)
        );
    }

    /// A server-only version draws no worlds tab, and an unsupported one draws
    /// neither; both still build.
    #[test]
    fn every_support_level_draws() {
        for support in [Support::Both, Support::Servers, Support::Unsupported] {
            let worlds = items(Kind::World);
            let panel = QuickJoinPanel::new().support(support).worlds(worlds);

            let element: iced::Element<'_, super::Message, Theme, iced::Renderer> =
                panel.view(Tokens::default());

            assert!(!element.as_widget().size_hint().is_void());
        }
    }
}
