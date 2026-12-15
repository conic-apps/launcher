// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/instance-summary.slint`: the current-instance panel — the
//! title, the metadata row under it, and the launch button with its install
//! strip and action icons.
//!
//! The three components are [`MetaItem`], [`InstallStrip`] and
//! [`InstanceSummary`]. The data the `.slint` file reads from `GameState` and
//! `GameIntro` arrives as properties, because the panel is a view over state the
//! game screen owns; the strings `@tr()` builds are this module's constants, since
//! the iced frontend has no message catalogue yet.
//!
//! What iced cannot express, and what stands in:
//!
//! * The intro. Every block slides in from `-50px` and fades over 330ms
//!   `ease-out-quart`, 30ms apart, and the card itself fades in on
//!   `GameIntro.played`. A `view` can neither translate a block nor fade a
//!   subtree — the second is the gap `MIGRATION.md` records for the screen
//!   transitions — so the blocks are drawn in place at rest opacity. There is
//!   therefore no `played` property: the flip has nothing to drive here.
//! * The launch button. Its `animate background, width` (200ms `ease`) and the
//!   three faces' 120ms cross-fade are drawn instead as the one face the state
//!   names, in the fill that state owns, at the width that face measures. The
//!   `opacity: pressed ? 0.9 : disabled ? 0.6 : 1` reaches the fill and the label
//!   through the style iced hands a button; the glyph's colour is fixed when it
//!   is built, so the glyph alone does not fade.
//! * `PillFace` fills the box it is given and publishes no width of its own, so
//!   the pill builds the face's row here — 18px glyph (16px for the cross), 4px
//!   gap, 15px label, 20px either side — and lets a shrink-wrapped button measure
//!   it, which is the `.slint` `pill-width` exactly.
//! * The action icons' `actions-slide` (220ms `ease-out-quart`) between beside
//!   the button and the row's right edge, and the install strip's 160ms fade.
//!   Both are placed per state: the strip only exists while a task is active, and
//!   the icons sit where that state puts them. The strip's contents are omitted
//!   rather than faded when it is closed, which is what `opacity: 0` looks like at
//!   rest.
//! * The card's own width is `stack.preferred-width` — the widest block, with
//!   `row3-cell` pinned at 360px. A `view` cannot measure a sibling, so the card
//!   fills the width the screen gives it and the row's pinned 360px is the
//!   caller's to reproduce.
//! * `overflow: elide` on the strip's sentence: a line too long is clipped rather
//!   than ended in an ellipsis, as everywhere else in the port.
//! * The card's translucent fill over a rounded right edge: a `Border` carries the
//!   two radii, but `clip: true` clips the children to the bounds rectangle, so a
//!   row reaching a rounded corner clips square.

use std::borrow::Cow;

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::{AppIcon, Progress, TooltipArea};
use crate::iced_frontend::graphics::slint_mix;

use crate::iced_frontend::i18n::tr;

use crate::iced_frontend::graphics::widgets::button;
use iced::widget::text::Wrapping;
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Shadow, alignment};

/// `height: 25px` on a metadata item, the row's scale under the title.
const META_HEIGHT: f32 = 25.0;

/// `border-radius: 6px`.
const META_RADIUS: f32 = 6.0;

/// The row's `padding-left` and `padding-right` when the item is filled or
/// tinted.
const META_PADDING: f32 = 10.0;

/// The row's `spacing`.
const META_SPACING: f32 = 6.0;

/// `AppIcon { size: 14px }`.
const META_ICON: f32 = 14.0;

/// The value's `font-size`.
const META_VALUE_SIZE: f32 = 13.0;

/// `Theme.surface-1.with-alpha(0.4)`: the version items' fill.
const META_FILLED_ALPHA: f32 = 0.4;

/// `Theme.surface-1.slint_mix(tint, 0.7).with-alpha(0.5)`: the loader item's tint over
/// the neutral fill.
const META_TINT_MIX: f32 = 0.7;
const META_TINT_ALPHA: f32 = 0.5;

/// The install strip's `height`.
const STRIP_HEIGHT: f32 = 36.0;

/// The strip's column `spacing`.
const STRIP_SPACING: f32 = 6.0;

/// `Text { height: 14px }`, and its `font-size`.
const STRIP_TEXT_HEIGHT: f32 = 14.0;
const STRIP_TEXT_SIZE: f32 = 12.0;

/// `Theme.default-text-color.transparentize(0.2)`.
const STRIP_TEXT_ALPHA: f32 = 0.8;

