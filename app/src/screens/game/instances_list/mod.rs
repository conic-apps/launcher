// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The grouped instance list the game screen is built around.
//!
//! [`InstancesList`] composes the toolbar pinned over the top right, the empty
//! state and [`InstanceListContent`], a custom list viewport. The viewport places
//! rows at the model's geometry and owns row animations, smooth scroll,
//! collapse/expand locks, selection and the scrollbar.

mod card;
mod content;
mod group;
mod row;
mod viewport;

pub use card::InstanceListCard;
// `InstanceListContent` stays part of the module's view API even though the
// game screen only names `InstancesList`.
#[allow(unused_imports)]
pub use content::InstanceListContent;
pub use content::InstancesList;
pub use group::InstanceGroupRow;
pub use row::InstanceListRow;

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Mutex, OnceLock};

use iced::font::Weight;
use iced::widget::text;
use iced::{Background, Border, Color, Element, Font, Pixels, Point, Size};

use crate::graphics::Tokens;
use crate::graphics::widgets::ModLoaderKind;

use super::instance_list_tool_bar;

const ROW_WIDTH: f32 = 480.0;

const CARD_HEIGHT: f32 = 54.0;
const GROUP_HEIGHT: f32 = 38.0;

const ROW_TOP: f32 = 2.0;

const FRAME_RADIUS: f32 = 8.0;

const CONTENT_RADIUS: f32 = 6.0;

pub const CARD_LEFT: f32 = 16.0;
const GROUP_LEFT: f32 = 20.0;

const FRAME_EDGE: f32 = 1.0;
const FRAME_RIGHT: f32 = 3.0;

const FRAME_ALPHA: f32 = 0.85;
const GROUP_FRAME_ALPHA: f32 = 0.8;

const CONTENT_ALPHA: f32 = 0.4;
const CONTENT_HOVER_ALPHA: f32 = 0.8;

const LABEL_ALPHA: f32 = 0.9;

const NAME_SIZE: f32 = 15.2;

const TEXT_INSET: f32 = 16.0;
const TEXT_INSET_Y: f32 = 8.0;

const DETAILS_HEIGHT: f32 = 14.0;

const DETAILS_SPACING: f32 = 8.0;

const TAG_SIZE: f32 = 10.0;

const TAG_HEIGHT: f32 = 13.0;
const TAG_RADIUS: f32 = 100.0;

const TAG_PADDING: f32 = 6.0;

const TIME_SIZE: f32 = 10.0;

const TIME_LABEL_ALPHA: f32 = 0.509;

const BACKGROUND_INSET: f32 = 100.0 - CARD_LEFT;

const CURRENT_SCALE: f32 = 1.03;

const PRESSED_SCALE: f32 = 0.99;

const CURRENT_SHIFT: f32 = -20.0;

pub const CONTENT_CARD_LEFT: f32 = 200.0;
pub const CONTENT_GROUP_LEFT: f32 = 160.0;

const RAIL_OFFSET: f32 = 160.0;

const INTRO_DX: f32 = 40.0;
const APPEAR_DX: f32 = 24.0;

const INTRO_CARD_DELAY: u64 = 165;
const INTRO_STAGGER: u64 = 30;
const INTRO_ROW_PITCH: f32 = 56.0;
const INTRO_DURATION: u64 = 300;

const GROUP_CHEVRON: f32 = 14.0;
const GROUP_CHEVRON_LEFT: f32 = 4.0;

const GROUP_TITLE_LEFT: f32 = 36.0;
const GROUP_TITLE_HEIGHT: f32 = 14.0;
const GROUP_TITLE_SIZE: f32 = 14.0;

const PLACEHOLDER_ICON: f32 = 64.0;
const PLACEHOLDER_ICON_GAP: f32 = 12.0;
const PLACEHOLDER_TEXT_GAP: f32 = 8.0;
const PLACEHOLDER_WIDTH: f32 = 380.0;

const PLACEHOLDER_TITLE_SIZE: f32 = 16.0;
const PLACEHOLDER_HINT_SIZE: f32 = 14.0;

const ROOT_WIDTH: f32 = 680.0;
const OVERHANG: f32 = super::layout::LIST_OVERHANG;
const TOOLBAR_OVERHANG: f32 = super::layout::TOOLBAR_OVERHANG;

const TOOL_BAR_TOP: f32 = 8.0;

const SCROLLBAR_TOP: f32 = 8.0 + 112.0 + 6.0;

const SCROLLBAR_BOTTOM: f32 = 54.0 + 4.0;

const SCROLLBAR_RIGHT: f32 = 8.0;
const SCROLLBAR_WIDTH: f32 = 6.0;
const THUMB_REST: f32 = 8.0;
const THUMB_HOT: f32 = 10.0;
const THUMB_MIN: f32 = 32.0;
const THUMB_OPACITY_REST: f32 = 0.35;
const THUMB_OPACITY_HOT: f32 = 0.55;

const GROUP_SCROLL_TOP: f32 = SCROLLBAR_TOP;

