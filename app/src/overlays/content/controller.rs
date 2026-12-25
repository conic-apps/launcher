// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The content browser — the four lists the overlay
//! draws, the filter form over the remote ones, the page bar under them, and the
//! local parses that feed the three lists the instance already has.
//!
//! The lists are saves, local mods and local resource packs (read off the
//! instance), and the remote list — `mods`, `resourcepacks` or `packs` on
//! Modrinth or CurseForge, one at a time. [`Content`] holds the projection; the
//! overlay that draws it is composed elsewhere and reads it through
//! [`Content::grid`], [`Content::search`] and [`Content::pages`].
//!
//! # How it is put together
//!
//! [`Content`] holds the four lists' state (the open panel, the source, the remote
//! kind and its loading or failure flags, the filter form's loading or failure,
//! and the grid heights), the [`SearchView`] and [`PageCell`]s rebuilt whenever a
//! filter changes, and the detail state this controller projects for
//! `overlays/content/detail.rs`, `details_panel.rs` and `save_details_panel.rs`.
//! The labels are resolved here rather than in the view, because a `view` cannot
//! resolve a string per frame.
//!
//! [`Content::open`] and [`Content::open_packs`] take the instance they act on
//! from the shell, which is the game screen's. The grid's placement is computed
//! from the size [`Content::update`]'s `Resized` carries, which the overlay takes
//! from `OverlayPanel::panel_width`/`panel_height`; `CardGrid` groups rows by
//! `y`.
//!
//! # The local lists, and the cache they are read through
//!
//! [`LocalCache`] parses the instance's three lists once and keeps them, so
//! opening a panel is a walk over memory and a write anywhere in the app
//! invalidates one kind rather than each panel reloading what it showed: a 60s
//! floor, a "the newest parse wins" sequence, and a landing parse that redraws the
//! open panel of its kind. `ensure`/`refresh`/`clear` are the three calls the game
//! screen makes into it — they stay `pub(crate)` because that screen re-reads the
//! instance too, and the shell is what hands them together.
//!
//! # Gaps
//!
//! Nothing below is dropped silently; each is a piece the module does not carry
//! yet.
//!
//! * **The version rows** — the page's body, its stats, its source and its
//!   gallery are `overlays/content/detail.rs`; the version rows under them are
//!   not, because the release request they come from is filed with the list
//!   rather than with the project.
//! * **Chip widths** — iced publishes no measured width, so the version track steps
//!   in [`estimate_chip_width`]'s per character. The filter rows do wrap:
//!   `graphics::layout` decides their line breaks from the same estimate.
//! * **`quick_join::invalidate`/`ensure`** after a save is deleted — those two
//!   calls re-read the game screen's quick-join rows, which is that screen's
//!   binding; this module only re-reads the saves list.
//!
#![allow(dead_code)]

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::overlays::content::card::{CardTag, ContentCard};
use crate::overlays::content::save_details_panel::{SaveChip, SaveDetail};
use chrono::{Datelike, Local, TimeZone};
use content::mods::{ModLoader, ResolvedMod};
use content::resourcepack::Resourcepack;
use content::saves::LevelSummary;
use futures::{StreamExt, stream};

use iced::Task;
use iced::widget::image::Handle;
use serde_json::{Value, json};

use crate::i18n::Lang;
use crate::overlays::content::model::{
    BuiltCard, CardTarget, CategoryOption, ContentSession, OpenDetail, PendingCard, PendingImage,
    PendingTag, Platform, RemoteKind, SearchForm, category_key, favorite_key,
};
use crate::services::config::resolve_locale;
use crate::shared::{Dialog, Shared};
use crate::support::json;

/// `MODRINTH_PAGE_SIZE`: how many results one Modrinth page carries.
pub(crate) const MODRINTH_PAGE_SIZE: usize = 100;
/// `CURSEFORGE_PAGE_SIZE`, the same for CurseForge.
pub(crate) const CURSEFORGE_PAGE_SIZE: usize = 50;

/// How many results one page of `platform`'s list carries.
pub(crate) fn page_size(platform: Platform) -> usize {
    match platform {
        Platform::Modrinth => MODRINTH_PAGE_SIZE,
        Platform::CurseForge => CURSEFORGE_PAGE_SIZE,
    }
}

/// How many version chips the carousel steps by; the whole track is drawn.
pub(crate) const VERSIONS_PER_PAGE: usize = 6;
/// The gap between two of the carousel's chips, which its offset sums.
pub(crate) const VERSION_GAP: f32 = 6.0;

/// Cards are at least this wide, with a 12px gap, inside the grid's own padding.
pub(crate) const GRID_MIN_CARD: f32 = 290.0;
pub(crate) const GRID_GAP: f32 = 12.0;
pub(crate) const GRID_PAD_X: f32 = 32.0;
pub(crate) const GRID_PAD_TOP: f32 = 16.0;
pub(crate) const GRID_PAD_BOTTOM: f32 = 32.0;
pub(crate) const CARD_SHIFT: f32 = 4.0;

/// A panel's header bar, below which the empty-state placeholder is given the
/// room.
pub(crate) const TITLE_BAR_HEIGHT: f32 = 52.0;

/// Every card of one list has the same shape, so its height is one number: the
/// info block's padding plus its lines.
pub(crate) const CARD_HEIGHT: f32 = 75.0;
/// The resource-pack cards, which have no authors line.
pub(crate) const CARD_HEIGHT_NO_SUBTITLE: f32 = 60.0;
/// The saves' cards, which have a folder line and no description.
pub(crate) const CARD_HEIGHT_SAVES: f32 = 64.0;

/// A filter chip is 20px tall, 6px apart in a row and 8px inside the field.
pub(crate) const FILTER_CHIP_HEIGHT: f32 = 20.0;
pub(crate) const FILTER_CHIP_GAP: f32 = 6.0;
pub(crate) const FILTER_CAROUSEL_HEIGHT: f32 = 26.0;
pub(crate) const FILTER_ROW_INSET: f32 = 8.0;
/// A chip's own 8px padding on each side.
pub(crate) const CHIP_PADDING_X: f32 = 8.0;

/// Where one 12px chip character lands. iced reports no measured width, so the
/// rows' heights and the carousel's offset are estimates over this advance.
pub(crate) const CHIP_CHAR_WIDTH: f32 = 6.2;

/// How many icons one page fetches at once: enough to keep a page in flight
/// without looking like an attack.
pub(crate) const ICON_FETCH_CONCURRENCY: usize = 16;

/// How many decoded icons the cache holds. An entry is a bitmap at the source's
/// own resolution, so a session that pages through thousands of projects would
/// otherwise grow it without bound.
const DECODED_IMAGE_LIMIT: usize = 500;

/// A floor on how often the disk is walked, so a file dropped in by hand shows up
/// without a reload. The app's own writes go through [`Content::refresh`].
const CACHE_TTL: Duration = Duration::from_secs(60);

/// The four grids, each laid out and drawn apart from the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Grid {
    /// `ContentState.saves`.
    Saves,
    /// `ContentState.local-mods`.
    LocalMods,
    /// `ContentState.local-resourcepacks`.
    LocalResourcePacks,
    /// `ContentState.remote-cards`.
    Remote,
}

impl Grid {
    /// The three lists read off the instance; [`Grid::Remote`] is the one that is
    /// not.
    pub(crate) const LOCAL: [Grid; 3] = [Grid::Saves, Grid::LocalMods, Grid::LocalResourcePacks];

    /// The card height this grid lays out at.
    pub(crate) fn card_height(self) -> f32 {
        match self {
            Grid::Saves => CARD_HEIGHT_SAVES,
            Grid::LocalResourcePacks => CARD_HEIGHT_NO_SUBTITLE,
            Grid::LocalMods | Grid::Remote => CARD_HEIGHT,
        }
    }

    /// Whether this grid is one of the lists read off the instance.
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
    /// The panel `open-panel`'s name stands for, or `None` for the content screen
    /// without a list.
    pub(crate) fn from_key(key: &str) -> Option<Self> {
        match key {
            "saves" => Some(Self::Saves),
            "mods" => Some(Self::Mods),
            "resourcepacks" => Some(Self::ResourcePacks),
            "packs" => Some(Self::Packs),
            _ => None,
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Saves => "saves",
            Self::Mods => "mods",
            Self::ResourcePacks => "resourcepacks",
            Self::Packs => "packs",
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
    /// `""` | `"fabric"` | `"forge"` | `"neoforge"` | `"quilt"`
    /// | `"minecraft-version"` | `"favorites"`: the selected fill.
    pub(crate) accent: &'static str,
}

/// One row of the filter form.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FilterRowView {
    pub(crate) label: &'static str,
    pub(crate) chips: Vec<ChipView>,
    /// `is-version-row`: this row draws the carousel rather than its own chips.
    pub(crate) paginated: bool,
    pub(crate) height: f32,
}

/// One cell of the page bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PageCell {
    pub(crate) text: String,
    /// The page, or `-1` for an ellipsis.
    pub(crate) page: i32,
}

/// The search header, as the filter panel draws it.
#[derive(Debug, Clone, Default)]
pub(crate) struct SearchView {
    /// `ContentSearch.query`: the field's own text, before it is searched for.
    pub(crate) query: String,
    /// `ContentText.search-placeholder`, by the open list's kind.
    pub(crate) placeholder: String,
    pub(crate) rows: Vec<FilterRowView>,
    /// `version-chips`: the whole track, not one page of it.
    pub(crate) version_chips: Vec<ChipView>,
    /// The row index that draws the carousel; `None` when this list has no
    /// release list, which is `version-row: -1`.
    pub(crate) version_row: Option<usize>,
    pub(crate) version_page: usize,
    pub(crate) version_page_count: usize,
    /// `version-offset`: how far the track is scrolled left.
    pub(crate) version_offset: f32,
    /// `filters-loading` and `filters-failed`: the form's spinner and its failure
    /// face.
    pub(crate) loading: bool,
    pub(crate) failed: bool,
}

/// `DeleteSaveState`: which world a confirmation is about, and whether its
/// removal is running.
#[derive(Debug, Clone, Default)]
pub(crate) struct SaveDeletion {
    /// The save folder, which is also what the removal names.
    pub(crate) folder: String,
    /// The world's name, which the confirmation shows instead of the folder.
    pub(crate) level: String,
    pub(crate) deleting: bool,
}

/// The text this projection resolves against: the catalogue, and the locale the
/// translation mirror is asked for in.
struct Text<'a> {
    catalog: Lang,
    locale: &'a str,
}

impl<'a> Text<'a> {
    fn of(shared: &'a Shared) -> Self {
        Self {
            catalog: shared.i18n,
            locale: shared.locale,
        }
    }
}

/// What the background work and the overlay's presses report back.
#[derive(Clone)]
pub(crate) enum Message {
    /// `ContentState.open-panel`: which of the four lists the manager shows, and
    /// with it the local source it reads.
    Open(String),
    /// `ContentState.set-source(source)`.
    SetSource(String),
    /// `ContentState.close`: the content screen without a list.
    Close,
    /// `ContentState.close-detail`.
    CloseDetail,
    /// The detail's leave finished: its data can be dropped.
    DetailSettled(u64),
    /// `ContentState.select-card`: a card was pressed, so its detail page opens.
    OpenDetail(String),
    /// The fetch behind that page answered, or failed.
    DetailLoaded {
        seq: u64,
        result: Box<Result<crate::overlays::content::detail::Fetched, String>>,
    },
    /// Whether the project is already installed, and which version's file says so.
    DetailInstalled {
        seq: u64,
        installed: bool,
        version: String,
        files: Vec<content::remote::InstalledFile>,
    },
    /// One image from the open project page's README arrived.
    DetailBodyImage {
        seq: u64,
        url: String,
        image: Option<PendingImage>,
    },
    /// The open save's own picture, decoded off the event loop.
    SaveDetailIcon {
        instance: String,
        folder: String,
        image: Option<PendingImage>,
    },
    /// `SaveDetailState.open`: a save's card was pressed, so its details — and its
    /// map — are what the panel draws.
    OpenSave(String),
    /// The map's own: a pointer move, a drag, the wheel. The shell translates it
    /// into the world-map binding's vocabulary, because the panel speaks the
    /// component's.
    Map(crate::overlays::content::world_map::Message),
    /// The filter field was written to.
    Input(String),
    /// `ContentSearch.search`: the field's Enter, or the magnifier.
    Search,
    /// `ContentSearch.chip-clicked(value)`: a chip asked to be toggled.
    ChipClicked(String),
    /// `ContentSearch.go-to-page(page)`.
    GoToPage(i32),
    /// `ContentSearch.version-page-prev()`.
    VersionPagePrev,
    /// `ContentSearch.version-page-next()`.
    VersionPageNext,
    /// `ContentSearch.retry()`: whatever failed is forgotten and asked for again.
    Retry,
    /// `grid-resized(width, height)`.
    Resized { width: f32, height: f32 },
    /// `ContentState.toggle-favorite(id)`.
    ToggleFavorite(String),
    /// `ContentState.open-path(id)`: the card's folder, revealed in the file
    /// manager.
    OpenPath(String),
    /// `ContentState.open-url(url)`: a project's link opened in the browser.
    OpenUrl(String),
    /// `ContentState.download()`: download the open project into the instance.
    Download,
    /// `ContentState.remove()`: remove the open installed project.
    Remove,
    /// The cancel face of the action pill: stop the open project's download.
    RequestCancel,
    /// A local card's trash button: remove the file or folder, then re-read.
    DeleteLocal(String),
    /// `body-section-toggled(id)`: a `<details>` section was clicked.
    ToggleDetailSection(usize),
    /// `ContentState.request-delete-save(folder, name)`.
    RequestDeleteSave { folder: String, name: String },
    /// `DeleteSaveState.confirm`.
    ConfirmDeleteSave,
    /// `DeleteSaveState.cancel`.
    CancelDeleteSave,
    /// The instance's `instance.toml` was read, so a remote list can be seeded
    /// from it.
    Runtime {
        generation: u64,
        runtime: instance::InstanceRuntime,
    },
    /// One local list finished parsing.
    Parsed {
        instance: String,
        grid: Grid,
        seq: u64,
        // `Arc` because the parsed lists come from the domain and are not
        // `Clone`; the message still travels by clone, which the overlay requires.
        lists: Arc<Parsed>,
    },
    /// The saves' cards were built, icons included.
    Saves {
        instance: String,
        cards: Vec<PendingCard>,
    },
    /// The Minecraft release list answered, or failed to.
    Versions { options: Option<Vec<String>> },
    /// One list's category answer.
    Categories {
        key: String,
        options: Option<Vec<CategoryOption>>,
    },
    /// One remote search answered.
    Searched {
        list: String,
        page: usize,
        generation: u64,
        token: u64,
        result: Result<(Vec<BuiltCard>, usize), RequestFailure>,
    },
    /// Translated descriptions arrived for the page on screen.
    Translations {
        platform: Platform,
        found: Vec<(String, String)>,
    },
    /// One folded icon fetch landed.
    Icon {
        grid: Grid,
        rows: Vec<(usize, String)>,
        image: Option<PendingImage>,
    },
    /// The favourites file could not be written, so an optimistic toggle is
    /// rolled back.
    FavoriteFailed { key: String, added: bool },
    /// The stored favourites, read once at start-up.
    Favorites(Vec<String>),
    /// A save's removal finished.
    SaveDeleted {
        instance: String,
        folder: String,
        outcome: Result<(), String>,
    },
    /// A local mod's or resource pack's file was removed.
    LocalDeleted {
        instance: String,
        grid: Grid,
        outcome: Result<(), String>,
    },
}

/// One local list, parsed off the disk and waiting to be filed.
pub(crate) enum Parsed {
    Saves(Vec<(String, LevelSummary)>),
    Mods(Vec<ResolvedMod>),
    ResourcePacks(Vec<Resourcepack>),
}

/// Why a remote request failed, as far as the panels are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailureKind {
    /// Nothing came back: the panel draws the connection face over itself,
    /// because neither the list nor its page bar says anything useful.
    Network,
    /// The answer arrived and was wrong; the grid's own failure block covers it.
    Other,
}

/// A failed request: what to log, and which face the panel answers with.
#[derive(Debug, Clone)]
pub(crate) struct RequestFailure {
    pub(crate) kind: FailureKind,
    pub(crate) message: String,
}

/// The content browser's state and the projection the overlay draws.
pub(crate) struct Content {
    /// The UI-neutral session: which list is open, its query, the search caches,
    /// the favourites and the page numbers.
    session: ContentSession,
    pub(crate) panel: Option<Panel>,

    pub(crate) saves: GridView,
    pub(crate) local_mods: GridView,
    pub(crate) local_resourcepacks: GridView,
    pub(crate) remote: GridView,
    cache: LocalCache,
    pub(crate) remote_loading: bool,
    pub(crate) remote_failed: bool,
    pub(crate) remote_offline: bool,
    /// The save whose detail is open, projected for the panel to borrow.
    pub(crate) save_detail: Option<SaveDetail>,
    /// The remote project whose detail page is open, fetched. `detail_seq` drops a
    /// reply that lands after the reader moved on.
    pub(crate) detail: Option<crate::overlays::content::detail::LoadedDetail>,
    /// `detail-installed` and `detail-installed-version`: the disk's answer, which
    /// lands after the page and is `None` until it does.
    pub(crate) detail_installed: Option<(bool, String)>,
    /// `detail-loading`: the project page's own fetch is still out.
    detail_loading: bool,
    /// `detail-body-section-open`: the reader's open state for the page's
    /// `<details>` sections.
    pub(crate) detail_sections: Vec<bool>,
    /// The page body's decoded images, by URL.
    pub(crate) detail_body_images: HashMap<String, Handle>,
    /// `detail-operating`, `detail-task-id` and the three progress properties.
    detail_operating: bool,
    detail_task_id: i32,
    detail_progress: f32,
    detail_progress_max: f32,
    detail_progress_text: String,
    detail_seq: u64,
    /// The save whose details are open, which is what the map is drawn for.
    open_save: Option<String>,
    detail_closing: Option<u64>,
    detail_generation: u64,
    search: SearchView,
    version_page: usize,
    /// `grid-resized`'s two numbers: the panel's own width and height.
    grid_width: f32,
    panel_height: f32,
    /// Which grid is on screen, so a resize knows what to lay out again.
    open_grid: Option<Grid>,
    pages: Vec<PageCell>,
    deletion: SaveDeletion,
}

impl Default for Content {
    fn default() -> Self {
        Self::new()
    }
}