/// `stack`'s `padding` and `spacing`.
const STACK_PADDING: f32 = 14.0;
const STACK_SPACING: f32 = 14.0;

/// The card's `border-top-right-radius` and `border-bottom-right-radius`; the two
/// left corners are square, because the card is flush with the window edge.
const CARD_RADIUS: f32 = 16.0;

/// `Theme.surface-0.transparentize(0.6)`.
const CARD_ALPHA: f32 = 0.4;

/// The title's `font-size`.
const TITLE_SIZE: f32 = 30.0;

/// `row2`'s `spacing`, and the two groups' inside it.
const ROW2_SPACING: f32 = 14.0;
const VERSIONS_SPACING: f32 = 6.0;
const PLAYED_SPACING: f32 = 16.0;

/// `row3-cell`'s height, and its fixed `preferred-width`: the action icons keep
/// their place while a long instance name widens the title above, and the card is
/// this wide even when the row is empty.
const ROW3_HEIGHT: f32 = 36.0;
const ROW3_WIDTH: f32 = 360.0;

/// The launch button's own: `icon-size`, the face's `spacing`, its `side-padding`
/// and the label's `font-size` are `display/pill-face.slint`'s.
const PILL_ICON: f32 = 18.0;
const PILL_ICON_SMALL: f32 = 16.0;
const PILL_SPACING: f32 = 4.0;
const PILL_PADDING: f32 = 20.0;
const PILL_LABEL_SIZE: f32 = 15.0;

/// `border-radius: 10000px`: a pill. Both renderers clamp a radius past half the
/// box, so the literal stands.
const PILL_RADIUS: f32 = 10000.0;

/// `launch-button.opacity: pressed ? 0.9 : button-disabled ? 0.6 : 1.0`.
const PILL_PRESSED_FADE: f32 = 0.9;
const PILL_DISABLED_FADE: f32 = 0.6;

/// `actions`' box, its glyphs and their spacing.
const ACTIONS_WIDTH: f32 = 100.0;
const ACTIONS_HEIGHT: f32 = 28.0;
const ACTION_BOX: f32 = 28.0;
const ACTION_GLYPH: f32 = 18.0;
const ACTIONS_SPACING: f32 = 8.0;

/// `border-radius: 100px` on a 28px box: a circle.
const ACTION_RADIUS: f32 = 100.0;

/// `actions`' `opacity: GameState.has-current ? 1.0 : 0.6`.
const ACTIONS_DISABLED_FADE: f32 = 0.6;

/// `AppIcon`'s own default ink: `Theme.default-text-color.transparentize(0.1)`.
const GLYPH_ALPHA: f32 = 0.9;

/// The `10px` between the button and the strip, and between the strip and the
/// icons.
const STRIP_INSET: f32 = 10.0;

/// The `12px` between the button and the icons while no task is active.
const ACTIONS_GAP: f32 = 12.0;

const ICON_FOLDER: &str = "folder-outline";
const ICON_STAR: &str = "star";
const ICON_STAR_OUTLINE: &str = "star-outline";
const ICON_SETTINGS: &str = "settings";
const ICON_MINECRAFT: &str = "minecraft";
const ICON_TIME: &str = "time";
const ICON_PLAY_TIME: &str = "speedometer";

/// `@tr("no instance selected!")`. The iced frontend has no message catalogue
/// yet, so the source string stands in for the translation.
fn no_instance() -> &'static str {
    tr("InstanceSummary", "no instance selected!")
}

/// `@tr("Minecraft version")`.
fn hint_minecraft() -> &'static str {
    tr("InstanceSummary", "Minecraft version")
}
/// `@tr("version")`, which the loader item's hint is built from.
fn hint_version() -> &'static str {
    tr("InstanceSummary", "version")
}
/// `@tr("Last played date")`.
fn hint_last_played() -> &'static str {
    tr("InstanceSummary", "Last played date")
}
/// `@tr("Play time")`.
fn hint_play_time() -> &'static str {
    tr("InstanceSummary", "Play time")
}
/// `@tr("Open instance folder")`.
fn hint_open_folder() -> &'static str {
    tr("InstanceSummary", "Open instance folder")
}
/// `@tr("Instance settings")`.
fn hint_settings() -> &'static str {
    tr("InstanceSummary", "Instance settings")
}
/// `@tr("Add to favorites")` and `@tr("Remove from favorites")`.
fn hint_star() -> &'static str {
    tr("InstanceSummary", "Add to favorites")
}
fn hint_unstar() -> &'static str {
    tr("InstanceSummary", "Remove from favorites")
}