/// The scroll glide's fraction per 60Hz frame, its wheel multiplier and the
/// reveal delay for rows added after the first layout.
const SCROLL_LERP: f32 = 0.16;
const WHEEL_STEP: f32 = 2.0;
const REVEAL_DELAY: u64 = 50;
const APPEAR_DURATION: u64 = 300;
const FLIP_DURATION: u64 = 400;
const COLLAPSE_DURATION: u64 = 300;
const ROW_FADE_DURATION: u64 = 300;
const SCROLLBAR_INTRO_DELAY: u64 = 50;
const SCROLLBAR_INTRO_DURATION: u64 = 300;
const SCROLLBAR_HOT_DURATION: u64 = 160;
const SCROLLBAR_PRESS_DURATION: u64 = 120;

/// The messages this list reports.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// A keyboard/Alt-wheel selection step.
    MoveSelection(i32),
    GroupClicked(String),
    CardClicked(String),
    /// The context menu opens on that card at the pointer without selecting it.
    CardRightClicked {
        key: String,
        x: f32,
        y: f32,
    },
    FocusCleared,
    /// The toolbar's own.
    ToolBar(instance_list_tool_bar::Message),
}

/// The colour a loader's tag, count badge and frame take.
pub fn accent(tokens: Tokens, loader: ModLoaderKind) -> Color {
    match loader {
        ModLoaderKind::Quilt => tokens.mauve,
        ModLoaderKind::Fabric => tokens.yellow,
        ModLoaderKind::Neoforge => tokens.peach,
        ModLoaderKind::Forge => tokens.blue,
        ModLoaderKind::Vanilla => tokens.green,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RingKey {
    width: u32,
    height: u32,
    outer_radius: u32,
    inner_x: u32,
    inner_y: u32,
    inner_width: u32,
    inner_height: u32,
    inner_radius: u32,
}

fn ring_handle(
    outer_radius: f32,
    inner_pos: Point,
    inner_size: Size,
    inner_radius: f32,
    size: Size,
) -> iced::advanced::svg::Handle {
    static RINGS: OnceLock<Mutex<HashMap<RingKey, iced::advanced::svg::Handle>>> = OnceLock::new();

    let key = RingKey {
        width: size.width.to_bits(),
        height: size.height.to_bits(),
        outer_radius: outer_radius.to_bits(),
        inner_x: inner_pos.x.to_bits(),
        inner_y: inner_pos.y.to_bits(),
        inner_width: inner_size.width.to_bits(),
        inner_height: inner_size.height.to_bits(),
        inner_radius: inner_radius.to_bits(),
    };

    let rings = RINGS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut rings = rings.lock().expect("Lock ring handles");
    if let Some(handle) = rings.get(&key) {
        return handle.clone();
    }
    // Live window resizes sweep across many pixel widths; only two ring sizes
    // (card and group) are active at once, so bound the cache to prevent bloat.
    if rings.len() >= 32 {
        rings.clear();
    }

    let mut path = String::new();
    rounded_rect_path(&mut path, 0.0, 0.0, size.width, size.height, outer_radius);
    rounded_rect_path(
        &mut path,
        inner_pos.x,
        inner_pos.y,
        inner_size.width,
        inner_size.height,
        inner_radius,
    );

    let markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\">\
         <path d=\"{path}\" fill=\"currentColor\" fill-rule=\"evenodd\"/></svg>",
        w = size.width,
        h = size.height,
    );
    let handle = iced::advanced::svg::Handle::from_memory(markup.into_bytes());
    let _ = rings.insert(key, handle.clone());
    handle
}

fn rounded_rect_path(out: &mut String, x: f32, y: f32, w: f32, h: f32, radius: f32) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }

    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    if r <= 0.0 {
        let _ = write!(out, "M {} {} H {} V {} H {} Z ", x, y, x + w, y + h, x);
        return;
    }

    let _ = write!(
        out,
        "M {} {} H {} A {} {} 0 0 1 {} {} V {} A {} {} 0 0 1 {} {} H {} A {} {} 0 0 1 {} {} V {} A {} {} 0 0 1 {} {} Z ",
        x + r,
        y,
        x + w - r,
        r,
        r,
        x + w,
        y + r,
        y + h - r,
        r,
        r,
        x + w - r,
        y + h,
        x + r,
        r,
        r,
        x,
        y + h - r,
        y + r,
        r,
        r,
        x + r,
        y,
    );
}

/// A piece of the last-played line.
fn detail_text<'a>(
    tokens: Tokens,
    label: &'a str,
    weight: Weight,
    label_alpha: f32,
) -> Element<'a, Message> {
    text(label)
        .size(Pixels(TIME_SIZE))
        .font(Font {
            weight,
            ..tokens.body_font()
        })
        .color(alpha(tokens.default_text_color, label_alpha))
        .into()
}

