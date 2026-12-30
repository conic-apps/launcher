// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! View projections, grid/filter layout geometry, and card builders for the
//! content browser.

use content::mods::{ModLoader, ResolvedMod};
use content::resourcepack::Resourcepack;
use content::saves::LevelSummary;
use iced::widget::image::Handle;
use serde_json::Value;

use super::icons::{cached_icon, resolve_icon, unknown_icon};
use crate::overlays::content::card::{CardTag, ContentCard};
use crate::overlays::content::filter_panel::FilterAccent;
use crate::overlays::content::model::{
    ActionKind, CardTagKind, GameMode, LoaderKind, PendingCard, PendingImage, PendingTag,
    RelativeTimeKind, RemoteKind,
};

pub(crate) const VERSIONS_PER_PAGE: usize = 6;
pub(crate) const VERSION_GAP: f32 = 6.0;

const GRID_MIN_CARD: f32 = 290.0;
const GRID_GAP: f32 = 12.0;
const GRID_PAD_X: f32 = 32.0;
const GRID_PAD_TOP: f32 = 16.0;
const GRID_PAD_BOTTOM: f32 = 32.0;
const CARD_SHIFT: f32 = 4.0;

pub(crate) const TITLE_BAR_HEIGHT: f32 = 52.0;

const CARD_HEIGHT: f32 = 75.0;
const CARD_HEIGHT_NO_SUBTITLE: f32 = 60.0;
const CARD_HEIGHT_SAVES: f32 = 64.0;

pub(crate) const FILTER_CHIP_HEIGHT: f32 = 20.0;
const FILTER_CHIP_GAP: f32 = 6.0;
pub(crate) const FILTER_CAROUSEL_HEIGHT: f32 = 26.0;
pub(crate) const FILTER_ROW_INSET: f32 = 8.0;
const CHIP_PADDING_X: f32 = 8.0;

/// The four grids, each laid out and drawn apart from the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Grid {
    Saves,
    LocalMods,
    LocalResourcePacks,
    Remote,
}

impl Grid {
    pub(crate) const LOCAL: [Grid; 3] = [Grid::Saves, Grid::LocalMods, Grid::LocalResourcePacks];

    /// The card height this grid lays out at.
    pub(crate) fn card_height(self) -> f32 {
        match self {
            Grid::Saves => CARD_HEIGHT_SAVES,
            Grid::LocalResourcePacks => CARD_HEIGHT_NO_SUBTITLE,
            Grid::LocalMods | Grid::Remote => CARD_HEIGHT,
        }
    }

    pub(crate) const fn local(self) -> bool {
        !matches!(self, Grid::Remote)
    }
}

/// The open panel, as one value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Panel {
    Saves,
    Mods,
    ResourcePacks,
    Packs,
}

impl Panel {
    #[cfg(test)]
    pub(crate) fn from_key(key: &str) -> Option<Self> {
        match key {
            "saves" => Some(Self::Saves),
            "mods" => Some(Self::Mods),
            "resourcepacks" => Some(Self::ResourcePacks),
            "packs" => Some(Self::Packs),
            _ => None,
        }
    }

    #[cfg(test)]
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Saves => "saves",
            Self::Mods => "mods",
            Self::ResourcePacks => "resourcepacks",
            Self::Packs => "packs",
        }
    }

    pub(crate) fn remote_kind(self) -> RemoteKind {
        match self {
            Self::Saves | Self::Mods => RemoteKind::Mods,
            Self::ResourcePacks => RemoteKind::ResourcePacks,
            Self::Packs => RemoteKind::Packs,
        }
    }

    pub(crate) fn from_remote(kind: RemoteKind) -> Self {
        match kind {
            RemoteKind::Mods => Self::Mods,
            RemoteKind::ResourcePacks => Self::ResourcePacks,
            RemoteKind::Packs => Self::Packs,
        }
    }

    /// The local grid this panel draws, if it is a local one.
    pub(crate) fn grid(self) -> Option<Grid> {
        match self {
            Self::Saves => Some(Grid::Saves),
            Self::Mods => Some(Grid::LocalMods),
            Self::ResourcePacks => Some(Grid::LocalResourcePacks),
            Self::Packs => None,
        }
    }
}

