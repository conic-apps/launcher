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
//! What iced cannot express, and what stands in:
//!
//! * The underline is one rectangle in the `.slint` file whose `x` and `width`
//!   animate together over 220ms `ease-out-quart`, so it slides and stretches as
//!   one move. Here each tab carries its own 2px rule below it and only the active
//!   one is drawn: the geometry at rest is the `.slint` file's, the slide is not.
//! * The tabs' `animate color { duration: 160ms }` and the rows'
//!   `animate background { duration: 120ms; easing: ease-out-quad }` are snaps,
//!   since a `view` owns no state to ease with. iced reports a button's hover and
//!   press as a status the style is asked for, which is where the four fills come
//!   from.
//! * `opacity: can-launch ? 1.0 : 0.55` on a row: iced has no per-subtree opacity,
//!   so the value multiplies into every colour the row paints.
//! * `overflow: elide` on the name and the description: a line too long is
//!   clipped rather than ended in an ellipsis.
//! * `item.icon` with `image-fit: cover` clips square in iced, where the `.slint`
//!   file's rounded `clip: true` keeps the box's 6px corners.

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::{AppIcon, Loading, ScrollView};
use crate::iced_frontend::i18n::tr;

use crate::iced_frontend::graphics::widgets::button;
use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, Stack, column, container, image, mouse_area, row, space, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Shadow, alignment,
};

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
    tr("QuickJoinPanel", "Recent worlds")
}
fn tab_servers() -> &'static str {
    tr("QuickJoinPanel", "Recent servers")
}

/// `@tr("No worlds yet")` and `@tr("No servers yet")`.
fn no_worlds() -> &'static str {
    tr("QuickJoinPanel", "No worlds yet")
}
fn no_servers() -> &'static str {
    tr("QuickJoinPanel", "No servers yet")
}

/// `@tr("Quick join is not available for this version")`.
fn unavailable() -> &'static str {
    tr(
        "QuickJoinPanel",
        "Quick join is not available for this version",
    )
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
                    .color(fade_color(tokens.subtext_0, fade))
                    .view()
            }
        };

        let thumb = container(thumb)
            .width(Length::Fixed(THUMB))
            .height(Length::Fixed(THUMB))
            .clip(true)
            .style(move |_| filled(fade_color(tokens.surface_1, fade), THUMB_RADIUS));

        let mut labels = column![
            text(item.name)
                .width(Length::Fill)
                .size(NAME_SIZE)
                .font(tokens.body_font())
                .color(fade_color(
                    with_alpha(tokens.default_text_color, NAME_ALPHA),
                    fade
                ))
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
                    .color(fade_color(tokens.subtext_0, fade))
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
                    .color(fade_color(tokens.subtext_0, fade)),
            );
        }

        let press = if self.can_launch { self.on_press } else { None };

        button(content)
            .width(Length::Fill)
            .height(Length::Fixed(ROW_HEIGHT))
            .padding(Padding::ZERO)
            .clip(true)
            .style(move |_theme, status| row_style(tokens, status, fade))
            .on_press_maybe(press)
            .into()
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
        let mut tabs = Row::new().spacing(TAB_GAP);

        // The worlds tab is hidden for a server-only version, and both are hidden
        // when the version supports neither.
        if self.support == Support::Both {
            tabs = tabs.push(self.tab(tokens, Kind::World, tab_worlds()));
        }

        if self.support != Support::Unsupported {
            tabs = tabs.push(self.tab(tokens, Kind::Server, tab_servers()));
        }

        // The tabs keep their height; the list below takes the rest.
        container(tabs)
            .width(Length::Fill)
            .height(Length::Fixed(TAB_HEIGHT + TAB_SPACING + UNDERLINE_HEIGHT))
            .align_y(alignment::Vertical::Top)
            .into()
    }

    /// One tab: its label on a 20px row, and the underline 2px below it. The
    /// underline spans the label's own width, which is why the tab is a stack
    /// whose base layer measures the label.
    fn tab(&self, tokens: Tokens, kind: Kind, label: &'a str) -> Element<'a, Message> {
        let active = self.mode == kind;
        let color = if active {
            tokens.default_text_color
        } else {
            tokens.subtext_0
        };

        let rule = if active {
            tokens.blue
        } else {
            Color::TRANSPARENT
        };

        let label = mouse_area(
            container(
                text(label)
                    .size(TAB_SIZE)
                    .font(tokens.body_font())
                    .color(color)
                    .wrapping(Wrapping::None),
            )
            .height(Length::Fixed(TAB_HEIGHT))
            .align_y(alignment::Vertical::Center),
        )
        .on_press(Message::SelectTab(kind));

        let underline = container(space())
            .width(Length::Fill)
            .height(Length::Fixed(UNDERLINE_HEIGHT))
            .style(move |_| filled(rule, UNDERLINE_RADIUS));

        Stack::new()
            .push(column![label, space().height(TAB_SPACING)])
            .push(
                container(underline)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_y(alignment::Vertical::Bottom),
            )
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

impl Default for QuickJoinPanel<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The row's three fills, with the disabled row's 55% over all of them.
fn row_style(tokens: Tokens, status: button::Status, fade: f32) -> button::Style {
    let background = match status {
        button::Status::Pressed => with_alpha(tokens.surface_2, ROW_PRESSED_ALPHA),
        button::Status::Hovered => with_alpha(tokens.surface_1, ROW_HOVERED_ALPHA),
        button::Status::Active | button::Status::Disabled => {
            with_alpha(tokens.surface_0, ROW_REST_ALPHA)
        }
    };

    button::Style {
        background: Some(Background::Color(fade_color(background, fade))),
        text_color: fade_color(tokens.default_text_color, fade),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: ROW_RADIUS.into(),
        },
        shadow: Shadow::default(),
        snap: true,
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

/// `opacity`, which iced has no per-subtree counterpart for: the colours carry it.
fn fade_color(color: Color, opacity: f32) -> Color {
    with_alpha(color, color.a * opacity)
}

#[cfg(test)]
mod tests {
    use super::{Kind, QuickJoinItem, QuickJoinPanel, Support};
    use crate::iced_frontend::graphics::Tokens;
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
