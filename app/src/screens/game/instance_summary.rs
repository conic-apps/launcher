// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The current-instance panel: title, metadata row, launch button with its
//! install strip and action icons.
//!
//! The launch pill measures its showing face at layout time, so a state change
//! snaps the width; the action icons are placed per state. The card's right
//! corners are rounded, but a clipped child reaching them clips square.

use std::borrow::Cow;

use std::time::Duration;

use crate::graphics::Tokens;
use crate::graphics::color_mix;
use crate::graphics::widgets::{AppIcon, ModLoaderKind, Progress, TooltipArea, tag_color};

use crate::graphics::motion::EASE as CSS_EASE;
use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::widget::button;
use iced::widget::text::Wrapping;
use iced::widget::{Animate, Faded};
use iced::widget::{column, container, row, space, text};
use iced::{
    Alignment, Background, Border, Color, Element, Event, Length, Padding, Rectangle, Shadow, Size,
    Theme, alignment, mouse, window,
};

const META_HEIGHT: f32 = 25.0;

const META_RADIUS: f32 = 6.0;

const META_PADDING: f32 = 10.0;

const META_SPACING: f32 = 6.0;

const META_ICON: f32 = 14.0;

const META_VALUE_SIZE: f32 = 13.0;

const META_FILLED_ALPHA: f32 = 0.4;

const META_TINT_MIX: f32 = 0.7;
const META_TINT_ALPHA: f32 = 0.5;

/// The install strip's `height`.
const STRIP_HEIGHT: f32 = 36.0;

const STRIP_SPACING: f32 = 6.0;

const STRIP_TEXT_HEIGHT: f32 = 14.0;
const STRIP_TEXT_SIZE: f32 = 12.0;

const STRIP_TEXT_ALPHA: f32 = 0.8;

const STACK_PADDING: f32 = 14.0;
const STACK_SPACING: f32 = 14.0;

const CARD_RADIUS: f32 = 16.0;

const CARD_ALPHA: f32 = 0.4;

const TITLE_SIZE: f32 = 30.0;

const ROW2_SPACING: f32 = 14.0;
const VERSIONS_SPACING: f32 = 6.0;
const PLAYED_SPACING: f32 = 16.0;

const ROW3_HEIGHT: f32 = 36.0;
const ROW3_WIDTH: f32 = 360.0;

/// The launch button's own icon size, spacing, side padding and label size.
const PILL_ICON: f32 = 18.0;
const PILL_ICON_SMALL: f32 = 16.0;
const PILL_SPACING: f32 = 4.0;
const PILL_PADDING: f32 = 20.0;
const PILL_LABEL_SIZE: f32 = 15.0;

const PILL_RADIUS: f32 = 10000.0;

const PILL_PRESSED_FADE: f32 = 0.9;
const PILL_DISABLED_FADE: f32 = 0.6;

/// `actions`' box, its glyphs and their spacing.
const ACTIONS_WIDTH: f32 = 100.0;
const ACTIONS_HEIGHT: f32 = 28.0;
const ACTION_BOX: f32 = 28.0;
const ACTION_GLYPH: f32 = 18.0;
const ACTIONS_SPACING: f32 = 8.0;

const ACTION_RADIUS: f32 = 100.0;

const ACTIONS_DISABLED_FADE: f32 = 0.6;

const GLYPH_ALPHA: f32 = 0.9;

const STRIP_INSET: f32 = 10.0;

const ACTIONS_GAP: f32 = 12.0;

const ICON_FOLDER: &str = "folder-outline";
const ICON_STAR: &str = "star";
const ICON_STAR_OUTLINE: &str = "star-outline";
const ICON_SETTINGS: &str = "settings";
const ICON_MINECRAFT: &str = "minecraft";
const ICON_TIME: &str = "time";
const ICON_PLAY_TIME: &str = "speedometer";

fn no_instance() -> &'static str {
    crate::i18n::game::instance_summary::no_instance_selected()
}