/// One grid's cards and the height its scroller needs.
#[derive(Default, Clone)]
pub(crate) struct GridView {
    pub(crate) cards: Vec<ContentCard>,
    pub(crate) height: f32,
}

/// One filter chip, its label already resolved: a language change rebuilds the
/// list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChipView {
    /// The option itself, or a CurseForge category's numeric id as a string.
    pub(crate) value: String,
    pub(crate) label: String,
    pub(crate) selected: bool,
    pub(crate) accent: FilterAccent,
}

/// One row of the filter form.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FilterRowView {
    pub(crate) label: &'static str,
    pub(crate) chips: Vec<ChipView>,
    pub(crate) paginated: bool,
    pub(crate) height: f32,
}

/// The search header, as the filter panel draws it.
#[derive(Debug, Clone, Default)]
pub(crate) struct SearchView {
    pub(crate) query: String,
    /// The placeholder for the open list's kind.
    pub(crate) placeholder: String,
    pub(crate) rows: Vec<FilterRowView>,
    pub(crate) version_chips: Vec<ChipView>,
    /// The row index that draws the carousel; `None` when this list has no
    /// release list, which is `version-row: -1`.
    pub(crate) version_row: Option<usize>,
    pub(crate) version_page: usize,
    pub(crate) version_page_count: usize,
    pub(crate) version_offset: f32,
    pub(crate) loading: bool,
    pub(crate) failed: bool,
}

/// Local-only mod metadata displayed in the detail overlay when a jar has no
/// Modrinth or CurseForge identity.
#[derive(Clone)]
pub(crate) struct LocalModDetail {
    pub(crate) path: std::path::PathBuf,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) version: String,
    pub(crate) icon: Option<Handle>,
    pub(crate) icon_loading: bool,
    pub(crate) disabled: bool,
}