impl Content {
    /// The save whose detail is open, as the panel wants it.
    ///
    /// The session keeps the detail's id — a save's folder name — and the parsed
    /// summary is in the cache under the current instance, so the two are joined
    /// here rather than in the panel.
    fn build_save(&self, text: crate::i18n::Lang) -> Option<SaveDetail> {
        let folder = self.open_save.as_ref()?;
        let instance = &self.session.instance_id;
        let cached = self.cache.instances.get(instance)?.saves.as_ref()?;
        let (folder, summary) = cached.data.iter().find(|(name, _)| name == folder)?;

        let mode = crate::overlays::content::controller::game_mode_key(summary.game_type);
        let mut chips = Vec::new();

        if !mode.is_empty() {
            chips.push(SaveChip {
                kind: "game-mode".to_owned(),
                key: mode.to_owned(),
                text: String::new(),
            });
        }

        if summary.allow_commands {
            chips.push(SaveChip {
                kind: "cheats".to_owned(),
                key: "cheats".to_owned(),
                text: String::new(),
            });
        }

        if let Some(version) = &summary.version {
            chips.push(SaveChip {
                kind: "version".to_owned(),
                key: "version".to_owned(),
                text: version.clone(),
            });
        }

        chips.push(SaveChip {
            kind: "folder".to_owned(),
            key: "folder".to_owned(),
            text: folder.clone(),
        });

        let (spawn_x, spawn_z, has_spawn) = match summary.spawn {
            Some([x, _, z]) => (x, z, true),
            None => (0, 0, false),
        };

        let _ = text;
        Some(SaveDetail {
            name: summary.name.clone().unwrap_or_else(|| folder.clone()),
            has_last_played: summary.last_played.is_some(),
            last_played_text: summary
                .last_played
                .and_then(last_played_text)
                .unwrap_or_default(),
            chips,
            folder: folder.clone(),
            instance_id: instance.clone(),
            has_spawn,
            spawn_x,
            spawn_z,
            // A save without a `DataVersion` predates the formats the map reads.
            map_supported: summary
                .data_version
                .is_some_and(content::worldmap::supports_data_version),
            icon: None,
        })
    }

    /// Whether the remote project detail panel should be shown.
    pub(crate) fn remote_detail_visible(&self) -> bool {
        self.detail_closing.is_none()
            && self.open_save.is_none()
            && (self.session.detail.is_some() || self.save_detail.is_none())
            && (self.session.detail.is_some() || self.detail.is_some())
    }

    /// Whether the save detail panel should be shown.
    pub(crate) fn save_detail_visible(&self) -> bool {
        self.detail_closing.is_none() && self.open_save.is_some() && self.save_detail.is_some()
    }

    pub(crate) fn detail_loading(&self) -> bool {
        self.detail_loading
    }

    pub(crate) fn detail_operating(&self) -> bool {
        self.detail_operating
    }

    pub(crate) fn detail_task_id(&self) -> i32 {
        self.detail_task_id
    }

    pub(crate) fn detail_progress(&self) -> f32 {
        self.detail_progress
    }

    pub(crate) fn detail_progress_max(&self) -> f32 {
        self.detail_progress_max
    }

    pub(crate) fn detail_progress_text(&self) -> &str {
        &self.detail_progress_text
    }

    pub(crate) fn detail_favorited(&self) -> bool {
        self.session
            .detail
            .as_ref()
            .is_some_and(|detail| self.session.is_favorited(detail.platform, &detail.id))
    }

    pub(crate) fn detail_checking_installed(&self) -> bool {
        !self.detail_loading
            && self.detail_installed.is_none()
            && self
                .session
                .detail
                .as_ref()
                .is_some_and(|detail| detail.kind.content_kind().is_some())
    }

    /// The project the open detail panel belongs to, for the shell's task
    /// progress projection and its two actions.
    pub(crate) fn open_detail_info(
        &self,
    ) -> Option<(crate::overlays::content::model::OpenDetail, String)> {
        Some((
            self.session.detail.clone()?,
            self.session.instance_id.clone(),
        ))
    }

    /// The title the detail panel draws in its action row context.
    pub(crate) fn open_detail_title(&self) -> String {
        self.detail
            .as_ref()
            .map(|detail| detail.title.clone())
            .filter(|title| !title.is_empty())
            .or_else(|| {
                self.session
                    .detail
                    .as_ref()
                    .and_then(|_detail| self.open_card().map(|card| card.title))
            })
            .unwrap_or_default()
    }

    pub(crate) fn set_detail_operating(&mut self, operating: bool) {
        self.detail_operating = operating;
        if !operating {
            self.detail_task_id = -1;
            self.detail_progress = 0.0;
            self.detail_progress_max = 0.0;
            self.detail_progress_text.clear();
        }
    }

    pub(crate) fn set_detail_task(
        &mut self,
        running: bool,
        task_id: i32,
        progress: f32,
        progress_max: f32,
        progress_text: String,
    ) {
        self.detail_operating = running;
        self.detail_task_id = if running { task_id } else { -1 };
        self.detail_progress = progress;
        self.detail_progress_max = progress_max;
        self.detail_progress_text = progress_text;
    }

    fn has_detail(&self) -> bool {
        self.open_save.is_some()
            || self.session.detail.is_some()
            || self.save_detail.is_some()
            || self.detail.is_some()
    }

    fn cancel_detail_close(&mut self) {
        if self.detail_closing.take().is_some() {
            self.detail_generation = self.detail_generation.wrapping_add(1);
        }
    }

    fn clear_detail(&mut self) {
        self.session.detail = None;
        self.save_detail = None;
        self.open_save = None;
        self.detail = None;
        self.detail_installed = None;
        self.detail_loading = false;
        self.detail_sections.clear();
        self.detail_body_images.clear();
        self.detail_operating = false;
        self.detail_task_id = -1;
        self.detail_progress = 0.0;
        self.detail_progress_max = 0.0;
        self.detail_progress_text.clear();
        self.detail_closing = None;
        self.detail_seq += 1;
    }

