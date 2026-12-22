// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/music-player.slint`: the background-music card in the window's
//! top-right corner and the playlist popup beneath it.
//!
//! The `.slint` file reads `MusicState` directly and calls into it from every
//! control; the port takes those values as fields of [`MusicPlayerOverlay`] and
//! reports each control as its own [`Message`]. The transport rules the `.slint`
//! keeps inside `begin-drag` / `end-drag` (pause on press, restore on release)
//! are the caller's: it is the side that knows whether the music was playing.
//!
//! # What is the caller's
//!
//! * **Both phase machines.** The overlay's 16ms `starting` frame, its 300ms
//!   spring entrance and 180ms leave, and the playlist's own 200ms fold. iced
//!   expresses neither a per-element opacity nor a subtree scale, so the card
//!   appears at full strength; keep the element mounted for as long as
//!   [`MusicPlayerOverlay::open`] says, and drive the entrance with
//!   [`ease`](crate::graphics::motion) if the shell fades the overlay in.
//! * **The playlist's height clamp.** `playlist-max-height` is
//!   `min(320px, height - 2 * 16px - 125px - 12px)` against the overlay's own
//!   height, which a widget cannot measure. Pass it in with
//!   [`MusicPlayerOverlay::window_height`]; without it the 320px cap stands
//!   alone.
//! * **The seek's pause.** iced's slider has no press callback, only a change
//!   and a release, so [`Message::SeekRatio`] arrives first: pause there and
//!   resume on [`Message::EndDrag`].
//!
//! # Gaps
//!
//! * `PlayerButton.ink` and `PlaylistItem`'s text are hover states of a
//!   `iced::widget::button`, whose content cannot be restyled by the
//!   status the style function sees. The background still reports the hover;
//!   the 120ms ink fade to `text` does not.
//! * `drop-shadow` becomes [`Shadow`], which has no spread and no per-flavor
//!   blur.

use std::time::Duration;

use crate::graphics::motion::cubic_bezier;
use iced::animation::Easing;
use iced::font::Weight;
use iced::widget::Animate;
use iced::widget::button;
use iced::widget::slider::{Handle, HandleShape, Rail, Style as SliderStyle};
use iced::widget::{column, container, mouse_area, opaque, row, space, stack, text};
use iced::{Background, Border, Color, Element, Font, Length, Padding, Shadow, Vector, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, ScrollView};

const CARD_ENTER: Duration = Duration::from_millis(300);
const CARD_LEAVE: Duration = Duration::from_millis(180);
const PANEL_LEAVE: Duration = Duration::from_millis(300);

fn card_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

/// `card-cell`'s width and the playlist viewport's.
const CARD_WIDTH: f32 = 340.0;

/// `card-height: 125px`.
const CARD_HEIGHT: f32 = 125.0;

/// The overlay layout's `padding: 16px` and `spacing: 12px`.
const OVERLAY_PADDING: f32 = 16.0;
const CARD_GAP: f32 = 12.0;

/// `border-radius: 8px` on both cards.
const CARD_RADIUS: f32 = 8.0;

/// `drop-shadow-color: #0000004d; drop-shadow-blur: 24px`.
const CARD_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x4d as f32 / 255.0,
};
const CARD_SHADOW_BLUR: f32 = 24.0;

/// `Theme.overlay-0.transparentize(0.5)`, the 1px border.
const BORDER_ALPHA: f32 = 0.5;

/// `progress-bar`: `height: 4px; border-radius: 4px` and
/// `Theme.surface-2.transparentize(0.2)`.
const TRACK_HEIGHT: f32 = 4.0;
const TRACK_RADIUS: f32 = 4.0;
const TRACK_ALPHA: f32 = 0.8;

/// `Theme.mauve.transparentize(0.45)` while buffering.
const BUFFERING_ALPHA: f32 = 0.55;

/// `PlayerButton`'s `size: 34px`, the play button's 40px override, the 10px
/// radius and the 18px / 24px icons.
const BUTTON_SIZE: f32 = 34.0;
const BUTTON_PRIMARY_SIZE: f32 = 40.0;
const BUTTON_RADIUS: f32 = 10.0;
const BUTTON_ICON: f32 = 18.0;
const BUTTON_PRIMARY_ICON: f32 = 24.0;

/// `Theme.surface-2.transparentize(0.3)` under the pointer and
/// `Theme.overlay-0.transparentize(0.3)` while pressed.
const BUTTON_HOVER_ALPHA: f32 = 0.7;