fn hint_minecraft() -> &'static str {
    crate::i18n::game::instance_summary::minecraft_version()
}
/// `version`, which the loader item's hint is built from.
fn hint_version() -> &'static str {
    crate::i18n::game::instance_summary::version()
}
fn hint_last_played() -> &'static str {
    crate::i18n::game::instance_summary::last_played_date()
}
fn hint_play_time() -> &'static str {
    crate::i18n::game::instance_summary::play_time()
}
fn hint_open_folder() -> &'static str {
    crate::i18n::game::instance_summary::open_instance_folder()
}
fn hint_settings() -> &'static str {
    crate::i18n::game::instance_summary::instance_settings()
}
/// `Add to favorites` and `Remove from favorites`.
fn hint_star() -> &'static str {
    crate::i18n::game::instance_summary::add_to_favorites()
}
fn hint_unstar() -> &'static str {
    crate::i18n::game::instance_summary::remove_from_favorites()
}

/// This panel's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The launch pill. Its action follows the state the caller set.
    Press,
    OpenFolder,
    ToggleStarred,
    OpenSettings,
}

/// The loader facts the tinted metadata item draws.
#[derive(Debug, Clone, Copy)]
pub struct Loader<'a> {
    /// The loader, which picks the accent, glyph and display name.
    pub kind: ModLoaderKind,
    /// The loader's own version.
    pub version: &'a str,
}

/// One item of the metadata row: the glyph that stands for the field, and the
/// value it holds. The field's own name is the tooltip, so the row stays a line
/// of glyphs under the title instead of a second block of text.
#[derive(Debug, Clone)]
pub struct MetaItem<'a> {
    icon: &'a str,
    value: Cow<'a, str>,
    hint: Cow<'a, str>,
    filled: bool,
    tinted: bool,
    tint: Option<Color>,
}

impl<'a> MetaItem<'a> {
    pub fn new() -> Self {
        Self {
            icon: "",
            value: Cow::Borrowed(""),
            hint: Cow::Borrowed(""),
            filled: false,
            tinted: false,
            tint: None,
        }
    }

    /// The glyph's name in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// What the item holds.
    pub fn value(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value = value.into();
        self
    }

    /// The field's name, shown on hover.
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = hint.into();
        self
    }

    /// The item carries a fill of its own rather than sitting on the card.
    pub fn filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    /// The item takes its loader's tag colour as a tint over the neutral fill.
    pub fn tinted(mut self, tinted: bool) -> Self {
        self.tinted = tinted;
        self
    }

    /// The colour a tinted item is drawn in.
    pub fn tint(mut self, tint: Color) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let tint = self.tint.unwrap_or(tokens.surface_1);
        let padded = self.filled || self.tinted;

        let background = if self.tinted {
            with_alpha(
                color_mix(tokens.surface_1, tint, META_TINT_MIX),
                META_TINT_ALPHA,
            )
        } else if self.filled {
            with_alpha(tokens.surface_1, META_FILLED_ALPHA)
        } else {
            Color::TRANSPARENT
        };

        let icon_color = if self.tinted {
            tint
        } else if self.filled {
            tokens.default_text_color
        } else {
            tokens.subtext_1
        };

        let value_color = if self.tinted { tint } else { tokens.subtext_0 };

        let content = row![
            AppIcon::new(tokens, self.icon)
                .size(META_ICON)
                .color(icon_color)
                .view(),
            text(self.value.clone())
                .size(META_VALUE_SIZE)
                .font(tokens.body_font())
                .color(value_color)
                .wrapping(Wrapping::None)
                .align_y(alignment::Vertical::Center),
        ]
        .spacing(META_SPACING)
        .align_y(Alignment::Center);

        let body = container(content)
            .height(Length::Fixed(META_HEIGHT))
            .padding(Padding {
                top: 0.0,
                right: if padded { META_PADDING } else { 0.0 },
                bottom: 0.0,
                left: if padded { META_PADDING } else { 0.0 },
            })
            .align_y(alignment::Vertical::Center)
            .style(move |_| filled(background, META_RADIUS));

        // Nothing here is clickable, so this only reports the hover.
        TooltipArea::new(tokens, self.hint.clone())
            .show_on_press(false)
            .view(body)
    }
}

impl Default for MetaItem<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The install strip beside the launch button: the task's own sentence over its
/// progress bar, in the space the button and the action icons leave.
#[derive(Debug, Clone)]
pub struct InstallStrip<'a> {
    shown: bool,
    queued: bool,
    text: &'a str,
    loading: bool,
    value: f32,
    max: f32,
}

impl<'a> InstallStrip<'a> {
    pub fn new() -> Self {
        Self {
            shown: false,
            queued: false,
            text: "",
            loading: false,
            value: 0.0,
            max: 0.0,
        }
    }