impl LocalModDetail {
    pub(crate) fn file_name(&self) -> String {
        self.path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

/// Lays the cards out and returns the grid's height. `CardGrid` groups the cards
/// by `y` and draws each group as a row, so the placement is still computed here
/// and the iced grid only reads it.
pub(crate) fn layout(cards: &mut [ContentCard], grid_width: f32, card_height: f32) -> f32 {
    let content = (grid_width - 2.0 * GRID_PAD_X).max(0.0);
    let columns = (((content + GRID_GAP) / (GRID_MIN_CARD + GRID_GAP)).max(1.0)) as usize;
    let card_width = ((content - (columns as f32 - 1.0) * GRID_GAP) / columns as f32).max(0.0);
    for (index, card) in cards.iter_mut().enumerate() {
        let column = (index % columns) as f32;
        let row = (index / columns) as f32;
        card.x = CARD_SHIFT + column * (card_width + GRID_GAP);
        card.y = row * (card_height + GRID_GAP);
        card.width = card_width;
        card.height = card_height;
        card.in_view = true;
    }
    let rows = cards.len().div_ceil(columns).max(1) as f32;
    GRID_PAD_TOP + rows * card_height + (rows - 1.0) * GRID_GAP + GRID_PAD_BOTTOM
}

/// The wrapping itself: the chips run left to right and a chip that does not fit
/// opens a new line. Returns the row's height, 20px per line with the gap between
/// them.
pub(crate) fn filter_row_height_of(available: f32, widths: impl Iterator<Item = f32>) -> f32 {
    let mut lines = 1.0f32;
    let mut x = 0.0f32;
    for width in widths {
        if x > 0.0 && x + FILTER_CHIP_GAP + width > available {
            lines += 1.0;
            x = width;
        } else {
            x += if x > 0.0 { FILTER_CHIP_GAP } else { 0.0 } + width;
        }
    }
    lines * FILTER_CHIP_HEIGHT + (lines - 1.0) * FILTER_CHIP_GAP
}

pub(crate) fn loader_accent(loader: LoaderKind) -> FilterAccent {
    match loader {
        LoaderKind::Fabric => FilterAccent::Fabric,
        LoaderKind::Forge => FilterAccent::Forge,
        LoaderKind::Neoforge => FilterAccent::Neoforge,
        LoaderKind::Quilt => FilterAccent::Quilt,
        LoaderKind::LiteLoader => FilterAccent::Lavender,
    }
}

/// A chip's width, estimated from its label: iced shapes text during layout and
/// publishes no width back, so `estimated_text_width` stands in for the shaping.
pub(crate) fn estimate_chip_width(label: &str) -> f32 {
    crate::graphics::layout::estimated_text_width(label, 12.0) + 2.0 * CHIP_PADDING_X
}

/// Turns a pending card into the one the grid draws: its icon from the buffer,
/// from an earlier decode of the same url, or the bundled fallback; its tags
/// resolved against the catalogue.
pub(crate) fn finish_card(favorited: bool, card: PendingCard) -> ContentCard {
    let tags: Vec<CardTag> = card.tags.into_iter().map(finish_tag).collect();
    // Three sources, in order: the buffer this pass decoded, an earlier list's
    // decode of the same url, and — only once nothing is coming — the bundled
    // fallback. A card still waiting keeps an empty box instead, because the
    // fallback texture under the spinner would be a card claiming to have an icon
    // it does not have yet.
    let decoded = card.icon.is_some();
    let icon_url = card
        .icon_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty());
    let icon = card
        .icon
        .and_then(resolve_icon)
        .or_else(|| icon_url.and_then(cached_icon));
    let icon_loading = !decoded && icon_url.is_some() && icon.is_none();
    let icon = if icon_loading {
        None
    } else {
        icon.or_else(unknown_icon)
    };

    ContentCard {
        in_view: true,
        id: card.id,
        link: card.link,
        title: card.title,
        subtitle: card.subtitle,
        has_subtitle: card.has_subtitle,
        description: card.description,
        tags,
        icon,
        icon_loading,
        action_kind: card.action_kind,
        favorited,
        mod_disabled: card.mod_disabled,
        ..ContentCard::default()
    }
}

/// One tag as the card draws it. The words are resolved here because a `view`
/// cannot resolve strings per frame.
pub(crate) fn finish_tag(tag: PendingTag) -> CardTag {
    let (time_kind, hours, month, day, year) =
        tag.time.unwrap_or((RelativeTimeKind::Never, 0, 0, 0, 0));
    let (label, text) = match tag.kind {
        CardTagKind::LastPlayed => (
            crate::localization::content::content_text::last_played().to_string(),
            last_played(time_kind, hours, month, day, year),
        ),
        CardTagKind::GameMode(_) | CardTagKind::CommandEnabled => {
            (String::new(), save_tag(tag.kind).to_string())
        }
        _ => (tag.label, tag.text),
    };

    CardTag {
        text,
        label,
        kind: tag.kind,
        time_kind,
        time_hours: hours,
        time_month: month,
        time_day: day,
        time_year: year,
    }
}

fn save_tag(kind: CardTagKind) -> &'static str {
    match kind {
        CardTagKind::GameMode(GameMode::Survival) => {
            crate::localization::content::content_text::survival()
        }
        CardTagKind::GameMode(GameMode::Creative) => {
            crate::localization::content::content_text::creative()
        }
        CardTagKind::GameMode(GameMode::Adventure) => {
            crate::localization::content::content_text::adventure()
        }
        CardTagKind::GameMode(GameMode::Spectator) => {
            crate::localization::content::content_text::spectator()
        }
        CardTagKind::CommandEnabled => crate::localization::content::content_text::cheats(),
        _ => "",
    }
}