/// `playlist-max-height: min(320px, …)`.
const PLAYLIST_MAX_HEIGHT: f32 = 320.0;

/// `playlist-row-height: 26px`, `playlist-empty-height: 36px` and the 4px + 8px
/// inset around the items.
const PLAYLIST_ROW_HEIGHT: f32 = 26.0;
const PLAYLIST_EMPTY_HEIGHT: f32 = 36.0;
const PLAYLIST_INSET: f32 = 12.0;

/// The playlist card's `padding: 8px`.
const PLAYLIST_PADDING: f32 = 8.0;

/// The track title's `font-size: 16px` at the literal `font-weight: 600`, and
/// the 11px clock labels.
const TITLE_SIZE: f32 = 16.0;
const TIME_SIZE: f32 = 11.0;

/// `track-info`'s `height: 34px` and `progress-area`'s `height: 19px` with an
/// 8px bottom padding.
const TRACK_INFO_HEIGHT: f32 = 34.0;
const PROGRESS_HEIGHT: f32 = 19.0;
const PROGRESS_PADDING_BOTTOM: f32 = 8.0;

/// `controls`' `height: 40px; spacing: 2px`.
const CONTROLS_HEIGHT: f32 = 40.0;
const CONTROLS_SPACING: f32 = 2.0;

/// `PlaylistItem`'s `height: 26px`, `padding-left/right: 8px` and 12px label.
const PLAYLIST_ITEM_PADDING: f32 = 8.0;
const PLAYLIST_ITEM_SIZE: f32 = 12.0;
const PLAYLIST_ITEM_RADIUS: f32 = 8.0;

/// `@tr("No music")` and `@tr("Nothing here")`.
fn no_music() -> &'static str {
    crate::i18n::music::music_player_overlay::no_music()
}
fn nothing_here() -> &'static str {
    crate::i18n::music::music_player_overlay::nothing_here()
}

/// `@tr()` on the four accessible labels and the two play labels.
fn shuffle() -> &'static str {
    crate::i18n::music::music_player_overlay::shuffle()
}
fn repeat() -> &'static str {
    crate::i18n::music::music_player_overlay::repeat()
}
fn previous() -> &'static str {
    crate::i18n::music::music_player_overlay::previous()
}
fn next() -> &'static str {
    crate::i18n::music::music_player_overlay::next()
}
fn open_folder() -> &'static str {
    crate::i18n::music::music_player_overlay::open_music_folder()
}
fn playlist() -> &'static str {
    crate::i18n::music::music_player_overlay::playlist()
}
fn play() -> &'static str {
    crate::i18n::music::music_player_overlay::play()
}
fn pause() -> &'static str {
    crate::i18n::music::music_player_overlay::pause()
}

/// One player control: `PlayerButton` in the `.slint` file.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerButton {
    icon: &'static str,
    size: f32,
    on: bool,
    primary: bool,
    /// Slint has no tooltip on an icon button, so this is the accessible label.
    label: String,
}

impl PlayerButton {
    /// The `.slint` defaults: a 34px button that is neither `on` nor `primary`.
    pub fn new(icon: &'static str) -> Self {
        Self {
            icon,
            size: BUTTON_SIZE,
            on: false,
            primary: false,
            label: String::new(),
        }
    }

    /// `icon`.
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = icon;
        self
    }

    /// `size`: the button's edge.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `on`: the control's state is active, which inks it with `mauve`.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// `primary`: the play button, drawn larger and inked with `mauve`.
    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }

    /// `label`, the accessible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `label`, the accessible label the `.slint` file carries. iced reports it
    /// only through the widget it builds, so it is read here rather than stored.
    pub fn accessible_label(&self) -> &str {
        &self.label
    }

    /// `clicked`, as the button's press.
    pub fn view<'a, Message: Clone + 'a>(
        self,
        tokens: Tokens,
        on_press: Message,
    ) -> Element<'a, Message> {
        let ink = if self.primary || self.on {
            tokens.mauve
        } else {
            tokens.subtext_0
        };
        let icon_size = if self.primary {
            BUTTON_PRIMARY_ICON
        } else {
            BUTTON_ICON
        };
        let icon = AppIcon::new(tokens, self.icon).size(icon_size).color(ink);

        button(
            container(icon)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .width(Length::Fixed(self.size))
        .height(Length::Fixed(self.size))
        .padding(0)
        .style(move |_, status| button_style(tokens, status))
        .on_press(on_press)
        .into()
    }
}

