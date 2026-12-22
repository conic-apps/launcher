// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/save-details-panel.slint`: what a save's `level.dat` says about the
//! world, and the map the world covers.
//!
//! The grid's cards used to expand into the map in place; this overlay is the one
//! place it is drawn now, so a card stays a card. It shares nothing with the
//! project detail panel: a save has no download, no favourites and no gallery, and
//! its map is the reason to open it.
//!
//! The parser's summary is the only source for the page, so it never disagrees
//! with the card the click came from. The words are resolved by the caller, which
//! is what lets a language change reach them — the `.slint` could read `@tr()`
//! directly because it was itself rebuilt on a language change.
//!
//! The pill row wraps with the same text estimate the `.slint` measured; the
//! world's name and the folder pill stay single-line and clip where the slint
//! elided. The map frame and icon box clip to their rounded bounds. The map
//! stays mounted while the overlay's leave animation runs, because the shell
//! closes the live map binding only when the detail settles.

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::graphics::widgets::display::header_bar::HeaderBar;
use crate::overlays::overlay_panel::OverlayPanel;

use iced::alignment::Vertical;
use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, image, row, text};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Shadow};

use super::world_map::WorldMap;

/// `SavePill`'s `height` and its `border-radius: 999px`.
const PILL_HEIGHT: f32 = 22.0;
const PILL_RADIUS: f32 = 999.0;
/// The pill's `x: 8px` and its 4px `spacing`.
const PILL_INSET: f32 = 8.0;
const PILL_GAP: f32 = 4.0;
/// The icon and both text runs are 11px; the icon is 14px.
const PILL_TEXT_SIZE: f32 = 11.0;
const PILL_ICON_SIZE: f32 = 14.0;
/// `default-text-color.transparentize(0.1)`.
const TEXT_ALPHA: f32 = 0.9;
/// `text-inverse.transparentize(0.35)` for the caption half of a filled pill.
const PILL_LABEL_ALPHA: f32 = 0.65;
/// A folder pill's `max-text-width: 180px`.
const FOLDER_MAX_TEXT: f32 = 180.0;

/// The header row: `padding-left/right: 24px`, `padding-top: 8px`,
/// `padding-bottom: 16px`, `spacing: 16px`.
const HEADER_PADDING_X: f32 = 24.0;
const HEADER_PADDING_TOP: f32 = 8.0;
const HEADER_PADDING_BOTTOM: f32 = 16.0;
const HEADER_GAP: f32 = 16.0;
/// The icon box: 88x88 at `border-radius: 12px`.
const ICON_BOX: f32 = 88.0;
const ICON_RADIUS: f32 = 12.0;
/// The name's 24px box and its 600 weight; the three lines are 6px apart.
const NAME_SIZE: f32 = 24.0;
const NAME_BOX: f32 = 24.0;
const LINES_GAP: f32 = 6.0;
/// The last-played row: 16px tall at 12px, the two halves 6px apart.
const LAST_PLAYED_SIZE: f32 = 12.0;
const LAST_PLAYED_BOX: f32 = 16.0;
const LAST_PLAYED_GAP: f32 = 6.0;

/// The map's frame: 24px in from each side, 16px above the bottom, 8px radius and
/// a 1px `surface-1` hairline; the map fills it less its 1px border.
const MAP_INSET: f32 = 24.0;
const MAP_BOTTOM: f32 = 16.0;
const MAP_RADIUS: f32 = 8.0;
const MAP_BORDER: f32 = 1.0;
/// `min-height: 160px`: a window short enough for the header to eat the page
/// loses the map's bottom, not its top.
/// The map's own height, which a caller that renders tiles has to know.
pub const MAP_HEIGHT: f32 = MAP_MIN_HEIGHT;

