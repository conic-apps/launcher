// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/footer.slint`: the bottom bar — the three content entries on the
//! left, new instance and install pack on the right, over the background music's
//! visualiser.
//!
//! The three components are [`FooterButton`], [`ContentTile`] and
//! [`GameFooterBar`]. What the `.slint` file reads from `GameState`,
//! `AppConfig.show-visualizer` and `MusicState` arrives as properties; the strings
//! `@tr()` builds are this module's constants, since the iced frontend has no
//! message catalogue yet.
//!
//! What iced cannot express, and what stands in:
//!
//! * The bar's own box is `height: 42px` with the tiles and the two buttons drawn
//!   *above* it — a child of a Slint element is not clipped to it. A `view` cannot
//!   paint outside the box it is given, so this block is 56px tall: the 14px the
//!   tiles rise above the bar, over the bar's own 42px at the bottom. The caller
//!   stacks it on the window's bottom edge, where nothing else moves.
//! * The intro. The bar slides up from `56px` over 600ms, the tiles fade in over
//!   300ms from their own `intro-delay`, and the two buttons fade and step in from
//!   `+10px` over 200ms on a shared `item-duration`; all of it hangs off
//!   `GameIntro.played`. A `view` can neither translate a block nor fade a
//!   subtree — the second is the gap `MIGRATION.md` records for the screen
//!   transitions — so the entries are drawn at rest and there is no `played`
//!   property. `intro-delay` therefore has nothing to stagger and is not a prop.
//! * `drop-shadow-*`: iced's [`Shadow`] has one blur radius and one offset, which
//!   is what each of these carries; the two fills that change on hover snap
//!   instead of easing, since a `view` owns no state to ease with.
//! * The `shield`: it exists so presses on the bar's empty space do not reach the
//!   card underneath, and to swallow the wheel so the instance list does not
//!   scroll under the bar. Neither applies here: iced only sends a press to a
//!   widget that claimed it, and the bar is a sibling below the list rather than an
//!   overlay over it, so nothing underneath is reachable through it.
//! * `opacity: 0.3` on the visualiser is carried by the block itself
//!   ([`AudioVisualizer::opacity`](super::audio_visualizer::AudioVisualizer::opacity)),
//!   since iced has no subtree opacity.

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::i18n::tr;

use iced::widget::{Stack, button, column, container, row, space, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Vector, alignment,
};

use super::audio_visualizer::{self, AudioVisualizer};

/// `height: 42px`: what the bar covers, the entry tiles being 56px tall and on
/// the window's bottom edge.
const BAR_HEIGHT: f32 = 42.0;

/// The entry tiles' `height`, and the overhang that makes this block 56px tall.
const TILE_HEIGHT: f32 = 56.0;

/// The tiles' box: `x: 48px`, `width: 348px`, a `108px` tile and a `12px` gap.
const TILES_LEFT: f32 = 48.0;
const TILE_WIDTH: f32 = 108.0;
const TILES_SPACING: f32 = 12.0;

/// `border-radius: 10px`, square at the bottom where the tile meets the edge.
const TILE_RADIUS: f32 = 10.0;

/// `Theme.surface-1.with-alpha(0.92)` and `Theme.surface-2.with-alpha(0.95)`.
const TILE_ALPHA: f32 = 0.92;
const TILE_PRESSED_ALPHA: f32 = 0.95;

/// `Theme.surface-2.with-alpha(0.35)`, the shell that lights the tile on hover.
const TILE_HOVER_ALPHA: f32 = 0.35;

/// `drop-shadow-color: #00000040; drop-shadow-blur: 14px; drop-shadow-offset-y:
/// 3px`.
const TILE_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x40 as f32 / 255.0);
const TILE_SHADOW_BLUR: f32 = 14.0;
const TILE_SHADOW_OFFSET: f32 = 3.0;

/// The tile's `opacity: (disabled ? 0.55 : 1.0) * (played ? 1.0 : 0.0)`.
const TILE_DISABLED_FADE: f32 = 0.55;