    fn begin_close_detail(&mut self) -> Task<Message> {
        if self.detail_closing.is_some() || !self.has_detail() {
            return Task::none();
        }

        self.detail_generation = self.detail_generation.wrapping_add(1);
        let generation = self.detail_generation;
        self.detail_closing = Some(generation);

        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                generation
            },
            Message::DetailSettled,
        )
    }

    /// The card whose detail is open, out of whichever grid holds it.
    ///
    /// The session keeps the detail's identity — platform, kind, id — and the card
    /// keeps what the panel draws, so the two are joined here.
    pub(crate) fn open_card(&self) -> Option<ContentCard> {
        let detail = self.session.detail.as_ref()?;
        if let Some(card) = self.card(&detail.id) {
            return Some(card);
        }

        // A notice can open a project page without its list ever having been
        // loaded; the fetched page already carries everything the panel needs.
        let loaded = self.detail.as_ref();

        Some(ContentCard {
            in_view: true,
            id: detail.id.clone(),
            title: loaded
                .map(|detail| detail.title.clone())
                .unwrap_or_default(),
            description: loaded
                .map(|detail| detail.description.clone())
                .unwrap_or_default(),
            icon: loaded.and_then(|detail| detail.icon.clone()),
            favorited: self.session.is_favorited(detail.platform, &detail.id),
            ..ContentCard::default()
        })
    }

    /// The card with that id, out of whichever grid holds it.
    fn card(&self, id: &str) -> Option<ContentCard> {
        let grid = match self.panel? {
            Panel::Saves => &self.saves,
            Panel::Mods => &self.local_mods,
            Panel::ResourcePacks => &self.local_resourcepacks,
            Panel::Packs => &self.remote,
        };

        grid.cards
            .iter()
            .chain(self.remote.cards.iter())
            .find(|card| card.id == id)
            .cloned()
    }

    pub(crate) fn new() -> Self {
        Self {
            session: ContentSession::default(),
            panel: None,
            saves: GridView::default(),
            local_mods: GridView::default(),
            local_resourcepacks: GridView::default(),
            remote: GridView::default(),
            cache: LocalCache::default(),
            remote_loading: false,
            remote_failed: false,
            remote_offline: false,
            save_detail: None,
            open_save: None,
            detail_closing: None,
            detail_generation: 0,
            detail: None,
            detail_installed: None,
            detail_loading: false,
            detail_sections: Vec::new(),
            detail_body_images: HashMap::new(),
            detail_operating: false,
            detail_task_id: -1,
            detail_progress: 0.0,
            detail_progress_max: 0.0,
            detail_progress_text: String::new(),
            detail_seq: 0,
            search: SearchView::default(),
            version_page: 0,
            grid_width: 0.0,
            panel_height: 0.0,
            open_grid: None,
            pages: Vec::new(),
            deletion: SaveDeletion::default(),
        }
    }

    /// `ContentState.open-panel`, or `None` while the content screen has no list.
    /// The filter form, from the search header's own projection.
    ///
    /// Only a platform list has one, so a local list gets its rows and nothing
    /// else.
    pub(crate) fn filter_panel(&self) -> crate::overlays::content::filter_panel::FilterPanel {
        use crate::overlays::content::filter_panel::{FilterChip, FilterRow, VersionCarousel};

        let search = &self.search;
        let chip = |chip: &ChipView| {
            FilterChip::new(chip.value.clone(), chip.label.clone())
                .selected(chip.selected, chip.accent)
        };
        let rows = search
            .rows
            .iter()
            .map(|row| {
                FilterRow::new(row.label).chips(row.chips.iter().map(chip).collect(), row.height)
            })
            .collect();

        let mut panel =
            crate::overlays::content::filter_panel::FilterPanel::new(search.query.clone())
                .placeholder(search.placeholder.clone())
                .filters(rows);

        if let Some(row) = search.version_row {
            let carousel = VersionCarousel::new(search.version_chips.iter().map(chip).collect())
                .page(search.version_page as i32, search.version_page_count as i32)
                .offset(search.version_offset);
            panel = panel.version_row(row as i32, carousel);
        }

        panel
    }

    pub(crate) fn panel(&self) -> Option<Panel> {
        self.panel
    }

    /// `ContentState.source`: `"local"`, `"modrinth"` or `"curseforge"`.
    pub(crate) fn source(&self) -> &str {
        &self.session.source
    }

    pub(crate) fn current_instance(&self) -> &str {
        &self.session.instance_id
    }

    /// The open list's kind, as its key (`"mods"`, `"resourcepacks"`, `"packs"`).
    pub(crate) fn kind(&self) -> &'static str {
        self.session.kind.key()
    }

    /// `ContentState.remote-loading`, `-failed` and `-offline`.
    pub(crate) fn remote_loading(&self) -> bool {
        self.remote_loading
    }

    pub(crate) fn remote_failed(&self) -> bool {
        self.remote_failed
    }

    pub(crate) fn remote_offline(&self) -> bool {
        self.remote_offline
    }

    /// One grid's cards and height, for the panel that draws it.
    pub(crate) fn grid(&self, grid: Grid) -> &GridView {
        match grid {
            Grid::Saves => &self.saves,
            Grid::LocalMods => &self.local_mods,
            Grid::LocalResourcePacks => &self.local_resourcepacks,
            Grid::Remote => &self.remote,
        }
    }

    /// `local-mods-loading` and its siblings: whether this kind is being parsed.
    pub(crate) fn local_loading(&self, grid: Grid) -> bool {
        self.cache.parsing(&self.session.instance_id, grid)
    }

    /// The filter form.
    pub(crate) fn search(&self) -> &SearchView {
        &self.search
    }

    /// `ContentSearch.pages`.
    pub(crate) fn pages(&self) -> &[PageCell] {
        &self.pages
    }

    /// The open list's `(current page, total pages)`; `(1, 0)` for a list that has
    /// not searched yet, which hides its page bar.
    pub(crate) fn page(&self) -> (usize, usize) {
        pages_of(&self.session.pages, self.session.kind, &self.session.source)
    }

    /// `DeleteSaveState`.
    pub(crate) fn deletion(&self) -> &SaveDeletion {
        &self.deletion
    }

    /// `GameState.open-content(kind)`: one of the local lists opens, which is a
    /// projection of what the cache already holds.
    pub(crate) fn open(
        &mut self,
        shared: &mut Shared,
        instance: &str,
        kind: &str,
    ) -> Task<Message> {
        self.sync_instance(instance);
        self.session.kind = RemoteKind::from_key(kind);
        self.session.source = "local".into();
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        if kind == "resourcepacks" {
            // The list the row opened carries its kind; the packs panel is only
            // reachable from the footer.
            self.session.kind = RemoteKind::ResourcePacks;
        }
        if let Ok(source) = std::env::var("CONIC_CONTENT_SOURCE") {
            self.session.source = source;
        }
        self.panel = Panel::from_key(kind);
        self.search.query.clear();
        self.push_pages();

        let text = Text::of(shared);
        if self.session.source == "local" {
            let grid = match kind {
                "saves" => Some(Grid::Saves),
                "resourcepacks" => Some(Grid::LocalResourcePacks),
                "mods" => Some(Grid::LocalMods),
                _ => None,
            };
            let listing = grid.map(|grid| self.show_local(&text, grid));
            self.push_search(&text);

            listing.unwrap_or_else(Task::none)
        } else {
            let instance = self.session.instance_id.clone();
            read_runtime(self.session.source_generation, &instance)
        }
    }

    /// Opens the project page a task's notification points at.
    pub(crate) fn open_task_target(
        &mut self,
        shared: &mut Shared,
        instance: &str,
        kind: &str,
        platform: &str,
        project_id: &str,
    ) -> Task<Message> {
        self.sync_instance(instance);
        let platform = if platform == "curseforge" {
            Platform::CurseForge
        } else {
            Platform::Modrinth
        };
        let kind = RemoteKind::from_key(kind);
        self.session.kind = kind;
        self.session.platform = platform;
        self.session.source = platform.key().to_owned();
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        self.search.query.clear();
        self.panel = Panel::from_key(kind.key());
        self.push_pages();
        let text = Text::of(shared);
        self.push_search(&text);

        self.open_detail(project_id.to_owned())
    }

    /// Opens a project's detail panel from outside the content overlays — the
    /// command palette's "open" on a search result. Both paths enter as a mod
    /// project: a command palette search is sent without facets.
    pub(crate) fn open_project_detail(
        &mut self,
        instance: &str,
        platform: &str,
        project_id: &str,
    ) -> Task<Message> {
        self.sync_instance(instance);
        let platform = if platform == "curseforge" {
            Platform::CurseForge
        } else {
            Platform::Modrinth
        };
        self.session.kind = RemoteKind::Mods;
        self.session.platform = platform;
        self.session.source = platform.key().to_owned();
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        self.search.query.clear();
        self.open_detail(project_id.to_owned())
    }

    /// `GameState.open-packs()`: the modpack list, on Modrinth, seeded from the
    /// instance's own loader and version.
    pub(crate) fn open_packs(&mut self, instance: &str) -> Task<Message> {
        self.sync_instance(instance);
        self.session.kind = RemoteKind::Packs;
        self.session.platform = Platform::Modrinth;
        self.session.source = "modrinth".into();
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        self.search.query.clear();
        self.search.failed = false;
        self.search.loading = true;
        self.remote_loading = false;
        self.remote_failed = false;
        self.remote_offline = false;
        // The panel is up while its seeding is still being read, covered by the
        // filter form's spinner until the first request is on its way.
        self.panel = Some(Panel::Packs);
        self.push_pages();

        read_runtime(self.session.source_generation, instance)
    }

    /// `cache::refresh`: one kind of one instance is forgotten and re-parsed after
    /// a write, and the panel showing it is redrawn from that one re-parse.
    pub(crate) fn refresh(&mut self, instance: &str, grid: Grid) -> Task<Message> {
        self.cache.forget(instance, grid);
        self.start_parse(instance, grid, false)
            .unwrap_or_else(Task::none)
    }

    /// `cache::ensure`: every local list of `instance` is read if it is not
    /// current, which is what the game screen ran on each of its applies.
    pub(crate) fn ensure(&mut self, instance: &str) -> Task<Message> {
        let mut tasks = Vec::new();
        for grid in Grid::LOCAL {
            tasks.extend(self.start_parse(instance, grid, true));
        }
        Task::batch(tasks)
    }

    /// `cache::clear`: every parsed list, dropped.
    pub(crate) fn clear(&mut self) {
        self.cache.instances.clear();
    }

    /// Reads the stored favourites once, since every panel shares them.
    pub(crate) fn load_favorites(&mut self) -> Task<Message> {
        Task::perform(
            async { content::favorites::list_favorites().unwrap_or_default() },
            |favorites| {
                Message::Favorites(
                    favorites
                        .into_iter()
                        .map(|favorite| {
                            favorite_key(
                                &favorite.platform,
                                &favorite.content_type,
                                &favorite.project_id,
                            )
                        })
                        .collect(),
                )
            },
        )
    }

    /// Applies what the overlay pressed or the background work reported.
    pub(crate) fn update(&mut self, shared: &mut Shared, message: Message) -> Task<Message> {
        match message {
            // `ContentState.open-panel` and `source` are two properties: the panel
            // says which of the four grids is up, the source says local or remote.
            // Opening from the footer sets both.
            Message::Open(key) => {
                self.panel = Panel::from_key(&key);
                self.session.kind = RemoteKind::from_key(&key);
                if key == "resourcepacks" {
                    self.session.kind = RemoteKind::ResourcePacks;
                }
                self.session.source_generation += 1;
                self.session.source = "local".to_owned();
                self.session.form = SearchForm::default();
                self.session.targets.clear();
                self.search.query.clear();
                self.push_pages();

                // The audit hook opens a list on a platform source instead, so the
                // remote half — its filter form and its cards — can be looked at
                // without a press that the headless harness cannot make.
                if let Ok(source) = std::env::var("CONIC_CONTENT_SOURCE") {
                    self.session.source = source;
                }

                let text = Text::of(shared);
                if self.session.source == "local" {
                    match self.panel {
                        Some(Panel::Saves) => self.show_local(&text, Grid::Saves),
                        Some(Panel::Mods) => self.show_local(&text, Grid::LocalMods),
                        Some(Panel::ResourcePacks) => {
                            self.show_local(&text, Grid::LocalResourcePacks)
                        }
                        _ => Task::none(),
                    }
                } else {
                    let instance = self.session.instance_id.clone();
                    read_runtime(self.session.source_generation, &instance)
                }
            }
            Message::SetSource(source) => self.set_source(&source),
            Message::Close => {
                self.session.source_generation += 1;
                self.panel = None;
                self.deletion = SaveDeletion::default();

                self.begin_close_detail()
            }
            Message::CloseDetail => self.begin_close_detail(),
            Message::DetailSettled(generation) => {
                if self.detail_closing == Some(generation) {
                    self.clear_detail();
                }

                Task::none()
            }
            Message::OpenDetail(id) => {
                let Some(CardTarget::Remote { platform, id }) =
                    self.session.targets.get(&id).cloned()
                else {
                    return Task::none();
                };
                self.session.platform = platform;
                self.open_detail(id)
            }
            Message::DetailInstalled {
                seq,
                installed,
                version,
                files,
            } => {
                if seq == self.detail_seq {
                    self.detail_installed = Some((installed, version));
                    if let Some(detail) = self.session.detail.as_mut() {
                        detail.installed_files = files;
                    }
                }

                Task::none()
            }
            Message::DetailLoaded { seq, result } => {
                // A reply that raced another card belongs to a page nobody is
                // looking at.
                if seq != self.detail_seq {
                    return Task::none();
                }

                self.detail_loading = false;
                self.detail_body_images.clear();
                match *result {
                    // The document is parsed here, on the event loop: it holds a
                    // `RefCell`, so it cannot cross a thread.
                    Ok(fetched) => {
                        let mut loaded = fetched.into_detail();
                        if loaded.body.is_none()
                            && self
                                .session
                                .detail
                                .as_ref()
                                .is_some_and(|detail| detail.platform == Platform::Modrinth)
                        {
                            loaded.body = Some(
                                crate::graphics::widgets::markdown::markdown_view::MarkdownDocument::parse(""),
                            );
                        }
                        self.detail_sections = loaded
                            .body
                            .as_ref()
                            .map(|document| document.default_sections())
                            .unwrap_or_default();
                        let urls: Vec<String> = loaded
                            .body
                            .as_ref()
                            .map(|document| document.image_urls())
                            .unwrap_or_default();
                        self.detail = Some(loaded);
                        let seq = self.detail_seq;
                        return Task::stream(
                            stream::iter(urls)
                                .map(move |url| async move {
                                    let image = fetch_icon(&url).await;
                                    Message::DetailBodyImage { seq, url, image }
                                })
                                .buffer_unordered(8),
                        );
                    }
                    Err(error) => {
                        log::error!("failed to load the detail panel: {error}");
                        self.detail = None;
                        self.detail_sections.clear();
                    }
                }

                Task::none()
            }
            Message::DetailBodyImage { seq, url, image } => {
                if seq == self.detail_seq
                    && let Some(image) = image.and_then(resolve_icon)
                {
                    self.detail_body_images.insert(url, image);
                }
                Task::none()
            }
            Message::OpenSave(folder) => {
                let text = Text::of(shared);
                self.cancel_detail_close();
                self.session.detail = None;
                self.detail = None;
                self.detail_installed = None;
                self.detail_loading = false;
                self.detail_sections.clear();
                self.detail_body_images.clear();
                self.detail_seq += 1;
                self.open_save = Some(folder.clone());
                self.save_detail = self.build_save(text.catalog);
                let instance = self.session.instance_id.clone();

                Task::perform(
                    async move {
                        let image = match content::saves::get_save_icon(&instance, &folder).await {
                            Ok(url) => fetch_icon(&url).await,
                            Err(_) => None,
                        };
                        Message::SaveDetailIcon {
                            instance,
                            folder,
                            image,
                        }
                    },
                    std::convert::identity,
                )
            }
            Message::SaveDetailIcon {
                instance,
                folder,
                image,
            } => {
                if instance != self.session.instance_id
                    || self.open_save.as_deref() != Some(&folder)
                {
                    return Task::none();
                }
                if let Some(detail) = self.save_detail.as_mut() {
                    detail.icon = image.and_then(resolve_icon);
                }
                Task::none()
            }
            Message::Input(query) => {
                self.search.query = query;
                Task::none()
            }
            Message::Search => {
                self.session.form.query = self.search.query.clone();
                let text = Text::of(shared);
                self.run_search(&text, 1)
            }
            Message::ChipClicked(value) => {
                let text = Text::of(shared);
                self.toggle_chip(&text, &value)
            }
            Message::GoToPage(page) => {
                // With no result yet the count is 0, so every page is out of range
                // and nothing is requested.
                let (_, total_pages) = self.page();
                let page = page.max(1) as usize;
                if page > total_pages {
                    return Task::none();
                }
                let text = Text::of(shared);
                self.run_search(&text, page)
            }
            Message::VersionPagePrev => {
                self.version_page = self.version_page.saturating_sub(1);
                self.push_version();
                Task::none()
            }
            Message::VersionPageNext => {
                let last = version_page_count(&self.session).saturating_sub(1);
                self.version_page = (self.version_page + 1).min(last);
                self.push_version();
                Task::none()
            }
            Message::Retry => {
                self.session.filters_failed = false;
                let key = category_key(self.session.kind, self.session.platform);
                // An empty answer is how a failure was filed, so it is dropped
                // rather than kept as "this list has no categories".
                if self
                    .session
                    .categories
                    .get(&key)
                    .is_some_and(|options| options.is_empty())
                {
                    self.session.categories.remove(&key);
                }
                if self.session.version_options.is_empty() {
                    self.session.versions_settled = false;
                }
                self.remote_offline = false;
                self.remote_failed = false;
                let text = Text::of(shared);
                let filters = self.ensure_filters(&text);
                Task::batch([filters, self.run_search(&text, 1)])
            }
            Message::Resized { width, height } => {
                self.grid_width = width;
                self.panel_height = height;
                // The rows wrap at the panel's width, so a resize changes how many
                // lines each of them takes.
                self.relayout_filters();
                self.relayout();
                Task::none()
            }
            Message::ToggleFavorite(id) => {
                self.toggle_favorite(&id);
                Task::none()
            }
            // The map's gestures belong to the world-map binding; the shell routes
            // them there rather than this module growing a second copy of it.
            Message::Map(_) => Task::none(),
            Message::OpenPath(id) => {
                self.open_path(&id);
                Task::none()
            }
            Message::OpenUrl(url) => {
                open_url(&url);
                Task::none()
            }
            Message::Download | Message::Remove | Message::RequestCancel => Task::none(),
            Message::DeleteLocal(id) => self.delete_local(&id),
            Message::ToggleDetailSection(index) => {
                if let Some(open) = self.detail_sections.get_mut(index) {
                    *open = !*open;
                }
                Task::none()
            }
            Message::RequestDeleteSave { folder, name } => {
                self.deletion = SaveDeletion {
                    folder,
                    level: name,
                    deleting: false,
                };
                shared.dialogs.open = Some(Dialog::DeleteSave);
                Task::none()
            }
            Message::ConfirmDeleteSave => self.confirm_delete_save(shared),
            Message::CancelDeleteSave => {
                shared.dialogs.close();
                Task::none()
            }
            Message::Runtime {
                generation,
                runtime,
            } => {
                let text = Text::of(shared);
                self.runtime_ready(&text, generation, &runtime)
            }
            Message::Parsed {
                instance,
                grid,
                seq,
                lists,
            } => {
                if !self.cache.land(&instance, grid, seq) {
                    return Task::none();
                }

                // The overlay clones the message to hand it to a panel; a clone
                // still alive here would mean the lists are being filed twice, so
                // the second arrival is dropped instead.
                let Ok(lists) = Arc::try_unwrap(lists) else {
                    return Task::none();
                };

                self.cache.file_parsed(&instance, lists);
                let text = Text::of(shared);
                // The open save's chips and spawn come from the parse, so a panel
                // that is already up is re-read rather than left on the old file.
                self.refresh_save_detail(text.catalog);
                self.repanel(&text, &instance, grid)
            }
            Message::Saves { instance, cards } => {
                if instance != self.session.instance_id {
                    return Task::none();
                }
                for card in &cards {
                    self.session
                        .targets
                        .insert(card.id.clone(), CardTarget::Save(card.id.clone()));
                }
                let text = Text::of(shared);
                self.set_cards(&text, Grid::Saves, cards)
            }
            Message::Versions { options } => {
                let failed = options.is_none();
                self.session.version_options = options.unwrap_or_default();
                self.session.versions_settled = true;
                self.session.filters_failed |= failed;
                // The selection can only be found once this list exists.
                self.sync_version_page();
                let text = Text::of(shared);
                self.push_search(&text);
                Task::none()
            }
            Message::Categories { key, options } => {
                self.session.categories_pending.remove(&key);
                let failed = options.is_none();
                self.session
                    .categories
                    .insert(key, options.unwrap_or_default());
                self.session.filters_failed |= failed;
                let text = Text::of(shared);
                self.push_search(&text);
                Task::none()
            }
            Message::Searched {
                list,
                page,
                generation,
                token,
                result,
            } => {
                let text = Text::of(shared);
                self.searched(&text, list, page, generation, token, result)
            }
            Message::Translations { platform, found } => {
                for (id, translated) in found {
                    self.session
                        .translations
                        .insert(translation_key(platform, &id), translated);
                }
                self.apply_translations();
                Task::none()
            }
            Message::Icon { grid, rows, image } => {
                self.place_icon(grid, &rows, image);
                Task::none()
            }
            Message::FavoriteFailed { key, added } => {
                if added {
                    self.session.favorites.remove(&key);
                } else {
                    self.session.favorites.insert(key);
                }
                self.refresh_favorite_flags();
                Task::none()
            }
            Message::Favorites(keys) => {
                self.session.favorites = keys.into_iter().collect();
                self.refresh_favorite_flags();
                Task::none()
            }
            Message::SaveDeleted {
                instance,
                folder,
                outcome,
            } => {
                self.deletion.deleting = false;
                if let Err(error) = outcome {
                    // A failure is logged and the dialog left open, so a save that
                    // could not be removed is still there to be retried.
                    log::error!("failed to delete the save {folder}: {error}");
                    return Task::none();
                }
                shared.dialogs.close();
                self.refresh(&instance, Grid::Saves)
            }
            Message::LocalDeleted {
                instance,
                grid,
                outcome,
            } => {
                if instance != self.session.instance_id {
                    return Task::none();
                }
                if outcome.is_ok() {
                    self.refresh(&instance, grid)
                } else {
                    Task::none()
                }
            }
        }
    }

    /// `ContentState.set-source(source)`: the header's switcher, which seeds a
    /// remote list from the instance's runtime before filling it in.
    fn set_source(&mut self, source: &str) -> Task<Message> {
        self.session.source = source.to_string();
        self.session.source_generation += 1;
        if source != "local" {
            self.session.platform = if source == "modrinth" {
                Platform::Modrinth
            } else {
                Platform::CurseForge
            };
            // A source switch resets the query, the page and the selections — the
            // filters it seeds come back only if this list has not already been
            // opened on this instance.
            self.session.form = SearchForm::default();
            self.search.query.clear();
        }
        let instance = self.session.instance_id.clone();
        read_runtime(self.session.source_generation, &instance)
    }

    /// The generation's runtime landed: seed the list, then draw it.
    fn runtime_ready(
        &mut self,
        text: &Text,
        generation: u64,
        runtime: &instance::InstanceRuntime,
    ) -> Task<Message> {
        if self.session.source_generation != generation {
            return Task::none();
        }
        let local = self.session.source == "local";
        if !local {
            let list = list_key(self.session.kind, self.session.platform.key());
            initialize_list(&mut self.session, &list, runtime);
            self.session.targets.clear();
        }
        self.remote_failed = false;
        self.remote_offline = false;

        if local {
            self.push_pages();
            // A local source never belongs to the packs panel, which has no local
            // half.
            return match self.session.kind {
                RemoteKind::Mods => self.show_local(text, Grid::LocalMods),
                RemoteKind::ResourcePacks => self.show_local(text, Grid::LocalResourcePacks),
                RemoteKind::Packs => Task::none(),
            };
        }

        // The list being shown is the grid a resize re-lays out from here on, and
        // it is re-laid out now — a local list in particular was loaded while
        // another source was open, at whatever width the panel had then.
        self.show_grid(Grid::Remote);
        // A source switch shows the other list's own page state, which for a list
        // that has not searched yet is a hidden bar.
        self.push_pages();
        let filters = self.ensure_filters(text);
        Task::batch([filters, self.run_search(text, 1)])
    }

    /// Shows one local grid, starting its parse if the cache does not answer, and
    /// draws whatever the cache holds.
    fn show_local(&mut self, text: &Text, grid: Grid) -> Task<Message> {
        self.show_grid(grid);
        let instance = self.session.instance_id.clone();
        let parse = self.start_parse(&instance, grid, true);
        let projection = self.project_local(text, grid);
        match parse {
            Some(parse) => Task::batch([parse, projection]),
            None => projection,
        }
    }

    /// Draws one local kind from the cache; a kind that has not been parsed yet
    /// stays as it is, under its spinner.
    fn project_local(&mut self, text: &Text, grid: Grid) -> Task<Message> {
        let instance = self.session.instance_id.clone();
        match grid {
            Grid::Saves => {
                let Some(levels) = self.cache.saves(&instance) else {
                    return Task::none();
                };
                Task::perform(
                    async move {
                        let mut cards = Vec::new();
                        for (folder, level) in levels.iter() {
                            let icon = match content::saves::get_save_icon(&instance, folder).await
                            {
                                Ok(url) => fetch_icon(&url).await,
                                Err(_) => None,
                            };
                            cards.push(save_card(folder, level, icon));
                        }
                        Message::Saves { instance, cards }
                    },
                    std::convert::identity,
                )
            }
            Grid::LocalMods => {
                let Some(mods) = self.cache.mods(&instance) else {
                    return Task::none();
                };
                let cards: Vec<PendingCard> = mods.iter().map(local_mod_card).collect();
                self.report_local(text, Grid::LocalMods, cards)
            }
            Grid::LocalResourcePacks => {
                let Some(packs) = self.cache.resourcepacks(&instance) else {
                    return Task::none();
                };
                let cards: Vec<PendingCard> = packs.iter().map(resourcepack_card).collect();
                self.report_local(text, Grid::LocalResourcePacks, cards)
            }
            Grid::Remote => Task::none(),
        }
    }

    /// What every local grid does with the cards it built: the row's file is the
    /// target of its actions, so it goes in before the cards are drawn.
    fn report_local(&mut self, text: &Text, grid: Grid, cards: Vec<PendingCard>) -> Task<Message> {
        for card in &cards {
            self.session
                .targets
                .insert(card.id.clone(), CardTarget::Path(card.id.clone()));
        }
        self.set_cards(text, grid, cards)
    }

    /// Replaces a grid's cards, laying them out for the width the panel has, and
    /// starts the fetches its icons still need.
    fn set_cards(&mut self, text: &Text, grid: Grid, pending: Vec<PendingCard>) -> Task<Message> {
        // Folded by url: a page can show the same default icon on several rows, and
        // one download of it serves all of them. A card that already carries a
        // decoded buffer has nothing to fetch, and neither has one whose url an
        // earlier list decoded.
        let mut icons: Vec<(String, Vec<(usize, String)>)> = Vec::new();
        for (index, card) in pending.iter().enumerate() {
            let Some(url) = card.icon_url.as_deref().filter(|url| !url.is_empty()) else {
                continue;
            };
            if card.icon.is_some() || cached_icon(url).is_some() {
                continue;
            }
            let id = card.id.clone();
            match icons.iter_mut().find(|(existing, _)| existing == url) {
                Some((_, rows)) => rows.push((index, id)),
                None => icons.push((url.to_string(), vec![(index, id)])),
            }
        }

        let mut cards: Vec<ContentCard> = pending
            .into_iter()
            .map(|card| {
                let favorited = favorited(&self.session, &card.id);
                finish_card(text.catalog, favorited, card)
            })
            .collect();
        let height = if cards.is_empty() {
            // Nothing to place: give the placeholder the room the grid would have
            // taken, so it sits where the cards would have been.
            (self.panel_height - TITLE_BAR_HEIGHT).max(0.0)
        } else {
            layout(&mut cards, self.grid_width, grid.card_height())
        };

        self.open_grid = Some(grid);
        let view = self.grid_mut(grid);
        view.cards = cards;
        view.height = height;

        load_icons(grid, icons)
    }

    fn grid_mut(&mut self, grid: Grid) -> &mut GridView {
        match grid {
            Grid::Saves => &mut self.saves,
            Grid::LocalMods => &mut self.local_mods,
            Grid::LocalResourcePacks => &mut self.local_resourcepacks,
            Grid::Remote => &mut self.remote,
        }
    }

    /// Makes `grid` the one on screen and re-lays it out: a grid loaded while
    /// another list was open still carries the positions it was given at the old
    /// panel width.
    fn show_grid(&mut self, grid: Grid) {
        self.open_grid = Some(grid);
        self.relayout();
    }

    /// Re-runs the open grid's layout, which a resize and a panel opening both
    /// need.
    fn relayout(&mut self) {
        let Some(grid) = self.open_grid else {
            return;
        };
        let (width, panel_height) = (self.grid_width, self.panel_height);
        let view = self.grid_mut(grid);
        let height = if view.cards.is_empty() {
            (panel_height - TITLE_BAR_HEIGHT).max(0.0)
        } else {
            layout(&mut view.cards, width, grid.card_height())
        };
        self.grid_mut(grid).height = height;
    }

    /// `sync-instance`: the list the overlay follows moved, so the old one's
    /// targets go and the remote icons stay — a `cdn.modrinth.com` url belongs to
    /// no instance, while a `data:` url is read out of one.
    pub(crate) fn sync_instance(&mut self, instance: &str) -> bool {
        if self.session.instance_id == instance {
            return false;
        }
        self.session.instance_id = instance.to_string();
        self.session.targets.clear();
        ICONS.with(|icons| {
            icons
                .borrow_mut()
                .retain(|url, _| !url.starts_with("data:"))
        });
        true
    }

    /// Favourites, updated optimistically and rolled back if the write fails.
    fn toggle_favorite(&mut self, id: &str) {
        let Some(CardTarget::Remote { platform, id }) = self.session.targets.get(id).cloned()
        else {
            return;
        };
        let kind = self.session.kind.key();
        let key = favorite_key(platform.key(), kind, &id);
        let added = !self.session.favorites.contains(&key);
        if added {
            self.session.favorites.insert(key.clone());
        } else {
            self.session.favorites.remove(&key);
        }
        let write = if added {
            content::favorites::add_favorite(platform.key().into(), kind.into(), id.clone())
        } else {
            content::favorites::remove_favorite(platform.key().into(), kind.into(), id.clone())
        };
        if let Err(error) = write {
            log::error!("failed to write favorites: {error}");
            if added {
                self.session.favorites.remove(&key);
            } else {
                self.session.favorites.insert(key);
            }
        }
        self.refresh_favorite_flags();
    }

    /// Puts the favourites as they are now into the remote grid.
    /// `select-card`: the project's page opens empty and fills when its fetch
    /// lands, so a second card pressed before the first answered is not overridden.
    fn open_detail(&mut self, id: String) -> Task<Message> {
        use crate::overlays::content::detail::{self, Platform};

        self.cancel_detail_close();
        self.save_detail = None;
        self.open_save = None;
        self.session.detail = Some(OpenDetail {
            platform: self.session.platform,
            kind: self.session.kind,
            id: id.clone(),
            installed_files: Vec::new(),
        });
        self.detail = None;
        self.detail_installed = None;
        self.detail_loading = true;
        self.detail_sections.clear();
        self.detail_body_images.clear();
        self.detail_operating = false;
        self.detail_task_id = -1;
        self.detail_progress = 0.0;
        self.detail_progress_max = 0.0;
        self.detail_progress_text.clear();
        self.detail_seq += 1;
        let seq = self.detail_seq;
        let platform = Platform::from_key(self.session.platform.key());

        let owned = id.clone();
        let page = Task::perform(
            async move { detail::load(platform, &owned).await },
            move |result| Message::DetailLoaded {
                seq,
                result: Box::new(result),
            },
        );

        // The disk is asked separately: a project page is worth drawing before its
        // installed state is known, and a modpack has no folder to ask about.
        let installed = self.session.kind.content_kind().map(|kind| {
            let scope = content::remote::ContentScope::new(self.session.instance_id.clone(), kind);
            let api = remote_api(self.session.platform);
            let id = id.clone();

            Task::perform(
                async move {
                    let checked = content::remote::check_installed(&scope, api, &id).await;
                    let version = checked
                        .files
                        .first()
                        .and_then(|file| file.version.clone())
                        .unwrap_or_default();

                    (checked.installed, version, checked.files)
                },
                move |(installed, version, files)| Message::DetailInstalled {
                    seq,
                    installed,
                    version,
                    files,
                },
            )
        });

        match installed {
            Some(installed) => Task::batch([page, installed]),
            None => page,
        }
    }

    /// Re-reads the open save's details, which is what a parse landing while its
    /// panel is up has to do.
    fn refresh_save_detail(&mut self, text: crate::i18n::Lang) {
        if self.open_save.is_none() {
            return;
        }
        let icon = self
            .save_detail
            .as_ref()
            .filter(|detail| Some(&detail.folder) == self.open_save.as_ref())
            .and_then(|detail| detail.icon.clone());
        self.save_detail = self.build_save(text);
        if let Some(detail) = self.save_detail.as_mut()
            && detail.icon.is_none()
        {
            detail.icon = icon;
        }
    }

    fn refresh_favorite_flags(&mut self) {
        let session = &self.session;
        for card in &mut self.remote.cards {
            let Some(CardTarget::Remote { platform, id }) = session.targets.get(card.id.as_str())
            else {
                continue;
            };
            card.favorited = session.is_favorited(*platform, id);
        }
    }

    /// A local card's trash button: removes the file or directory and re-reads
    /// the list it came from.
    fn delete_local(&mut self, id: &str) -> Task<Message> {
        let grid = if self.local_mods.cards.iter().any(|card| card.id == id) {
            Grid::LocalMods
        } else if self
            .local_resourcepacks
            .cards
            .iter()
            .any(|card| card.id == id)
        {
            Grid::LocalResourcePacks
        } else {
            return Task::none();
        };
        let path = id.to_string();
        let target_path = path.clone();
        let instance = self.session.instance_id.clone();
        Task::perform(
            async move {
                let metadata = tokio::fs::metadata(&target_path).await;
                match metadata {
                    Ok(metadata) if metadata.is_dir() => tokio::fs::remove_dir_all(&target_path)
                        .await
                        .map_err(|e| e.to_string()),
                    Ok(_) => tokio::fs::remove_file(&target_path)
                        .await
                        .map_err(|e| e.to_string()),
                    Err(error) => Err(error.to_string()),
                }
            },
            move |outcome| {
                if let Err(error) = &outcome {
                    log::error!("failed to delete local content {path}: {error}");
                }
                Message::LocalDeleted {
                    instance: instance.clone(),
                    grid,
                    outcome,
                }
            },
        )
    }

    /// Re-asks the disk whether the open project is installed.
    pub(crate) fn refresh_installed(&mut self) -> Task<Message> {
        let Some(detail) = self.session.detail.clone() else {
            return Task::none();
        };
        let Some(kind) = detail.kind.content_kind() else {
            return Task::none();
        };
        let scope = content::remote::ContentScope::new(self.session.instance_id.clone(), kind);
        let api = remote_api(detail.platform);
        let id = detail.id.clone();
        let seq = self.detail_seq;
        self.detail_installed = None;
        Task::perform(
            async move {
                let checked = content::remote::check_installed(&scope, api, &id).await;
                let version = checked
                    .files
                    .first()
                    .and_then(|file| file.version.clone())
                    .unwrap_or_default();
                (checked.installed, version, checked.files)
            },
            move |(installed, version, files)| Message::DetailInstalled {
                seq,
                installed,
                version,
                files,
            },
        )
    }

    /// `open-path(id)`: a card's folder, revealed in the file manager.
    fn open_path(&mut self, id: &str) {
        let path = match self.session.targets.get(id) {
            Some(CardTarget::Path(path)) => Some(path.clone()),
            // A save's target is its folder name, not a path: the instance the
            // grid was read for is what turns it into one.
            Some(CardTarget::Save(folder)) => {
                content::saves::get_save_path(&self.session.instance_id, folder).ok()
            }
            _ => None,
        };
        let Some(path) = path else {
            return;
        };
        // The file manager opens with the file selected, which launching it would
        // not do.
        if let Err(error) = reveal_in_dir(&path) {
            log::warn!("failed to reveal {path}: {error}");
        }
    }

    /// `delete-save`, confirmed: the world goes and the list is re-read.
    fn confirm_delete_save(&mut self, shared: &mut Shared) -> Task<Message> {
        if self.deletion.folder.is_empty() {
            return Task::none();
        }
        self.deletion.deleting = true;
        shared.dialogs.open = Some(Dialog::DeleteSave);
        let folder = self.deletion.folder.clone();
        let instance = self.session.instance_id.clone();
        let target = instance.clone();
        let named = folder.clone();
        Task::perform(
            async move {
                content::saves::delete_save(&target, &folder)
                    .await
                    .map_err(|error| error.to_string())
            },
            move |outcome| Message::SaveDeleted {
                instance: instance.clone(),
                folder: named.clone(),
                outcome,
            },
        )
    }

    /// The Minecraft release list and the platform's categories, each asked for at
    /// most once per session.
    fn ensure_filters(&mut self, text: &Text) -> Task<Message> {
        let key = category_key(self.session.kind, self.session.platform);
        // An empty answer is how a failure was filed for this list, so it is
        // dropped and asked for again rather than kept as "this list has no
        // categories".
        if self.session.categories.get(&key).is_some_and(Vec::is_empty) {
            self.session.categories.remove(&key);
        }
        if self.session.versions_settled && self.session.version_options.is_empty() {
            self.session.versions_settled = false;
        }
        let want_categories = !self.session.categories.contains_key(&key)
            && !self.session.categories_pending.contains(&key);
        let want_versions = !self.session.versions_settled;
        if want_categories || want_versions {
            self.session.filters_failed = false;
        }
        let mut tasks = Vec::new();
        if want_categories {
            self.session.categories_pending.insert(key.clone());
            tasks.push(fetch_categories(
                key,
                self.session.kind,
                self.session.platform,
            ));
        }
        if want_versions {
            tasks.push(fetch_versions());
        }
        // The cache still has to be re-synced: every open lands the carousel on the
        // page holding the instance's own version, whatever page it was left on.
        self.sync_version_page();
        self.push_search(text);
        Task::batch(tasks)
    }

    /// The carousel opens on the page holding the selected version, so it starts at
    /// the instance's own version rather than at the newest release. Run when a
    /// remote list opens, never while paging.
    fn sync_version_page(&mut self) {
        let selected = self.session.form.versions.first().cloned();
        self.version_page = selected
            .and_then(|current| {
                self.session
                    .version_options
                    .iter()
                    .position(|option| *option == current)
            })
            .map(|index| index / VERSIONS_PER_PAGE)
            .unwrap_or(0);
    }

    /// Rebuilds the filter form: its rows, every chip's label, the carousel's page
    /// and offset.
    fn push_search(&mut self, text: &Text) {
        let catalog = text.catalog;
        let form = &self.session.form;
        let kind = self.session.kind;
        let platform = self.session.platform;

        self.search.placeholder = search_placeholder(catalog, kind).to_string();
        self.search.version_chips = self
            .session
            .version_options
            .iter()
            .map(|option| ChipView {
                value: option.clone(),
                // A version is not in any table; it reads as itself.
                label: option.clone(),
                selected: form.versions.iter().any(|chosen| chosen == option),
                accent: "minecraft-version",
            })
            .collect();

        let mut rows: Vec<FilterRowView> = Vec::new();
        if kind.has_loaders() {
            rows.push(FilterRowView {
                label: crate::i18n::content::content_text::loader_in(catalog),
                chips: ["fabric", "forge", "neoforge", "quilt"]
                    .iter()
                    .map(|key| ChipView {
                        value: (*key).to_string(),
                        label: loader_name(key).to_string(),
                        selected: form.loaders.iter().any(|loader| loader == key),
                        accent: key,
                    })
                    .collect(),
                paginated: false,
                height: FILTER_CHIP_HEIGHT,
            });
        }
        // A list whose release list never arrived has no version row at all,
        // rather than an empty carousel with its pagers disabled.
        self.search.version_row = if self.session.version_options.is_empty() {
            None
        } else {
            let index = rows.len();
            rows.push(FilterRowView {
                label: crate::i18n::content::content_text::version_in(catalog),
                // Empty on purpose: the carousel draws the whole track, which is
                // not a page's worth and so not what a row carries.
                chips: Vec::new(),
                paginated: true,
                height: FILTER_CAROUSEL_HEIGHT,
            });
            Some(index)
        };

        let mut categories: Vec<ChipView> = self
            .category_options()
            .iter()
            .map(|option| ChipView {
                value: option.value.clone(),
                label: chip_label(catalog, kind, platform, &option.label_key, &option.name),
                selected: form.categories.iter().any(|chosen| chosen == &option.value),
                accent: "",
            })
            .collect();
        categories.push(ChipView {
            value: "favorites".to_string(),
            label: crate::i18n::content::content_text::favorites_in(catalog).to_string(),
            selected: form.favorites_only,
            accent: "favorites",
        });
        rows.push(FilterRowView {
            label: crate::i18n::content::content_text::category_in(catalog),
            chips: categories,
            paginated: false,
            height: FILTER_CHIP_HEIGHT,
        });

        let available = self.rows_available();
        for row in &mut rows {
            if !row.paginated {
                row.height = filter_row_height_of(
                    available,
                    row.chips
                        .iter()
                        .map(|chip| estimate_chip_width(&chip.label)),
                );
            }
        }
        self.search.rows = rows;

        self.push_version();
        self.search.loading = !self.filters_ready();
        self.search.failed = self.session.filters_failed;
    }

    /// `filters-loading`: both answers are in, so the rows and the carousel's page
    /// are settled before the first visible frame.
    fn filters_ready(&self) -> bool {
        self.session.versions_settled
            && self
                .session
                .categories
                .contains_key(&category_key(self.session.kind, self.session.platform))
    }

    /// The width a row's chips wrap inside: the panel, less the form's own 48px of
    /// padding, the 8px each side of the rows, and the 62px the label and its gap
    /// take.
    fn rows_available(&self) -> f32 {
        (self.grid_width - 48.0 - 2.0 * FILTER_ROW_INSET - 62.0).max(0.0)
    }

    /// The category options the platform in use answered with. Empty until the
    /// request lands, and empty for good when it failed.
    fn category_options(&self) -> &[CategoryOption] {
        self.session
            .categories
            .get(&category_key(self.session.kind, self.session.platform))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    fn push_version(&mut self) {
        self.search.version_page = self.version_page;
        self.search.version_page_count = version_page_count(&self.session);
        self.search.version_offset = self.version_offset();
    }

    /// `version-offset`: the width of every chip before the page's first, each
    /// followed by the track's gap.
    fn version_offset(&self) -> f32 {
        let first = self.version_page * VERSIONS_PER_PAGE;
        self.search
            .version_chips
            .iter()
            .take(first)
            .map(|chip| estimate_chip_width(&chip.label) + VERSION_GAP)
            .sum()
    }

    /// Recomputes each row's height for the panel's width, which a resize changes
    /// and nothing else does.
    fn relayout_filters(&mut self) {
        let available = self.rows_available();
        let rows = &mut self.search.rows;
        for row in rows {
            let height = if row.paginated {
                FILTER_CAROUSEL_HEIGHT
            } else {
                filter_row_height_of(
                    available,
                    row.chips
                        .iter()
                        .map(|chip| estimate_chip_width(&chip.label)),
                )
            };
            if (row.height - height).abs() < 0.5 {
                continue;
            }
            row.height = height;
        }
    }

    fn toggle_chip(&mut self, text: &Text, value: &str) -> Task<Message> {
        let is_loader = ["fabric", "forge", "neoforge", "quilt"].contains(&value);
        let is_version = self
            .session
            .version_options
            .iter()
            .any(|option| option == value);
        let form = &mut self.session.form;
        if is_loader {
            toggle(&mut form.loaders, value);
        } else if is_version {
            toggle(&mut form.versions, value);
        } else if value == "favorites" {
            form.favorites_only = !form.favorites_only;
        } else {
            // Selecting a category clears the favourites filter.
            form.favorites_only = false;
            toggle(&mut form.categories, value);
        }
        self.push_search(text);
        self.run_search(text, 1)
    }

    /// One page of one list: from the cache when it has been seen, and from the
    /// platform when it has not.
    fn run_search(&mut self, text: &Text, page: usize) -> Task<Message> {
        // The request is identified, and every earlier request for this list is
        // invalidated, before anything else happens.
        self.session.form.page = page;
        let list = list_key(self.session.kind, self.session.platform.key());
        let request = request_key_of(&self.session, page);
        // The page the user picked is the page the bar shows *now*, before the
        // answer arrives; only the total comes from the result.
        self.session
            .pages
            .entry(list.clone())
            .or_insert((page, 0))
            .0 = page;
        let entry = self.session.lists.entry(list.clone()).or_default();
        entry.token += 1;
        let token = entry.token;

        // A new request clears the previous failure before the cache is consulted:
        // a cached page is a success, and a fresh request owns the loading state.
        self.remote_failed = false;
        self.remote_offline = false;

        // The cache is read *before* the loading flag is raised, so a page that has
        // been seen is drawn without the spinner a fresh request shows.
        let cached = self
            .session
            .lists
            .get(&list)
            .and_then(|entry| entry.cache.get(&request))
            .cloned();
        if let Some((cards, total)) = cached {
            return self.show_results(text, &list, self.session.platform, page, cards, total);
        }

        // The request is composed from a snapshot: the task runs on another thread
        // and may not reach the state.
        let platform = self.session.platform;
        let kind = self.session.kind;
        let form = self.session.form.clone();
        let generation = self.session.source_generation;
        self.remote_loading = true;
        self.push_pages();

        let reply_list = list.clone();
        Task::perform(
            async move { search(platform, kind, form).await },
            move |result| Message::Searched {
                list: reply_list.clone(),
                page,
                generation,
                token,
                result,
            },
        )
    }

    /// Applies one search's answer, which races the page the user may have moved to
    /// and the source they may have switched.
    fn searched(
        &mut self,
        text: &Text,
        list: String,
        page: usize,
        generation: u64,
        token: u64,
        result: Result<(Vec<BuiltCard>, usize), RequestFailure>,
    ) -> Task<Message> {
        // An answer for a request the user has paged (or switched) away from is
        // dropped, and dropped *before* it is cached. The list check covers the
        // source switch as well: its token belongs to a list that is no longer the
        // one on screen.
        let newest = self
            .session
            .lists
            .get(&list)
            .map(|entry| entry.token == token)
            .unwrap_or(false);
        if !newest || self.session.source_generation != generation || !self.list_is_open(&list) {
            return Task::none();
        }
        let platform = self.session.platform;
        let (cards, total) = match result {
            Ok(result) => result,
            Err(failure) => {
                log::error!("content search failed: {}", failure.message);
                // A failed request draws the failure placeholder and discards the
                // previous list's cards: leaving them up would show them under the
                // new source.
                self.session.targets.clear();
                self.session.pages.insert(list, (page, 0));
                let cards = self.set_cards(text, Grid::Remote, Vec::new());
                self.remote_loading = false;
                // A list the network could not reach has nothing to draw and no
                // page bar to draw it from, so the whole panel says so; anything
                // else is the grid's own failure block.
                match failure.kind {
                    FailureKind::Network => self.remote_offline = true,
                    FailureKind::Other => self.remote_failed = true,
                }
                self.push_pages();
                return cards;
            }
        };
        // The *unfiltered* page is cached: the favourites chip filters what is
        // drawn, not what was requested.
        let request = request_key_of(&self.session, page);
        self.session
            .lists
            .entry(list.clone())
            .or_default()
            .cache
            .insert(request, (cards.clone(), total));
        self.show_results(text, &list, platform, page, cards, total)
    }

    /// Whether `list` is the remote list on screen. A local source has no remote
    /// list, even though `platform` still names the last remote one.
    fn list_is_open(&self, list: &str) -> bool {
        self.session.source != "local"
            && list_key(self.session.kind, self.session.platform.key()) == list
    }

    /// Draws a page of results — from the cache or straight off the wire.
    fn show_results(
        &mut self,
        text: &Text,
        list: &str,
        platform: Platform,
        page: usize,
        cards: Vec<BuiltCard>,
        total: usize,
    ) -> Task<Message> {
        if !self.list_is_open(list) {
            return Task::none();
        }
        // The favourites chip narrows what is drawn, against the favourites as they
        // are now; the page itself, and the hit count its page numbers come from,
        // are untouched.
        let cards: Vec<BuiltCard> = if self.session.form.favorites_only {
            cards
                .into_iter()
                .filter(|built| match &built.target {
                    CardTarget::Remote { platform, id } => self.session.is_favorited(*platform, id),
                    _ => true,
                })
                .collect()
        } else {
            cards
        };
        let total_pages = total.div_ceil(page_size(platform)).max(1);
        self.session.targets.clear();
        for built in &cards {
            if let CardTarget::Remote { id, .. } = &built.target {
                self.session
                    .targets
                    .insert(id.clone(), built.target.clone());
            }
        }
        self.session
            .pages
            .insert(list.to_string(), (page, total_pages));
        self.remote_loading = false;
        self.remote_failed = false;
        self.remote_offline = false;
        let ids: Vec<String> = cards
            .iter()
            .filter_map(|built| match &built.target {
                CardTarget::Remote { id, .. } => Some(id.clone()),
                _ => None,
            })
            .collect();
        let drawn = self.set_cards(
            text,
            Grid::Remote,
            cards.into_iter().map(|built| built.card).collect(),
        );
        self.push_pages();
        // A page whose translations are already cached gets them in the same frame;
        // the rest arrive later and are substituted then.
        self.apply_translations();
        Task::batch([drawn, self.ensure_translations(text, platform, ids)])
    }

    /// Fetches the translated descriptions of the projects now on screen, for the
    /// ids that are not cached yet.
    fn ensure_translations(
        &self,
        text: &Text,
        platform: Platform,
        ids: Vec<String>,
    ) -> Task<Message> {
        if !chinese_locale(text.locale) {
            return Task::none();
        }
        let mut seen = HashSet::new();
        let missing: Vec<String> = ids
            .into_iter()
            .filter(|id| {
                !id.is_empty()
                    && !self
                        .session
                        .translations
                        .contains_key(&translation_key(platform, id))
                    && seen.insert(id.clone())
            })
            .collect();
        if missing.is_empty() {
            return Task::none();
        }

        Task::perform(
            async move {
                let answer = match platform {
                    Platform::Modrinth => modrinth::get_project_translations(&missing)
                        .await
                        .map_err(|error| error.to_string()),
                    Platform::CurseForge => {
                        let ids: Vec<i64> =
                            missing.iter().filter_map(|id| id.parse().ok()).collect();
                        curseforge::get_mod_translations(&ids)
                            .await
                            .map_err(|error| error.to_string())
                    }
                };
                let Ok(answer) = answer else {
                    log::warn!("failed to fetch the translated descriptions");
                    return Vec::new();
                };
                // `[{ project_id, translated }]`, or `[{ modid, translated }]` for
                // CurseForge. A project the mirror has no translation for is simply
                // absent.
                let mut found: Vec<(String, String)> = Vec::new();
                for entry in answer.as_array().map(Vec::as_slice).unwrap_or_default() {
                    let id = entry
                        .get("project_id")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .or_else(|| {
                            entry
                                .get("modid")
                                .and_then(Value::as_i64)
                                .map(|id| id.to_string())
                        });
                    let translated = entry.get("translated").and_then(Value::as_str);
                    if let (Some(id), Some(translated)) = (id, translated)
                        && !translated.is_empty()
                    {
                        found.push((id, translated.to_string()));
                    }
                }
                found
            },
            move |found| Message::Translations { platform, found },
        )
    }

    /// Substitutes the translations that have arrived into what is on screen: the
    /// remote grid's cards in place, so each keeps its icon and its hover.
    fn apply_translations(&mut self) {
        let platform = self.session.platform;
        for card in &mut self.remote.cards {
            let Some(translated) = self
                .session
                .translations
                .get(&translation_key(platform, card.id.as_str()))
            else {
                continue;
            };
            if card.description == *translated {
                continue;
            }
            card.description.clone_from(translated);
        }
    }

    /// Writes this list's page bar: the numbered cells the bar draws.
    fn push_pages(&mut self) {
        let (page, total_pages) = self.page();
        self.pages = pagination_pages(total_pages, page);
    }

    /// Files one folded icon fetch into the rows that asked for it, if those rows
    /// are still the cards that asked.
    fn place_icon(&mut self, grid: Grid, rows: &[(usize, String)], image: Option<PendingImage>) {
        // The same grid a resize is allowed to re-lay out; a different one means the
        // panel moved on and these rows belong to something else now.
        if self.open_grid != Some(grid) {
            return;
        }
        let icon = image.and_then(resolve_icon).or_else(unknown_icon);
        let view = self.grid_mut(grid);
        for (index, id) in rows {
            let Some(card) = view.cards.get_mut(*index) else {
                continue;
            };
            if card.id != *id {
                continue;
            }
            card.icon.clone_from(&icon);
            card.icon_loading = false;
        }
    }

    /// Redraws the page the overlay shows when a parse of its kind lands.
    ///
    /// Only the open one: a grid is laid out at the width of the panel showing it,
    /// and projecting into a closed one would take over the grid a window resize
    /// re-lays out.
    fn repanel(&mut self, text: &Text, instance: &str, grid: Grid) -> Task<Message> {
        if instance != self.session.instance_id {
            return Task::none();
        }
        if self.panel.and_then(Panel::grid) != Some(grid) {
            return Task::none();
        }
        self.project_local(text, grid)
    }

    /// Starts a parse of one local kind. `deduped` is [`Content::ensure`]'s case —
    /// it runs on every game screen apply, so a search keystroke must not start a
    /// second parse over the same folder; a write passes `false`.
    fn start_parse(&mut self, instance: &str, grid: Grid, deduped: bool) -> Option<Task<Message>> {
        if !grid.local() {
            return None;
        }
        let key = (instance.to_string(), grid);
        // A fresh entry answers on its own, and so does one already being parsed. A
        // refresh is exempt from the first because it has just invalidated the
        // entry on purpose — that is the whole of what it is for.
        if deduped && (self.cache.fresh(instance, grid) || self.cache.is_running(&key)) {
            return None;
        }
        let seq = {
            let next = self.cache.seq.entry(key.clone()).or_default();
            *next += 1;
            *next
        };
        *self.cache.inflight.entry(key).or_default() += 1;

        let parsed_instance = instance.to_string();
        let reply_instance = parsed_instance.clone();
        Some(Task::perform(
            async move { parse(&parsed_instance, grid).await },
            move |lists| Message::Parsed {
                instance: reply_instance.clone(),
                grid,
                seq,
                lists: Arc::new(lists),
            },
        ))
    }
}