/// The box the live map is laid out in, given the window it sits in: the panel
/// is 150px narrower, the frame leaves 24px on each side and a 1px border, and
/// the map takes what the header bar and the world header leave above `MAP_BOTTOM`.
pub fn map_size(window_size: iced::Size) -> (f32, f32) {
    let panel_width = (window_size.width - 150.0).max(0.0);
    let panel_height = (window_size.height - crate::window::title_bar::HEIGHT).max(0.0);
    let width = (panel_width - 2.0 * MAP_INSET - 2.0 * MAP_BORDER).max(0.0);
    let height = (panel_height - 52.0 - 112.0 - MAP_BOTTOM - 2.0 * MAP_BORDER).max(0.0);
    (width, height)
}
const MAP_MIN_HEIGHT: f32 = 160.0;
/// The "not supported" column's 24px insets and 6px spacing; its two lines are
/// 16px and 12px.
const UNSUPPORTED_PADDING: f32 = 24.0;
const UNSUPPORTED_GAP: f32 = 6.0;
const UNSUPPORTED_TITLE: f32 = 16.0;
const UNSUPPORTED_BODY: f32 = 12.0;

/// `SaveChip` from `globals/content.slint`: one fact about the world.
#[derive(Debug, Clone, Default)]
pub struct SaveChip {
    /// `kind`: `"game-mode"`, `"cheats"`, `"version"` or `"folder"`.
    pub kind: String,
    /// `key`: for a game mode, the mode itself — `"survival"` and the others — so
    /// the four modes keep the four colours the card gives them.
    pub key: String,
    /// `text`: the value, already worded by the caller.
    pub text: String,
}

/// `SaveDetail` from `globals/content.slint`: everything the panel prints.
#[derive(Debug, Clone, Default)]
pub struct SaveDetail {
    /// `name`: the world's folder name as the parser read it.
    pub name: String,
    /// `has-last-played`: whether the row under the name is drawn.
    pub has_last_played: bool,
    /// `last-played-text`, already formatted.
    pub last_played_text: String,
    /// `chips`.
    pub chips: Vec<SaveChip>,
    /// `folder`: the world's directory, which the folder pill opens.
    pub folder: String,
    /// `instance-id`: empty while there is no world to draw a map for.
    pub instance_id: String,
    /// `has-spawn`: whether the map centres on `spawn.pos`.
    pub has_spawn: bool,
    /// `spawn-x`.
    pub spawn_x: i32,
    /// `spawn-z`.
    pub spawn_z: i32,
    /// `map-supported`: false for a world the renderer cannot read, which is why
    /// the map is not mounted at all — no component, no `open`.
    pub map_supported: bool,
    /// `detail-icon`: the world's own `icon.png`, when it has one. The box is
    /// filled with `surface-0` first because this is empty until it is read.
    pub icon: Option<iced::widget::image::Handle>,
}

/// This panel's messages: the two things it does.
#[derive(Debug, Clone)]
pub enum Message {
    /// `SaveDetailState.close()`.
    Close,
    /// `ContentState.open-path(folder)`: the folder pill was pressed.
    OpenPath(String),
    /// The map's own: the pointer, a drag, the wheel.
    Map(super::world_map::Message),
}

/// One pill.
pub struct SavePill<'a> {
    icon: &'a str,
    label: &'a str,
    text: &'a str,
    tone: &'a str,
    max_text_width: f32,
    clickable: bool,
    on_press: Option<Message>,
    tokens: Tokens,
}

impl<'a> SavePill<'a> {
    /// A pill with the `.slint` defaults: no icon or caption, an unbounded value
    /// and a press that does nothing.
    pub fn new(tokens: Tokens, text: &'a str) -> Self {
        Self {
            icon: "",
            label: "",
            text,
            tone: "",
            max_text_width: 4000.0,
            clickable: false,
            on_press: None,
            tokens,
        }
    }

    /// `icon`.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `label`: the caption half, drawn dimmer than the value.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// `tone`, which picks the fill the way a card's tag does.
    pub fn tone(mut self, tone: &'a str) -> Self {
        self.tone = tone;
        self
    }

    /// `max-text-width`.
    pub fn max_text_width(mut self, max_text_width: f32) -> Self {
        self.max_text_width = max_text_width;
        self
    }

    /// `clickable`: only the folder pill is, and it is also the only one with a
    /// hover state.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// `filled`: the six tones that carry their own colour rather than sitting on
    /// `surface-0`.
    fn filled(&self) -> bool {
        matches!(
            self.tone,
            "game-mode-survival"
                | "game-mode-creative"
                | "game-mode-adventure"
                | "game-mode-spectator"
                | "cheats"
                | "version"
        )
    }