/// A tile's glyph, its label's `font-size` and the `spacing` between them.
const TILE_GLYPH: f32 = 16.0;
const TILE_LABEL_SIZE: f32 = 13.0;
const TILE_SPACING: f32 = 8.0;

/// `height: 36px` on a footer button, its `border-radius` and its label size.
const BUTTON_HEIGHT: f32 = 36.0;
const BUTTON_RADIUS: f32 = 8.0;
const BUTTON_LABEL_SIZE: f32 = 14.0;

/// The `12px` on each side of a button's row, which is what makes an icon-only
/// button 46px and a labelled one `54px + label.preferred-width`.
const BUTTON_PADDING: f32 = 12.0;

/// The label's own padding: `54px` for the row plus the label is `icon 22 + 8 +
/// label + 24`, so the 8px gap is what the 54 accounts for.
const BUTTON_GAP: f32 = 8.0;

/// The button's glyph.
const BUTTON_GLYPH: f32 = 22.0;

/// `Theme.default-text-color.transparentize(0.1)`, the button's ink.
const BUTTON_INK_ALPHA: f32 = 0.9;

/// `Theme.surface-2.transparentize(0.2)` while hovered, over `Theme.surface-1`.
const BUTTON_HOVER_ALPHA: f32 = 0.8;

/// `drop-shadow-color: #00000033; drop-shadow-blur: 10px`.
const BUTTON_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x33 as f32 / 255.0);
const BUTTON_SHADOW_BLUR: f32 = 10.0;

/// The two buttons sit this far from the window's right edge, 8px apart.
const BUTTONS_RIGHT: f32 = 52.0;
const BUTTONS_GAP: f32 = 8.0;

/// `background: Theme.surface-0.transparentize(0.2)`.
const BAR_ALPHA: f32 = 0.8;

/// The visualiser's `opacity: 0.3` over the bar.
const VISUALIZER_OPACITY: f32 = 0.3;

const ICON_SAVE: &str = "save";
const ICON_MODS: &str = "extension-puzzle";
const ICON_PACKS: &str = "sparkles";
const ICON_PACKAGE: &str = "package";
const ICON_ADD: &str = "add";

/// `@tr("Saves")`, `@tr("Mods")` and `@tr("Resource packs")`. The iced frontend
/// has no message catalogue yet, so the source strings stand in for the
/// translations.
const LABEL_SAVES: &str = "Saves";
const LABEL_MODS: &str = "Mods";
fn label_packs() -> &'static str {
    tr("GameFooterBar", "Resource packs")
}

/// `@tr("New instance")`.
fn label_new_instance() -> &'static str {
    tr("GameFooterBar", "New instance")
}

/// The content surfaces the tiles open, as `GameState.open-content` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    /// `"saves"`.
    Saves,
    /// `"mods"`.
    Mods,
    /// `"resourcepacks"`.
    ResourcePacks,
}

/// This bar's messages: the three entry tiles, the two buttons, and the bar
/// count the visualiser reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// `GameState.open-content(kind)`.
    OpenContent(ContentKind),
    /// `GameState.new-instance()`.
    NewInstance,
    /// `GameState.open-packs()`.
    OpenPacks,
    /// `MusicState.resized(bar-count)`: the analyser's resolution follows the
    /// visualiser's width.
    VisualizerResized(usize),
}

/// A pill-shaped footer action; the label is hidden for icon-only buttons.
pub struct FooterButton<'a> {
    icon: &'a str,
    show_label: bool,
    label: &'a str,
    on_press: Option<Message>,
}

impl<'a> FooterButton<'a> {
    pub fn new() -> Self {
        Self {
            icon: "",
            show_label: false,
            label: "",
            on_press: None,
        }
    }