/// `background: touch.pressed ? … : touch.has-hover ? … : Colors.transparent`,
/// with the 120ms `animate background` folded into the status it settles on.
fn button_style(tokens: Tokens, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Pressed => Some(Background::Color(transparentize(
            tokens.overlay_0,
            BUTTON_HOVER_ALPHA,
        ))),
        button::Status::Hovered => Some(Background::Color(transparentize(
            tokens.surface_2,
            BUTTON_HOVER_ALPHA,
        ))),
        button::Status::Active | button::Status::Disabled => None,
    };

    button::Style {
        background,
        text_color: tokens.text,
        border: Border {
            radius: BUTTON_RADIUS.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// One row of the playlist: `PlaylistItem` in the `.slint` file.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItem {
    name: String,
    playing: bool,
}

impl PlaylistItem {
    /// The `.slint` defaults: an unplayed track.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            playing: false,
        }
    }

    /// `name`.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// `playing`: the row is the current track, which inks it with `blue`.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// `clicked`, as the row's press.
    pub fn view<Message: Clone + 'static>(
        &self,
        tokens: Tokens,
        on_press: Message,
    ) -> Element<'static, Message> {
        let color = if self.playing {
            tokens.blue
        } else {
            tokens.subtext_0
        };
        let label = text(self.name.clone())
            .size(PLAYLIST_ITEM_SIZE)
            .color(color);

        button(
            container(label)
                .width(Length::Fill)
                .padding(Padding::ZERO.horizontal(PLAYLIST_ITEM_PADDING))
                .align_y(alignment::Vertical::Center)
                .height(Length::Fixed(PLAYLIST_ROW_HEIGHT)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PLAYLIST_ROW_HEIGHT))
        .padding(0)
        .style(move |_, status| playlist_item_style(tokens, status))
        .on_press(on_press)
        .into()
    }
}

