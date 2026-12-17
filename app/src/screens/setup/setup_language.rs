// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup/setup-language.slint`: the wizard's first step, which has no
//! intro of its own — a title, three paragraphs, and the tiles of every
//! catalogue the launcher ships.
//!
//! The tiles are laid out the way the `.slint` computes them: as many 100px
//! tracks as the card's width holds, stretched to fill it, eight pixels apart,
//! with the first row sixteen pixels down. That is a measure-then-lay-out
//! decision, which iced spells `responsive` and the
//! `.slint` spells in its own properties; both end up running the same
//! arithmetic on the width the card gives the step.
//!
//! A tile eases its fill over a duration it picks from the state it is moving
//! *to* — 200ms into a selected or pressed fill, no time at all into a hover,
//! 100ms back out — so the four durations go to
//! `PointerFill` one at a time. Selecting a
//! tile is [`Message::Selected`]: the `.slint` writes `AppConfig.language` and
//! saves, which is the screen's to do, not this view's.

use std::time::Duration;

use iced::widget::{column, responsive, row, text};
use iced::{Color, Element, Length, Padding};

use crate::graphics::Tokens;

use super::pointer_fill::{Durations, PointerFill, centred};
use super::wizard_text::{WizardMessage, WizardTitle};

/// The tile's `height` and `border-radius`.
const TILE_HEIGHT: f32 = 42.0;
const TILE_RADIUS: f32 = 8.0;
/// The tile's label: `font-size: 12px`, above the default button label size
/// since these are read rather than recognised.
const TILE_FONT_SIZE: f32 = 12.0;
/// `default-text-color.transparentize(0.1)`.
const TILE_LABEL_ALPHA: f32 = 0.9;

/// The grid's `16px` top margin, its `8px` gaps, and the `100px` track the
/// `.slint` fits as many of as it can.
const GRID_TOP: f32 = 16.0;
const GRID_GAP: f32 = 8.0;
const MIN_TRACK_WIDTH: f32 = 100.0;

/// The three fades a pointer starts, and the one a selection starts.
const DURATION_TO_SELECTED: Duration = Duration::from_millis(200);
const DURATION_TO_HOVERED: Duration = Duration::ZERO;
const DURATION_FROM_HOVERED: Duration = Duration::from_millis(100);

/// The catalogues, in the same order as the General settings dropdown.
const CODES: [&str; 12] = [
    "en_us", "zh_cn", "zh_tw", "ja_jp", "ko_kr", "de_de", "fr_fr", "es_es", "pt_br", "ru_ru",
    "tr_tr", "pl_pl",
];

/// The name a language is listed under. The trailing semicolon on the Brazilian
/// catalogue is the `.slint`'s, kept so the two frontends read the same.
fn language_label(code: &str) -> &'static str {
    match code {
        "en_us" => "English",
        "zh_cn" => "简体中文",
        "zh_tw" => "繁體中文",
        "ja_jp" => "日本語",
        "ko_kr" => "한국어",
        "de_de" => "Deutsch",
        "fr_fr" => "Français",
        "es_es" => "Español",
        "pt_br" => "Português (Brasil);",
        "ru_ru" => "Русский",
        "tr_tr" => "Türkçe",
        "pl_pl" => "Polski",
        _ => "",
    }
}

/// This step's messages: a tile was chosen.
#[derive(Debug, Clone)]
pub enum Message {
    Selected(String),
}

/// One language tile.
pub struct LanguageButton<'a> {
    code: &'a str,
    label: &'a str,
    track_width: f32,
    selected: bool,
}

impl<'a> LanguageButton<'a> {
    pub fn new(code: &'a str, label: &'a str) -> Self {
        Self {
            code,
            label,
            track_width: 0.0,
            selected: false,
        }
    }

    /// `code`: the catalogue this tile picks.
    pub fn code(mut self, code: &'a str) -> Self {
        self.code = code;
        self
    }

    /// `label`.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// `track-width`: the column width the grid worked out for this tile.
    pub fn track_width(mut self, track_width: f32) -> Self {
        self.track_width = track_width;
        self
    }