    /// `icon`.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `show-label`: whether the button carries its label at all.
    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }

    /// `label-text`.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// The icon padding on each side, plus an 8px gap and the label when it is
    /// labelled: `46px` icon-only, `54px + label` labelled.
    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let ink = with_alpha(tokens.default_text_color, BUTTON_INK_ALPHA);

        let mut content = row![
            AppIcon::new(tokens, self.icon)
                .size(BUTTON_GLYPH)
                .color(ink)
                .view()
        ]
        .spacing(if self.show_label { BUTTON_GAP } else { 0.0 })
        .align_y(Alignment::Center);

        if self.show_label {
            content = content.push(
                text(self.label)
                    .size(BUTTON_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(ink),
            );
        }

        button(content)
            .padding(Padding {
                top: 0.0,
                right: BUTTON_PADDING,
                bottom: 0.0,
                left: BUTTON_PADDING,
            })
            .height(Length::Fixed(BUTTON_HEIGHT))
            .style(move |_theme, status| footer_button_style(tokens, status))
            .on_press_maybe(self.on_press)
            .into()
    }
}

impl Default for FooterButton<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// A footer entry tile: the kind's icon over its label in a neutral card, on the
/// bar's bottom edge. The accent colours the icon only.
pub struct ContentTile<'a> {
    icon: &'a str,
    accent: Option<Color>,
    label: &'a str,
    disabled: bool,
    on_press: Option<Message>,
}

impl<'a> ContentTile<'a> {
    pub fn new() -> Self {
        Self {
            icon: "",
            accent: None,
            label: "",
            disabled: false,
            on_press: None,
        }
    }

    /// `icon`.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `accent`: the glyph's colour. The `.slint` file gives it no default, so an
    /// unset accent draws `Theme.default-text-color`.
    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = Some(accent);
        self
    }

    /// `label-text`.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// `disabled`: the tile still draws, at 55% of its colours, and takes no
    /// press.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// `opacity: disabled ? 0.55 : 1.0`, which iced carries in the colours.
    fn fade(&self) -> f32 {
        if self.disabled {
            TILE_DISABLED_FADE
        } else {
            1.0
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let fade = self.fade();
        let accent = self.accent.unwrap_or(tokens.default_text_color);

        let glyph = AppIcon::new(tokens, self.icon)
            .size(TILE_GLYPH)
            .color(fade_color(accent, fade))
            .view();

        let label = text(self.label)
            .width(Length::Fill)
            .size(TILE_LABEL_SIZE)
            .font(tokens.body_font())
            .color(fade_color(tokens.default_text_color, fade))
            .align_x(alignment::Horizontal::Center);

        let content = column![
            container(glyph)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center),
            label,
        ]
        .spacing(TILE_SPACING)
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Center);

        let press = if self.disabled { None } else { self.on_press };

        button(
            container(content)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(alignment::Vertical::Center),
        )
        .width(Length::Fixed(TILE_WIDTH))
        .height(Length::Fixed(TILE_HEIGHT))
        .padding(Padding::ZERO)
        .clip(true)
        .style(move |_theme, status| tile_style(tokens, status, fade))
        .on_press_maybe(press)
        .into()
    }
}

impl Default for ContentTile<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Bottom bar: the content entries on the left, new instance / install pack on the
/// right, over the background music's visualiser.
pub struct GameFooterBar<'a> {
    has_current: bool,
    has_loader: bool,
    show_visualizer: bool,
    levels: &'a [f32],
    music_live: bool,
}

impl<'a> GameFooterBar<'a> {
    /// The `.slint` component's defaults: no instance, no visualiser and no
    /// spectrum.
    pub fn new() -> Self {
        Self {
            has_current: false,
            has_loader: false,
            show_visualizer: false,
            levels: &[],
            music_live: false,
        }
    }

    /// `GameState.has-current`, which the two content entries follow.
    pub fn has_current(mut self, has_current: bool) -> Self {
        self.has_current = has_current;
        self
    }

    /// `GameState.current-has-loader`, which the mods entry follows as well.
    pub fn has_loader(mut self, has_loader: bool) -> Self {
        self.has_loader = has_loader;
        self
    }

    /// `AppConfig.show-visualizer`.
    pub fn show_visualizer(mut self, show_visualizer: bool) -> Self {
        self.show_visualizer = show_visualizer;
        self
    }