/// `background: touch.has-hover ? Theme.surface-1.transparentize(0.3) :
/// Colors.transparent`.
fn playlist_item_style(tokens: Tokens, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => {
            Some(Background::Color(transparentize(tokens.surface_1, 0.7)))
        }
        button::Status::Active | button::Status::Disabled => None,
    };

    button::Style {
        background,
        text_color: tokens.text,
        border: Border {
            radius: PLAYLIST_ITEM_RADIUS.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// Slint's `Color.transparentize`.
fn transparentize(color: Color, amount: f32) -> Color {
    Color {
        a: color.a * (1.0 - amount),
        ..color
    }
}

/// The `MusicState` values the panel draws.
#[derive(Debug, Clone, PartialEq)]
pub struct MusicPlayerOverlay {
    open: bool,
    current_name: String,
    current_time_text: String,
    duration_text: String,
    progress: f32,
    buffering: bool,
    playing: bool,
    shuffle: bool,
    repeat: bool,
    playlist_open: bool,
    tracks: Vec<String>,
    current_index: Option<usize>,
    window_height: Option<f32>,
}

impl MusicPlayerOverlay {
    /// The card and its playlist from the music projection and panel state.
    pub fn from_music(
        music: &crate::services::music::Music,
        panel_open: bool,
        playlist_open: bool,
        window_height: f32,
    ) -> MusicPlayerOverlay {
        MusicPlayerOverlay::new()
            .open(panel_open)
            .current_name(music.current_name().to_owned())
            .current_time_text(music.current_time_text.clone())
            .duration_text(music.duration_text.clone())
            .progress(music.progress)
            .buffering(music.buffering)
            .playing(music.playing)
            .shuffle(music.shuffle)
            .repeat(music.repeat)
            .playlist_open(playlist_open)
            .tracks(music.tracks.clone())
            .current_index(music.current_index)
            .window_height(window_height)
    }
}

impl Default for MusicPlayerOverlay {
    fn default() -> Self {
        Self {
            open: false,
            current_name: String::new(),
            current_time_text: String::new(),
            duration_text: String::new(),
            progress: 0.0,
            buffering: false,
            playing: false,
            shuffle: false,
            repeat: false,
            playlist_open: false,
            tracks: Vec::new(),
            current_index: None,
            window_height: None,
        }
    }
}

impl MusicPlayerOverlay {
    /// The `.slint` default: closed, nothing playing.
    pub fn new() -> Self {
        Self::default()
    }

    /// `open: MusicState.panel-open`, and with it whether the overlay is drawn.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `MusicState.current-name`.
    pub fn current_name(mut self, name: impl Into<String>) -> Self {
        self.current_name = name.into();
        self
    }

    /// `MusicState.current-time-text`.
    pub fn current_time_text(mut self, current_time_text: impl Into<String>) -> Self {
        self.current_time_text = current_time_text.into();
        self
    }

    /// `MusicState.duration-text`.
    pub fn duration_text(mut self, duration_text: impl Into<String>) -> Self {
        self.duration_text = duration_text.into();
        self
    }

    /// `MusicState.progress`, `0` at the start and `1` at the end.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// `MusicState.buffering`.
    pub fn buffering(mut self, buffering: bool) -> Self {
        self.buffering = buffering;
        self
    }

    /// `MusicState.is-playing`.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// `MusicState.shuffle`.
    pub fn shuffle(mut self, shuffle: bool) -> Self {
        self.shuffle = shuffle;
        self
    }

    /// `MusicState.repeat`.
    pub fn repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// `MusicState.playlist-open`.
    pub fn playlist_open(mut self, playlist_open: bool) -> Self {
        self.playlist_open = playlist_open;
        self
    }

    /// `MusicState.tracks`, by name.
    pub fn tracks(mut self, tracks: Vec<String>) -> Self {
        self.tracks = tracks;
        self
    }

    /// `MusicState.current-index`: which track is highlighted, if any.
    pub fn current_index(mut self, current_index: Option<usize>) -> Self {
        self.current_index = current_index;
        self
    }

    /// The overlay's own height, which `playlist-max-height` clamps against.
    pub fn window_height(mut self, window_height: f32) -> Self {
        self.window_height = Some(window_height);
        self
    }

    /// The panel is drawn only while `open`: the `.slint` `visible` tracks a
    /// phase machine whose `closed` state is not the same frame the flag drops.
    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let open = self.open;

        let card: Element<'static, Message> = Animate::enter(opaque(self.card(tokens)), open)
            .opacity(0.0, 1.0)
            .scale(0.9, 1.0)
            .enter_duration(CARD_ENTER)
            .enter_easing(Easing::Custom(card_enter_curve))
            .leave_duration(CARD_LEAVE)
            .leave_easing(Easing::EaseOutQuad)
            .into();

        let mut content = column![card]
            .spacing(CARD_GAP)
            .padding(OVERLAY_PADDING)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right);

        if self.playlist_open {
            content = content.push(self.playlist(tokens));
        }

        // A press on the scrim closes the panel; each card is `opaque`, so a
        // press on a card never reaches this layer while the empty space around
        // them falls through to it.
        let scrim = mouse_area(space().width(Length::Fill).height(Length::Fill))
            .on_press(Message::ClosePanel);

        let root: Element<'static, Message> = stack![scrim, content]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'static, Message> = opaque(root);

        Animate::enter(root, open)
            .opacity(1.0, 1.0)
            .enter_duration(CARD_ENTER)
            .leave_duration(PANEL_LEAVE)
            .gate(true)
            .into()
    }

    /// `card`: the 340x125 player card.
    fn card(&self, tokens: Tokens) -> Element<'static, Message> {
        let name = if self.current_name.is_empty() {
            no_music().to_owned()
        } else {
            self.current_name.clone()
        };
        let title_color = if self.buffering {
            tokens.subtext_0
        } else {
            tokens.text
        };
        let title = text(name)
            .size(TITLE_SIZE)
            .font(Font {
                weight: Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(title_color)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center);

        // `alignment: start`: a 34px block with the 16px line at its top.
        let track_info = container(title)
            .width(Length::Fill)
            .height(Length::Fixed(TRACK_INFO_HEIGHT))
            .align_y(alignment::Vertical::Top);

        let fill = if self.buffering {
            transparentize(tokens.mauve, 1.0 - BUFFERING_ALPHA)
        } else {
            tokens.mauve
        };
        let track = transparentize(tokens.surface_2, 1.0 - TRACK_ALPHA);
        let bar =
            iced::widget::slider(0.0..=1.0, self.progress.clamp(0.0, 1.0), Message::SeekRatio)
                .step(0.001f32)
                .on_release(Message::EndDrag)
                .width(Length::Fill)
                .height(TRACK_HEIGHT)
                .style(move |_, _| SliderStyle {
                    rail: Rail {
                        backgrounds: (Background::Color(fill), Background::Color(track)),
                        width: TRACK_HEIGHT,
                        border: Border {
                            radius: TRACK_RADIUS.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                    },
                    handle: Handle {
                        shape: HandleShape::Circle { radius: 0.0 },
                        background: Background::Color(Color::TRANSPARENT),
                        border_width: 0.0,
                        border_color: Color::TRANSPARENT,
                    },
                });

        let clock = |value: &'_ str| {
            text(value.to_owned())
                .size(TIME_SIZE)
                .color(tokens.subtext_0)
        };
        let progress_area = container(
            row![
                clock(self.current_time_text.as_str()),
                bar,
                clock(self.duration_text.as_str()),
            ]
            .spacing(8.0)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fixed(PROGRESS_HEIGHT - PROGRESS_PADDING_BOTTOM)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PROGRESS_HEIGHT))
        .padding(Padding {
            bottom: PROGRESS_PADDING_BOTTOM,
            ..Padding::ZERO
        });

        let play_icon = if self.playing {
            "pause-circle-outline"
        } else {
            "play-circle-outline"
        };
        let play_label = if self.playing { pause() } else { play() };

        let controls = row![
            PlayerButton::new("shuffle")
                .on(self.shuffle)
                .label(shuffle())
                .view(tokens, Message::ToggleShuffle),
            PlayerButton::new("repeat")
                .on(self.repeat)
                .label(repeat())
                .view(tokens, Message::CycleRepeat),
            space().width(Length::Fill),
            PlayerButton::new("play-skip-back")
                .label(previous())
                .view(tokens, Message::Previous),
            PlayerButton::new(play_icon)
                .size(BUTTON_PRIMARY_SIZE)
                .primary(true)
                .label(play_label)
                .view(tokens, Message::TogglePlay),
            PlayerButton::new("play-skip-forward")
                .label(next())
                .view(tokens, Message::Next),
            space().width(Length::Fill),
            PlayerButton::new("folder-outline")
                .label(open_folder())
                .view(tokens, Message::OpenMusicFolder),
            PlayerButton::new("list")
                .on(self.playlist_open)
                .label(playlist())
                .view(tokens, Message::TogglePlaylist),
        ]
        .spacing(CONTROLS_SPACING)
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(CONTROLS_HEIGHT));

        let body = column![track_info, progress_area, controls].padding(OVERLAY_PADDING);

        container(body)
            .width(Length::Fixed(CARD_WIDTH))
            .height(Length::Fixed(CARD_HEIGHT))
            .style(move |_| card_style(tokens))
            .into()
    }

    /// The playlist popup: `playlist-viewport` around `playlist-card`.
    fn playlist(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut list = column![].width(Length::Fill).spacing(0.0);

        if self.tracks.is_empty() {
            list = list.push(
                container(
                    text(nothing_here())
                        .size(PLAYLIST_ITEM_SIZE)
                        .color(tokens.overlay_0),
                )
                .width(Length::Fill)
                .height(Length::Fixed(PLAYLIST_EMPTY_HEIGHT))
                .align_x(alignment::Horizontal::Center)
                .align_y(alignment::Vertical::Center),
            );
        } else {
            for (index, name) in self.tracks.iter().enumerate() {
                list = list.push(self.track_row(tokens, index, name));
            }
        }

        let inner = container(list).width(Length::Fill).padding(Padding {
            top: 4.0,
            bottom: 8.0,
            ..Padding::ZERO
        });

        let card = container(ScrollView::new(tokens, inner).view())
            .width(Length::Fixed(CARD_WIDTH - 2.0 * PLAYLIST_PADDING))
            .padding(PLAYLIST_PADDING)
            .height(Length::Fixed(self.playlist_height() - 2.0))
            .style(move |_| card_style(tokens));

        // The viewport keeps the card's final height while it folds open, so the
        // shadow is not rebuilt every frame; `clip` is the rectangular scissors.
        container(opaque(card))
            .width(Length::Fixed(CARD_WIDTH))
            .height(Length::Fixed(self.playlist_height()))
            .clip(true)
            .into()
    }

    fn track_row(&self, tokens: Tokens, index: usize, name: &str) -> Element<'static, Message> {
        let playing = self.current_index == Some(index);

        container(
            PlaylistItem::new(name)
                .playing(playing)
                .view(tokens, Message::PlayIndex(index)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PLAYLIST_ROW_HEIGHT))
        .into()
    }

    /// `playlist-natural-height`: the items plus their 4px + 8px inset, capped
    /// at the viewport's maximum.
    fn playlist_height(&self) -> f32 {
        let items = if self.tracks.is_empty() {
            PLAYLIST_EMPTY_HEIGHT
        } else {
            PLAYLIST_ROW_HEIGHT * self.tracks.len() as f32
        };
        let natural = 2.0 * PLAYLIST_PADDING + PLAYLIST_INSET + items;
        let maximum = self
            .window_height
            .map_or(PLAYLIST_MAX_HEIGHT, |height| {
                PLAYLIST_MAX_HEIGHT.min(height - 2.0 * OVERLAY_PADDING - CARD_HEIGHT - CARD_GAP)
            })
            .max(0.0);

        natural.min(maximum)
    }
}