/// This panel's messages. Each is one of the `GameState` calls the `.slint` file
/// makes from its `TouchArea`s.
#[derive(Debug, Clone)]
pub enum Message {
    /// The launch pill. Which of `launch`, `start-download`, `cancel-task` and the
    /// stop confirmation it means follows the state the caller set, the way the
    /// `.slint` file reads it back from `GameState`.
    Press,
    /// `GameState.open-instance-folder`.
    OpenFolder,
    /// `GameState.toggle-starred`.
    ToggleStarred,
    /// `GameState.open-instance-settings`.
    OpenSettings,
}

/// The loader facts the tinted metadata item draws, from `GameState`'s
/// `current-loader*` and `GameLoader`.
#[derive(Debug, Clone, Copy)]
pub struct Loader<'a> {
    /// The lower-case key: it picks the accent and the glyph.
    pub key: &'a str,
    /// The loader's display name, `Fabric` and the like.
    pub name: &'a str,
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

    /// `icon`: the glyph's name in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `value`: what the item holds.
    pub fn value(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value = value.into();
        self
    }

    /// `hint`: the field's name, shown on hover.
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = hint.into();
        self
    }

    /// `filled`: the item carries a fill of its own rather than sitting on the
    /// card.
    pub fn filled(mut self, filled: bool) -> Self {
        self.filled = filled;
        self
    }

    /// `tinted`: the item takes its loader's tag colour, as a tint over the
    /// neutral fill with the ink in that colour.
    pub fn tinted(mut self, tinted: bool) -> Self {
        self.tinted = tinted;
        self
    }

    /// `tint`: the colour a tinted item is drawn in. Unset is `Theme.surface-1`.
    pub fn tint(mut self, tint: Color) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let tint = self.tint.unwrap_or(tokens.surface_1);
        let padded = self.filled || self.tinted;

        let background = if self.tinted {
            with_alpha(
                slint_mix(tokens.surface_1, tint, META_TINT_MIX),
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

    /// `shown`: whether the strip is open at all.
    pub fn shown(mut self, shown: bool) -> Self {
        self.shown = shown;
        self
    }

    /// `queued`: the task is waiting for the exclusive lane.
    pub fn queued(mut self, queued: bool) -> Self {
        self.queued = queued;
        self
    }

    /// `text`: the task's sentence, already built by `GameInstallText`.
    pub fn text(mut self, text: &'a str) -> Self {
        self.text = text;
        self
    }

    /// `GameState.install-loading`, which sweeps the bar instead of filling it.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `GameState.install-value`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// `GameState.install-max`.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let body: Element<'a, Message> = if self.shown {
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

            container(column![label, progress].spacing(STRIP_SPACING))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(alignment::Vertical::Center)
                .into()
        } else {
            space().into()
        };

        // The box is clipped, so a sentence that grows past the strip is cut at
        // its edge instead of reflowing into a second line.
        container(body)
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
    button_label: &'a str,
    install: InstallStrip<'a>,
}