/// Whether the card `id` names a project the launcher has favourited.
fn favorited(session: &ContentSession, id: &str) -> bool {
    match session.targets.get(id) {
        Some(CardTarget::Remote { platform, id }) => session.is_favorited(*platform, id),
        _ => false,
    }
}

/// `initialize_list`: the loader and version a list opens on, seeded from the
/// instance's runtime, once per instance.
fn initialize_list(session: &mut ContentSession, list: &str, runtime: &instance::InstanceRuntime) {
    let key = format!(
        "{}|{}",
        runtime
            .mod_loader_type
            .as_ref()
            .map(|loader| loader.to_string())
            .unwrap_or_default(),
        runtime.minecraft
    );
    let entry = session.lists.entry(list.to_string()).or_default();
    if entry.initialized_for.as_deref() == Some(key.as_str()) {
        return;
    }
    entry.initialized_for = Some(key);
    if session.kind.has_loaders()
        && let Some(loader) = &runtime.mod_loader_type
    {
        // `ModLoaderType` displays as "Fabric"/"NeoForge"; the API and the chips
        // use the lower-case key.
        session.form.loaders.push(loader.to_string().to_lowercase());
    }
    if !runtime.minecraft.is_empty() {
        session.form.versions.push(runtime.minecraft.clone());
    }
}