    /// Whether the strip is open at all.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// The task is waiting for the exclusive lane.
    pub fn queued(mut self, queued: bool) -> Self {
        self.queued = queued;
        self
    }

    /// The task's sentence.
    pub fn text(mut self, text: &'a str) -> Self {
        self.text = text;
        self
    }

    /// Sweeps the bar instead of filling it.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let label = text(self.text)
            .size(STRIP_TEXT_SIZE)
            .width(Length::Fill)
            .height(Length::Fixed(STRIP_TEXT_HEIGHT))
            .font(tokens.body_font())
            .color(with_alpha(tokens.default_text_color, STRIP_TEXT_ALPHA))
            .wrapping(Wrapping::None)
            .align_y(alignment::Vertical::Center);

        let progress = Progress::new(tokens)
            .loading(self.queued || self.loading)
            .value(self.value)
            .max(self.max);

        let content: Element<'a, Message> =
            container(column![label, progress].spacing(STRIP_SPACING))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(alignment::Vertical::Center)
                .into();

        let content = Animate::enter(content, self.shown)
            .duration(std::time::Duration::from_millis(160))
            .delay(std::time::Duration::from_millis(if self.shown {
                60
            } else {
                0
            }))
            .easing(Easing::EaseOutQuad);

        // The box is clipped, so a sentence that grows past the strip is cut at
        // its edge instead of reflowing into a second line.
        container(content)
            .width(Length::Fill)
            .height(Length::Fixed(STRIP_HEIGHT))
            .clip(true)
            .into()
    }
}

impl Default for InstallStrip<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// The current-instance panel: title, metadata row and launch/actions row, on one
/// card that answers the instance list's toolbar on the other side.
#[derive(Debug, Clone)]
pub struct InstanceSummary<'a> {
    name: &'a str,
    has_current: bool,
    minecraft: &'a str,
    loader: Option<Loader<'a>>,
    last_played: &'a str,
    playtime: Option<&'a str>,
    starred: bool,
    running: bool,
    installed: bool,
    task_active: bool,
    intro_played: bool,
    install: InstallStrip<'a>,
}

impl<'a> InstanceSummary<'a> {
    /// The defaults: no instance, no loader, no playtime, an
    /// idle instance that is not installed and a closed install strip.
    pub fn new() -> Self {
        Self {
            name: "",
            has_current: false,
            minecraft: "",
            loader: None,
            last_played: "",
            playtime: None,
            starred: false,
            running: false,
            installed: false,
            task_active: false,
            intro_played: false,
            install: InstallStrip::new(),
        }
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    pub fn has_current(mut self, has_current: bool) -> Self {
        self.has_current = has_current;
        self
    }

    pub fn minecraft(mut self, minecraft: &'a str) -> Self {
        self.minecraft = minecraft;
        self
    }

    /// The loader's facts.
    pub fn loader(mut self, loader: Loader<'a>) -> Self {
        self.loader = Some(loader);
        self
    }

    /// The formatted last-played line.
    pub fn last_played(mut self, last_played: &'a str) -> Self {
        self.last_played = last_played;
        self
    }

    /// The formatted playtime, drawn only when the instance has played.
    pub fn playtime(mut self, playtime: &'a str) -> Self {
        self.playtime = Some(playtime);
        self
    }

    pub fn starred(mut self, starred: bool) -> Self {
        self.starred = starred;
        self
    }

    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    pub fn installed(mut self, installed: bool) -> Self {
        self.installed = installed;
        self
    }

    /// An install task is active for the instance.
    pub fn task_active(mut self, task_active: bool) -> Self {
        self.task_active = task_active;
        self
    }

    /// Whether the entrance animation has played.
    pub fn intro_played(mut self, played: bool) -> Self {
        self.intro_played = played;
        self
    }

    /// The strip beside the button. Its `shown` follows
    /// [`InstanceSummary::task_active`].
    pub fn install(mut self, install: InstallStrip<'a>) -> Self {
        self.install = install;
        self
    }

    /// An install wins over a running game: it holds the exclusive lane, so the
    /// two cannot belong to the same instance.
    fn kind(&self) -> LaunchKind {
        if self.task_active {
            LaunchKind::Cancel
        } else if self.running {
            LaunchKind::Stop
        } else if self.installed {
            LaunchKind::Launch
        } else {
            LaunchKind::Download
        }
    }

    /// The fill owned by that state, so the button says what it does. Stop and
    /// Cancel share the purple because both end work the player started.
    fn fill(&self, tokens: Tokens, kind: LaunchKind) -> Color {
        match kind {
            LaunchKind::Download => tokens.blue,
            LaunchKind::Cancel | LaunchKind::Stop => tokens.mauve,
            LaunchKind::Launch => tokens.green,
        }
    }

    /// The two facts about what the instance is, on their own fill.
    fn versions(&self, tokens: Tokens) -> Element<'a, Message> {
        let minecraft = MetaItem::new()
            .filled(true)
            .icon(ICON_MINECRAFT)
            .value(self.minecraft)
            .hint(hint_minecraft());

        let mut versions = row![minecraft.view(tokens)]
            .spacing(VERSIONS_SPACING)
            .align_y(Alignment::Center);

        if let Some(loader) = &self.loader {
            let hint = Cow::Owned(format!("{} {}", loader.kind.name(), hint_version()));
            let item = MetaItem::new()
                .tinted(true)
                .tint(loader_accent(tokens, loader.kind))
                .icon(loader_icon(loader.kind))
                .value(loader.version)
                .hint(hint);

            versions = versions.push(item.view(tokens));
        }

        versions.into()
    }

