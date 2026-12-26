// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A save's detail overlay: world metadata and its live map.
//!
//! iced cannot measure the pill row's wrapped text, so the line breaks are computed from the text estimate.

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::graphics::widgets::display::header_bar::HeaderBar;
use crate::overlays::overlay_panel::OverlayPanel;

use iced::alignment::Vertical;
use iced::widget::text::Wrapping;
use iced::widget::{Space, button, column, container, image, row, text};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Shadow};

use super::world_map::{CursorPosition, WorldMap};
use crate::overlays::content::model::GameMode;

const PILL_HEIGHT: f32 = 22.0;
const PILL_RADIUS: f32 = 999.0;
const PILL_INSET: f32 = 8.0;
const PILL_GAP: f32 = 4.0;
const PILL_TEXT_SIZE: f32 = 11.0;
const PILL_ICON_SIZE: f32 = 14.0;
const TEXT_ALPHA: f32 = 0.9;
const PILL_LABEL_ALPHA: f32 = 0.65;
const FOLDER_MAX_TEXT: f32 = 180.0;

const HEADER_PADDING_X: f32 = 24.0;
const HEADER_PADDING_TOP: f32 = 8.0;
const HEADER_PADDING_BOTTOM: f32 = 16.0;
const HEADER_GAP: f32 = 16.0;
const ICON_BOX: f32 = 88.0;
const ICON_RADIUS: f32 = 12.0;
const NAME_SIZE: f32 = 24.0;
const NAME_BOX: f32 = 24.0;
const LINES_GAP: f32 = 6.0;
const LAST_PLAYED_SIZE: f32 = 12.0;
const LAST_PLAYED_BOX: f32 = 16.0;
const LAST_PLAYED_GAP: f32 = 6.0;

const MAP_INSET: f32 = 24.0;
const MAP_BOTTOM: f32 = 16.0;
const MAP_RADIUS: f32 = 8.0;
const MAP_BORDER: f32 = 1.0;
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
const UNSUPPORTED_PADDING: f32 = 24.0;
const UNSUPPORTED_GAP: f32 = 6.0;
const UNSUPPORTED_TITLE: f32 = 16.0;
const UNSUPPORTED_BODY: f32 = 12.0;

/// What a save chip describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveChipKind {
    GameMode(GameMode),
    Cheats,
    Version,
    Folder,
}

/// One fact about the world.
#[derive(Debug, Clone)]
pub struct SaveChip {
    pub(crate) kind: SaveChipKind,
    /// The value, already worded by the caller.
    pub text: String,
}

/// The fill a save pill draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PillTone {
    #[default]
    Neutral,
    GameMode(GameMode),
    Cheats,
    Version,
}

/// Everything the panel prints.
#[derive(Debug, Clone, Default)]
pub struct SaveDetail {
    pub name: String,
    pub has_last_played: bool,
    pub last_played_text: String,
    pub chips: Vec<SaveChip>,
    pub folder: String,
    pub instance_id: String,
    pub has_spawn: bool,
    pub spawn_x: i32,
    pub spawn_z: i32,
    pub map_supported: bool,
    pub icon: Option<iced::widget::image::Handle>,
}

/// This panel's messages: the two things it does.
#[derive(Debug, Clone)]
pub enum Message {
    Close,
    OpenPath(String),
    /// The map's own: the pointer, a drag, the wheel.
    Map(super::world_map::Message),
}

/// One pill.
pub struct SavePill<'a> {
    icon: &'a str,
    label: &'a str,
    text: &'a str,
    tone: PillTone,
    max_text_width: f32,
    clickable: bool,
    on_press: Option<Message>,
    tokens: Tokens,
}