fn last_played(kind: RelativeTimeKind, hours: i32, month: i32, day: i32, year: i32) -> String {
    match kind {
        RelativeTimeKind::JustNow => {
            crate::localization::content::content_time::just_now().to_string()
        }
        RelativeTimeKind::HoursAgo if hours == 1 => {
            crate::localization::content::content_time::n_1_hour_ago().to_string()
        }
        RelativeTimeKind::HoursAgo => crate::localization::fill(
            crate::localization::content::content_time::hours_ago(),
            &[&hours],
        ),
        RelativeTimeKind::Yesterday => {
            crate::localization::content::content_time::yesterday().to_string()
        }
        RelativeTimeKind::MonthDay => crate::localization::fill(
            crate::localization::content::content_time::month_day(),
            &[&month, &day],
        ),
        RelativeTimeKind::YearMonthDay => crate::localization::fill(
            crate::localization::content::content_time::month_day_year(),
            &[&month, &day, &year],
        ),
        RelativeTimeKind::Never => {
            crate::localization::content::content_time::never_played().to_string()
        }
    }
}

/// A save's last-played time as the details page prints it, in the local zone.
pub(crate) fn last_played_text(timestamp: u64) -> Option<String> {
    let millis = i64::try_from(timestamp).ok()?;
    let instant = chrono::DateTime::from_timestamp_millis(millis)?;
    Some(
        instant
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M")
            .to_string(),
    )
}

/// A save's last-played stamp in the parts the last-played formatter needs.
/// The launch script stores the timestamp in milliseconds.
fn relative_time(timestamp: Option<u64>) -> (RelativeTimeKind, i32, i32, i32, i32) {
    match crate::support::formatting::relative_time(timestamp) {
        crate::support::formatting::RelativeTime::JustNow => {
            (RelativeTimeKind::JustNow, 0, 0, 0, 0)
        }
        crate::support::formatting::RelativeTime::HoursAgo(hours) => {
            (RelativeTimeKind::HoursAgo, hours, 0, 0, 0)
        }
        crate::support::formatting::RelativeTime::Yesterday => {
            (RelativeTimeKind::Yesterday, 0, 0, 0, 0)
        }
        crate::support::formatting::RelativeTime::MonthDay { month, day } => {
            (RelativeTimeKind::MonthDay, 0, month, day, 0)
        }
        crate::support::formatting::RelativeTime::YearMonthDay { month, day, year } => {
            (RelativeTimeKind::YearMonthDay, 0, month, day, year)
        }
        crate::support::formatting::RelativeTime::Never => (RelativeTimeKind::Never, 0, 0, 0, 0),
    }
}

/// A save's card. Its icon is read by the projection rather than by the parse,
/// which needs the world's name and game mode but not its picture.
pub(crate) fn save_card(
    folder: &str,
    level: &LevelSummary,
    icon: Option<PendingImage>,
) -> PendingCard {
    let name = level.name.clone().unwrap_or_else(|| folder.to_string());
    let mut tags: Vec<PendingTag> = Vec::new();
    // The four names are words the user reads, so they are resolved in the card
    // rather than composed here: a string pushed from Rust would not follow a
    // language change.
    if let Some(mode) = GameMode::from_game_type(level.game_type) {
        tags.push(translated_tag(CardTagKind::GameMode(mode)));
    }
    if level.allow_commands {
        tags.push(translated_tag(CardTagKind::CommandEnabled));
    }
    if level.last_played.is_some() {
        let (kind, hours, month, day, year) = relative_time(level.last_played);
        tags.push(PendingTag {
            text: String::new(),
            label: String::new(),
            kind: CardTagKind::LastPlayed,
            time: Some((kind, hours, month, day, year)),
        });
    }

    PendingCard {
        id: folder.to_string(),
        title: name,
        subtitle: folder.to_string(),
        has_subtitle: true,
        tags,
        icon,
        action_kind: ActionKind::File,
        ..PendingCard::default()
    }
}

fn translated_tag(kind: CardTagKind) -> PendingTag {
    PendingTag {
        text: String::new(),
        label: String::new(),
        kind,
        time: None,
    }
}

pub(crate) fn plain_tag(text: &str, kind: CardTagKind) -> PendingTag {
    PendingTag {
        text: text.to_string(),
        label: String::new(),
        kind,
        time: None,
    }
}