/// `background: Theme.base`, a 1px `overlay-0` border at half alpha and the
/// blurred shadow both cards share.
fn card_style(tokens: Tokens) -> container::Style {
    container::Style {
        background: Some(Background::Color(tokens.base)),
        border: Border {
            radius: CARD_RADIUS.into(),
            width: 1.0,
            color: transparentize(tokens.overlay_0, BORDER_ALPHA),
        },
        shadow: Shadow {
            color: CARD_SHADOW,
            offset: Vector::ZERO,
            blur_radius: CARD_SHADOW_BLUR,
        },
        ..container::Style::default()
    }
}

/// `MusicPlayerOverlay`'s controls, one variant per `MusicState` call.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `MusicState.close-panel`, from a press on the scrim.
    ClosePanel,
    /// `MusicState.toggle-shuffle`.
    ToggleShuffle,
    /// `MusicState.cycle-repeat`.
    CycleRepeat,
    /// `MusicState.previous`.
    Previous,
    /// `MusicState.toggle-play`.
    TogglePlay,
    /// `MusicState.next`.
    Next,
    /// `MusicState.open-music-folder`.
    OpenMusicFolder,
    /// `MusicState.toggle-playlist`.
    TogglePlaylist,
    /// `MusicState.play-index`.
    PlayIndex(usize),
    /// `MusicState.seek-ratio`: the position the bar picked, from `0` to `1`.
    SeekRatio(f32),
    /// `end-drag`: the pointer left the bar, so playback can resume.
    EndDrag,
}