    /// `selected`: the catalogue in effect.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        // Selection first, then press, then hover, so a selected tile never
        // shows a pointer state.
        let fill = PointerFill::new(centred(
            text(self.label)
                .size(TILE_FONT_SIZE)
                .font(tokens.body_font())
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center)
                .color(if self.selected {
                    tokens.mauve
                } else {
                    fade(tokens.default_text_color, TILE_LABEL_ALPHA)
                }),
        ))
        .rest(if self.selected {
            tokens.surface_1
        } else {
            Color::TRANSPARENT
        })
        .hover(if self.selected {
            tokens.surface_1
        } else {
            tokens.surface_0
        })
        .press(tokens.surface_1)
        .border(iced::Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: TILE_RADIUS.into(),
        })
        .size(Length::Fixed(self.track_width), TILE_HEIGHT)
        .durations(Durations {
            hover_in: DURATION_TO_HOVERED,
            hover_out: DURATION_FROM_HOVERED,
            press: DURATION_TO_SELECTED,
            paint: DURATION_TO_SELECTED,
        })
        // `clicked` writes `root.code` into `AppConfig.language`.
        .on_press(Message::Selected(self.code.to_owned()));

        fill.into()
    }
}

/// The wizard's welcome step.
pub struct SetupLanguage<'a> {
    language: &'a str,
}

impl<'a> SetupLanguage<'a> {
    pub fn new(language: &'a str) -> Self {
        Self { language }
    }

    /// `AppConfig.language`: the catalogue in effect, which one tile shows as
    /// selected.
    #[allow(dead_code)] // `new` already takes it; the setter is for a live change
    pub fn language(mut self, language: &'a str) -> Self {
        self.language = language;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let language = self.language;

        let grid: Element<'_, Message> = responsive(move |size| {
            let columns = columns(size.width);
            let track_width = track_width(size.width, columns);
            let rows = CODES.len().div_ceil(columns);

            let mut grid = column(Vec::with_capacity(rows))
                .spacing(GRID_GAP)
                .padding(Padding {
                    top: GRID_TOP,
                    ..Padding::ZERO
                })
                .width(Length::Fill);

            for row_index in 0..rows {
                let mut tiles = row(Vec::with_capacity(columns))
                    .spacing(GRID_GAP)
                    .width(Length::Fill);

                let first = row_index * columns;
                let last = (first + columns).min(CODES.len());

                for &code in &CODES[first..last] {
                    tiles = tiles.push(
                        LanguageButton::new(code, language_label(code))
                            .track_width(track_width)
                            .selected(language == code)
                            .view(tokens),
                    );
                }

                grid = grid.push(tiles);
            }

            grid.into()
        })
        .height(Length::Shrink)
        .into();

        column![
            WizardTitle::new(crate::i18n::setup::setup_language::welcome()).view(tokens),
            WizardMessage::new(crate::i18n::setup::setup_language::welcome_to_the_first_run_setup_wizard()).view(tokens),
            WizardMessage::new(
                crate::i18n::setup::setup_language::conic_launcher_is_highly_customizable_but_the_complex_settings_might_be_overwhelming()
            )
            .view(tokens),
            WizardMessage::new(
                crate::i18n::setup::setup_language::this_wizard_will_quickly_walk_you_through_some_important_settings_so_you_can_start_playing_right_away()
            )
            .view(tokens),
            grid,
        ]
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Left)
        .into()
    }
}

/// `columns: max(1, floor((self.width + 8px) / 108px))`.
fn columns(width: f32) -> usize {
    const CELL: f32 = MIN_TRACK_WIDTH + GRID_GAP;

    ((width + GRID_GAP) / CELL).floor().max(1.0) as usize
}

/// `track-width: (self.width - (self.columns - 1) * 8px) / self.columns`.
fn track_width(width: f32, columns: usize) -> f32 {
    (width - (columns as f32 - 1.0) * GRID_GAP) / columns as f32
}

/// `default-text-color.transparentize(0.1)`.
fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