/// Reads `instance.toml` on the runtime, since the remote lists are seeded from
/// it. An instance that cannot be read seeds nothing.
async fn instance_runtime(instance: &str) -> instance::InstanceRuntime {
    instance::get_instance_by_id(instance)
        .await
        .map(|instance| instance.config.runtime)
        .unwrap_or_default()
}

/// The runtime read one source switch is waiting for.
fn read_runtime(generation: u64, instance: &str) -> Task<Message> {
    let instance = instance.to_string();
    Task::perform(
        async move { instance_runtime(&instance).await },
        move |runtime| Message::Runtime {
            generation,
            runtime,
        },
    )
}

/// Lays the cards out and returns the grid's height. `CardGrid` groups the cards
/// by `y` and draws each group as a row, so the placement is still computed here
/// and the iced grid only reads it.
fn layout(cards: &mut [ContentCard], grid_width: f32, card_height: f32) -> f32 {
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
fn filter_row_height_of(available: f32, widths: impl Iterator<Item = f32>) -> f32 {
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

/// A chip's width, estimated from its label: iced shapes text during layout and
/// publishes no width back, so [`CHIP_CHAR_WIDTH`] stands in for the shaping.
/// The content crate's own spelling of a platform, which its remote calls take.
fn remote_api(platform: Platform) -> content::remote::RemotePlatform {
    match platform {
        Platform::Modrinth => content::remote::RemotePlatform::Modrinth,
        Platform::CurseForge => content::remote::RemotePlatform::CurseForge,
    }
}

fn estimate_chip_width(label: &str) -> f32 {
    crate::graphics::layout::estimated_text_width(label, 12.0) + 2.0 * CHIP_PADDING_X
}

/// The page bar: numbered cells with an ellipsis on either side of a long run, and
/// no ellipsis at all up to 15 pages.
fn pagination_pages(total: usize, current: usize) -> Vec<PageCell> {
    let number = |page: usize| PageCell {
        text: page.to_string(),
        page: page as i32,
    };
    let ellipsis = || PageCell {
        text: "…".to_string(),
        page: -1,
    };
    let mut pages = Vec::new();
    if total <= 15 {
        (1..=total).for_each(|page| pages.push(number(page)));
    } else if current <= 7 {
        (1..=13).for_each(|page| pages.push(number(page)));
        pages.push(ellipsis());
        pages.push(number(total));
    } else if current >= total - 6 {
        pages.push(number(1));
        pages.push(ellipsis());
        (total - 12..=total).for_each(|page| pages.push(number(page)));
    } else {
        pages.push(number(1));
        pages.push(ellipsis());
        (current - 5..=current + 5).for_each(|page| pages.push(number(page)));
        pages.push(ellipsis());
        pages.push(number(total));
    }
    pages
}

/// The key one list's page state is filed under. It is the *source*
/// (`"local" | "modrinth" | "curseforge"`), not the platform: the local lists have
/// no platform of their own.
fn list_key(kind: RemoteKind, source: &str) -> String {
    format!("{}:{}", kind.key(), source)
}

/// `(1, 0)` for a list that has not searched yet, which hides its page bar.
fn pages_of(
    pages: &HashMap<String, (usize, usize)>,
    kind: RemoteKind,
    source: &str,
) -> (usize, usize) {
    pages
        .get(&list_key(kind, source))
        .copied()
        .unwrap_or((1, 0))
}

/// How many pages the carousel holds.
fn version_page_count(session: &ContentSession) -> usize {
    session.version_options.len().div_ceil(VERSIONS_PER_PAGE)
}

fn version_order(id: &str) -> (u32, u32, u32) {
    let mut parts = id.split('.').map(|part| part.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// What one request is identified by, and it has to cover everything the request
/// carries and nothing it does not. The favourites chip is not in it: it filters
/// what comes back, it does not change what is asked for.
fn request_key_of(session: &ContentSession, page: usize) -> String {
    request_key(session.kind, session.platform, page, &session.form)
}

fn request_key(kind: RemoteKind, platform: Platform, page: usize, form: &SearchForm) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        kind.key(),
        platform.key(),
        page,
        form.query.trim(),
        form.loaders.join(","),
        form.versions.join(","),
        form.categories.join(","),
    )
}

fn toggle(list: &mut Vec<String>, value: &str) {
    match list.iter().position(|item| item == value) {
        Some(index) => {
            list.remove(index);
        }
        None => list.push(value.to_string()),
    }
}

/// The cache's name for a project's translated description, keyed so the two
/// platforms' ids cannot collide.
fn translation_key(platform: Platform, id: &str) -> String {
    format!("{}:{id}", platform.key())
}

/// Chinese is the only locale a translation is asked for in.
fn chinese_locale(locale: &str) -> bool {
    resolve_locale(locale).starts_with("zh")
}

// ---------------------------------------------------------------- projection --

/// Turns a pending card into the one the grid draws: its icon from the buffer,
/// from an earlier decode of the same url, or the bundled fallback; its tags
/// resolved against the catalogue.
fn finish_card(catalog: Lang, favorited: bool, card: PendingCard) -> ContentCard {
    let tags: Vec<CardTag> = card
        .tags
        .into_iter()
        .map(|tag| finish_tag(catalog, tag))
        .collect();
    // Three sources, in order: the buffer this pass decoded, an earlier list's
    // decode of the same url, and — only once nothing is coming — the bundled
    // fallback. A card still waiting keeps an empty box instead, because the
    // fallback texture under the spinner would be a card claiming to have an icon
    // it does not have yet.
    let decoded = card.icon.is_some();
    let icon = card
        .icon
        .and_then(resolve_icon)
        .or_else(|| card.icon_url.as_deref().and_then(cached_icon));
    let icon_loading = !decoded && card.icon_url.is_some() && icon.is_none();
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
        action_kind: card.action_kind.to_string(),
        favorited,
        mod_disabled: card.mod_disabled,
        ..ContentCard::default()
    }
}

/// One tag as the card draws it. The words are resolved here because a `view`
/// cannot resolve strings per frame.
fn finish_tag(catalog: Lang, tag: PendingTag) -> CardTag {
    let (time_kind, hours, month, day, year) = tag.time.unwrap_or(("", 0, 0, 0, 0));
    let (label, text) = if tag.kind == "last-played" {
        (
            crate::i18n::content::content_text::last_played_in(catalog).to_string(),
            last_played(catalog, time_kind, hours, month, day, year),
        )
    } else if tag.kind.starts_with("game-mode-") || tag.kind == "command-enabled" {
        (String::new(), save_tag(catalog, &tag.kind).to_string())
    } else {
        (tag.label, tag.text)
    };

    CardTag {
        text,
        label,
        kind: tag.kind,
        time_kind: time_kind.to_string(),
        time_hours: hours,
        time_month: month,
        time_day: day,
        time_year: year,
    }
}

/// `ContentText.save-tag`: a save card's game-mode and cheats chips.
fn save_tag(catalog: Lang, kind: &str) -> &'static str {
    match kind {
        "game-mode-survival" => crate::i18n::content::content_text::survival_in(catalog),
        "game-mode-creative" => crate::i18n::content::content_text::creative_in(catalog),
        "game-mode-adventure" => crate::i18n::content::content_text::adventure_in(catalog),
        "game-mode-spectator" => crate::i18n::content::content_text::spectator_in(catalog),
        "command-enabled" => crate::i18n::content::content_text::cheats_in(catalog),
        _ => "",
    }
}

/// `GameTime.last-played`, over the parts [`relative_time`] produced.
fn last_played(catalog: Lang, kind: &str, hours: i32, month: i32, day: i32, year: i32) -> String {
    match kind {
        "just-now" => crate::i18n::game::game_time::just_now_in(catalog).to_string(),
        "hours-ago" if hours == 1 => {
            crate::i18n::game::game_time::n_1_hour_ago_in(catalog).to_string()
        }
        "hours-ago" => crate::i18n::fill(
            crate::i18n::game::game_time::hours_ago_in(catalog),
            &[&hours],
        ),
        "yesterday" => crate::i18n::game::game_time::yesterday_in(catalog).to_string(),
        "month-day" => crate::i18n::fill(
            crate::i18n::game::game_time::month_day_in(catalog),
            &[&month, &day],
        ),
        "year-month-day" => crate::i18n::fill(
            crate::i18n::game::game_time::month_day_year_in(catalog),
            &[&month, &day, &year],
        ),
        _ => crate::i18n::game::game_time::never_played_in(catalog).to_string(),
    }
}

/// Opens a URL in the user's browser.
fn open_url(url: &str) {
    if url.is_empty() {
        return;
    }
    if let Err(error) = open::that_detached(url) {
        log::warn!("failed to open {url}: {error}");
    }
}

/// `Data.LastPlayed` as the save details page prints it, in the local zone.
fn last_played_text(timestamp: u64) -> Option<String> {
    let millis = i64::try_from(timestamp).ok()?;
    let instant = chrono::DateTime::from_timestamp_millis(millis)?;
    Some(
        instant
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M")
            .to_string(),
    )
}

/// A save's last-played stamp as the parts `GameTime.last-played` formats. The
/// launch script stores the timestamp in milliseconds.
///
/// The game screen has the same projection; this is the content browser's half of
/// it.
fn relative_time(timestamp: Option<u64>) -> (&'static str, i32, i32, i32, i32) {
    let Some(date) =
        timestamp.and_then(|timestamp| Local.timestamp_millis_opt(timestamp as i64).single())
    else {
        return ("never", 0, 0, 0, 0);
    };
    let now = Local::now();

    if date.date_naive() == now.date_naive() {
        let hours = (now - date).num_hours().max(0);
        if hours < 1 {
            return ("just-now", 0, 0, 0, 0);
        }
        return ("hours-ago", hours as i32, 0, 0, 0);
    }
    if date.date_naive() == now.date_naive() - chrono::Duration::days(1) {
        return ("yesterday", 0, 0, 0, 0);
    }
    if date.year() == now.year() {
        return ("month-day", 0, date.month() as i32, date.day() as i32, 0);
    }
    (
        "year-month-day",
        0,
        date.month() as i32,
        date.day() as i32,
        date.year(),
    )
}

/// A save's card. Its icon is read by the projection rather than by the parse,
/// which needs the world's name and game mode but not its picture.
fn save_card(folder: &str, level: &LevelSummary, icon: Option<PendingImage>) -> PendingCard {
    let name = level.name.clone().unwrap_or_else(|| folder.to_string());
    let mut tags: Vec<PendingTag> = Vec::new();
    // The four names are words the user reads, so they are resolved in the card
    // rather than composed here: a string pushed from Rust would not follow a
    // language change.
    let game_mode = game_mode_key(level.game_type);
    if !game_mode.is_empty() {
        tags.push(translated_tag(game_mode));
    }
    if level.allow_commands {
        tags.push(translated_tag("command-enabled"));
    }
    if level.last_played.is_some() {
        let (kind, hours, month, day, year) = relative_time(level.last_played);
        tags.push(PendingTag {
            text: String::new(),
            label: String::new(),
            kind: "last-played".to_string(),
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
        action_kind: "file",
        ..PendingCard::default()
    }
}

/// The `ContentText.save-tag` key of a `Data.GameType` value: the four modes the
/// game has, and nothing for a number it does not know.
fn game_mode_key(game_type: Option<i32>) -> &'static str {
    match game_type {
        Some(0) => "game-mode-survival",
        Some(1) => "game-mode-creative",
        Some(2) => "game-mode-adventure",
        Some(3) => "game-mode-spectator",
        _ => "",
    }
}

/// A tag whose *text* is a word the user reads and the card has to resolve: the
/// saves' game-mode and cheats chips. Only the kind travels.
fn translated_tag(kind: &str) -> PendingTag {
    PendingTag {
        text: String::new(),
        label: String::new(),
        kind: kind.to_string(),
        time: None,
    }
}

/// The plain tags: a fill and a text, with no label of their own.
fn plain_tag(text: &str, kind: &str) -> PendingTag {
    PendingTag {
        text: text.to_string(),
        label: String::new(),
        kind: kind.to_string(),
        time: None,
    }
}

fn local_mod_card(mod_info: &ResolvedMod) -> PendingCard {
    let mut tags: Vec<PendingTag> = Vec::new();
    if mod_info.loader != ModLoader::Unknown {
        let key = loader_key(mod_info.loader);
        tags.push(plain_tag(&capitalize(key), &format!("loader-{key}")));
    }
    if let Some(version) = &mod_info.version {
        tags.push(plain_tag(version, "version"));
    }
    PendingCard {
        id: mod_info.path.to_string_lossy().to_string(),
        title: mod_info.name.clone(),
        subtitle: crate::i18n::command_palette::command_text::by().replace(
            "{}",
            &mod_info
                .authors
                .iter()
                .map(|author| author.name.as_str())
                .collect::<Vec<_>>()
                .join(","),
        ),
        has_subtitle: true,
        description: mod_info.description.clone().unwrap_or_default(),
        tags,
        // A local icon is a base64 data URL and an online one a plain URL; both
        // load the same way, and neither is fetched here — the cards go up and the
        // icons follow, so the list appears while they are still arriving.
        icon: None,
        icon_url: mod_info.icon.clone(),
        action_kind: "file",
        mod_disabled: mod_info.disabled,
        ..PendingCard::default()
    }
}

fn resourcepack_card(pack: &Resourcepack) -> PendingCard {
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
        tags.push(plain_tag(&range, "version"));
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
        action_kind: "file",
        ..PendingCard::default()
    }
}