    /// The fill the tone selects, falling back to `surface-0` — or `surface-1`
    /// while a clickable pill is hovered.
    fn fill(&self) -> Color {
        let tokens = self.tokens;

        match self.tone {
            "game-mode-survival" => tokens.green,
            "game-mode-creative" => tokens.mauve,
            "game-mode-adventure" => tokens.peach,
            "game-mode-spectator" => tokens.blue,
            "cheats" => tokens.yellow,
            "version" => tokens.lavender,
            _ => tokens.surface_0,
        }
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let filled = self.filled();
        let ink = if filled {
            tokens.text_inverse
        } else {
            with_alpha(tokens.default_text_color, TEXT_ALPHA)
        };

        let mut inner = row![]
            .spacing(PILL_GAP)
            .align_y(Vertical::Center)
            .width(Length::Shrink);

        if !self.icon.is_empty() {
            inner = inner.push(
                AppIcon::new(tokens, self.icon)
                    .size(PILL_ICON_SIZE)
                    .color(ink)
                    .view(),
            );
        }

        if !self.label.is_empty() {
            let label_color = if filled {
                with_alpha(tokens.text_inverse, PILL_LABEL_ALPHA)
            } else {
                tokens.subtext_1
            };

            inner = inner.push(
                text(self.label)
                    .size(PILL_TEXT_SIZE)
                    .font(tokens.body_font())
                    .line_height(1.0)
                    .color(label_color)
                    .align_y(Vertical::Center),
            );
        }

        inner = inner.push(
            container(
                text(self.text)
                    .size(PILL_TEXT_SIZE)
                    .font(tokens.body_font())
                    .line_height(1.0)
                    .wrapping(Wrapping::None)
                    .color(ink)
                    .align_y(Vertical::Center),
            )
            .max_width(self.max_text_width)
            .clip(self.max_text_width < FOLDER_MAX_TEXT + 1.0)
            .align_y(Vertical::Center),
        );

        let fill = self.fill();
        let clickable = self.clickable;

        match self.on_press.filter(|_| self.clickable) {
            Some(message) => button(inner)
                .padding(Padding {
                    top: 0.0,
                    bottom: 0.0,
                    left: PILL_INSET,
                    right: PILL_INSET,
                })
                .height(Length::Fixed(PILL_HEIGHT))
                .style(move |_theme, status| {
                    let background = if !clickable {
                        fill
                    } else {
                        match status {
                            button::Status::Hovered | button::Status::Pressed => tokens.surface_1,
                            _ => tokens.surface_0,
                        }
                    };
                    button::Style {
                        background: Some(Background::Color(background)),
                        text_color: ink,
                        border: Border {
                            radius: iced::border::Radius::new(PILL_RADIUS),
                            ..Border::default()
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                })
                .on_press(message)
                .into(),
            None => container(inner)
                .height(Length::Fixed(PILL_HEIGHT))
                .padding(Padding {
                    top: 0.0,
                    bottom: 0.0,
                    left: PILL_INSET,
                    right: PILL_INSET,
                })
                .style(move |_| container::Style {
                    background: Some(fill.into()),
                    border: Border {
                        radius: iced::border::Radius::new(PILL_RADIUS),
                        ..Border::default()
                    },
                    ..container::Style::default()
                })
                .into(),
        }
    }
}

/// The save details overlay.
///
/// It borrows its detail rather than owning it: a pill draws the chip's text, so
/// owning it would leave the panel leaking a copy per frame to satisfy a `'static`
/// bound a `view` does not actually have.
pub struct SaveDetailsPanel<'a> {
    tokens: Tokens,
    detail: &'a SaveDetail,
    open: bool,
    window_size: iced::Size,
    /// The live map the world-map binding projected, with the tiles it has drawn.
    /// `None` draws the empty frame, which is what a map with no binding was.
    map: Option<WorldMap>,
}

impl<'a> SaveDetailsPanel<'a> {
    /// The `.slint` defaults: closed, and no window yet.
    pub fn new(tokens: Tokens, detail: &'a SaveDetail) -> Self {
        Self {
            tokens,
            detail,
            open: false,
            window_size: iced::Size::ZERO,
            map: None,
        }
    }