    /// The two facts about how it has been played, on the card.
    fn played(&self, tokens: Tokens) -> Element<'a, Message> {
        let last_played = MetaItem::new()
            .icon(ICON_TIME)
            .value(self.last_played)
            .hint(hint_last_played());

        let mut played = row![last_played.view(tokens)]
            .spacing(PLAYED_SPACING)
            .align_y(Alignment::Center);

        if let Some(playtime) = self.playtime {
            let item = MetaItem::new()
                .icon(ICON_PLAY_TIME)
                .value(playtime)
                .hint(hint_play_time());

            played = played.push(item.view(tokens));
        }

        played.into()
    }

    /// The launch button, then whatever the button and the icons leave: the strip
    /// while a task is active, and the icons beside the button or at the row's
    /// right edge.
    fn launch_row(&self, tokens: Tokens, kind: LaunchKind) -> Element<'a, Message> {
        let pill = self.pill(tokens, kind);
        let actions = self.actions(tokens);

        if self.task_active {
            row![
                pill,
                space().width(STRIP_INSET),
                self.install.clone().shown(true).view(tokens),
                space().width(STRIP_INSET),
                actions,
            ]
        } else {
            row![pill, space().width(ACTIONS_GAP), actions]
        }
        .width(Length::Fixed(ROW3_WIDTH))
        .height(Length::Fixed(ROW3_HEIGHT))
        .align_y(Alignment::Center)
        .into()
    }

    /// The button's face and its fill, in the state the caller's data names.
    fn pill(&self, tokens: Tokens, kind: LaunchKind) -> Element<'a, Message> {
        let face = |icon: &'a str, icon_size: f32, label: &'a str| -> Element<'a, Message> {
            row![
                AppIcon::new(tokens, icon)
                    .size(icon_size)
                    .color(tokens.text_inverse)
                    .view(),
                text(label)
                    .size(PILL_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.text_inverse)
                    .wrapping(Wrapping::None),
            ]
            .spacing(PILL_SPACING)
            .align_y(Alignment::Center)
            .into()
        };

        let idle_icon = if self.installed { "play" } else { "download" };
        let idle_label = if self.installed {
            crate::i18n::game::instance_summary::launch()
        } else {
            crate::i18n::game::instance_summary::download()
        };

        let faces = [
            face(idle_icon, PILL_ICON, idle_label),
            face(
                "xmark",
                PILL_ICON_SMALL,
                crate::i18n::game::instance_summary::cancel(),
            ),
            face(
                "xmark",
                PILL_ICON_SMALL,
                crate::i18n::game::instance_summary::stop(),
            ),
        ];

        let active = match kind {
            LaunchKind::Download | LaunchKind::Launch => 0,
            LaunchKind::Cancel => 1,
            LaunchKind::Stop => 2,
        };

        Element::new(PillWidget {
            tokens,
            faces,
            active,
            fill: self.fill(tokens, kind),
            enabled: self.has_current,
            on_press: self.has_current.then_some(Message::Press),
        })
    }

    /// The three action icons: the folder, the star and the settings.
    fn actions(&self, tokens: Tokens) -> Element<'a, Message> {
        let star = if self.starred {
            ICON_STAR
        } else {
            ICON_STAR_OUTLINE
        };

        // The icon names the state, so the hint names the action that changes it.
        let star_hint = if self.starred {
            hint_unstar()
        } else {
            hint_star()
        };

        let actions: Element<'a, Message> = row![
            self.action(tokens, ICON_FOLDER, hint_open_folder(), Message::OpenFolder),
            self.action(tokens, star, star_hint, Message::ToggleStarred),
            self.action(
                tokens,
                ICON_SETTINGS,
                hint_settings(),
                Message::OpenSettings
            ),
        ]
        .spacing(ACTIONS_SPACING)
        .width(Length::Fixed(ACTIONS_WIDTH))
        .height(Length::Fixed(ACTIONS_HEIGHT))
        .align_y(Alignment::Center)
        .into();

        let opacity = if self.has_current {
            1.0
        } else {
            ACTIONS_DISABLED_FADE
        };

        Faded::new(actions, opacity).into()
    }

    /// One action icon: a circular box that fills on hover, named by its tooltip
    /// since the glyph carries no label.
    fn action(
        &self,
        tokens: Tokens,
        icon: &'a str,
        hint: &'a str,
        message: Message,
    ) -> Element<'a, Message> {
        let glyph = AppIcon::new(tokens, icon)
            .size(ACTION_GLYPH)
            .color(with_alpha(tokens.default_text_color, GLYPH_ALPHA))
            .view();

        let enabled = self.has_current;

        TooltipArea::new(tokens, hint).show_on_press(false).view(
            button(glyph)
                .padding(Padding::ZERO)
                .width(Length::Fixed(ACTION_BOX))
                .height(Length::Fixed(ACTION_BOX))
                .style(move |_theme, status| action_style(tokens, status))
                .on_press_maybe(enabled.then_some(message)),
        )
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let kind = self.kind();
        let title = text(if self.has_current {
            self.name
        } else {
            no_instance()
        })
        .size(TITLE_SIZE)
        .font(tokens.body_font())
        .color(tokens.default_text_color)
        .wrapping(Wrapping::None);

        let metadata = row![self.versions(tokens), self.played(tokens)]
            .spacing(ROW2_SPACING)
            .align_y(Alignment::Center);

        let row = |content: Element<'a, Message>, delay: u64| -> Element<'a, Message> {
            Animate::enter(content, self.intro_played)
                .offset(-50.0, 0.0)
                .duration(std::time::Duration::from_millis(330))
                .delay(std::time::Duration::from_millis(delay))
                .easing(Easing::EaseOutQuart)
                .into()
        };

        let title = row(title.into(), 0);
        let metadata = row(metadata.into(), 30);
        let launch = row(self.launch_row(tokens, kind), 60);

        let card: Element<'a, Message> = container(
            column![title, metadata, launch]
                .spacing(STACK_SPACING)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Left),
        )
        .width(Length::Shrink)
        .padding(STACK_PADDING)
        .clip(true)
        .style(move |_| card_style(tokens))
        .into();

        Animate::enter(card, self.intro_played)
            .duration(std::time::Duration::from_millis(330))
            .easing(Easing::EaseOutQuart)
            .into()
    }
}