fn mix_color(rest: Color, hover: Color, factor: f32) -> Color {
    Color {
        r: rest.r + (hover.r - rest.r) * factor,
        g: rest.g + (hover.g - rest.g) * factor,
        b: rest.b + (hover.b - rest.b) * factor,
        a: rest.a + (hover.a - rest.a) * factor,
    }
}

fn css_ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0_f32, 1.0_f32);

    for _ in 0..24 {
        let t = (low + high) / 2.0;
        let cx = 3.0 * (1.0 - t).powi(2) * t * 0.58 + t * t * t;

        if cx < x {
            low = t;
        } else {
            high = t;
        }
    }

    let t = (low + high) / 2.0;

    3.0 * (1.0 - t).powi(2) * t + 3.0 * (1.0 - t) * t * t + t * t * t
}

fn filled(color: Color, radius: f32) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..iced::widget::container::Style::default()
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::advanced::widget::Tree;
    use iced::{Element, Length, Theme};

    use crate::graphics::Tokens;
    use crate::graphics::widgets::ModLoaderKind;

    use super::card::CardState;
    use super::group::GroupState;
    use super::viewport::rail_x;
    use super::{
        CARD_HEIGHT, CURRENT_SHIFT, GROUP_HEIGHT, InstanceGroupRow, InstanceListCard,
        InstanceListContent, InstanceListRow, Message, accent,
    };

    #[test]
    fn a_row_takes_the_colour_of_its_loader() {
        let tokens = Tokens::default();

        assert_eq!(accent(tokens, ModLoaderKind::Quilt), tokens.mauve);
        assert_eq!(accent(tokens, ModLoaderKind::Fabric), tokens.yellow);
        assert_eq!(accent(tokens, ModLoaderKind::Neoforge), tokens.peach);
        assert_eq!(accent(tokens, ModLoaderKind::Forge), tokens.blue);
        assert_eq!(accent(tokens, ModLoaderKind::Vanilla), tokens.green);
    }

    #[test]
    fn the_rail_pulls_hardest_at_the_viewports_centre() {
        assert_eq!(rail_x(200.0, 400.0), -160.0);
        // Half a viewport above or below the centre the pull is at its end.
        assert_eq!(rail_x(-200.0, 400.0), 0.0);
        assert_eq!(rail_x(600.0, 400.0), 0.0);
        assert_eq!(rail_x(0.0, 400.0), -120.0);
        // Past the viewport the parabola is clamped rather than turned around.
        assert_eq!(rail_x(-600.0, 400.0), 0.0);
        assert_eq!(rail_x(1000.0, 400.0), 0.0);
    }

    /// A list that has not been given its height yet has nothing to pull against.
    #[test]
    fn a_list_with_no_height_leaves_its_rows_on_the_rail() {
        assert_eq!(rail_x(120.0, 0.0), 0.0);
    }

    #[test]
    fn rows_fill_their_allocated_width() {
        let tokens = Tokens::default();

        let card: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListCard::new("Latest").view(tokens);
        assert_eq!(card.as_widget().size_hint().width, Length::Fill);
        assert_eq!(
            card.as_widget().size_hint().height,
            Length::Fixed(CARD_HEIGHT)
        );

        let group: Element<'_, Message, Theme, iced::Renderer> =
            InstanceGroupRow::new("Favorites").view(tokens);
        assert_eq!(group.as_widget().size_hint().width, Length::Fill);
        assert_eq!(
            group.as_widget().size_hint().height,
            Length::Fixed(GROUP_HEIGHT)
        );
    }

    #[test]
    fn inserting_a_row_keeps_each_child_tree_with_its_key() {
        let tokens = Tokens::default();
        let group = || InstanceListRow::group(0.0, 40.0, InstanceGroupRow::new("Fabric")).key("g");
        let card =
            |name, key| InstanceListRow::card(40.0, 56.0, InstanceListCard::new(name)).key(key);

        let old: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListContent::new().rows(vec![group()]).view(tokens);
        let new: Element<'_, Message, Theme, iced::Renderer> = InstanceListContent::new()
            .rows(vec![group(), card("b", "b"), card("a", "a")])
            .view(tokens);

        let mut tree = Tree::new(&old);
        new.as_widget().diff(&mut tree);

        assert_eq!(tree.children.len(), 3);
        let _: &GroupState = tree.children[0].state.downcast_ref::<GroupState>();
        let _: &CardState = tree.children[1].state.downcast_ref::<CardState>();
        let _: &CardState = tree.children[2].state.downcast_ref::<CardState>();
    }

    #[test]
    fn the_current_card_is_nudged_left() {
        let tokens = Tokens::default();

        let plain: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListCard::new("Latest").view(tokens);
        let current: Element<'_, Message, Theme, iced::Renderer> =
            InstanceListCard::new("Latest").current(true).view(tokens);

        assert_eq!(plain.as_widget().size_hint().width, Length::Fill);
        assert_eq!(current.as_widget().size_hint().width, Length::Fill);

        assert_eq!(CardState::new(false).shift_value, 0.0);
        assert_eq!(CardState::new(true).shift_value, CURRENT_SHIFT);
    }
}