fn loader_key(loader: ModLoader) -> &'static str {
    match loader {
        ModLoader::Fabric => "fabric",
        ModLoader::Forge => "forge",
        ModLoader::Quilt => "quilt",
        ModLoader::NeoForge => "neoforge",
        ModLoader::LiteLoader => "liteloader",
        ModLoader::Unknown => "",
    }
}

/// `fabric` → `Fabric`. A loader name is never translated.
fn capitalize(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

// -------------------------------------------------------------------- labels --

/// The loader names, never translated.
pub(crate) fn loader_name(key: &str) -> &str {
    match key {
        "fabric" => "Fabric",
        "forge" => "Forge",
        "neoforge" => "NeoForge",
        "quilt" => "Quilt",
        "liteloader" => "LiteLoader",
        other => other,
    }
}

/// `ContentText.search-placeholder`.
fn search_placeholder(catalog: Lang, kind: RemoteKind) -> &'static str {
    match kind {
        RemoteKind::Mods => crate::i18n::content::content_text::search_mods_in(catalog),
        RemoteKind::ResourcePacks => {
            crate::i18n::content::content_text::search_resource_packs_in(catalog)
        }
        RemoteKind::Packs => crate::i18n::content::content_text::search_modpacks_in(catalog),
    }
}

/// `ContentText.chip-label`: a category the catalogue does not know — the lists
/// answer with their own set, which grows — reads as the platform's own name for
/// it rather than as its slug.
fn chip_label(
    catalog: Lang,
    kind: RemoteKind,
    platform: Platform,
    key: &str,
    fallback: &str,
) -> String {
    if key == "favorites" {
        return crate::i18n::content::content_text::favorites_in(catalog).to_string();
    }
    if ["fabric", "forge", "neoforge", "quilt", "liteloader"].contains(&key) {
        return loader_name(key).to_string();
    }
    match category(catalog, kind, platform, key) {
        Some(label) => label.to_string(),
        None if fallback.is_empty() => key.to_string(),
        None => fallback.to_string(),
    }
}

/// `ContentText.category`'s table: every slug the catalogues carry a word for.
/// `(kind, platform, slug, context, english)`.
///
/// The table is data rather than a chain of `if`s because a lookup is what it is;
/// the context travels with the row so a translator's `msgctxt` stays stable.
// i18n-keys-begin: these are `ContentText.category` keys, not text a `view`
// draws — `category()` looks each one up in the catalogue when it is shown.
type CategoryText = fn(Lang) -> &'static str;
type Category = (&'static str, &'static str, &'static str, CategoryText);

const CATEGORIES: &[Category] = &[
    (
        "mods",
        "curseforge",
        "adventure-rpg",
        crate::i18n::content::category_mods_curseforge::adventure_rpg_in,
    ),
    (
        "mods",
        "curseforge",
        "armor-weapons-tools",
        crate::i18n::content::category_mods_curseforge::armor_tools_weapons_in,
    ),
    (
        "mods",
        "curseforge",
        "world-gen",
        crate::i18n::content::category_mods_curseforge::world_generation_in,
    ),
    (
        "mods",
        "curseforge",
        "technology",
        crate::i18n::content::category_mods_curseforge::technology_in,
    ),
    (
        "mods",
        "curseforge",
        "magic",
        crate::i18n::content::category_mods_curseforge::magic_in,
    ),
    (
        "mods",
        "curseforge",
        "storage",
        crate::i18n::content::category_mods_curseforge::storage_in,
    ),
    (
        "mods",
        "curseforge",
        "library-api",
        crate::i18n::content::category_mods_curseforge::library_api_in,
    ),
    (
        "mods",
        "curseforge",
        "map-information",
        crate::i18n::content::category_mods_curseforge::maps_info_in,
    ),
    (
        "mods",
        "curseforge",
        "utility-qol",
        crate::i18n::content::category_mods_curseforge::utility_qol_in,
    ),
    (
        "mods",
        "curseforge",
        "server-utility",
        crate::i18n::content::category_mods_curseforge::server_utility_in,
    ),
    (
        "mods",
        "curseforge",
        "mc-food",
        crate::i18n::content::category_mods_curseforge::food_in,
    ),
    (
        "mods",
        "curseforge",
        "performance",
        crate::i18n::content::category_mods_curseforge::performance_in,
    ),
    (
        "mods",
        "curseforge",
        "bug-fixes",
        crate::i18n::content::category_mods_curseforge::bug_fixes_in,
    ),
    (
        "mods",
        "curseforge",
        "redstone",
        crate::i18n::content::category_mods_curseforge::redstone_in,
    ),
    (
        "mods",
        "curseforge",
        "cosmetic",
        crate::i18n::content::category_mods_curseforge::cosmetic_in,
    ),
    (
        "mods",
        "curseforge",
        "mc-miscellaneous",
        crate::i18n::content::category_mods_curseforge::miscellaneous_in,
    ),
    (
        "mods",
        "curseforge",
        "education",
        crate::i18n::content::category_mods_curseforge::education_in,
    ),
    (
        "mods",
        "curseforge",
        "mc-addons",
        crate::i18n::content::category_mods_curseforge::addons_in,
    ),
    (
        "mods",
        "curseforge",
        "creativemode",
        crate::i18n::content::category_mods_curseforge::creative_mode_in,
    ),
    (
        "mods",
        "curseforge",
        "horror",
        crate::i18n::content::category_mods_curseforge::horror_in,
    ),
    (
        "mods",
        "modrinth",
        "adventure",
        crate::i18n::content::category_mods_modrinth::adventure_in,
    ),
    (
        "mods",
        "modrinth",
        "cursed",
        crate::i18n::content::category_mods_modrinth::cursed_in,
    ),
    (
        "mods",
        "modrinth",
        "decoration",
        crate::i18n::content::category_mods_modrinth::decoration_in,
    ),
    (
        "mods",
        "modrinth",
        "economy",
        crate::i18n::content::category_mods_modrinth::economy_in,
    ),
    (
        "mods",
        "modrinth",
        "equipment",
        crate::i18n::content::category_mods_modrinth::equipment_in,
    ),
    (
        "mods",
        "modrinth",
        "food",
        crate::i18n::content::category_mods_modrinth::food_in,
    ),
    (
        "mods",
        "modrinth",
        "game-mechanics",
        crate::i18n::content::category_mods_modrinth::game_mechanics_in,
    ),
    (
        "mods",
        "modrinth",
        "library",
        crate::i18n::content::category_mods_modrinth::library_in,
    ),
    (
        "mods",
        "modrinth",
        "magic",
        crate::i18n::content::category_mods_modrinth::magic_in,
    ),
    (
        "mods",
        "modrinth",
        "management",
        crate::i18n::content::category_mods_modrinth::management_in,
    ),
    (
        "mods",
        "modrinth",
        "minigame",
        crate::i18n::content::category_mods_modrinth::minigame_in,
    ),
    (
        "mods",
        "modrinth",
        "mobs",
        crate::i18n::content::category_mods_modrinth::mobs_in,
    ),
    (
        "mods",
        "modrinth",
        "optimization",
        crate::i18n::content::category_mods_modrinth::optimization_in,
    ),
    (
        "mods",
        "modrinth",
        "social",
        crate::i18n::content::category_mods_modrinth::social_in,
    ),
    (
        "mods",
        "modrinth",
        "storage",
        crate::i18n::content::category_mods_modrinth::storage_in,
    ),
    (
        "mods",
        "modrinth",
        "technology",
        crate::i18n::content::category_mods_modrinth::technology_in,
    ),
    (
        "mods",
        "modrinth",
        "transportation",
        crate::i18n::content::category_mods_modrinth::transportation_in,
    ),
    (
        "mods",
        "modrinth",
        "utility",
        crate::i18n::content::category_mods_modrinth::utility_in,
    ),
    (
        "mods",
        "modrinth",
        "worldgen",
        crate::i18n::content::category_mods_modrinth::world_generation_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "miscellaneous",
        crate::i18n::content::category_resourcepacks_curseforge::miscellaneous_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "traditional",
        crate::i18n::content::category_resourcepacks_curseforge::traditional_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "photo-realistic",
        crate::i18n::content::category_resourcepacks_curseforge::photorealistic_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "animated",
        crate::i18n::content::category_resourcepacks_curseforge::animated_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "steampunk",
        crate::i18n::content::category_resourcepacks_curseforge::steampunk_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "modern",
        crate::i18n::content::category_resourcepacks_curseforge::modern_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "mod-support",
        crate::i18n::content::category_resourcepacks_curseforge::mod_support_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "font-packs",
        crate::i18n::content::category_resourcepacks_curseforge::font_packs_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "data-packs",
        crate::i18n::content::category_resourcepacks_curseforge::data_packs_in,
    ),
    (
        "resourcepacks",
        "curseforge",
        "medieval",
        crate::i18n::content::category_resourcepacks_curseforge::medieval_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "combat",
        crate::i18n::content::category_resourcepacks_modrinth::combat_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "cursed",
        crate::i18n::content::category_resourcepacks_modrinth::cursed_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "decoration",
        crate::i18n::content::category_resourcepacks_modrinth::decoration_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "modded",
        crate::i18n::content::category_resourcepacks_modrinth::modded_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "realistic",
        crate::i18n::content::category_resourcepacks_modrinth::realistic_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "simplistic",
        crate::i18n::content::category_resourcepacks_modrinth::simplistic_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "themed",
        crate::i18n::content::category_resourcepacks_modrinth::themed_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "tweaks",
        crate::i18n::content::category_resourcepacks_modrinth::tweaks_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "utility",
        crate::i18n::content::category_resourcepacks_modrinth::utility_in,
    ),
    (
        "resourcepacks",
        "modrinth",
        "vanilla-like",
        crate::i18n::content::category_resourcepacks_modrinth::vanilla_like_in,
    ),
    (
        "packs",
        "curseforge",
        "tech",
        crate::i18n::content::category_packs_curseforge::technology_in,
    ),
    (
        "packs",
        "curseforge",
        "magic",
        crate::i18n::content::category_packs_curseforge::magic_in,
    ),
    (
        "packs",
        "curseforge",
        "sci-fi",
        crate::i18n::content::category_packs_curseforge::sci_fi_in,
    ),
    (
        "packs",
        "curseforge",
        "adventure-and-rpg",
        crate::i18n::content::category_packs_curseforge::adventure_rpg_in,
    ),
    (
        "packs",
        "curseforge",
        "exploration",
        crate::i18n::content::category_packs_curseforge::exploration_in,
    ),
    (
        "packs",
        "curseforge",
        "mini-game",
        crate::i18n::content::category_packs_curseforge::minigame_in,
    ),
    (
        "packs",
        "curseforge",
        "quests",
        crate::i18n::content::category_packs_curseforge::quests_in,
    ),
    (
        "packs",
        "curseforge",
        "hardcore",
        crate::i18n::content::category_packs_curseforge::hardcore_in,
    ),
    (
        "packs",
        "curseforge",
        "map-based",
        crate::i18n::content::category_packs_curseforge::map_based_in,
    ),
    (
        "packs",
        "curseforge",
        "small-light",
        crate::i18n::content::category_packs_curseforge::lightweight_in,
    ),
    (
        "packs",
        "curseforge",
        "extra-large",
        crate::i18n::content::category_packs_curseforge::extra_large_in,
    ),
    (
        "packs",
        "curseforge",
        "combat-pvp",
        crate::i18n::content::category_packs_curseforge::combat_pvp_in,
    ),
    (
        "packs",
        "curseforge",
        "multiplayer",
        crate::i18n::content::category_packs_curseforge::multiplayer_in,
    ),
    (
        "packs",
        "curseforge",
        "ftb-official-pack",
        crate::i18n::content::category_packs_curseforge::ftb_modpacks_in,
    ),
    (
        "packs",
        "curseforge",
        "skyblock",
        crate::i18n::content::category_packs_curseforge::skyblock_in,
    ),
    (
        "packs",
        "curseforge",
        "vanilla",
        crate::i18n::content::category_packs_curseforge::vanilla_plus_in,
    ),
    (
        "packs",
        "curseforge",
        "horror",
        crate::i18n::content::category_packs_curseforge::horror_in,
    ),
    (
        "packs",
        "curseforge",
        "expert",
        crate::i18n::content::category_packs_curseforge::expert_in,
    ),
    (
        "packs",
        "modrinth",
        "adventure",
        crate::i18n::content::category_packs_modrinth::adventure_in,
    ),
    (
        "packs",
        "modrinth",
        "challenging",
        crate::i18n::content::category_packs_modrinth::challenging_in,
    ),
    (
        "packs",
        "modrinth",
        "combat",
        crate::i18n::content::category_packs_modrinth::combat_in,
    ),
    (
        "packs",
        "modrinth",
        "kitchen-sink",
        crate::i18n::content::category_packs_modrinth::kitchen_sink_in,
    ),
    (
        "packs",
        "modrinth",
        "lightweight",
        crate::i18n::content::category_packs_modrinth::lightweight_in,
    ),
    (
        "packs",
        "modrinth",
        "magic",
        crate::i18n::content::category_packs_modrinth::magic_in,
    ),
    (
        "packs",
        "modrinth",
        "multiplayer",
        crate::i18n::content::category_packs_modrinth::multiplayer_in,
    ),
    (
        "packs",
        "modrinth",
        "optimization",
        crate::i18n::content::category_packs_modrinth::optimization_in,
    ),
    (
        "packs",
        "modrinth",
        "quests",
        crate::i18n::content::category_packs_modrinth::quests_in,
    ),
    (
        "packs",
        "modrinth",
        "technology",
        crate::i18n::content::category_packs_modrinth::technology_in,
    ),
];
// i18n-keys-end

/// The translated category name for `key`, if the table has one.
fn category(lang: Lang, kind: RemoteKind, platform: Platform, key: &str) -> Option<&'static str> {
    CATEGORIES
        .iter()
        .find(|(category_kind, category_platform, slug, _)| {
            *category_kind == kind.key() && *category_platform == platform.key() && *slug == key
        })
        .map(|(_, _, _, text)| text(lang))
}

// --------------------------------------------------------------------- icons --

thread_local! {
    /// Decoded icons, by URL. A card is rebuilt on every relayout, so without this
    /// a resize would re-make every icon on screen.
    static ICONS: std::cell::RefCell<HashMap<String, Handle>> =
        std::cell::RefCell::new(HashMap::new());
    /// The world a card shows when it has no icon of its own, decoded once.
    static UNKNOWN_ICON: std::cell::RefCell<Option<Handle>> =
        const { std::cell::RefCell::new(None) };
}

/// Fetches the icons a freshly delivered grid is still missing, dropping each one
/// in as it arrives, so a grid is on screen before a single icon has been fetched.
fn load_icons(grid: Grid, icons: Vec<(String, Vec<(usize, String)>)>) -> Task<Message> {
    if icons.is_empty() {
        return Task::none();
    }

    Task::stream(
        stream::iter(icons)
            .map(move |(url, rows)| async move {
                let image = fetch_icon(&url).await;
                Message::Icon { grid, rows, image }
            })
            .buffer_unordered(ICON_FETCH_CONCURRENCY),
    )
}

/// Fetches and decodes one icon: a local `data:` URL is decoded here, everything
/// else goes through `shared::http_cache`.
pub(crate) async fn fetch_icon(url: &str) -> Option<PendingImage> {
    let bytes = fetch_icon_bytes(url).await?;
    if let Some(image) = decode_icon(url, bytes) {
        return Some(image);
    }
    // The bytes did not decode. If they came off disk that may be the cache's fault
    // — a truncated write, or an entry left by a version that stored something else
    // — so ask the server once and give up if that fails too.
    let bytes = force_fetch_icon_bytes(url).await?;
    decode_icon(url, bytes)
}

pub(crate) async fn fetch_icon_bytes(url: &str) -> Option<Vec<u8>> {
    if url.is_empty() {
        return None;
    }
    match url.strip_prefix("data:") {
        Some(data) => decode_base64(data),
        None => shared::http_cache::fetch(url).await,
    }
}

/// [`fetch_icon_bytes`] for the reload path: a `data:` URL has nothing to refetch
/// for, because the payload is the URL.
async fn force_fetch_icon_bytes(url: &str) -> Option<Vec<u8>> {
    if url.starts_with("data:") {
        return None;
    }
    shared::http_cache::force_fetch(url).await
}

pub(crate) fn decode_icon(url: &str, bytes: Vec<u8>) -> Option<PendingImage> {
    let (width, height, rgba) = decode_to_rgba(&bytes)?;
    Some(PendingImage {
        key: url.to_string(),
        width,
        height,
        rgba,
    })
}

/// Builds the handle, memoised by key: a card is rebuilt on every relayout, so
/// without this a resize would re-make every icon on screen.
pub(crate) fn resolve_icon(image: PendingImage) -> Option<Handle> {
    if let Some(cached) = cached_icon(&image.key) {
        return Some(cached);
    }
    let built = Handle::from_rgba(image.width, image.height, image.rgba);
    ICONS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= DECODED_IMAGE_LIMIT {
            // A flush rather than a selective eviction: a `HashMap` has no order to
            // evict from the back of, and guessing wrong would blank an icon that is
            // on screen. The disk cache makes it a re-decode, not a round-trip.
            cache.clear();
        }
        cache.insert(image.key, built.clone());
    });
    Some(built)
}

/// The icon at `url`, if some earlier list already fetched and decoded it.
pub(crate) fn cached_icon(url: &str) -> Option<Handle> {
    if url.is_empty() {
        return None;
    }
    ICONS.with(|cache| cache.borrow().get(url).cloned())
}

/// The card icon a save, mod, resource pack or pack falls back to, rather than an
/// empty box. Decoded on first use and kept.
pub(crate) fn unknown_icon() -> Option<Handle> {
    if let Some(cached) = UNKNOWN_ICON.with(|cached| cached.borrow().clone()) {
        return Some(cached);
    }
    let bytes = crate::assets::UNKNOWN_SERVER_WEBP;
    let (width, height, rgba) = decode_to_rgba(bytes)?;
    let built = Handle::from_rgba(width, height, rgba);
    UNKNOWN_ICON.with(|cached| *cached.borrow_mut() = Some(built.clone()));
    Some(built)
}