    /// `MusicState.levels`, one bar height per bar.
    pub fn levels(mut self, levels: &'a [f32]) -> Self {
        self.levels = levels;
        self
    }

    /// `MusicState.live`.
    pub fn music_live(mut self, music_live: bool) -> Self {
        self.music_live = music_live;
        self
    }

    /// The bar's own fill, with the tiles' 14px of overhang above it left clear.
    fn bar(&self, tokens: Tokens) -> Element<'a, Message> {
        let visualizer: Element<'a, Message> = if self.show_visualizer {
            AudioVisualizer::new()
                .fill(true)
                .transparent(true)
                .opacity(VISUALIZER_OPACITY)
                .live(self.music_live)
                .levels(self.levels)
                .view(tokens)
                .map(|message| {
                    let audio_visualizer::Message::Resized(count) = message;

                    Message::VisualizerResized(count)
                })
        } else {
            space().into()
        };

        // Declared first: the visualiser is the layer under every sibling, inside
        // the bar's own box rather than over the tiles.
        Stack::new()
            .width(Length::Fill)
            .height(Length::Fixed(BAR_HEIGHT))
            .push(
                container(space())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(move |_| filled(with_alpha(tokens.surface_0, BAR_ALPHA))),
            )
            .push(visualizer)
            .into()
    }

    /// The three content entries, sitting on the window's bottom edge.
    fn tiles(&self, tokens: Tokens) -> Element<'a, Message> {
        let saves = ContentTile::new()
            .icon(ICON_SAVE)
            .accent(tokens.green)
            .label(LABEL_SAVES)
            .disabled(!self.has_current)
            .on_press(Message::OpenContent(ContentKind::Saves));

        // A version without a loader has no mods to list.
        let mods = ContentTile::new()
            .icon(ICON_MODS)
            .accent(tokens.blue)
            .label(LABEL_MODS)
            .disabled(!self.has_current || !self.has_loader)
            .on_press(Message::OpenContent(ContentKind::Mods));

        let packs = ContentTile::new()
            .icon(ICON_PACKS)
            .accent(tokens.mauve)
            .label(label_packs())
            .disabled(!self.has_current)
            .on_press(Message::OpenContent(ContentKind::ResourcePacks));

        container(
            row![saves.view(tokens), mods.view(tokens), packs.view(tokens)].spacing(TILES_SPACING),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: TILES_LEFT,
        })
        .align_y(alignment::Vertical::Top)
        .into()
    }

    /// The install pack and new instance buttons, on the bar's right edge 14px
    /// above it.
    fn buttons(&self, tokens: Tokens) -> Element<'a, Message> {
        let new_instance = FooterButton::new()
            .icon(ICON_ADD)
            .show_label(true)
            .label(label_new_instance())
            .on_press(Message::NewInstance);

        let packs = FooterButton::new()
            .icon(ICON_PACKAGE)
            .on_press(Message::OpenPacks);

        container(
            row![
                space().width(Length::Fill),
                new_instance.view(tokens),
                space().width(BUTTONS_GAP),
                packs.view(tokens),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 0.0,
            right: BUTTONS_RIGHT,
            bottom: 0.0,
            left: 0.0,
        })
        .align_y(alignment::Vertical::Top)
        .into()
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        // The bar's 42px sit on the window's bottom edge; the tiles rise 14px
        // above it, which is why this block is 56px tall.
        Stack::new()
            .width(Length::Fill)
            .height(Length::Fixed(TILE_HEIGHT))
            .push(
                column![space().height(Length::Fill), self.bar(tokens)]
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .push(self.tiles(tokens))
            .push(self.buttons(tokens))
            .into()
    }
}