pub(crate) fn local_mod_card(mod_info: &ResolvedMod) -> PendingCard {
    let mut tags: Vec<PendingTag> = Vec::new();
    if let Some(loader) = loader_kind(mod_info.loader) {
        tags.push(plain_tag(loader.name(), CardTagKind::Loader(loader)));
    }
    if let Some(version) = &mod_info.version {
        tags.push(plain_tag(version, CardTagKind::Version));
    }
    PendingCard {
        id: mod_info.path.to_string_lossy().to_string(),
        title: mod_info.name.clone(),
        subtitle: crate::localization::fill(
            crate::localization::content::content_text::by(),
            &[&mod_info
                .authors
                .iter()
                .map(|author| author.name.as_str())
                .collect::<Vec<_>>()
                .join(",")],
        ),
        has_subtitle: true,
        description: mod_info.description.clone().unwrap_or_default(),
        tags,
        // A local icon is a base64 data URL and an online one a plain URL; both
        // load the same way, and neither is fetched here — the cards go up and the
        // icons follow, so the list appears while they are still arriving.
        icon: None,
        icon_url: mod_info.icon.clone(),
        action_kind: ActionKind::File,
        mod_disabled: mod_info.disabled,
        ..PendingCard::default()
    }
}

pub(crate) fn resourcepack_card(pack: &Resourcepack) -> PendingCard {
    let min = pack
        .metadata
        .pointer("/pack/min_format/0")
        .and_then(Value::as_i64);
    let max = pack
        .metadata
        .pointer("/pack/max_format/0")
        .and_then(Value::as_i64);
    let range = match (min, max) {
        (Some(min), Some(max)) if min == max => format!("{min}"),
        (Some(min), None) => format!("{min}+"),
        (Some(min), Some(max)) => format!("{min}-{max}"),
        (None, _) => String::new(),
    };
    let mut tags: Vec<PendingTag> = Vec::new();
    if !range.is_empty() {
        tags.push(plain_tag(&range, CardTagKind::Version));
    }
    PendingCard {
        id: pack.path.to_string_lossy().to_string(),
        title: pack.name.clone(),
        description: pack
            .metadata
            .pointer("/pack/description")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        tags,
        // Deferred, like a local mod's: the cards go up with a spinner and the
        // data URLs decode after them.
        icon_url: pack.icon.clone(),
        action_kind: ActionKind::File,
        ..PendingCard::default()
    }
}

fn loader_kind(loader: ModLoader) -> Option<LoaderKind> {
    match loader {
        ModLoader::Fabric => Some(LoaderKind::Fabric),
        ModLoader::Forge => Some(LoaderKind::Forge),
        ModLoader::Quilt => Some(LoaderKind::Quilt),
        ModLoader::NeoForge => Some(LoaderKind::Neoforge),
        ModLoader::LiteLoader => Some(LoaderKind::LiteLoader),
        ModLoader::Unknown => None,
    }
}

/// The loader names, never translated.
pub(crate) fn loader_name(key: &str) -> &str {
    match LoaderKind::from_key(key) {
        Some(loader) => loader.name(),
        None => key,
    }
}