    /// The map's tiles and transform, from the world-map binding.
    pub fn live_map(mut self, map: Option<WorldMap>) -> Self {
        self.map = map;
        self
    }

    /// `SaveDetailState.open`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The window the overlay is measured against; the `.slint` reads its own
    /// width and height instead.
    pub fn window_size(mut self, window_size: iced::Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// `pill-tone`: a game mode keeps its own key, so the four modes stay the four
    /// colours the card gives them.
    fn pill_tone(chip: &SaveChip) -> &str {
        if chip.kind == "game-mode" {
            &chip.key
        } else {
            &chip.kind
        }
    }

    /// `pill-text`: a game mode and cheats resolve their word through
    /// `ContentText.save-tag`, the rest carry their own value.
    fn pill_text(chip: &'a SaveChip) -> &'a str {
        use crate::i18n::content::content_text as text;
        match chip.kind.as_str() {
            "game-mode" => match chip.key.as_str() {
                "game-mode-survival" => text::survival(),
                "game-mode-creative" => text::creative(),
                "game-mode-adventure" => text::adventure(),
                "game-mode-spectator" => text::spectator(),
                _ => "",
            },
            "cheats" => text::cheats(),
            _ => &chip.text,
        }
    }

    /// `pill-label`: the page's own words, and only for the version pill.
    fn pill_label(chip: &SaveChip) -> &'static str {
        if chip.kind == "version" {
            crate::i18n::content::save_details_panel::version()
        } else {
            ""
        }
    }

    /// `pill-icon`: the folder pill is the only one with a glyph.
    fn pill_icon(chip: &SaveChip) -> &'static str {
        if chip.kind == "folder" {
            "folder-outline"
        } else {
            ""
        }
    }

    /// The chips split into rows of at most `per_row`, which is the wrap the
    /// `.slint` gets from `FlexboxLayout` and a `view` does not.
    pub fn pill_rows(&self, per_row: usize) -> Vec<&'a [SaveChip]> {
        if per_row == 0 {
            return Vec::new();
        }

        self.detail.chips.chunks(per_row).collect()
    }

    pub fn view(&self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let detail = self.detail;

        let mut body = column![];

        body = body.push(
            HeaderBar::new(
                tokens,
                crate::i18n::content::save_details_panel::save_info(),
            )
            .icon("save-outline")
            .view(),
        );
        body = body.push(self.header(tokens, detail));

        if !detail.instance_id.is_empty() {
            body = body.push(self.map(tokens, detail));
        }

        let body = body.width(Length::Fill).height(Length::Fill);

        OverlayPanel::new(tokens, body)
            .panel_visible(self.open)
            .panel_background(tokens.base)
            .window_size(self.window_size)
            .on_closed(Message::Close)
            .view()
    }