impl Default for GameFooterBar<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn footer_button_style(tokens: Tokens, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Pressed => tokens.surface_2,
        button::Status::Hovered => with_alpha(tokens.surface_2, BUTTON_HOVER_ALPHA),
        button::Status::Active | button::Status::Disabled => tokens.surface_1,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: with_alpha(tokens.default_text_color, BUTTON_INK_ALPHA),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: BUTTON_RADIUS.into(),
        },
        shadow: Shadow {
            color: BUTTON_SHADOW,
            offset: Vector::ZERO,
            blur_radius: BUTTON_SHADOW_BLUR,
        },
        snap: true,
    }
}

/// The tile's two fills, with the hover shell composited over the base one: the
/// `.slint` file draws `surface-2` at 35% on top of the card rather than
/// replacing it, and a quad carries one fill.
fn tile_style(tokens: Tokens, status: button::Status, fade: f32) -> button::Style {
    let base = match status {
        button::Status::Pressed => with_alpha(tokens.surface_2, TILE_PRESSED_ALPHA),
        _ => with_alpha(tokens.surface_1, TILE_ALPHA),
    };

    let background = if matches!(status, button::Status::Pressed | button::Status::Hovered) {
        over(with_alpha(tokens.surface_2, TILE_HOVER_ALPHA), base)
    } else {
        base
    };

    button::Style {
        background: Some(Background::Color(fade_color(background, fade))),
        text_color: fade_color(tokens.default_text_color, fade),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: iced::border::Radius {
                top_left: TILE_RADIUS,
                top_right: TILE_RADIUS,
                ..iced::border::Radius::default()
            },
        },
        shadow: Shadow {
            color: fade_color(TILE_SHADOW, fade),
            offset: Vector::new(0.0, TILE_SHADOW_OFFSET),
            blur_radius: TILE_SHADOW_BLUR,
        },
        snap: true,
    }
}

/// `top` painted over `bottom`, which is what nesting two fills does.
fn over(top: Color, bottom: Color) -> Color {
    let alpha = top.a + bottom.a * (1.0 - top.a);

    if alpha <= 0.0 {
        return Color::TRANSPARENT;
    }

    let channel = |over: f32, under: f32| (over * top.a + under * bottom.a * (1.0 - top.a)) / alpha;

    Color {
        r: channel(top.r, bottom.r),
        g: channel(top.g, bottom.g),
        b: channel(top.b, bottom.b),
        a: alpha,
    }
}

fn filled(background: Color) -> container::Style {
    container::Style {
        text_color: None,
        background: Some(Background::Color(background)),
        border: Border::default(),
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
    use super::{BAR_HEIGHT, GameFooterBar, TILE_HEIGHT, over};
    use crate::iced_frontend::graphics::Tokens;
    use iced::{Color, Length, Theme};

    /// The block is the tiles' 56px, with the bar's 42px at the bottom of it.
    #[test]
    fn the_bar_leaves_the_tiles_their_overhang() {
        assert_eq!(TILE_HEIGHT - BAR_HEIGHT, 14.0);
    }

    /// `surface-2 at 35%` over `surface-1 at 92%`: the hover shell composites to
    /// an almost opaque fill rather than replacing the card's.
    #[test]
    fn the_hover_shell_is_composited_over_the_card() {
        let card = Color::from_rgba(0.2, 0.2, 0.2, 0.92);
        let shell = Color::from_rgba(0.4, 0.4, 0.4, 0.35);

        let mixed = over(shell, card);

        assert!((mixed.a - (0.35 + 0.92 * 0.65)).abs() < 1e-6);
        assert!(mixed.r > card.r, "the shell lightens the card");
        assert!(mixed.r < shell.r);
    }

    /// `over` on nothing is nothing, so a transparent tile stays transparent.
    #[test]
    fn a_transparent_bottom_paints_nothing() {
        assert_eq!(over(Color::TRANSPARENT, Color::TRANSPARENT).a, 0.0);
    }

    #[test]
    fn the_bar_is_a_full_width_fifty_six_pixel_block() {
        let bar = GameFooterBar::new().has_current(true).has_loader(true);
        let element: iced::Element<'_, super::Message, Theme, iced::Renderer> =
            bar.view(Tokens::default());
        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fixed(TILE_HEIGHT));
    }
}