impl Default for InstanceSummary<'_> {
    fn default() -> Self {
        Self::new()
    }
}

struct PillWidget<'a> {
    tokens: Tokens,
    faces: [Element<'a, Message>; 3],
    active: usize,
    fill: Color,
    enabled: bool,
    on_press: Option<Message>,
}

#[derive(Debug)]
struct PillState {
    pressed: bool,
    hovered: bool,
    from: Color,
    to: Color,
    fill_fraction: Animation<f32>,
    current: Option<Color>,
    fill_target: Color,
    faces: [Animation<f32>; 3],
    face_values: [f32; 3],
    face_targets: [f32; 3],
    sizes: [Size; 3],
}

impl PillState {
    fn new(active: usize, fill: Color) -> Self {
        let mut values = [0.0_f32; 3];
        values[active] = 1.0;

        let mut faces = [(); 3].map(|()| {
            Animation::new(0.0)
                .duration(Duration::from_millis(120))
                .easing(Easing::EaseOutQuad)
        });
        for (index, face) in faces.iter_mut().enumerate() {
            *face = Animation::new(values[index])
                .duration(Duration::from_millis(120))
                .easing(Easing::EaseOutQuad);
        }

        Self {
            pressed: false,
            hovered: false,
            from: fill,
            to: fill,
            fill_fraction: Animation::new(1.0),
            current: Some(fill),
            fill_target: fill,
            faces,
            face_values: values,
            face_targets: values,
            sizes: [Size::ZERO; 3],
        }
    }
}