impl<'a> SavePill<'a> {
    /// A pill with no icon or caption, an unbounded value and a press that does
    /// nothing.
    pub fn new(tokens: Tokens, text: &'a str) -> Self {
        Self {
            icon: "",
            label: "",
            text,
            tone: PillTone::Neutral,
            max_text_width: 4000.0,
            clickable: false,
            on_press: None,
            tokens,
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    pub(crate) fn tone(mut self, tone: PillTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn max_text_width(mut self, max_text_width: f32) -> Self {
        self.max_text_width = max_text_width;
        self
    }

    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    fn filled(&self) -> bool {
        !matches!(self.tone, PillTone::Neutral)
    }

    fn fill(&self) -> Color {
        let tokens = self.tokens;

        match self.tone {
            PillTone::GameMode(GameMode::Survival) => tokens.green,
            PillTone::GameMode(GameMode::Creative) => tokens.mauve,
            PillTone::GameMode(GameMode::Adventure) => tokens.peach,
            PillTone::GameMode(GameMode::Spectator) => tokens.blue,
            PillTone::Cheats => tokens.yellow,
            PillTone::Version => tokens.lavender,
            PillTone::Neutral => tokens.surface_0,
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
    /// The defaults: closed, and no window yet.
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

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The window the overlay is measured against.
    pub fn window_size(mut self, window_size: iced::Size) -> Self {
        self.window_size = window_size;
        self
    }

    fn pill_tone(chip: &SaveChip) -> PillTone {
        match chip.kind {
            SaveChipKind::GameMode(mode) => PillTone::GameMode(mode),
            SaveChipKind::Cheats => PillTone::Cheats,
            SaveChipKind::Version => PillTone::Version,
            SaveChipKind::Folder => PillTone::Neutral,
        }
    }

    fn pill_text(chip: &'a SaveChip) -> &'a str {
        use crate::localization::content::content_text as text;
        match chip.kind {
            SaveChipKind::GameMode(GameMode::Survival) => text::survival(),
            SaveChipKind::GameMode(GameMode::Creative) => text::creative(),
            SaveChipKind::GameMode(GameMode::Adventure) => text::adventure(),
            SaveChipKind::GameMode(GameMode::Spectator) => text::spectator(),
            SaveChipKind::Cheats => text::cheats(),
            SaveChipKind::Version | SaveChipKind::Folder => &chip.text,
        }
    }

    fn pill_label(chip: &SaveChip) -> &'static str {
        if matches!(chip.kind, SaveChipKind::Version) {
            crate::localization::content::save_details_panel::version()
        } else {
            ""
        }
    }

    fn pill_icon(chip: &SaveChip) -> &'static str {
        if matches!(chip.kind, SaveChipKind::Folder) {
            "folder-outline"
        } else {
            ""
        }
    }

    /// The chips split into rows of at most `per_row`, a wrap a `view` does not
    /// do.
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
                crate::localization::content::save_details_panel::save_info(),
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
                    text(crate::localization::content::save_details_panel::last_played_at())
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

    /// The pill row: the line breaks are decided here from the same text
    /// estimate.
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
            let text_width = if matches!(chip.kind, SaveChipKind::Folder) {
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
                .clickable(matches!(chip.kind, SaveChipKind::Folder));

            if matches!(chip.kind, SaveChipKind::Folder) {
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
                    // A zero spawn position is unset; fall back to the world's
                    // own spawn.
                    (0, 0)
                };

                WorldMap::new(detail.folder.clone(), detail.instance_id.clone())
                    .center(center_x, center_z)
                    .cursor_coordinates(CursorPosition::BottomCenter)
            });

            map.view(tokens).map(Message::Map)
        } else {
            column![
                container(
                    text(crate::localization::content::save_details_panel::map_preview_not_supported())
                        .size(UNSUPPORTED_TITLE)
                        .font(tokens.body_font())
                        .color(with_alpha(tokens.default_text_color, TEXT_ALPHA)),
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
                Space::new().height(Length::Fixed(UNSUPPORTED_GAP)),
                container(
                    text(crate::localization::content::save_details_panel::this_world_s_format_is_not_supported_by_the_map_preview())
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

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::{PillTone, SaveChip, SaveChipKind, SaveDetail, SaveDetailsPanel, SavePill};
    use crate::graphics::Tokens;
    use crate::overlays::content::model::GameMode;

    fn chip(kind: SaveChipKind, text: &str) -> SaveChip {
        SaveChip {
            kind,
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_game_mode_keeps_its_own_key_as_the_tone() {
        let survival = chip(SaveChipKind::GameMode(GameMode::Survival), "Survival");

        assert_eq!(
            SaveDetailsPanel::pill_tone(&survival),
            PillTone::GameMode(GameMode::Survival)
        );
        assert_eq!(
            SaveDetailsPanel::pill_tone(&chip(SaveChipKind::Cheats, "On")),
            PillTone::Cheats
        );
    }

    #[test]
    fn only_the_version_pill_carries_a_caption() {
        assert_eq!(
            SaveDetailsPanel::pill_label(&chip(SaveChipKind::Version, "1.21.1")),
            "Version"
        );
        assert_eq!(
            SaveDetailsPanel::pill_label(&chip(SaveChipKind::Cheats, "On")),
            ""
        );
    }

    #[test]
    fn only_the_folder_pill_has_a_glyph() {
        assert_eq!(
            SaveDetailsPanel::pill_icon(&chip(SaveChipKind::Folder, "saves")),
            "folder-outline"
        );
        assert_eq!(
            SaveDetailsPanel::pill_icon(&chip(SaveChipKind::Version, "1")),
            ""
        );
    }

    #[test]
    fn the_six_coloured_tones_fill_and_the_rest_sit_on_surface_zero() {
        let tokens = Tokens::default();

        for tone in [
            PillTone::GameMode(GameMode::Survival),
            PillTone::GameMode(GameMode::Creative),
            PillTone::GameMode(GameMode::Adventure),
            PillTone::GameMode(GameMode::Spectator),
            PillTone::Cheats,
            PillTone::Version,
        ] {
            assert!(
                SavePill::new(tokens, "x").tone(tone).filled(),
                "{tone:?} should fill"
            );
        }

        assert!(!SavePill::new(tokens, "x").tone(PillTone::Neutral).filled());
        assert!(!SavePill::new(tokens, "x").filled());
    }

    #[test]
    fn the_chips_chunk_into_the_rows_the_caller_wraps() {
        let detail = SaveDetail {
            chips: vec![
                chip(SaveChipKind::GameMode(GameMode::Survival), "Survival"),
                chip(SaveChipKind::Cheats, "On"),
                chip(SaveChipKind::Version, "1.21.1"),
            ],
            ..SaveDetail::default()
        };
        let panel = SaveDetailsPanel::new(Tokens::default(), &detail);

        assert_eq!(panel.pill_rows(2).len(), 2);
        assert_eq!(panel.pill_rows(2)[1].len(), 1);
        assert!(panel.pill_rows(0).is_empty());
    }
}