impl<'a> InstanceSummary<'a> {
    /// The `.slint` component's defaults: no instance, no loader, no playtime, an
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
            button_label: "",
            install: InstallStrip::new(),
        }
    }

    /// `GameState.current-name`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// `GameState.has-current`.
    pub fn has_current(mut self, has_current: bool) -> Self {
        self.has_current = has_current;
        self
    }

    /// `GameState.current-minecraft`.
    pub fn minecraft(mut self, minecraft: &'a str) -> Self {
        self.minecraft = minecraft;
        self
    }

    /// `GameState.current-has-loader`, and the three facts it carries.
    pub fn loader(mut self, loader: Loader<'a>) -> Self {
        self.loader = Some(loader);
        self
    }

    /// `GameTime.last-played(...)`.
    pub fn last_played(mut self, last_played: &'a str) -> Self {
        self.last_played = last_played;
        self
    }

    /// `GameTime.play-time(...)`, drawn only when the instance has played.
    pub fn playtime(mut self, playtime: &'a str) -> Self {
        self.playtime = Some(playtime);
        self
    }

    /// `GameState.current-starred`.
    pub fn starred(mut self, starred: bool) -> Self {
        self.starred = starred;
        self
    }

    /// `GameState.current-running`.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// `GameState.current-installed`.
    pub fn installed(mut self, installed: bool) -> Self {
        self.installed = installed;
        self
    }

    /// `GameState.current-task != "idle"`, on the task centre's own view of the
    /// instance.
    pub fn task_active(mut self, task_active: bool) -> Self {
        self.task_active = task_active;
        self
    }

    /// The label of the face the button shows: `@tr("Launch")`, `@tr("Download")`,
    /// `@tr("Cancel")` or `@tr("Stop")`, matching the state above.
    pub fn button_label(mut self, button_label: &'a str) -> Self {
        self.button_label = button_label;
        self
    }

    /// The strip beside the button. Its `shown` follows
    /// [`InstanceSummary::task_active`], as the `.slint` file's does.
    pub fn install(mut self, install: InstallStrip<'a>) -> Self {
        self.install = install;
        self
    }

    /// `button-kind`, from the state the caller set. An install wins over a
    /// running game: it holds the exclusive lane, so the two cannot belong to the
    /// same instance, and the task's own cancel is what the player can act on.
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
            let hint = Cow::Owned(format!("{} {}", loader.name, hint_version()));
            let item = MetaItem::new()
                .tinted(true)
                .tint(loader_accent(tokens, loader.key))
                .icon(loader_icon(loader.key))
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
        let (icon, icon_size) = match kind {
            LaunchKind::Download => ("download", PILL_ICON),
            LaunchKind::Launch => ("play", PILL_ICON),
            LaunchKind::Cancel | LaunchKind::Stop => ("xmark", PILL_ICON_SMALL),
        };

        let fill = self.fill(tokens, kind);
        let label = tokens.text_inverse;
        let enabled = self.has_current;

        let face = row![
            AppIcon::new(tokens, icon)
                .size(icon_size)
                .color(label)
                .view(),
            // The label inherits the style's colour, which is where the pressed and
            // disabled fades reach it.
            text(self.button_label)
                .size(PILL_LABEL_SIZE)
                .font(tokens.body_font())
                .wrapping(Wrapping::None),
        ]
        .spacing(PILL_SPACING)
        .align_y(Alignment::Center);

        button(face)
            .padding(Padding {
                top: 0.0,
                right: PILL_PADDING,
                bottom: 0.0,
                left: PILL_PADDING,
            })
            .height(Length::Fixed(ROW3_HEIGHT))
            .clip(true)
            .style(move |_theme, status| pill_style(fill, label, status))
            .on_press_maybe(enabled.then_some(Message::Press))
            .into()
    }

    /// The three action icons: the folder, the star and the settings.
    fn actions(&self, tokens: Tokens) -> Element<'a, Message> {
        let opacity = if self.has_current {
            1.0
        } else {
            ACTIONS_DISABLED_FADE
        };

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

        row![
            self.action(
                tokens,
                ICON_FOLDER,
                hint_open_folder(),
                Message::OpenFolder,
                opacity
            ),
            self.action(tokens, star, star_hint, Message::ToggleStarred, opacity),
            self.action(
                tokens,
                ICON_SETTINGS,
                hint_settings(),
                Message::OpenSettings,
                opacity
            ),
        ]
        .spacing(ACTIONS_SPACING)
        .width(Length::Fixed(ACTIONS_WIDTH))
        .height(Length::Fixed(ACTIONS_HEIGHT))
        .align_y(Alignment::Center)
        .into()
    }

    /// One action icon: a circular box that fills on hover, named by its tooltip
    /// since the glyph carries no label.
    fn action(
        &self,
        tokens: Tokens,
        icon: &'a str,
        hint: &'a str,
        message: Message,
        opacity: f32,
    ) -> Element<'a, Message> {
        let glyph = AppIcon::new(tokens, icon)
            .size(ACTION_GLYPH)
            .color(with_alpha(tokens.default_text_color, GLYPH_ALPHA * opacity))
            .view();

        let enabled = self.has_current;

        TooltipArea::new(tokens, hint).show_on_press(false).view(
            button(glyph)
                .padding(Padding::ZERO)
                .width(Length::Fixed(ACTION_BOX))
                .height(Length::Fixed(ACTION_BOX))
                .style(move |_theme, status| action_style(tokens, status, opacity))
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

        container(
            column![title, metadata, self.launch_row(tokens, kind)]
                .spacing(STACK_SPACING)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Left),
        )
        // `width: layout.preferred-width`: the card is as wide as what it holds.
        .width(Length::Shrink)
        .padding(STACK_PADDING)
        .clip(true)
        .style(move |_| card_style(tokens))
        .into()
    }
}