pub(crate) fn search_placeholder(kind: RemoteKind) -> &'static str {
    match kind {
        RemoteKind::Mods => crate::localization::content::content_text::search_mods(),
        RemoteKind::ResourcePacks => {
            crate::localization::content::content_text::search_resource_packs()
        }
        RemoteKind::Packs => crate::localization::content::content_text::search_modpacks(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_wider_panel_lays_the_same_cards_out_in_fewer_rows() {
        let mut cards = vec![ContentCard::default(); 5];

        // 1280 - 64 = 1216 of content, so four columns and two rows.
        let height = layout(&mut cards, 1280.0, CARD_HEIGHT);

        assert_eq!(cards[0].width, 295.0);
        assert_eq!(cards[4].x, CARD_SHIFT);
        assert_eq!(cards[4].y, CARD_HEIGHT + GRID_GAP);
        assert_eq!(
            height,
            GRID_PAD_TOP + 2.0 * CARD_HEIGHT + GRID_GAP + GRID_PAD_BOTTOM
        );
    }

    #[test]
    fn a_narrow_panel_still_places_one_card_per_row() {
        let mut cards = vec![ContentCard::default(); 2];

        layout(&mut cards, 200.0, CARD_HEIGHT_SAVES);

        assert_eq!(cards[0].width, 136.0);
        assert_eq!(cards[1].y, CARD_HEIGHT_SAVES + GRID_GAP);
    }

    #[test]
    fn each_grid_lays_out_at_its_own_card_height() {
        assert_eq!(Grid::Saves.card_height(), 64.0);
        assert_eq!(Grid::LocalResourcePacks.card_height(), 60.0);
        assert_eq!(Grid::LocalMods.card_height(), 75.0);
        assert_eq!(Grid::Remote.card_height(), 75.0);
        assert!(Grid::Saves.local());
        assert!(!Grid::Remote.local());
    }

    #[test]
    fn a_narrower_row_takes_more_lines() {
        let chips = [60.0, 60.0, 60.0, 60.0, 60.0];
        // 5 x 60 + 4 x 6 = 324 for one line, so 330 fits and 320 does not.
        assert_eq!(filter_row_height_of(330.0, chips.into_iter()), 20.0);
        assert_eq!(
            filter_row_height_of(320.0, chips.into_iter()),
            FILTER_CHIP_HEIGHT * 2.0 + FILTER_CHIP_GAP
        );
        // Two lines of two chips and a third for the last one.
        assert_eq!(
            filter_row_height_of(130.0, chips.into_iter()),
            FILTER_CHIP_HEIGHT * 3.0 + FILTER_CHIP_GAP * 2.0
        );
    }

    #[test]
    fn a_save_card_resolves_its_own_words() {
        let level = LevelSummary {
            name: Some("A world".into()),
            game_type: Some(1),
            allow_commands: true,
            ..LevelSummary::default()
        };

        let card = save_card("world", &level, None);
        let tags: Vec<CardTag> = card.tags.into_iter().map(finish_tag).collect();

        assert_eq!(tags[0].text, "Creative");
        assert_eq!(tags[1].text, "Cheats");
        assert!(tags[0].label.is_empty());
    }

    #[test]
    fn a_save_that_was_never_played_carries_no_last_played_tag() {
        let level = LevelSummary {
            name: None,
            game_type: None,
            allow_commands: false,
            ..LevelSummary::default()
        };

        let card = save_card("world", &level, None);

        assert!(card.tags.is_empty());
        // The folder stands in for a world with no name of its own.
        assert_eq!(card.title, "world");
        assert_eq!(relative_time(None).0, RelativeTimeKind::Never);
    }

    #[test]
    fn one_panel_at_a_time_and_the_packs_panel_is_the_footer_s() {
        assert_eq!(Panel::from_key("saves"), Some(Panel::Saves));
        assert_eq!(Panel::from_key("packs"), Some(Panel::Packs));
        assert_eq!(Panel::from_key(""), None);
        assert_eq!(Panel::Packs.grid(), None);
        assert_eq!(Panel::Mods.grid(), Some(Grid::LocalMods));
        assert_eq!(Panel::Mods.key(), "mods");
    }

    #[test]
    fn a_chip_is_as_wide_as_its_label_and_its_padding() {
        assert_eq!(estimate_chip_width(""), 2.0 * CHIP_PADDING_X);
        assert!(estimate_chip_width("Optimization") > estimate_chip_width("Food"));
    }

    #[test]
    fn a_mod_icon_is_fetched_after_its_card_is_built() {
        let pack = Resourcepack {
            metadata: json!({ "pack": { "description": "A pack" } }),
            icon: Some("data:image/png;base64,AAAA".to_string()),
            name: "Pack".to_string(),
            path: std::path::PathBuf::from("/tmp/pack"),
        };

        let card = resourcepack_card(&pack);

        assert!(card.icon.is_none());
        assert_eq!(card.icon_url.as_deref(), pack.icon.as_deref());
    }
}