impl<'a> Widget<Message, Theme, iced::Renderer> for PillWidget<'a> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(ROW3_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PillState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(PillState::new(self.active, self.fill))
    }

    fn children(&self) -> Vec<Tree> {
        self.faces.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.faces);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state = tree.state.downcast_mut::<PillState>();
        let max_width = (limits.max().width - 2.0 * PILL_PADDING).max(0.0);
        let loose = layout::Limits::new(Size::ZERO, Size::new(max_width, ROW3_HEIGHT));

        let mut children = Vec::with_capacity(3);
        let mut width = 0.0_f32;
        for (index, face) in self.faces.iter_mut().enumerate() {
            let child = face
                .as_widget_mut()
                .layout(&mut tree.children[index], renderer, &loose);
            let size = child.size();
            state.sizes[index] = size;
            let visible = state.face_values[index] > 0.01 || index == self.active;
            if visible {
                width = width.max(size.width);
            }
            children.push(child);
        }

        let width = width + 2.0 * PILL_PADDING;
        let size = Size::new(width, ROW3_HEIGHT);
        let centered: Vec<_> = children
            .into_iter()
            .map(|child| {
                let child_height = child.size().height;
                child.move_to(iced::Point::new(
                    PILL_PADDING,
                    (ROW3_HEIGHT - child_height) / 2.0,
                ))
            })
            .collect();

        layout::Node::with_children(size, centered)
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
            for (index, child) in layout.children().enumerate() {
                if let Some(face) = self.faces.get_mut(index) {
                    face.as_widget_mut().operate(
                        &mut tree.children[index],
                        child,
                        renderer,
                        operation,
                    );
                }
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
        let hovered = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<PillState>();

        if state.hovered != hovered {
            state.hovered = hovered;
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if self.enabled && hovered =>
            {
                state.pressed = true;
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    shell.request_redraw();

                    if hovered && let Some(message) = self.on_press.clone() {
                        shell.publish(message);
                    }

                    shell.capture_event();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let now = *now;
                if state.fill_target != self.fill {
                    state.fill_target = self.fill;
                    state.from = state.current.unwrap_or(self.fill);
                    state.to = self.fill;
                    state.fill_fraction = Animation::new(0.0)
                        .duration(Duration::from_millis(200))
                        .easing(CSS_EASE)
                        .go(1.0, now);
                }

                let fraction = state.fill_fraction.interpolate_with(|value| value, now);
                state.current = Some(mix_color(state.from, state.to, fraction));

                let mut animating = state.fill_fraction.is_animating(now);
                for index in 0..3 {
                    let target = f32::from(index == self.active);
                    if state.face_targets[index] != target {
                        state.face_targets[index] = target;
                        state.faces[index].go_mut(target, now);
                    }
                    state.face_values[index] =
                        state.faces[index].interpolate_with(|value| value, now);
                    animating |= state.faces[index].is_animating(now);
                }

                if animating {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        for (index, child) in layout.children().enumerate() {
            if let Some(face) = self.faces.get_mut(index) {
                face.as_widget_mut().update(
                    &mut tree.children[index],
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
        let state = tree.state.downcast_ref::<PillState>();
        let bounds = layout.bounds();
        let fill = state.current.unwrap_or(self.fill);
        let opacity = if state.pressed {
            PILL_PRESSED_FADE
        } else if self.enabled {
            1.0
        } else {
            PILL_DISABLED_FADE
        };

        let draw = |renderer: &mut iced::Renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: PILL_RADIUS.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(fill),
            );

            for (index, child) in layout.children().enumerate() {
                let value = state.face_values[index].clamp(0.0, 1.0);
                if value <= 0.01 {
                    continue;
                }
                let face = &self.faces[index];
                if value >= 0.999 {
                    face.as_widget().draw(
                        &tree.children[index],
                        renderer,
                        theme,
                        style,
                        child,
                        cursor,
                        viewport,
                    );
                } else {
                    renderer.with_group(
                        child.bounds(),
                        renderer::Group::opacity(value),
                        |renderer| {
                            face.as_widget().draw(
                                &tree.children[index],
                                renderer,
                                theme,
                                style,
                                child,
                                cursor,
                                viewport,
                            );
                        },
                    );
                }
            }
        };

        if opacity >= 0.999 {
            draw(renderer);
        } else {
            renderer.with_group(bounds, renderer::Group::opacity(opacity), draw);
        }
    }
}

fn mix_color(from: Color, to: Color, fraction: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * fraction,
        g: from.g + (to.g - from.g) * fraction,
        b: from.b + (to.b - from.b) * fraction,
        a: from.a + (to.a - from.a) * fraction,
    }
}

/// What the launch button does, read off the state the caller set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LaunchKind {
    /// A task of this instance is running.
    Cancel,
    /// The instance is not installed yet.
    Download,
    /// Installed and idle.
    Launch,
    /// The game is running.
    Stop,
}

/// The loader accent, matching the instance card's tag colour.
fn loader_accent(tokens: Tokens, loader: ModLoaderKind) -> Color {
    tag_color(tokens, loader)
}

/// The mark that stands for the loader in the summary.
fn loader_icon(loader: ModLoaderKind) -> &'static str {
    match loader {
        ModLoaderKind::Fabric => "fabric",
        ModLoaderKind::Quilt => "quilt",
        ModLoaderKind::Forge => "forge",
        ModLoaderKind::Neoforge => "neoforge",
        ModLoaderKind::Vanilla => "extension-puzzle",
    }
}