    /// The picture and, beside it, the three lines read off the world.
    fn header(&self, tokens: Tokens, detail: &'a SaveDetail) -> Element<'a, Message> {
        let picture: Element<'a, Message> = match detail.icon.clone() {
            Some(icon) => image(icon)
                .content_fit(ContentFit::Cover)
                .width(Length::Fixed(ICON_BOX))
                .height(Length::Fixed(ICON_BOX))
                .into(),
            None => Space::new()
                .width(Length::Fixed(ICON_BOX))
                .height(Length::Fixed(ICON_BOX))
                .into(),
        };

        let boxed = container(picture)
            .width(Length::Fixed(ICON_BOX))
            .height(Length::Fixed(ICON_BOX))
            .clip(true)
            .style(move |_| container::Style {
                background: Some(tokens.surface_0.into()),
                border: Border {
                    radius: iced::border::Radius::new(ICON_RADIUS),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        let mut lines = column![
            container(
                text(detail.name.clone())
                    .size(NAME_SIZE)
                    .font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..tokens.body_font()
                    })
                    .line_height(1.0)
                    .color(with_alpha(tokens.default_text_color, TEXT_ALPHA))
                    .width(Length::Fill)
                    .height(Length::Fixed(NAME_BOX))
                    .align_y(Vertical::Center)
                    .wrapping(Wrapping::None),
            )
            .width(Length::Fill)
            .height(Length::Fixed(NAME_BOX))
            .align_y(Vertical::Center),
        ]
        .spacing(LINES_GAP)
        .align_x(Alignment::Start)
        .width(Length::Fill);

        if detail.has_last_played {
            lines = lines.push(
                row![
                    text(crate::i18n::content::save_details_panel::last_played_at())
                        .size(LAST_PLAYED_SIZE)
                        .font(tokens.body_font())
                        .color(tokens.subtext_1)
                        .align_y(Vertical::Center),
                    Space::new().width(Length::Fixed(LAST_PLAYED_GAP)),
                    text(detail.last_played_text.clone())
                        .size(LAST_PLAYED_SIZE)
                        .font(tokens.body_font())
                        .color(with_alpha(tokens.default_text_color, TEXT_ALPHA))
                        .align_y(Vertical::Center),
                ]
                .height(Length::Fixed(LAST_PLAYED_BOX))
                .align_y(Vertical::Center),
            );
        }

        lines = lines.push(self.pills(tokens, detail));

        row![
            boxed,
            Space::new().width(Length::Fixed(HEADER_GAP)),
            container(lines)
                .width(Length::Fill)
                .align_y(Vertical::Center),
        ]
        .padding(Padding {
            top: HEADER_PADDING_TOP,
            bottom: HEADER_PADDING_BOTTOM,
            left: HEADER_PADDING_X,
            right: HEADER_PADDING_X,
        })
        .align_y(Vertical::Center)
        .into()
    }

    /// The pill row: the `.slint` wraps it with a `FlexboxLayout`; the line
    /// breaks are decided here from the same text estimate.
    fn pills(&self, tokens: Tokens, detail: &'a SaveDetail) -> Element<'a, Message> {
        let folder = detail.folder.clone();
        let panel_width = (self.window_size.width - 150.0).max(0.0);
        let available = (panel_width - 2.0 * HEADER_PADDING_X - HEADER_GAP - ICON_BOX).max(0.0);

        let mut pills = Vec::with_capacity(detail.chips.len());
        for chip in &detail.chips {
            let text_value = Self::pill_text(chip);
            let label = Self::pill_label(chip);
            let icon = Self::pill_icon(chip);
            let mut width = 2.0 * PILL_INSET;
            let mut parts = 0;
            if !icon.is_empty() {
                width += PILL_ICON_SIZE;
                parts += 1;
            }
            if !label.is_empty() {
                width += crate::graphics::layout::estimated_text_width(label, PILL_TEXT_SIZE);
                parts += 1;
            }
            let text_width = if chip.kind == "folder" {
                crate::graphics::layout::estimated_text_width(text_value, PILL_TEXT_SIZE)
                    .min(FOLDER_MAX_TEXT)
            } else {
                crate::graphics::layout::estimated_text_width(text_value, PILL_TEXT_SIZE)
            };
            width += text_width;
            parts += 1;
            width += PILL_GAP * (parts as f32 - 1.0).max(0.0);

            let mut pill = SavePill::new(tokens, text_value)
                .icon(icon)
                .label(label)
                .tone(Self::pill_tone(chip))
                .clickable(chip.kind == "folder");

            if chip.kind == "folder" {
                pill = pill
                    .max_text_width(FOLDER_MAX_TEXT)
                    .on_press(Message::OpenPath(folder.clone()));
            }

            pills.push((width, pill.view()));
        }

        crate::graphics::layout::wrap(pills, available, LINES_GAP)
    }

    /// The map, or the two lines that say why there is none.
    fn map(&self, tokens: Tokens, detail: &'a SaveDetail) -> Element<'a, Message> {
        let frame: Element<'a, Message> = if detail.map_supported {
            // The binding's projection when there is one, which carries the tiles
            // it has drawn and the transform it was given; the bare frame otherwise,
            // which is a save whose map has not been asked for.
            let map = self.map.clone().unwrap_or_else(|| {
                let (center_x, center_z) = if detail.has_spawn {
                    (detail.spawn_x, detail.spawn_z)
                } else {
                    // `0, 0` means no `spawn.pos`; Rust falls back to the world's
                    // own spawn.
                    (0, 0)
                };

                WorldMap::new(detail.folder.clone(), detail.instance_id.clone())
                    .center(center_x, center_z)
                    .cursor_coordinates("bottom-center")
            });

            map.view(tokens).map(Message::Map)
        } else {
            column![
                container(
                    text(crate::i18n::content::save_details_panel::map_preview_not_supported())
                        .size(UNSUPPORTED_TITLE)
                        .font(tokens.body_font())
                        .color(with_alpha(tokens.default_text_color, TEXT_ALPHA)),
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
                Space::new().height(Length::Fixed(UNSUPPORTED_GAP)),
                container(
                    text(crate::i18n::content::save_details_panel::this_world_s_format_is_not_supported_by_the_map_preview())
                    .size(UNSUPPORTED_BODY)
                    .font(tokens.body_font())
                    .color(tokens.subtext_0),
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
            ]
            .spacing(UNSUPPORTED_GAP)
            .padding(Padding {
                top: 0.0,
                bottom: 0.0,
                left: UNSUPPORTED_PADDING,
                right: UNSUPPORTED_PADDING,
            })
            .align_x(Alignment::Center)
            .into()
        };

        // Unexplored chunks render nothing, so the frame is what stops a young
        // world from looking like a blank page.
        container(
            container(frame)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(Padding::from(MAP_BORDER))
                .clip(true)
                .style(move |_| container::Style {
                    background: Some(tokens.surface_0.into()),
                    border: Border {
                        color: tokens.surface_1,
                        width: MAP_BORDER,
                        radius: iced::border::Radius::new(MAP_RADIUS),
                    },
                    ..container::Style::default()
                }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: 0.0,
            bottom: MAP_BOTTOM,
            left: MAP_INSET,
            right: MAP_INSET,
        })
        .into()
    }
}

/// `Theme.<color>.with-alpha(α)`.
fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::{SaveChip, SaveDetail, SaveDetailsPanel, SavePill};
    use crate::graphics::Tokens;

    fn chip(kind: &str, key: &str, text: &str) -> SaveChip {
        SaveChip {
            kind: kind.to_owned(),
            key: key.to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_game_mode_keeps_its_own_key_as_the_tone() {
        let survival = chip("game-mode", "survival", "Survival");

        assert_eq!(SaveDetailsPanel::pill_tone(&survival), "survival");
        assert_eq!(
            SaveDetailsPanel::pill_tone(&chip("cheats", "cheats", "On")),
            "cheats"
        );
    }

    #[test]
    fn only_the_version_pill_carries_a_caption() {
        assert_eq!(
            SaveDetailsPanel::pill_label(&chip("version", "version", "1.21.1")),
            "Version"
        );
        assert_eq!(SaveDetailsPanel::pill_label(&chip("cheats", "", "On")), "");
    }

    #[test]
    fn only_the_folder_pill_has_a_glyph() {
        assert_eq!(
            SaveDetailsPanel::pill_icon(&chip("folder", "", "saves")),
            "folder-outline"
        );
        assert_eq!(SaveDetailsPanel::pill_icon(&chip("version", "", "1")), "");
    }

    #[test]
    fn the_six_coloured_tones_fill_and_the_rest_sit_on_surface_zero() {
        let tokens = Tokens::default();

        for tone in [
            "game-mode-survival",
            "game-mode-creative",
            "game-mode-adventure",
            "game-mode-spectator",
            "cheats",
            "version",
        ] {
            assert!(
                SavePill::new(tokens, "x").tone(tone).filled(),
                "{tone} should fill"
            );
        }

        assert!(!SavePill::new(tokens, "x").tone("folder").filled());
        assert!(!SavePill::new(tokens, "x").filled());
    }

    #[test]
    fn the_chips_chunk_into_the_rows_the_caller_wraps() {
        let detail = SaveDetail {
            chips: vec![
                chip("game-mode", "survival", "Survival"),
                chip("cheats", "cheats", "On"),
                chip("version", "version", "1.21.1"),
            ],
            ..SaveDetail::default()
        };
        let panel = SaveDetailsPanel::new(Tokens::default(), &detail);

        assert_eq!(panel.pill_rows(2).len(), 2);
        assert_eq!(panel.pill_rows(2)[1].len(), 1);
        assert!(panel.pill_rows(0).is_empty());
    }
}