/// `image/png;base64,AAAA…` — the part of a `data:` URL after `data:`.
///
/// The `content` crate emits two paddings — `STANDARD` for a save's icon and
/// `STANDARD_NO_PAD` for a mod's or a resource pack's — so both are accepted.
fn decode_base64(data: &str) -> Option<Vec<u8>> {
    let (meta, payload) = data.split_once(',')?;
    if !meta.contains("base64") {
        return None;
    }
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(payload.trim())
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(payload.trim()))
        .ok()
}

fn decode_to_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some((width, height, rgba.into_raw()))
}

// -------------------------------------------------------------- local cache --

/// One list, parsed and timestamped.
struct Cached<T> {
    data: Arc<Vec<T>>,
    at: Instant,
}

/// One instance's three lists. A kind is `None` until it has been parsed once,
/// which is what tells "nothing loaded yet" from "parsed, and there is none".
#[derive(Default)]
struct InstanceContent {
    saves: Option<Cached<(String, LevelSummary)>>,
    mods: Option<Cached<ResolvedMod>>,
    resourcepacks: Option<Cached<Resourcepack>>,
}

impl InstanceContent {
    fn parsed_at(&self, grid: Grid) -> Option<Instant> {
        match grid {
            Grid::Saves => self.saves.as_ref().map(|cached| cached.at),
            Grid::LocalMods => self.mods.as_ref().map(|cached| cached.at),
            Grid::LocalResourcePacks => self.resourcepacks.as_ref().map(|cached| cached.at),
            Grid::Remote => None,
        }
    }
}

/// The parsed lists, by instance, with the bookkeeping that keeps a parse from
/// landing out of order.
#[derive(Default)]
struct LocalCache {
    instances: HashMap<String, InstanceContent>,
    /// How many parses of each kind are running; a panel's spinner is true while
    /// its own kind is out.
    inflight: HashMap<(String, Grid), usize>,
    /// The parse number handed to each started parse. A result whose number has
    /// been overtaken is dropped rather than filed, which is what stops a re-parse
    /// started after an install from losing to the parse already running.
    seq: HashMap<(String, Grid), u64>,
}

impl LocalCache {
    fn saves(&self, instance: &str) -> Option<Arc<Vec<(String, LevelSummary)>>> {
        self.instances
            .get(instance)
            .and_then(|entry| entry.saves.as_ref())
            .map(|cached| Arc::clone(&cached.data))
    }

    /// The instance's mods, jar-in-jar ones already filtered out — the store
    /// decides what a mod is, so no panel has to repeat the rule.
    fn mods(&self, instance: &str) -> Option<Arc<Vec<ResolvedMod>>> {
        self.instances
            .get(instance)
            .and_then(|entry| entry.mods.as_ref())
            .map(|cached| Arc::clone(&cached.data))
    }

    fn resourcepacks(&self, instance: &str) -> Option<Arc<Vec<Resourcepack>>> {
        self.instances
            .get(instance)
            .and_then(|entry| entry.resourcepacks.as_ref())
            .map(|cached| Arc::clone(&cached.data))
    }

    /// Whether the cache still answers for this kind without going to the disk.
    /// This is the only place [`CACHE_TTL`] is read, which is what lets the
    /// accessors hand out a stale list rather than nothing.
    fn fresh(&self, instance: &str, grid: Grid) -> bool {
        self.instances
            .get(instance)
            .and_then(|entry| entry.parsed_at(grid))
            .is_some_and(|at| at.elapsed() < CACHE_TTL)
    }

    fn parsing(&self, instance: &str, grid: Grid) -> bool {
        self.inflight
            .get(&(instance.to_string(), grid))
            .is_some_and(|count| *count > 0)
    }

    fn is_running(&self, key: &(String, Grid)) -> bool {
        self.inflight.get(key).is_some_and(|count| *count > 0)
    }

    fn forget(&mut self, instance: &str, grid: Grid) {
        let Some(entry) = self.instances.get_mut(instance) else {
            return;
        };
        match grid {
            Grid::Saves => entry.saves = None,
            Grid::LocalMods => entry.mods = None,
            Grid::LocalResourcePacks => entry.resourcepacks = None,
            Grid::Remote => {}
        }
    }

    fn file_parsed(&mut self, instance: &str, parsed: Parsed) {
        let entry = self.instances.entry(instance.to_string()).or_default();
        let at = Instant::now();
        match parsed {
            Parsed::Saves(mut data) => {
                // By folder, so the panel's list is in a stable order.
                data.sort_by(|(left, _), (right, _)| left.cmp(right));
                entry.saves = Some(Cached {
                    data: Arc::new(data),
                    at,
                });
            }
            Parsed::Mods(data) => {
                entry.mods = Some(Cached {
                    data: Arc::new(data),
                    at,
                });
            }
            Parsed::ResourcePacks(data) => {
                entry.resourcepacks = Some(Cached {
                    data: Arc::new(data),
                    at,
                });
            }
        }
    }

    /// Files `parsed` and reports back whether it was still the newest one. A parse
    /// that has been overtaken is dropped: the one that replaced it read the folder
    /// later, so it is the one that saw what is actually on disk.
    fn land(&mut self, instance: &str, grid: Grid, seq: u64) -> bool {
        let key = (instance.to_string(), grid);
        let current = self.seq.get(&key).copied();
        if let Some(count) = self.inflight.get_mut(&key) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.inflight.remove(&key);
            }
        }
        current == Some(seq)
    }
}

/// Reads one kind off the disk. Everything that can block does.
async fn parse(instance: &str, grid: Grid) -> Parsed {
    match grid {
        // Gzip and NBT parsing is blocking, so it runs on the blocking pool.
        Grid::Saves => {
            let levels = crate::support::runtime::spawn_blocking({
                let instance = instance.to_string();
                move || {
                    content::saves::get_all_levels(&instance).map(|levels| {
                        levels
                            .into_iter()
                            .map(|(folder, root)| (folder, content::saves::summarize_level(&root)))
                            .collect::<Vec<_>>()
                    })
                }
            })
            .await
            // The aborted-or-panicked task and the failed read carry different
            // error types, so they are logged separately rather than chained.
            .map(|result| {
                result.unwrap_or_else(|error| {
                    log::warn!("The saves of {instance} could not be read: {error}");
                    Vec::new()
                })
            })
            .unwrap_or_else(|error| {
                log::warn!("Reading the saves of {instance} did not run: {error}");
                Vec::new()
            });
            Parsed::Saves(levels)
        }
        // Jar-in-jar mods are hidden here rather than in each projection: they are
        // one entry inside another mod's jar, not a file of their own.
        Grid::LocalMods => Parsed::Mods(
            content::remote::mods::parse_mods(instance)
                .await
                .into_iter()
                .filter(|mod_info| !mod_info.embedded)
                .collect(),
        ),
        Grid::LocalResourcePacks => Parsed::ResourcePacks(
            content::remote::resourcepacks::parse_resourcepacks(instance).await,
        ),
        // Not a local list; nothing ever asks.
        Grid::Remote => Parsed::Mods(Vec::new()),
    }
}

// ------------------------------------------------------------------ requests --

/// The Minecraft release list, newest first. Settles either way: a failure is the
/// panel's own to show, not a reason to wait for an answer that is not coming.
fn fetch_versions() -> Task<Message> {
    Task::perform(
        async {
            match install::get_minecraft_version_list().await {
                Ok(manifest) => {
                    let mut options: Vec<String> = manifest
                        .versions
                        .iter()
                        .filter(|version| version.r#type == "release")
                        .map(|version| version.id.clone())
                        .collect();
                    // The ids sort the same way as `releaseTime` descending for the
                    // release line.
                    options.sort_by_key(|id| std::cmp::Reverse(version_order(id)));
                    options.dedup();
                    Some(options)
                }
                Err(error) => {
                    log::warn!(
                        "failed to fetch the Minecraft version list for the filter: {error}"
                    );
                    None
                }
            }
        },
        |options| Message::Versions { options },
    )
}

/// The categories of the list on screen. A failure is remembered as an empty answer
/// for that list, so the panel shows its failure face instead of waiting.
fn fetch_categories(key: String, kind: RemoteKind, platform: Platform) -> Task<Message> {
    let reply_key = key.clone();
    Task::perform(
        async move {
            let answer = match platform {
                Platform::Modrinth => modrinth::get_categories()
                    .await
                    .map_err(|error| error.to_string()),
                Platform::CurseForge => curseforge::get_categories(kind.curseforge_class())
                    .await
                    .map_err(|error| error.to_string()),
            };
            match answer {
                Ok(answer) => parse_categories(kind, platform, &answer),
                Err(error) => {
                    log::warn!("failed to fetch the category list for the filter: {error}");
                    None
                }
            }
        },
        move |options| Message::Categories {
            key: reply_key.clone(),
            options,
        },
    )
}

/// The categories one answer offers, in the order the list shows them. `None` when
/// the answer does not carry a list at all, which is what a request that failed on
/// the way looks like from here.
fn parse_categories(
    kind: RemoteKind,
    platform: Platform,
    answer: &Value,
) -> Option<Vec<CategoryOption>> {
    match platform {
        Platform::Modrinth => {
            let tags = answer.as_array()?;
            // A resource pack's resolutions are the other facet its list filters by,
            // and Modrinth files them under the same tag endpoint; they go after the
            // categories, which is where the list reads them.
            let mut headers = vec!["categories"];
            if kind == RemoteKind::ResourcePacks {
                headers.push("resolutions");
            }
            let mut options = Vec::new();
            for header in headers {
                options.extend(
                    tags.iter()
                        .filter(|tag| {
                            tag.get("project_type").and_then(Value::as_str)
                                == Some(kind.modrinth_type())
                        })
                        .filter(|tag| tag.get("header").and_then(Value::as_str) == Some(header))
                        .filter_map(|tag| {
                            // A Modrinth tag's name is its slug; the catalogue has
                            // the words for the ones it knows.
                            let name = tag.get("name").and_then(Value::as_str)?;
                            Some(CategoryOption {
                                value: name.to_string(),
                                label_key: name.to_string(),
                                name: name.to_string(),
                            })
                        }),
                );
            }
            Some(options)
        }
        Platform::CurseForge => {
            let class = kind.curseforge_class();
            let entries = answer.get("data")?.as_array()?;
            let options = entries
                .iter()
                .filter(|entry| entry.get("classId").and_then(Value::as_i64) == Some(class))
                // A class's own children are its top level; the grandchildren under
                // them are one project's own sub-genres.
                .filter(|entry| {
                    entry.get("parentCategoryId").and_then(Value::as_i64) == Some(class)
                })
                .filter(|entry| {
                    entry
                        .get("slug")
                        .and_then(Value::as_str)
                        .is_none_or(|slug| !is_noise_category(slug))
                })
                .filter_map(|entry| {
                    let id = entry.get("id").and_then(Value::as_i64)?;
                    Some(CategoryOption {
                        value: id.to_string(),
                        label_key: entry.get("slug").and_then(Value::as_str)?.to_string(),
                        name: json::string(entry, "name"),
                    })
                })
                .collect();
            Some(options)
        }
    }
}

/// CurseForge files a few entries among a class's top level that are not a
/// category of it: one event's tag, one pack's own name, and two tool or service
/// names. They are dropped rather than listed as filters.
fn is_noise_category(slug: &str) -> bool {
    matches!(
        slug,
        "modjam-2025" | "rlcraft" | "mc-creator" | "twitch-integration"
    )
}

async fn search(
    platform: Platform,
    kind: RemoteKind,
    form: SearchForm,
) -> Result<(Vec<BuiltCard>, usize), RequestFailure> {
    match platform {
        Platform::Modrinth => search_modrinth(kind, &form).await,
        Platform::CurseForge => search_curseforge(kind, &form).await,
    }
}

async fn search_modrinth(
    kind: RemoteKind,
    form: &SearchForm,
) -> Result<(Vec<BuiltCard>, usize), RequestFailure> {
    let facets =
        serde_json::to_string(&modrinth_facets(kind, form)).map_err(|error| RequestFailure {
            kind: FailureKind::Other,
            message: error.to_string(),
        })?;
    let params = modrinth::SearchParameters {
        query: Some(form.query.trim().to_string()).filter(|query| !query.is_empty()),
        facets: Some(facets),
        index: None,
        offset: Some(form.page.saturating_sub(1) * MODRINTH_PAGE_SIZE),
        limit: Some(MODRINTH_PAGE_SIZE),
    };
    let response = modrinth::search_projects(&params).await.map_err(|error| {
        let kind = match &error {
            // The client files a non-2xx answer and an unreadable body under
            // `Network` too: from here they are all "no answer".
            modrinth::error::Error::Network(_)
            | modrinth::error::Error::Io(_)
            | modrinth::error::Error::Aborted(_) => FailureKind::Network,
            _ => FailureKind::Other,
        };
        RequestFailure {
            kind,
            message: error.to_string(),
        }
    })?;
    let total = response
        .get("total_hits")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let cards = response
        .get("hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .filter_map(|hit| modrinth_card(hit, kind))
                .collect()
        })
        .unwrap_or_default();
    Ok((cards, total))
}

/// The facets are Modrinth's: the project type, then one group per filter, where a
/// group is an OR and the groups are ANDed.
fn modrinth_facets(kind: RemoteKind, form: &SearchForm) -> Vec<Vec<String>> {
    let mut facets = vec![vec![format!("project_type:{}", kind.modrinth_type())]];
    if kind.has_loaders() && !form.loaders.is_empty() {
        facets.push(
            form.loaders
                .iter()
                .map(|loader| format!("categories:{loader}"))
                .collect(),
        );
    }
    if !form.versions.is_empty() {
        facets.push(
            form.versions
                .iter()
                .map(|version| format!("versions:{version}"))
                .collect(),
        );
    }
    if !form.categories.is_empty() {
        facets.push(
            form.categories
                .iter()
                .map(|category| format!("categories:{category}"))
                .collect(),
        );
    }
    facets
}

/// One Modrinth hit as a card, or `None` when it carries no project id.
fn modrinth_card(hit: &Value, kind: RemoteKind) -> Option<BuiltCard> {
    let project_id = hit.get("project_id").and_then(Value::as_str)?;
    if project_id.is_empty() {
        return None;
    }
    Some(BuiltCard {
        card: PendingCard {
            id: project_id.to_string(),
            link: format!(
                "https://modrinth.com/{}/{}",
                hit.get("project_type")
                    .and_then(Value::as_str)
                    .unwrap_or(kind.modrinth_type()),
                json::string(hit, "slug"),
            ),
            title: json::string(hit, "title"),
            subtitle: format!("by {}", json::string(hit, "author")),
            has_subtitle: true,
            description: json::string(hit, "description"),
            tags: modrinth_loader_tags(hit, kind),
            icon: None,
            icon_url: hit
                .get("icon_url")
                .and_then(Value::as_str)
                .map(str::to_string),
            action_kind: "favorite",
            ..PendingCard::default()
        },
        target: CardTarget::Remote {
            platform: Platform::Modrinth,
            id: project_id.to_string(),
        },
    })
}

/// The loader tags a Modrinth hit's `categories` earn; a kind without loaders earns
/// none.
fn modrinth_loader_tags(hit: &Value, kind: RemoteKind) -> Vec<PendingTag> {
    if !kind.has_loaders() {
        return Vec::new();
    }
    let Some(categories) = hit.get("categories").and_then(Value::as_array) else {
        return Vec::new();
    };
    LOADER_SLUGS
        .iter()
        .filter(|loader| {
            categories
                .iter()
                .any(|category| category.as_str() == Some(**loader))
        })
        .map(|loader| plain_tag(&capitalize(loader), &format!("loader-{loader}")))
        .collect()
}

/// The four loader slugs a Modrinth hit's categories are read against.
pub(crate) const LOADER_SLUGS: [&str; 4] = ["fabric", "forge", "quilt", "neoforge"];

async fn search_curseforge(
    kind: RemoteKind,
    form: &SearchForm,
) -> Result<(Vec<BuiltCard>, usize), RequestFailure> {
    let params = curseforge_search_params(kind, form);
    let response = curseforge::search_mods(&params).await.map_err(|error| {
        let kind = match &error {
            curseforge::error::Error::Network(_) | curseforge::error::Error::Io(_) => {
                FailureKind::Network
            }
            _ => FailureKind::Other,
        };
        RequestFailure {
            kind,
            message: error.to_string(),
        }
    })?;
    let total = response
        .pointer("/pagination/totalCount")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0) as usize;
    let cards = response
        .get("data")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(curseforge_card).collect())
        .unwrap_or_default();
    Ok((cards, total))
}

/// The CurseForge search body. `apply_query` passes a string through verbatim and
/// `Value::to_string`es everything else, so the list parameters are JSON-encoded
/// here.
fn curseforge_search_params(kind: RemoteKind, form: &SearchForm) -> Value {
    let mut params = json!({
        "gameId": curseforge::MINECRAFT_GAME_ID,
        "classId": kind.curseforge_class(),
        "index": form.page.saturating_sub(1) * CURSEFORGE_PAGE_SIZE,
        "pageSize": CURSEFORGE_PAGE_SIZE,
    });
    let Some(object) = params.as_object_mut() else {
        return params;
    };
    if !form.query.trim().is_empty() {
        object.insert("searchFilter".into(), json!(form.query.trim()));
    }
    if !form.versions.is_empty() {
        let versions: Vec<&String> = form.versions.iter().take(4).collect();
        object.insert(
            "gameVersions".into(),
            json!(serde_json::to_string(&versions).unwrap_or_default()),
        );
    }
    if kind.has_loaders() && !form.loaders.is_empty() {
        let types: Vec<i64> = form
            .loaders
            .iter()
            .filter_map(|loader| curseforge_loader_type(loader))
            .take(5)
            .collect();
        object.insert(
            "modLoaderTypes".into(),
            json!(serde_json::to_string(&types).unwrap_or_default()),
        );
    }
    if !form.categories.is_empty() {
        let ids: Vec<i64> = form
            .categories
            .iter()
            .filter_map(|id| id.parse().ok())
            .collect();
        object.insert(
            "categoryIds".into(),
            json!(serde_json::to_string(&ids).unwrap_or_default()),
        );
    }
    params
}

/// One CurseForge entry as a card, or `None` when it carries no id.
fn curseforge_card(entry: &Value) -> Option<BuiltCard> {
    let project_id = entry.get("id").and_then(Value::as_i64)?.to_string();
    let mut tags = Vec::new();
    if let Some(version) = entry
        .pointer("/latestFilesIndexes/0/gameVersion")
        .and_then(Value::as_str)
    {
        tags.push(plain_tag(version, "version"));
    }
    let authors = entry
        .get("authors")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| author.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    Some(BuiltCard {
        card: PendingCard {
            id: project_id.clone(),
            link: entry
                .pointer("/links/websiteUrl")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            title: json::string(entry, "name"),
            subtitle: format!("by {authors}"),
            has_subtitle: true,
            description: json::string(entry, "summary"),
            tags,
            icon: None,
            icon_url: entry
                .pointer("/logo/url")
                .and_then(Value::as_str)
                .map(str::to_string),
            action_kind: "favorite",
            ..PendingCard::default()
        },
        target: CardTarget::Remote {
            platform: Platform::CurseForge,
            id: project_id,
        },
    })
}