impl Default for InstanceSummary<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// `button-kind`: what the launch button does, read off the state the caller set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LaunchKind {
    /// `"cancel"`: a task of this instance is running.
    Cancel,
    /// `"download"`: the instance is not installed yet.
    Download,
    /// `"launch"`: installed and idle.
    Launch,
    /// `"stop"`: the game is running.
    Stop,
}

/// `GameLoader.accent`, keyed by the lower-case loader key Rust already computes:
/// the four loaders the summary tints for, `Theme.green` for vanilla, and
/// `Theme.lavender` for one it does not name. `GameLoader` itself belongs to
/// `app/src/iced/globals/game.rs`, with the rest of `globals/game.slint`.
fn loader_accent(tokens: Tokens, key: &str) -> Color {
    match key {
        "quilt" => tokens.mauve,
        "fabric" => tokens.yellow,
        "neoforge" => tokens.peach,
        "forge" => tokens.blue,
        "vanilla" => tokens.green,
        _ => tokens.lavender,
    }
}

/// `GameLoader.icon`: the mark that stands for the loader in the summary.
fn loader_icon(key: &str) -> &'static str {
    match key {
        "fabric" => "fabric",
        "quilt" => "quilt",
        "forge" => "forge",
        "neoforge" => "neoforge",
        _ => "extension-puzzle",
    }
}

fn pill_style(fill: Color, label: Color, status: button::Status) -> button::Style {
    let fade = match status {
        button::Status::Pressed => PILL_PRESSED_FADE,
        button::Status::Disabled => PILL_DISABLED_FADE,
        button::Status::Active | button::Status::Hovered => 1.0,
    };

    button::Style {
        background: Some(Background::Color(with_alpha(fill, fade))),
        text_color: with_alpha(label, fade),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: PILL_RADIUS.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

fn action_style(tokens: Tokens, status: button::Status, opacity: f32) -> button::Style {
    let background = match status {
        button::Status::Pressed => tokens.surface_0,
        button::Status::Hovered => tokens.surface_1,
        button::Status::Active | button::Status::Disabled => Color::TRANSPARENT,
    };

    button::Style {
        background: Some(Background::Color(with_alpha(
            background,
            background.a * opacity,
        ))),
        text_color: with_alpha(tokens.default_text_color, opacity),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: ACTION_RADIUS.into(),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// The card: `Theme.surface-0.transparentize(0.6)`, square on the left because it
/// is flush with the window edge.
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

/// `.with-alpha(...)`, which sets the alpha rather than scaling it.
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
    use crate::iced_frontend::graphics::{Flavor, Tokens};
    use iced::{Length, Theme};

    /// `GameLoader.accent` tints the four loaders and falls back to the theme's
    /// lavender — not to the vanilla green, which is a case of its own.
    #[test]
    fn the_loader_picks_the_accent_and_the_glyph() {
        let tokens = Tokens::new(Flavor::Mocha, false);

        assert_eq!(loader_accent(tokens, "quilt"), tokens.mauve);
        assert_eq!(loader_accent(tokens, "fabric"), tokens.yellow);
        assert_eq!(loader_accent(tokens, "forge"), tokens.blue);
        assert_eq!(loader_accent(tokens, "neoforge"), tokens.peach);
        assert_eq!(loader_accent(tokens, "vanilla"), tokens.green);
        assert_eq!(loader_accent(tokens, "liteloader"), tokens.lavender);

        assert_eq!(loader_icon("fabric"), "fabric");
        assert_eq!(loader_icon("neoforge"), "neoforge");
        assert_eq!(loader_icon("vanilla"), "extension-puzzle");
    }

    /// A metadata row sits under the title at the filter dropdown header's scale.
    #[test]
    fn the_metadata_item_is_a_twenty_five_pixel_row() {
        assert_eq!(META_HEIGHT, 25.0);
        assert_eq!(META_FILLED_ALPHA, 0.4);
    }

    /// The pill is the face's row plus its padding, which is what a
    /// shrink-wrapped button measures: the glyph, the 4px gap and the label,
    /// with `side-padding` twice.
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
                key: "fabric",
                name: "Fabric",
                version: "0.16.9",
            })
            .last_played("2 hours ago")
            .playtime("12 hr")
            .installed(true)
            .button_label("Launch")
            .install(InstallStrip::new().text("Preparing download"));

        let element: iced::Element<'_, super::Message, Theme, iced::Renderer> =
            summary.view(Tokens::default());
        let size = element.as_widget().size_hint();

        // `width: layout.preferred-width`: content-sized, like the `.slint` root.
        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Shrink);
    }
}