/// The music binding message for one overlay press.
pub fn binding_message(message: Message) -> crate::services::music::Message {
    use crate::services::music::Message as Binding;

    match message {
        Message::ClosePanel => Binding::ClosePanel,
        Message::ToggleShuffle => Binding::ToggleShuffle,
        Message::CycleRepeat => Binding::CycleRepeat,
        Message::Previous => Binding::Previous,
        Message::TogglePlay => Binding::TogglePlay,
        Message::Next => Binding::Next,
        Message::OpenMusicFolder => Binding::OpenMusicFolder,
        Message::TogglePlaylist => Binding::TogglePlaylist,
        Message::PlayIndex(index) => Binding::PlayIndex(index),
        Message::SeekRatio(ratio) => Binding::SeekRatio(ratio),
        Message::EndDrag => Binding::EndDrag,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn tokens() -> Tokens {
        Tokens::new(Flavor::Mocha, false)
    }

    #[test]
    fn a_closed_panel_draws_nothing() {
        let panel = MusicPlayerOverlay::new();

        assert!(!panel.open);
        let _: Element<'_, Message> = panel.view(tokens());
    }

    #[test]
    fn every_control_produces_its_own_message() {
        let panel = MusicPlayerOverlay::new()
            .open(true)
            .playing(true)
            .playlist_open(true)
            .tracks(vec!["one".into(), "two".into()])
            .current_index(Some(1));

        let _: Element<'_, Message> = panel.view(tokens());
        assert_eq!(
            panel.playlist_height(),
            2.0 * PLAYLIST_PADDING + PLAYLIST_INSET + 2.0 * PLAYLIST_ROW_HEIGHT
        );
    }

    #[test]
    fn the_empty_playlist_keeps_its_own_height() {
        let panel = MusicPlayerOverlay::new().open(true).playlist_open(true);

        assert_eq!(
            panel.playlist_height(),
            2.0 * PLAYLIST_PADDING + PLAYLIST_INSET + PLAYLIST_EMPTY_HEIGHT
        );
    }

    #[test]
    fn the_window_height_clamps_the_playlist() {
        let panel = MusicPlayerOverlay::new()
            .open(true)
            .playlist_open(true)
            .tracks(vec!["one".into(); 24])
            .window_height(400.0);

        assert_eq!(
            panel.playlist_height(),
            400.0 - 2.0 * OVERLAY_PADDING - CARD_HEIGHT - CARD_GAP
        );
    }
}