/// CurseForge's `ModLoaderType` numbering.
fn curseforge_loader_type(loader: &str) -> Option<i64> {
    match loader {
        "forge" => Some(1),
        "fabric" => Some(4),
        "quilt" => Some(5),
        "neoforge" => Some(6),
        _ => None,
    }
}

// ------------------------------------------------------------ OS integration --

/// Opens the file manager with `path` selected. Launching the file is not a
/// substitute, so this is not `open`'s job.
///
/// The three platform arms, until a shared OS-integration module exists. Linux
/// falls back to the parent directory on desktops without
/// `org.freedesktop.FileManager1`.
fn reveal_in_dir(path: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", path])
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{path}"))
            .spawn()
            .map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let uri = format!("file://{}", path.replace(' ', "%20"));
        let shown = std::process::Command::new("dbus-send")
            .args([
                "--session",
                "--dest=org.freedesktop.FileManager1",
                "--type=method_call",
                "/org/freedesktop/FileManager1",
                "org.freedesktop.FileManager1.ShowItems",
            ])
            .arg(format!("array:string:{uri}"))
            .arg("string:")
            .spawn()
            .map(|_| ());
        if shown.is_ok() {
            return shown;
        }
        let parent = std::path::Path::new(path)
            .parent()
            .map(|parent| parent.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());
        open::that_detached(parent)
    }
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// Reports the content panel's own size to its controller. The panels sit
    /// below the title bar and 150px inside the window.
    pub(crate) fn resize_content(
        &mut self,
        size: iced::Size,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let width = (size.width - 150.0).max(0.0);
        let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
        let mut content = std::mem::take(&mut self.content);
        let task = content.update(
            &mut *cx.shared,
            crate::overlays::content::controller::Message::Resized { width, height },
        );
        self.content = content;

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Keeps the content browser's instance in step with the game screen's and
    /// warms its local lists.
    pub(crate) fn sync_content_instance(
        &mut self,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let Some(id) = cx.screens.game_binding.list.current_id().map(str::to_owned) else {
            return Task::none();
        };
        let mut content = std::mem::take(&mut self.content);
        let changed = content.sync_instance(&id);
        let task = if changed {
            content.ensure(&id)
        } else {
            Task::none()
        };
        self.content = content;

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Re-warms the content browser after the instance listing was re-read.
    pub(crate) fn warm_content_lists(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        let Some(id) = cx.screens.game_binding.list.current_id().map(str::to_owned) else {
            return Task::none();
        };
        let mut content = std::mem::take(&mut self.content);
        content.sync_instance(&id);
        content.clear();
        let task = content.ensure(&id);
        self.content = content;

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Resets a content panel's scroller when the panel opens.
    pub(crate) fn reset_content_scroll(key: &str) -> Task<ShellMessage> {
        iced::widget::operation::scroll_to(
            crate::overlays::content::panel_scroll_id(key),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        )
    }

    pub(crate) fn content_ignored(&mut self, _cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        log::debug!(target: "app", "a content panel press has no binding counterpart");

        Task::none()
    }

    /// The content manager's own messages, plus the world map and install task
    /// they drive.
    pub(crate) fn content_message(
        &mut self,
        inner: crate::overlays::content::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::content::controller::Message as ContentMessage;

        let opened = matches!(&inner, ContentMessage::OpenSave(_));
        let detail_settled = matches!(&inner, ContentMessage::DetailSettled(_));
        let open_detail = matches!(&inner, ContentMessage::OpenDetail(_));
        let request_delete = match &inner {
            ContentMessage::RequestDeleteSave { folder, name } => {
                Some((folder.clone(), name.clone()))
            }
            _ => None,
        };
        let download = matches!(&inner, ContentMessage::Download);
        let remove = matches!(&inner, ContentMessage::Remove);
        let request_cancel = matches!(&inner, ContentMessage::RequestCancel);

        if let Some((folder, name)) = request_delete {
            let instance = self.content.current_instance().to_owned();
            self.dialogs
                .open_delete_save(&mut *cx.shared, &instance, &folder, &name);
            return Task::none();
        }

        if matches!(&inner, ContentMessage::Close) {
            self.content_open = false;
        } else if matches!(&inner, ContentMessage::CloseDetail) {
            self.content_open = self.content.panel().is_some();
        }
        if detail_settled {
            self.world_map.close();
        }

        if download {
            return self.start_content_download(cx);
        }
        if remove {
            return self.remove_content(cx);
        }
        if request_cancel {
            let id = self.content.detail_task_id();
            if id >= 0 {
                return self.cancel_task(id, cx);
            }
            return Task::none();
        }

        let gesture = match &inner {
            ContentMessage::Map(gesture) => Some(*gesture),
            _ => None,
        };
        let task = self
            .content
            .update(&mut *cx.shared, inner)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));

        if open_detail && self.content.save_detail.is_none() {
            self.world_map.close();
        }

        if opened {
            return Task::batch([task, self.open_save_map(cx)]);
        }

        if let Some(gesture) = gesture {
            let task = self.world_map.gesture(gesture);

            return Task::batch([
                task.map(|inner| ShellMessage::Overlays(OverlayMessage::WorldMap(inner)))
            ]);
        }

        task
    }

    /// Queues the open project for download through the task centre.
    fn start_content_download(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        let Some((detail, instance)) = self.content.open_detail_info() else {
            return Task::none();
        };
        if self.content.detail_operating() {
            return Task::none();
        }
        let title = self.content.open_detail_title();
        let context = cx
            .screens
            .game_binding
            .list
            .current()
            .map(|instance| instance.config.name.clone())
            .unwrap_or_default();
        let spec = shared::task::TaskSpec {
            kind: shared::task::TaskKind::ContentDownload,
            subject: if title.is_empty() {
                detail.id.clone()
            } else {
                title
            },
            context,
            target: shared::task::TaskTarget::Content {
                instance_id: instance.clone(),
                kind: detail.kind.key().into(),
                platform: detail.platform.key().into(),
                project_id: detail.id.clone(),
            },
        };
        let centre = std::sync::Arc::clone(&cx.services.centre);
        let runner = std::sync::Arc::clone(&cx.services.centre);
        let work: crate::services::tasks::center::TaskWork = Box::new(move |task| {
            let completion = task.clone();
            let id = task.id();
            let instance = instance.clone();
            let detail = detail.clone();
            let handle = crate::support::runtime::spawn(async move {
                let outcome =
                    crate::overlays::content::install::install(&instance, &detail, task).await;
                match &outcome {
                    Ok(()) => completion.succeed(),
                    Err(error) => {
                        log::error!("failed to download content: {error}");
                        completion.fail(error.clone());
                    }
                }
            });
            runner.attach_cancel(id, std::sync::Arc::new(move || handle.abort()));
        });
        let id = centre.submit(spec, work);
        self.content
            .set_detail_task(true, id, 0.0, 0.0, String::new());

        Task::none()
    }

    /// Removes the open project's installed files and re-reads its list.
    fn remove_content(&mut self, _cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        let Some((detail, instance)) = self.content.open_detail_info() else {
            return Task::none();
        };
        self.content.set_detail_operating(true);
        let files: Vec<String> = detail
            .installed_files
            .iter()
            .map(|file| file.path.to_string_lossy().to_string())
            .collect();
        match ::content::remote::remove_content_files(&instance, files) {
            Ok(()) => {
                let refresh = self
                    .content
                    .refresh_installed()
                    .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
                self.content.set_detail_operating(false);
                Task::batch([refresh, self.reload_content_kind(&instance, detail.kind)])
            }
            Err(error) => {
                log::error!("failed to remove content: {error}");
                self.content.set_detail_operating(false);
                Task::none()
            }
        }
    }

    /// Re-reads one instance-content list after a write.
    pub(crate) fn reload_content_kind(
        &mut self,
        instance: &str,
        kind: crate::overlays::content::model::RemoteKind,
    ) -> Task<ShellMessage> {
        use crate::overlays::content::controller::Grid;
        use crate::overlays::content::model::RemoteKind;

        let grid = match kind {
            RemoteKind::Mods => Grid::LocalMods,
            RemoteKind::ResourcePacks => Grid::LocalResourcePacks,
            RemoteKind::Packs => return Task::none(),
        };
        let mut content = std::mem::take(&mut self.content);
        let task = content.refresh(instance, grid);
        self.content = content;

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Projects the active content download into the open detail panel.
    pub(crate) fn sync_content_detail_task(&mut self, cx: &mut OverlayContext<'_>) {
        let Some((detail, instance)) = self.content.open_detail_info() else {
            return;
        };
        let active = cx
            .services
            .tasks
            .active_content_download(&*cx.shared, &instance, &detail.id);
        match active {
            Some((id, item)) => {
                let text = if item.indeterminate {
                    String::new()
                } else {
                    format!(
                        "{} / {}",
                        crate::support::formatting::bytes(item.value as u64),
                        crate::support::formatting::bytes(item.max as u64)
                    )
                };
                self.content
                    .set_detail_task(true, id, item.value, item.max, text);
            }
            None => self
                .content
                .set_detail_task(false, -1, 0.0, 0.0, String::new()),
        }
    }

    pub(crate) fn world_map_message(
        &mut self,
        inner: crate::overlays::content::world_map_data::Message,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let task = self.world_map.update(inner);

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::WorldMap(inner)))
    }

    /// The save whose details just opened, and its map with it.
    pub(crate) fn open_save_map(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        let Some(detail) = self.content.save_detail.as_ref() else {
            return Task::none();
        };
        if !detail.map_supported {
            self.world_map.close();

            return Task::none();
        }

        let spawn = detail.has_spawn.then_some((detail.spawn_x, detail.spawn_z));
        let size = crate::overlays::content::save_details_panel::map_size(cx.shared.window_size);

        self.world_map
            .open(&detail.instance_id, &detail.folder, spawn, size)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::WorldMap(inner)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(catalog: Lang) -> Text<'static> {
        Text {
            catalog,
            locale: "en_US",
        }
    }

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
    fn an_empty_grid_is_given_the_room_below_the_title_bar() {
        let mut content = Content::new();
        content.panel_height = 620.0;

        content.show_grid(Grid::Saves);

        assert_eq!(content.grid(Grid::Saves).height, 620.0 - TITLE_BAR_HEIGHT);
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
    fn the_page_bar_folds_a_long_run_at_both_ends() {
        let short = pagination_pages(3, 1);
        assert_eq!(short.len(), 3);
        assert!(short.iter().all(|page| page.page > 0));

        let first = pagination_pages(40, 2);
        assert_eq!(first.last().map(|page| page.text.as_str()), Some("40"));
        assert_eq!(first[13].page, -1);

        let last = pagination_pages(40, 38);
        assert_eq!(last.first().map(|page| page.text.as_str()), Some("1"));
        assert_eq!(last[1].page, -1);
        assert_eq!(last.last().map(|page| page.text.as_str()), Some("40"));

        let middle = pagination_pages(40, 20);
        assert_eq!(middle[0].page, 1);
        assert_eq!(middle[middle.len() - 1].page, 40);
        assert_eq!(middle.iter().filter(|page| page.page == -1).count(), 2);
        assert!(middle.iter().any(|page| page.page == 20));
    }

    #[test]
    fn a_list_only_ever_reads_its_own_pages() {
        let mut pages = HashMap::new();
        pages.insert(list_key(RemoteKind::Mods, "modrinth"), (1, 247));
        pages.insert(list_key(RemoteKind::Mods, "curseforge"), (3, 158));

        assert_eq!(pages_of(&pages, RemoteKind::Mods, "local"), (1, 0));
        assert_eq!(pages_of(&pages, RemoteKind::Mods, "modrinth"), (1, 247));
        assert_eq!(pages_of(&pages, RemoteKind::Mods, "curseforge"), (3, 158));
        assert_eq!(
            pages_of(&pages, RemoteKind::ResourcePacks, "curseforge"),
            (1, 0)
        );
    }

    /// A page that has been seen is only re-used when everything the request
    /// carries is the same. The favourites chip is deliberately not part of it — it
    /// narrows what is drawn, not what is asked for.
    #[test]
    fn a_request_is_identified_by_what_it_asks_for() {
        let form = SearchForm {
            query: "sodium".into(),
            loaders: vec!["quilt".into()],
            versions: vec!["1.20.1".into()],
            categories: vec!["optimization".into()],
            favorites_only: false,
            page: 1,
        };
        let key = request_key(RemoteKind::Mods, Platform::Modrinth, 1, &form);

        assert_ne!(
            key,
            request_key(RemoteKind::Mods, Platform::Modrinth, 2, &form)
        );
        assert_ne!(
            key,
            request_key(RemoteKind::Packs, Platform::Modrinth, 1, &form)
        );
        assert_ne!(
            key,
            request_key(RemoteKind::Mods, Platform::CurseForge, 1, &form)
        );

        let mut favorited = form.clone();
        favorited.favorites_only = true;
        assert_eq!(
            key,
            request_key(RemoteKind::Mods, Platform::Modrinth, 1, &favorited)
        );
    }

    /// A page steps by its own source's bound, so the next one neither overlaps the
    /// previous page nor leaves a gap before it.
    #[test]
    fn a_page_steps_by_its_sources_bound() {
        assert_eq!(MODRINTH_PAGE_SIZE, 100);
        assert_eq!(CURSEFORGE_PAGE_SIZE, 50);

        let form = SearchForm {
            page: 3,
            ..SearchForm::default()
        };
        let params = curseforge_search_params(RemoteKind::Mods, &form);
        assert_eq!(params["pageSize"], json!(CURSEFORGE_PAGE_SIZE));
        assert_eq!(params["index"], json!(2 * CURSEFORGE_PAGE_SIZE));
    }

    #[test]
    fn a_chip_reads_the_catalogues_word_for_its_slug() {
        let catalog = Lang::default();

        assert_eq!(
            chip_label(
                catalog,
                RemoteKind::Mods,
                Platform::CurseForge,
                "technology",
                ""
            ),
            "Technology"
        );
        // The lists answer with their own set: a slug with no entry reads as the
        // platform's own name for it, and with neither, as the slug itself.
        assert_eq!(
            chip_label(
                catalog,
                RemoteKind::Mods,
                Platform::CurseForge,
                "brand-new",
                "Brand New"
            ),
            "Brand New"
        );
        assert_eq!(
            chip_label(
                catalog,
                RemoteKind::Mods,
                Platform::Modrinth,
                "brand-new",
                ""
            ),
            "brand-new"
        );
        // Loaders and the favourites chip name themselves.
        assert_eq!(
            chip_label(
                catalog,
                RemoteKind::Mods,
                Platform::Modrinth,
                "neoforge",
                ""
            ),
            "NeoForge"
        );
        assert_eq!(
            chip_label(
                catalog,
                RemoteKind::Mods,
                Platform::Modrinth,
                "favorites",
                ""
            ),
            "Favorites"
        );
    }

    #[test]
    fn a_save_card_resolves_its_own_words() {
        let catalog = Lang::default();
        let level = LevelSummary {
            name: Some("A world".into()),
            game_type: Some(1),
            allow_commands: true,
            ..LevelSummary::default()
        };

        let card = save_card("world", &level, None);
        let tags: Vec<CardTag> = card
            .tags
            .into_iter()
            .map(|tag| finish_tag(catalog, tag))
            .collect();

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
        assert_eq!(relative_time(None).0, "never");
    }

    #[test]
    fn the_carousel_steps_by_the_chips_before_its_page() {
        let catalog = Lang::default();
        let text = text(catalog);
        let mut content = Content::new();
        content.session.version_options = [
            "1.21.1", "1.21", "1.20.6", "1.20.4", "1.20.1", "1.19.4", "1.19.2", "1.18.2",
        ]
        .iter()
        .map(|version| (*version).to_string())
        .collect();

        content.push_search(&text);

        assert_eq!(content.search().version_page_count, 2);
        assert_eq!(content.version_offset(), 0.0);

        content.version_page = 1;
        content.push_version();
        let expected: f32 = content
            .search()
            .version_chips
            .iter()
            .take(VERSIONS_PER_PAGE)
            .map(|chip| estimate_chip_width(&chip.label) + VERSION_GAP)
            .sum();
        assert_eq!(content.version_offset(), expected);
        assert!(expected > 0.0);
    }

    #[test]
    fn a_filter_form_waits_for_both_answers_and_estimates_its_rows() {
        let catalog = Lang::default();
        let mut content = Content::new();
        content.grid_width = 1000.0;
        content.session.kind = RemoteKind::Mods;
        content.session.platform = Platform::Modrinth;

        content.push_search(&text(catalog));

        assert!(content.search().loading);
        assert_eq!(content.search().version_row, None);
        assert_eq!(content.search().placeholder, "Search mods...");
        // A mods list has its loader row and its category row; the release list
        // never arrived, so there is no version row between them.
        assert_eq!(content.search().rows.len(), 2);
        assert_eq!(content.search().rows[0].label, "Loader");
        assert_eq!(content.search().rows[1].label, "Category");
        assert!(
            content.search().rows[1]
                .chips
                .iter()
                .any(|chip| chip.value == "favorites")
        );
    }

    #[test]
    fn a_parse_that_has_been_overtaken_never_lands() {
        let mut cache = LocalCache::default();
        *cache.seq.entry(("i".into(), Grid::Saves)).or_default() = 2;
        *cache.inflight.entry(("i".into(), Grid::Saves)).or_default() = 2;

        assert!(!cache.land("i", Grid::Saves, 1));
        assert!(cache.parsing("i", Grid::Saves));
        assert!(cache.land("i", Grid::Saves, 2));
        assert!(!cache.parsing("i", Grid::Saves));
    }

    #[test]
    fn a_parsed_list_is_served_until_it_is_forgotten() {
        let mut cache = LocalCache::default();
        assert!(cache.saves("i").is_none());

        cache.file_parsed(
            "i",
            Parsed::Saves(vec![("world".into(), LevelSummary::default())]),
        );

        assert_eq!(cache.saves("i").map(|levels| levels.len()), Some(1));
        assert!(cache.fresh("i", Grid::Saves));

        cache.forget("i", Grid::Saves);
        assert!(cache.saves("i").is_none());
    }

    #[test]
    fn the_page_pair_of_a_new_list_hides_its_bar() {
        let content = Content::new();

        assert_eq!(content.page(), (1, 0));
        assert!(content.pages().is_empty());
        assert_eq!(content.panel(), None);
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

    #[test]
    fn a_categories_answer_that_carries_no_list_is_a_failure() {
        assert!(parse_categories(RemoteKind::Mods, Platform::Modrinth, &json!({})).is_none());
        assert!(parse_categories(RemoteKind::Mods, Platform::CurseForge, &json!({})).is_none());
    }
}