fn action_style(tokens: Tokens, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Pressed => tokens.surface_0,
        button::Status::Hovered => tokens.surface_1,
        button::Status::Active | button::Status::Disabled => Color::TRANSPARENT,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: tokens.default_text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: ACTION_RADIUS.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

fn card_style(tokens: Tokens) -> container::Style {
    container::Style {
        text_color: Some(tokens.default_text_color),
        background: Some(Background::Color(with_alpha(tokens.surface_0, CARD_ALPHA))),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: iced::border::Radius {
                top_right: CARD_RADIUS,
                bottom_right: CARD_RADIUS,
                ..iced::border::Radius::default()
            },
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

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::{
        InstallStrip, InstanceSummary, Loader, META_FILLED_ALPHA, META_HEIGHT, PILL_PADDING,
        PILL_SPACING, ROW3_HEIGHT, loader_accent, loader_icon,
    };
    use crate::graphics::widgets::ModLoaderKind;
    use crate::graphics::{Flavor, Tokens};
    use iced::{Length, Theme};

    #[test]
    fn the_loader_picks_the_accent_and_the_glyph() {
        let tokens = Tokens::new(Flavor::Mocha, false);

        assert_eq!(loader_accent(tokens, ModLoaderKind::Quilt), tokens.mauve);
        assert_eq!(loader_accent(tokens, ModLoaderKind::Fabric), tokens.yellow);
        assert_eq!(loader_accent(tokens, ModLoaderKind::Forge), tokens.blue);
        assert_eq!(loader_accent(tokens, ModLoaderKind::Neoforge), tokens.peach);
        assert_eq!(loader_accent(tokens, ModLoaderKind::Vanilla), tokens.green);

        assert_eq!(loader_icon(ModLoaderKind::Fabric), "fabric");
        assert_eq!(loader_icon(ModLoaderKind::Neoforge), "neoforge");
        assert_eq!(loader_icon(ModLoaderKind::Vanilla), "extension-puzzle");
    }

    /// A metadata row sits under the title at the filter dropdown header's scale.
    #[test]
    fn the_metadata_item_is_a_twenty_five_pixel_row() {
        assert_eq!(META_HEIGHT, 25.0);
        assert_eq!(META_FILLED_ALPHA, 0.4);
    }

    #[test]
    fn the_pill_adds_its_padding_to_the_face_row() {
        assert_eq!(PILL_PADDING * 2.0 + 18.0 + PILL_SPACING, 62.0);
        assert_eq!(ROW3_HEIGHT, 36.0);
    }

    #[test]
    fn the_card_is_as_wide_as_what_it_holds() {
        let summary = InstanceSummary::new()
            .name("1.21")
            .has_current(true)
            .minecraft("1.21.4")
            .loader(Loader {
                kind: ModLoaderKind::Fabric,
                version: "0.16.9",
            })
            .last_played("2 hours ago")
            .playtime("12 hr")
            .installed(true)
            .install(InstallStrip::new().text("Preparing download"));

        let element: iced::Element<'_, super::Message, Theme, iced::Renderer> =
            summary.view(Tokens::default());
        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Shrink);
    }
}
