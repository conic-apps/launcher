// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The content browser's state and controller: the four lists, remote search
//! and filters, local cache coordination, favourites, version picker, and
//! detail state.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use content::mods::ResolvedMod;
use content::resourcepack::Resourcepack;
use content::saves::LevelSummary;
use futures::{StreamExt, stream};
use iced::Task;
use iced::widget::image::Handle;
use serde_json::Value;

use crate::graphics::widgets::display::header_bar::ContentSource;
use crate::overlays::content::card::ContentCard;
use crate::overlays::content::filter_panel::FilterAccent;
use crate::overlays::content::model::{
    BuiltCard, CardTarget, CategoryOption, ContentSession, GameMode, LoaderKind, OpenDetail,
    PendingCard, PendingImage, Platform, RemoteKind, SearchForm, category_key, favorite_key,
};
use crate::overlays::content::save_details_panel::{SaveChip, SaveChipKind, SaveDetail};
use crate::overlays::content::version_picker::{
    ChannelFilter, Message as PickerMessage, PickerMode, VERSION_LIST_ID, VersionPicker,
};
use crate::overlays::content::versions::{RemoteVersion, RuntimeConstraint};
use crate::services::config::resolve_locale;
use crate::shared::Shared;
use crate::support::process::open_url;

use super::icons::{IconDelivery, clear_data_url_icons, fetch_icon, load_icons};
use super::local_cache::{LocalCache, parse, read_runtime, reveal_in_dir};
use super::projection::{
    ChipView, FILTER_CAROUSEL_HEIGHT, FILTER_CHIP_HEIGHT, FILTER_ROW_INSET, FilterRowView,
    GridView, LocalModDetail, SearchView, TITLE_BAR_HEIGHT, VERSION_GAP, VERSIONS_PER_PAGE,
    estimate_chip_width, filter_row_height_of, finish_card, last_played_text, layout,
    loader_accent, local_mod_card, resourcepack_card, save_card, search_placeholder,
};
use super::remote::{
    FailureKind, RequestFailure, chip_label, fetch_categories, fetch_versions, page_size,
    remote_api, request_key_of, search,
};

// Re-exports preserved for external callers importing from
// `overlays::content::controller`.
pub(crate) use super::icons::{
    ICON_FETCH_CONCURRENCY, cached_icon, decode_icon, fetch_icon_bytes, resolve_icon, unknown_icon,
};
pub(crate) use super::projection::{Grid, Panel, loader_name};
pub(crate) use super::remote::LOADER_SLUGS;

/// Distance from the bottom of the scroller (in logical pixels) at which the
/// next page of remote search results begins loading automatically.
const LOAD_MORE_THRESHOLD: f32 = 500.0;

/// The text this projection resolves against: the locale the translation mirror
/// is asked for in.
struct Text<'a> {
    locale: &'a str,
}

impl<'a> Text<'a> {
    fn of(shared: &'a Shared) -> Self {
        Self {
            locale: shared.locale,
        }
    }
}

/// What the background work and the overlay's presses report back.
#[derive(Clone)]
pub(crate) enum Message {
    /// Switches the open list to another source.
    SetSource(ContentSource),
    Close,
    CloseDetail,
    /// The detail's leave finished: its data can be dropped.
    DetailSettled(u64),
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
    /// The remote project's version catalogue arrived.
    DetailVersionsLoaded {
        seq: u64,
        runtime: RuntimeConstraint,
        result: Result<Vec<RemoteVersion>, String>,
    },
    /// The open project page's icon arrived, or failed to load.
    DetailIcon {
        seq: u64,
        image: Option<PendingImage>,
    },
    /// One screenshot from the open project page's gallery arrived, or failed.
    DetailGalleryImage {
        seq: u64,
        url: String,
        image: Option<PendingImage>,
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
    OpenSave(String),
    /// The map's own: a pointer move, a drag, the wheel. The shell translates it
    /// into the world-map binding's vocabulary, because the panel speaks the
    /// component's.
    Map(crate::overlays::content::world_map::Message),
    /// The filter field was written to.
    Input(String),
    Search,
    ChipClicked(String),
    Scrolled {
        offset: f32,
        viewport: f32,
        content: f32,
    },
    ScrollToTop,
    VersionPagePrev,
    VersionPageNext,
    Retry,
    Resized {
        width: f32,
        height: f32,
    },
    ToggleFavorite(String),
    OpenPath(String),
    OpenUrl(String),
    Download,
    SwitchVersion,
    Upgrade,
    ToggleDisabled,
    OpenInstalledFolder,
    VersionPicker(PickerMessage),
    VersionPickerSettled(u64),
    ConfirmIncompatible,
    CancelIncompatible,
    IncompatibleConfirmSettled(u64),
    Remove,
    /// The cancel face of the action pill: stop the open project's download.
    RequestCancel,
    /// A local card's trash button: remove the file or folder, then re-read.
    DeleteLocal(String),
    ToggleDetailSection(usize),
    RequestDeleteSave {
        folder: String,
        name: String,
    },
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
    Versions {
        options: Option<Vec<String>>,
    },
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
    /// A batch of folded icon fetches landed together.
    Icons {
        grid: Grid,
        items: Vec<IconDelivery>,
    },
    /// The stored favourites, read once at start-up.
    Favorites(Vec<String>),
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

/// Transient state of the version selection modal.
struct VersionPickerState {
    open: bool,
    closing: Option<u64>,
    generation: u64,
    mode: PickerMode,
    search: String,
    channel: ChannelFilter,
    compatible_only: bool,
    scroll_y: f32,
    viewport_height: f32,
}

impl Default for VersionPickerState {
    fn default() -> Self {
        Self {
            open: false,
            closing: None,
            generation: 0,
            mode: PickerMode::Download,
            search: String::new(),
            channel: ChannelFilter::All,
            compatible_only: true,
            scroll_y: 0.0,
            viewport_height: 360.0,
        }
    }
}

impl VersionPickerState {
    fn mounted(&self) -> bool {
        self.open || self.closing.is_some()
    }
}

/// Non-hold confirmation dialog state when the user picks an incompatible
/// version in the version picker.
#[derive(Default)]
struct IncompatibleConfirmState {
    open: bool,
    closing: Option<u64>,
    generation: u64,
    pending: Option<RemoteVersion>,
}

impl IncompatibleConfirmState {
    fn mounted(&self) -> bool {
        self.open || self.closing.is_some()
    }
}

/// The content browser's state and the projection the overlay draws.
pub(crate) struct Content {
    /// The UI-neutral session: which list is open, its query, the search caches,
    /// the favourites and the page numbers.
    session: ContentSession,
    pub(crate) panel: Option<Panel>,
    last_panel: Option<Panel>,

    pub(crate) saves: GridView,
    pub(crate) local_mods: GridView,
    pub(crate) local_resourcepacks: GridView,
    pub(crate) remote: GridView,
    cache: LocalCache,
    pub(crate) remote_loading: bool,
    pub(crate) remote_loading_more: bool,
    pub(crate) remote_failed: bool,
    pub(crate) remote_offline: bool,
    scroll_back: crate::graphics::widgets::ScrollBackState,
    /// The save whose detail is open, projected for the panel to borrow.
    pub(crate) save_detail: Option<SaveDetail>,
    /// The remote project whose detail page is open, fetched. `detail_seq` drops a
    /// reply that lands after the reader moved on.
    pub(crate) detail: Option<crate::overlays::content::detail::LoadedDetail>,
    /// A local-only mod whose detail page is open without a remote counterpart.
    detail_local_mod: Option<LocalModDetail>,
    pub(crate) detail_installed: Option<(bool, String)>,
    detail_versions: Vec<RemoteVersion>,
    detail_versions_loading: bool,
    detail_versions_error: Option<String>,
    detail_runtime: RuntimeConstraint,
    picker: VersionPickerState,
    incompatible_confirm: IncompatibleConfirmState,
    detail_loading: bool,
    /// `<details>` sections.
    pub(crate) detail_sections: Vec<bool>,
    /// The page body's decoded images, by URL.
    pub(crate) detail_body_images: HashMap<String, Handle>,
    /// README image URLs currently being fetched.
    pub(crate) detail_body_images_loading: HashSet<String>,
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
    grid_width: f32,
    panel_height: f32,
    /// Which grid is on screen, so a resize knows what to lay out again.
    open_grid: Option<Grid>,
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
    fn build_save(&self) -> Option<SaveDetail> {
        let folder = self.open_save.as_ref()?;
        let instance = &self.session.instance_id;
        let (folder, summary) = self.cache.save_entry(instance, folder)?;

        let mut chips = Vec::new();

        if let Some(mode) = GameMode::from_game_type(summary.game_type) {
            chips.push(SaveChip {
                kind: SaveChipKind::GameMode(mode),
                text: String::new(),
            });
        }

        if summary.allow_commands {
            chips.push(SaveChip {
                kind: SaveChipKind::Cheats,
                text: String::new(),
            });
        }

        if let Some(version) = &summary.version {
            chips.push(SaveChip {
                kind: SaveChipKind::Version,
                text: version.clone(),
            });
        }

        chips.push(SaveChip {
            kind: SaveChipKind::Folder,
            text: folder.to_owned(),
        });

        let (spawn_x, spawn_z, has_spawn) = match summary.spawn {
            Some([x, _, z]) => (x, z, true),
            None => (0, 0, false),
        };

        Some(SaveDetail {
            name: summary.name.clone().unwrap_or_else(|| folder.to_owned()),
            has_last_played: summary.last_played.is_some(),
            last_played_text: summary
                .last_played
                .and_then(last_played_text)
                .unwrap_or_default(),
            chips,
            folder: folder.to_owned(),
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

    /// Whether the remote project (or local mod) detail panel should be shown.
    pub(crate) fn remote_detail_visible(&self) -> bool {
        self.detail_closing.is_none()
            && self.open_save.is_none()
            && (self.session.detail.is_some()
                || self.detail_local_mod.is_some()
                || self.save_detail.is_none())
            && (self.session.detail.is_some()
                || self.detail.is_some()
                || self.detail_local_mod.is_some())
    }

    pub(crate) fn local_mod_detail(&self) -> Option<&LocalModDetail> {
        self.detail_local_mod.as_ref()
    }

    pub(crate) fn detail_installed_version(&self) -> String {
        if let Some((_, version)) = self.detail_installed.as_ref()
            && !version.is_empty()
        {
            return version.clone();
        }
        if let Some(detail) = self.session.detail.as_ref()
            && let Some(matched) = crate::overlays::content::versions::match_installed_version(
                &self.detail_versions,
                &detail.installed_files,
            )
        {
            return matched.short_version().to_owned();
        }
        String::new()
    }

    pub(crate) fn detail_installed_file_name(&self) -> String {
        if let Some(local) = self.detail_local_mod.as_ref() {
            return local.file_name();
        }
        self.session
            .detail
            .as_ref()
            .and_then(|detail| detail.installed_files.first())
            .and_then(|file| file.path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub(crate) fn detail_mod_disabled(&self) -> bool {
        if let Some(local) = self.detail_local_mod.as_ref() {
            return local.disabled;
        }
        self.session
            .detail
            .as_ref()
            .filter(|detail| !detail.installed_files.is_empty())
            .is_some_and(|detail| detail.installed_files.iter().all(|file| file.disabled))
    }

    pub(crate) fn detail_upgrade_target(&self) -> Option<&RemoteVersion> {
        let detail = self.session.detail.as_ref()?;
        if detail.kind == RemoteKind::Packs {
            return None;
        }
        crate::overlays::content::versions::find_upgrade(
            &self.detail_versions,
            &detail.installed_files,
        )
    }

    pub(crate) fn detail_upgrade_version(&self) -> Option<String> {
        self.detail_upgrade_target()
            .map(|version| version.short_version().to_owned())
    }

    pub(crate) fn detail_platform(&self) -> Platform {
        self.session
            .detail
            .as_ref()
            .map_or(self.session.platform, |detail| detail.platform)
    }

    pub(crate) fn version_picker_open(&self) -> bool {
        self.picker.open
    }

    pub(crate) fn incompatible_confirm_open(&self) -> bool {
        self.incompatible_confirm.open
    }

    /// Renders the non-hold confirmation prompt when an incompatible version
    /// is chosen from the version picker.
    pub(crate) fn incompatible_confirm_view(
        &self,
        tokens: crate::graphics::Tokens,
    ) -> Option<iced::Element<'_, Message>> {
        if !self.incompatible_confirm.mounted() {
            return None;
        }
        let version = self.incompatible_confirm.pending.as_ref()?;
        let version_name = version.display_title();
        let runtime_summary = self.runtime_summary();
        let body = if runtime_summary.is_empty() {
            crate::localization::fill(
                crate::localization::content::version_picker::incompatible_confirm_body_plain(),
                &[&version_name],
            )
        } else {
            crate::localization::fill(
                crate::localization::content::version_picker::incompatible_confirm_body(),
                &[&version_name, &runtime_summary],
            )
        };

        Some(
            crate::overlays::dialogs::confirm_dialog::ConfirmDialog::confirm()
                .visible(self.incompatible_confirm.open)
                .header(crate::localization::content::version_picker::incompatible_confirm_title())
                .body(body)
                .cancel_text(crate::localization::content::version_picker::cancel())
                .confirm_text(
                    crate::localization::content::version_picker::incompatible_confirm_continue(),
                )
                .on_cancel(Message::CancelIncompatible)
                .on_confirm(Message::ConfirmIncompatible)
                .view(tokens),
        )
    }

    fn runtime_summary(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(loader) = self.detail_runtime.loader.as_deref() {
            let label = LoaderKind::from_key(loader)
                .map(LoaderKind::name)
                .unwrap_or(loader);
            parts.push(label.to_owned());
        }
        if let Some(mc) = self.detail_runtime.minecraft.as_deref() {
            parts.push(mc.to_owned());
        }
        parts.join(" · ")
    }

    /// Renders the version selection modal while open or playing its exit.
    pub(crate) fn version_picker_view(
        &self,
        tokens: crate::graphics::Tokens,
        window_size: iced::Size,
    ) -> Option<iced::Element<'_, Message>> {
        if !self.picker.mounted() {
            return None;
        }
        let detail = self.session.detail.as_ref()?;
        let icon = self
            .detail
            .as_ref()
            .and_then(|loaded| loaded.icon.clone())
            .or_else(|| self.open_card().and_then(|card| card.icon));
        let installed_id = crate::overlays::content::versions::match_installed_version(
            &self.detail_versions,
            &detail.installed_files,
        )
        .map(|v| v.id.as_str());
        let recommended_id =
            crate::overlays::content::versions::recommended_version(&self.detail_versions)
                .map(|v| v.id.as_str());

        Some(
            VersionPicker::new(tokens, &self.detail_runtime)
                .visible(self.picker.open)
                .window_size(window_size)
                .mode(self.picker.mode)
                .kind(detail.kind)
                .project_icon(icon)
                .versions(&self.detail_versions)
                .loading(self.detail_versions_loading)
                .error(self.detail_versions_error.as_deref())
                .search_query(&self.picker.search)
                .channel_filter(self.picker.channel)
                .compatible_only(self.picker.compatible_only)
                .installed_version_id(installed_id)
                .recommended_id(recommended_id)
                .content_y(self.picker.scroll_y)
                .viewport_height(self.picker.viewport_height)
                .view()
                .map(Message::VersionPicker),
        )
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
    pub(crate) fn open_detail_info(&self) -> Option<(OpenDetail, String)> {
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
            || self.detail_local_mod.is_some()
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
        self.detail_local_mod = None;
        self.detail_installed = None;
        self.detail_versions.clear();
        self.detail_versions_loading = false;
        self.detail_versions_error = None;
        self.detail_runtime = RuntimeConstraint::default();
        self.picker = VersionPickerState::default();
        self.incompatible_confirm = IncompatibleConfirmState::default();
        self.detail_loading = false;
        self.detail_sections.clear();
        self.detail_body_images.clear();
        self.detail_body_images_loading.clear();
        self.detail_operating = false;
        self.detail_task_id = -1;
        self.detail_progress = 0.0;
        self.detail_progress_max = 0.0;
        self.detail_progress_text.clear();
        self.detail_closing = None;
        self.detail_seq += 1;
    }

    pub(crate) fn begin_close_detail(&mut self) -> Task<Message> {
        if self.incompatible_confirm.open {
            self.incompatible_confirm.open = false;
            self.incompatible_confirm.closing = None;
        }
        if self.picker.open {
            self.picker.open = false;
            self.picker.closing = None;
        }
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
        let (icon, icon_loading) = match loaded {
            Some(loaded) => (loaded.icon.clone(), loaded.icon_loading),
            None if self.detail_loading => (None, true),
            None => (unknown_icon(), false),
        };

        Some(ContentCard {
            in_view: true,
            id: detail.id.clone(),
            title: loaded
                .map(|detail| detail.title.clone())
                .unwrap_or_default(),
            description: loaded
                .map(|detail| detail.description.clone())
                .unwrap_or_default(),
            icon,
            icon_loading,
            favorited: self.session.is_favorited(detail.platform, &detail.id),
            ..ContentCard::default()
        })
    }

    /// The card with that id, out of whichever grid holds it.
    fn card(&self, id: &str) -> Option<ContentCard> {
        let grid = match self.mounted_panel()? {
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
            last_panel: None,
            saves: GridView::default(),
            local_mods: GridView::default(),
            local_resourcepacks: GridView::default(),
            remote: GridView::default(),
            cache: LocalCache::default(),
            remote_loading: false,
            remote_loading_more: false,
            remote_failed: false,
            remote_offline: false,
            scroll_back: crate::graphics::widgets::ScrollBackState::default(),
            save_detail: None,
            open_save: None,
            detail_closing: None,
            detail_generation: 0,
            detail: None,
            detail_local_mod: None,
            detail_installed: None,
            detail_versions: Vec::new(),
            detail_versions_loading: false,
            detail_versions_error: None,
            detail_runtime: RuntimeConstraint::default(),
            picker: VersionPickerState::default(),
            incompatible_confirm: IncompatibleConfirmState::default(),
            detail_loading: false,
            detail_sections: Vec::new(),
            detail_body_images: HashMap::new(),
            detail_body_images_loading: HashSet::new(),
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
        }
    }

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

    /// The panel currently open, or the last panel opened so it stays mounted
    /// during its exit slide while the other three closed slots skip building.
    pub(crate) fn mounted_panel(&self) -> Option<Panel> {
        self.panel.or(self.last_panel)
    }

    /// Drops the remembered panel once the overlay's leave animation finishes.
    pub(crate) fn clear_mounted_panel(&mut self) {
        if self.panel.is_none() {
            self.last_panel = None;
        }
    }

    fn set_panel(&mut self, panel: Panel) {
        self.panel = Some(panel);
        self.last_panel = Some(panel);
    }

    pub(crate) fn source(&self) -> ContentSource {
        self.session.source
    }

    pub(crate) fn current_instance(&self) -> &str {
        &self.session.instance_id
    }

    pub(crate) fn kind(&self) -> RemoteKind {
        self.session.kind
    }

    pub(crate) fn remote_loading(&self) -> bool {
        self.remote_loading
    }

    pub(crate) fn remote_loading_more(&self) -> bool {
        self.remote_loading_more
    }

    pub(crate) fn scroll_back(&self) -> crate::graphics::widgets::ScrollBackState {
        self.scroll_back
    }

    pub(crate) fn remote_failed(&self) -> bool {
        self.remote_failed
    }

    pub(crate) fn remote_offline(&self) -> bool {
        self.remote_offline
    }

    /// One grid's cards and height, for the panel that draws it.
    #[cfg(test)]
    pub(crate) fn grid(&self, grid: Grid) -> &GridView {
        match grid {
            Grid::Saves => &self.saves,
            Grid::LocalMods => &self.local_mods,
            Grid::LocalResourcePacks => &self.local_resourcepacks,
            Grid::Remote => &self.remote,
        }
    }

    pub(crate) fn local_loading(&self, grid: Grid) -> bool {
        self.cache.parsing(&self.session.instance_id, grid)
    }

    /// The filter form.
    pub(crate) fn search(&self) -> &SearchView {
        &self.search
    }

    /// The open list's `(loaded page, total pages)`; `(1, 0)` for a list that has
    /// not searched yet.
    pub(crate) fn page(&self) -> (usize, usize) {
        pages_of(&self.session.pages, self.session.kind, self.session.source)
    }

    pub(crate) fn open(&mut self, instance: &str, panel: Panel) -> Task<Message> {
        self.sync_instance(instance);
        self.session.kind = panel.remote_kind();
        self.session.source = ContentSource::Local;
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        if let Ok(source) = std::env::var("CONIC_CONTENT_SOURCE")
            && let Some(source) = ContentSource::from_key(&source)
        {
            self.session.source = source;
        }
        self.set_panel(panel);
        self.scroll_back.reset();
        self.remote_loading_more = false;
        self.search.query.clear();

        if self.session.source == ContentSource::Local {
            let listing = panel.grid().map(|grid| self.show_local(grid));
            self.push_search();

            listing.unwrap_or_else(Task::none)
        } else {
            let instance = self.session.instance_id.clone();
            read_runtime(self.session.source_generation, &instance)
        }
    }

    /// Opens the project page a task's notification points at.
    pub(crate) fn open_task_target(
        &mut self,
        instance: &str,
        kind: shared::task::TaskContentKind,
        platform: shared::task::TaskPlatform,
        project_id: &str,
    ) -> Task<Message> {
        self.sync_instance(instance);
        let platform = Platform::from_target(platform);
        let kind = RemoteKind::from_target(kind);
        self.session.kind = kind;
        self.session.platform = platform;
        self.session.source = source_for_platform(platform);
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        self.search.query.clear();
        self.set_panel(Panel::from_remote(kind));
        self.scroll_back.reset();
        self.remote_loading_more = false;
        self.push_search();

        self.open_detail(project_id.to_owned())
    }

    /// Opens a project's detail panel from outside the content overlays — the
    /// command palette's "open" on a search result.
    pub(crate) fn open_project_detail(
        &mut self,
        instance: &str,
        platform: Platform,
        kind: RemoteKind,
        project_id: &str,
    ) -> Task<Message> {
        self.sync_instance(instance);
        self.session.kind = kind;
        self.session.platform = platform;
        self.session.source = source_for_platform(platform);
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        self.search.query.clear();
        self.open_detail(project_id.to_owned())
    }

    pub(crate) fn open_packs(&mut self, instance: &str) -> Task<Message> {
        self.sync_instance(instance);
        self.session.kind = RemoteKind::Packs;
        self.session.platform = Platform::Modrinth;
        self.session.source = ContentSource::Modrinth;
        self.session.source_generation += 1;
        self.session.form = SearchForm::default();
        self.session.targets.clear();
        self.search.query.clear();
        self.search.failed = false;
        self.search.loading = true;
        self.remote_loading = false;
        self.remote_failed = false;
        self.remote_offline = false;
        // The panel opens straight into the unfiltered modpack search.
        self.set_panel(Panel::Packs);
        self.scroll_back.reset();
        self.remote_loading_more = false;

        Task::done(Message::Runtime {
            generation: self.session.source_generation,
            runtime: instance::InstanceRuntime::default(),
        })
    }

    pub(crate) fn refresh(&mut self, instance: &str, grid: Grid) -> Task<Message> {
        self.cache.forget(instance, grid);
        self.start_parse(instance, grid, false)
            .unwrap_or_else(Task::none)
    }

    pub(crate) fn ensure(&mut self, instance: &str) -> Task<Message> {
        let mut tasks = Vec::new();
        for grid in Grid::LOCAL {
            tasks.extend(self.start_parse(instance, grid, true));
        }
        Task::batch(tasks)
    }

    pub(crate) fn clear(&mut self) {
        self.cache.clear();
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

    // ------------------------------------------------------------- dispatch --

    /// Applies what the overlay pressed or the background work reported.
    pub(crate) fn update(&mut self, shared: &mut Shared, message: Message) -> Task<Message> {
        match message {
            // Navigation, layout, and shell-forwarded actions
            Message::SetSource(_)
            | Message::Close
            | Message::CloseDetail
            | Message::DetailSettled(_)
            | Message::Resized { .. }
            | Message::ToggleFavorite(_)
            | Message::OpenPath(_)
            | Message::OpenUrl(_)
            | Message::OpenInstalledFolder
            | Message::Favorites(_)
            | Message::Map(_)
            | Message::ConfirmIncompatible
            | Message::CancelIncompatible
            | Message::Upgrade
            | Message::ToggleDisabled
            | Message::Remove
            | Message::RequestCancel
            | Message::RequestDeleteSave { .. } => self.update_navigation(message),

            // Remote & local project/save detail lifecycle
            Message::OpenDetail(_)
            | Message::DetailInstalled { .. }
            | Message::DetailVersionsLoaded { .. }
            | Message::DetailLoaded { .. }
            | Message::DetailIcon { .. }
            | Message::DetailGalleryImage { .. }
            | Message::DetailBodyImage { .. }
            | Message::OpenSave(_)
            | Message::SaveDetailIcon { .. }
            | Message::ToggleDetailSection(_) => self.update_detail(message),

            // Version picker & incompatible-version confirmation
            Message::Download
            | Message::SwitchVersion
            | Message::VersionPicker(_)
            | Message::VersionPickerSettled(_)
            | Message::IncompatibleConfirmSettled(_) => self.update_version_picker(message),

            // Remote search, filters, scrolling, and translations
            Message::Input(_)
            | Message::Search
            | Message::ChipClicked(_)
            | Message::Scrolled { .. }
            | Message::ScrollToTop
            | Message::VersionPagePrev
            | Message::VersionPageNext
            | Message::Retry
            | Message::Runtime { .. }
            | Message::Versions { .. }
            | Message::Categories { .. }
            | Message::Searched { .. }
            | Message::Translations { .. } => self.update_search_and_filters(shared, message),

            // Local parsing, deletions, and icon batches
            Message::Parsed { .. }
            | Message::Saves { .. }
            | Message::Icons { .. }
            | Message::DeleteLocal(_)
            | Message::LocalDeleted { .. } => self.update_local_lists(message),
        }
    }

    fn update_navigation(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetSource(source) => self.set_source(source),
            Message::Close => {
                self.session.source_generation += 1;
                self.panel = None;
                self.begin_close_detail()
            }
            Message::CloseDetail => self.begin_close_detail(),
            Message::DetailSettled(generation) => {
                if self.detail_closing == Some(generation) {
                    self.clear_detail();
                }
                Task::none()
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
            Message::OpenPath(id) => {
                self.open_path(&id);
                Task::none()
            }
            Message::OpenUrl(url) => {
                open_url(&url);
                Task::none()
            }
            Message::OpenInstalledFolder => {
                self.open_installed_folder();
                Task::none()
            }
            Message::Favorites(keys) => {
                self.session.favorites = keys.into_iter().collect();
                self.refresh_favorite_flags();
                Task::none()
            }
            // Handled by the shell (world map gestures, confirmations, installs, removals).
            _ => Task::none(),
        }
    }

    fn update_detail(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenDetail(id) => match self.session.targets.get(&id).cloned() {
                Some(CardTarget::Remote { platform, id }) => {
                    self.session.platform = platform;
                    self.open_detail(id)
                }
                Some(CardTarget::LocalMod {
                    remote: Some((platform, project_id)),
                    ..
                }) => {
                    self.session.kind = RemoteKind::Mods;
                    self.session.platform = platform;
                    self.open_detail(project_id)
                }
                Some(CardTarget::LocalMod { path, remote: None }) => {
                    self.open_local_mod_detail(&path);
                    Task::none()
                }
                _ => Task::none(),
            },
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
            Message::DetailVersionsLoaded {
                seq,
                runtime,
                result,
            } => {
                if seq != self.detail_seq {
                    return Task::none();
                }
                self.detail_versions_loading = false;
                self.detail_runtime = runtime;
                match result {
                    Ok(versions) => {
                        self.detail_versions = versions;
                        self.detail_versions_error = None;
                    }
                    Err(error) => {
                        log::error!("failed to load project versions: {error}");
                        self.detail_versions.clear();
                        self.detail_versions_error = Some(error);
                    }
                }
                Task::none()
            }
            Message::DetailLoaded { seq, result } => self.handle_detail_loaded(seq, *result),
            Message::DetailIcon { seq, image } => {
                if seq == self.detail_seq
                    && let Some(loaded) = self.detail.as_mut()
                {
                    loaded.icon = image.and_then(resolve_icon).or_else(unknown_icon);
                    loaded.icon_loading = false;
                }
                Task::none()
            }
            Message::DetailGalleryImage { seq, url, image } => {
                if seq == self.detail_seq
                    && let Some(loaded) = self.detail.as_mut()
                {
                    if let Some(handle) = image.and_then(resolve_icon) {
                        let ratio = crate::overlays::content::detail::image_ratio(&handle);
                        for shot in &mut loaded.gallery {
                            if shot.url == url {
                                shot.ratio = ratio;
                                shot.image = Some(handle.clone());
                            }
                        }
                    } else {
                        loaded.gallery.retain(|shot| shot.url != url);
                    }
                }
                Task::none()
            }
            Message::DetailBodyImage { seq, url, image } => {
                if seq == self.detail_seq {
                    self.detail_body_images_loading.remove(&url);
                    if let Some(image) = image.and_then(resolve_icon) {
                        self.detail_body_images.insert(url, image);
                    }
                }
                Task::none()
            }
            Message::OpenSave(folder) => self.handle_open_save(folder),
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
                    detail.icon = image.and_then(resolve_icon).or_else(unknown_icon);
                }
                Task::none()
            }
            Message::ToggleDetailSection(index) => {
                if let Some(open) = self.detail_sections.get_mut(index) {
                    *open = !*open;
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn handle_detail_loaded(
        &mut self,
        seq: u64,
        result: Result<crate::overlays::content::detail::Fetched, String>,
    ) -> Task<Message> {
        // A reply that raced another card belongs to a page nobody is looking at.
        if seq != self.detail_seq {
            return Task::none();
        }

        self.detail_loading = false;
        self.detail_body_images.clear();
        self.detail_body_images_loading.clear();
        match result {
            // The document is parsed here, on the event loop: it holds a
            // `RefCell`, so it cannot cross a thread.
            Ok(fetched) => {
                let icon_url = fetched.icon_url.clone();
                let mut loaded = fetched.into_detail();
                let icon_to_fetch = match icon_url {
                    Some(url) => {
                        if let Some(cached) = cached_icon(&url) {
                            loaded.icon = Some(cached);
                            loaded.icon_loading = false;
                            None
                        } else {
                            loaded.icon = None;
                            loaded.icon_loading = true;
                            Some(url)
                        }
                    }
                    None => {
                        loaded.icon = unknown_icon();
                        loaded.icon_loading = false;
                        None
                    }
                };

                let mut gallery_to_fetch: Vec<String> = Vec::new();
                let mut gallery_seen: HashSet<String> = HashSet::new();
                for shot in &mut loaded.gallery {
                    if let Some(cached) = cached_icon(&shot.url) {
                        shot.ratio = crate::overlays::content::detail::image_ratio(&cached);
                        shot.image = Some(cached);
                    } else if gallery_seen.insert(shot.url.clone()) {
                        gallery_to_fetch.push(shot.url.clone());
                    }
                }

                if loaded.body.is_none()
                    && self
                        .session
                        .detail
                        .as_ref()
                        .is_some_and(|detail| detail.platform == Platform::Modrinth)
                {
                    loaded.body = Some(
                        crate::graphics::widgets::markdown::markdown_view::MarkdownDocument::parse(
                            "",
                        ),
                    );
                }
                self.detail_sections = loaded
                    .body
                    .as_ref()
                    .map(|document| document.default_sections())
                    .unwrap_or_default();
                let body_urls: Vec<String> = loaded
                    .body
                    .as_ref()
                    .map(|document| document.image_urls())
                    .unwrap_or_default();
                let mut body_to_fetch: Vec<String> = Vec::new();
                for url in body_urls {
                    if let Some(cached) = cached_icon(&url) {
                        self.detail_body_images.insert(url, cached);
                    } else {
                        self.detail_body_images_loading.insert(url.clone());
                        body_to_fetch.push(url);
                    }
                }
                self.detail = Some(loaded);
                let seq = self.detail_seq;
                let mut tasks: Vec<Task<Message>> = Vec::new();
                if let Some(url) = icon_to_fetch {
                    tasks.push(Task::perform(
                        async move {
                            let image = fetch_icon(&url).await;
                            Message::DetailIcon { seq, image }
                        },
                        std::convert::identity,
                    ));
                }
                if !gallery_to_fetch.is_empty() {
                    tasks.push(Task::stream(
                        stream::iter(gallery_to_fetch)
                            .map(move |url| async move {
                                let image = fetch_icon(&url).await;
                                Message::DetailGalleryImage { seq, url, image }
                            })
                            .buffer_unordered(8),
                    ));
                }
                if !body_to_fetch.is_empty() {
                    tasks.push(Task::stream(
                        stream::iter(body_to_fetch)
                            .map(move |url| async move {
                                let image = fetch_icon(&url).await;
                                Message::DetailBodyImage { seq, url, image }
                            })
                            .buffer_unordered(8),
                    ));
                }
                Task::batch(tasks)
            }
            Err(error) => {
                log::error!("failed to load the detail panel: {error}");
                self.detail = None;
                self.detail_sections.clear();
                Task::none()
            }
        }
    }

    fn handle_open_save(&mut self, folder: String) -> Task<Message> {
        self.cancel_detail_close();
        self.session.detail = None;
        self.detail = None;
        self.detail_installed = None;
        self.detail_loading = false;
        self.detail_sections.clear();
        self.detail_body_images.clear();
        self.detail_body_images_loading.clear();
        self.detail_seq += 1;
        self.open_save = Some(folder.clone());
        self.save_detail = self.build_save();
        if let Some(detail) = self.save_detail.as_mut() {
            detail.icon = self
                .saves
                .cards
                .iter()
                .find(|card| card.id == folder)
                .and_then(|card| card.icon.clone());
        }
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

    fn update_version_picker(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Download => self.open_version_picker(PickerMode::Download),
            Message::SwitchVersion => self.open_version_picker(PickerMode::Switch),
            Message::VersionPicker(picker_msg) => self.handle_picker_message(picker_msg),
            Message::VersionPickerSettled(generation) => {
                if self.picker.closing == Some(generation) {
                    self.picker.closing = None;
                }
                Task::none()
            }
            Message::IncompatibleConfirmSettled(generation) => {
                if self.incompatible_confirm.closing == Some(generation) {
                    self.incompatible_confirm.closing = None;
                    self.incompatible_confirm.pending = None;
                }
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn update_search_and_filters(
        &mut self,
        shared: &mut Shared,
        message: Message,
    ) -> Task<Message> {
        match message {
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
            Message::Scrolled {
                offset,
                viewport,
                content,
            } => {
                self.scroll_back.update(offset, viewport, content);
                if self.can_load_more() && offset + viewport >= content - LOAD_MORE_THRESHOLD {
                    let text = Text::of(shared);
                    return self.load_next_page(&text);
                }
                Task::none()
            }
            Message::ScrollToTop => {
                let Some(panel) = self.panel else {
                    return Task::none();
                };
                let target = self.scroll_back.toggle();
                iced::widget::operation::scroll_to_animated(
                    crate::overlays::content::panel_scroll_id(panel),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(target),
                    },
                )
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
                let filters = self.ensure_filters();
                Task::batch([filters, self.run_search(&text, 1)])
            }
            Message::Runtime {
                generation,
                runtime,
            } => {
                let text = Text::of(shared);
                self.runtime_ready(&text, generation, &runtime)
            }
            Message::Versions { options } => {
                let failed = options.is_none();
                self.session.version_options = options.unwrap_or_default();
                self.session.versions_settled = true;
                self.session.filters_failed |= failed;
                // The selection can only be found once this list exists.
                self.sync_version_page();
                self.push_search();
                Task::none()
            }
            Message::Categories { key, options } => {
                self.session.categories_pending.remove(&key);
                let failed = options.is_none();
                self.session
                    .categories
                    .insert(key, options.unwrap_or_default());
                self.session.filters_failed |= failed;
                self.push_search();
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
            _ => Task::none(),
        }
    }

    fn update_local_lists(&mut self, message: Message) -> Task<Message> {
        match message {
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
                // The open save's chips and spawn come from the parse, so refresh it.
                self.refresh_save_detail();
                self.repanel(&instance, grid)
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
                self.set_cards(Grid::Saves, cards)
            }
            Message::Icons { grid, items } => {
                for (rows, image) in items {
                    self.place_icon(grid, &rows, image);
                }
                Task::none()
            }
            Message::DeleteLocal(id) => self.delete_local(&id),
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
            _ => Task::none(),
        }
    }

    // ------------------------------------------------------------- helpers --

    fn set_source(&mut self, source: ContentSource) -> Task<Message> {
        self.session.source = source;
        self.session.source_generation += 1;
        if let Some(platform) = platform_of_source(source) {
            self.session.platform = platform;
            self.session.form = SearchForm::default();
            self.search.query.clear();
        }
        if self.session.kind == RemoteKind::Packs {
            return Task::done(Message::Runtime {
                generation: self.session.source_generation,
                runtime: instance::InstanceRuntime::default(),
            });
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
        let local = self.session.source == ContentSource::Local;
        if !local {
            let list = list_key(self.session.kind, self.session.source);
            initialize_list(&mut self.session, &list, runtime);
            self.session.targets.clear();
        }
        self.remote_failed = false;
        self.remote_offline = false;
        self.remote_loading_more = false;
        self.scroll_back.reset();

        if local {
            // A local source never belongs to the packs panel, which has no local
            // half.
            return match self.session.kind {
                RemoteKind::Mods => self.show_local(Grid::LocalMods),
                RemoteKind::ResourcePacks => self.show_local(Grid::LocalResourcePacks),
                RemoteKind::Packs => Task::none(),
            };
        }

        // The list being shown is the grid a resize re-lays out from here on, and
        // it is re-laid out now — a local list in particular was loaded while
        // another source was open, at whatever width the panel had then.
        self.show_grid(Grid::Remote);
        let filters = self.ensure_filters();
        Task::batch([filters, self.run_search(text, 1)])
    }

    /// Shows one local grid, starting its parse if the cache does not answer, and
    /// draws whatever the cache holds.
    fn show_local(&mut self, grid: Grid) -> Task<Message> {
        self.show_grid(grid);
        let instance = self.session.instance_id.clone();
        let parse = self.start_parse(&instance, grid, true);
        let projection = self.project_local(grid);
        match parse {
            Some(parse) => Task::batch([parse, projection]),
            None => projection,
        }
    }

    /// Draws one local kind from the cache; a kind that has not been parsed yet
    /// stays as it is, under its spinner.
    fn project_local(&mut self, grid: Grid) -> Task<Message> {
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
                let targets: Vec<(String, CardTarget)> = mods
                    .iter()
                    .map(|mod_info| {
                        let path = mod_info.path.to_string_lossy().to_string();
                        let remote = mod_info
                            .source
                            .zip(mod_info.source_id.as_ref())
                            .map(|(source, id)| (Platform::from_api(source), id.clone()));
                        (path.clone(), CardTarget::LocalMod { path, remote })
                    })
                    .collect();
                for (id, target) in targets {
                    self.session.targets.insert(id, target);
                }
                self.set_cards(Grid::LocalMods, cards)
            }
            Grid::LocalResourcePacks => {
                let Some(packs) = self.cache.resourcepacks(&instance) else {
                    return Task::none();
                };
                let cards: Vec<PendingCard> = packs.iter().map(resourcepack_card).collect();
                self.report_local(Grid::LocalResourcePacks, cards)
            }
            Grid::Remote => Task::none(),
        }
    }

    /// What every local grid does with the cards it built: the row's file is the
    /// target of its actions, so it goes in before the cards are drawn.
    fn report_local(&mut self, grid: Grid, cards: Vec<PendingCard>) -> Task<Message> {
        for card in &cards {
            self.session
                .targets
                .insert(card.id.clone(), CardTarget::Path(card.id.clone()));
        }
        self.set_cards(grid, cards)
    }

    /// Replaces a grid's cards, laying them out for the width the panel has, and
    /// starts the fetches its icons still need.
    fn set_cards(&mut self, grid: Grid, pending: Vec<PendingCard>) -> Task<Message> {
        // Folded by url: a page can show the same default icon on several rows, and
        // one download of it serves all of them. A card that already carries a
        // decoded buffer has nothing to fetch, and neither has one whose url an
        // earlier list decoded.
        let mut icons: Vec<(String, Vec<(usize, String)>)> = Vec::new();
        for (index, card) in pending.iter().enumerate() {
            let Some(url) = card
                .icon_url
                .as_deref()
                .map(str::trim)
                .filter(|url| !url.is_empty())
            else {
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

        let (cards, height) = self.build_grid_cards(grid, pending);
        let fallback_height = (self.panel_height - TITLE_BAR_HEIGHT).max(0.0);

        self.open_grid = Some(grid);
        let view = self.grid_mut(grid);
        view.cards = cards;
        view.height = height.unwrap_or(fallback_height);

        load_icons(grid, icons)
    }

    /// Appends new remote cards to the existing grid and re-lays out the whole
    /// list, starting icon fetches at the newly appended indices.
    fn append_remote_cards(&mut self, pending: Vec<PendingCard>) -> Task<Message> {
        if pending.is_empty() {
            return Task::none();
        }
        let start_index = self.remote.cards.len();
        let mut icons: Vec<(String, Vec<(usize, String)>)> = Vec::new();
        for (offset, card) in pending.iter().enumerate() {
            let Some(url) = card
                .icon_url
                .as_deref()
                .map(str::trim)
                .filter(|url| !url.is_empty())
            else {
                continue;
            };
            if card.icon.is_some() || cached_icon(url).is_some() {
                continue;
            }
            let index = start_index + offset;
            let id = card.id.clone();
            match icons.iter_mut().find(|(existing, _)| existing == url) {
                Some((_, rows)) => rows.push((index, id)),
                None => icons.push((url.to_string(), vec![(index, id)])),
            }
        }

        let (mut new_cards, _) = self.build_grid_cards(Grid::Remote, pending);
        self.remote.cards.append(&mut new_cards);
        self.remote.height = layout(
            &mut self.remote.cards,
            self.grid_width,
            Grid::Remote.card_height(),
        );

        load_icons(Grid::Remote, icons)
    }

    fn build_grid_cards(
        &self,
        grid: Grid,
        pending: Vec<PendingCard>,
    ) -> (Vec<ContentCard>, Option<f32>) {
        let mut cards: Vec<ContentCard> = pending
            .into_iter()
            .map(|card| {
                let favorited = favorited(&self.session, &card.id);
                finish_card(favorited, card)
            })
            .collect();
        let height = if cards.is_empty() {
            None
        } else {
            Some(layout(&mut cards, self.grid_width, grid.card_height()))
        };
        (cards, height)
    }

    fn grid_mut(&mut self, grid: Grid) -> &mut GridView {
        match grid {
            Grid::Saves => &mut self.saves,
            Grid::LocalMods => &mut self.local_mods,
            Grid::LocalResourcePacks => &mut self.local_resourcepacks,
            Grid::Remote => &mut self.remote,
        }
    }

    /// Makes `grid` the one on screen and re-lays it out at the current panel width.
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

    pub(crate) fn sync_instance(&mut self, instance: &str) -> bool {
        if self.session.instance_id == instance {
            return false;
        }
        self.session.instance_id = instance.to_string();
        if self.panel != Some(Panel::Packs) {
            self.session.targets.clear();
        }
        clear_data_url_icons();
        true
    }

    /// Favourites, updated optimistically and rolled back if the write fails.
    fn toggle_favorite(&mut self, id: &str) {
        let Some((platform, id)) = (match self.session.targets.get(id) {
            Some(CardTarget::Remote { platform, id }) => Some((*platform, id.clone())),
            _ => self
                .session
                .detail
                .as_ref()
                .filter(|detail| detail.id == id)
                .map(|detail| (detail.platform, detail.id.clone())),
        }) else {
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

    /// Opens a remote project's detail page and fires its metadata, version
    /// list, and installed-state fetches in parallel.
    fn open_detail(&mut self, id: String) -> Task<Message> {
        use crate::overlays::content::detail;

        self.cancel_detail_close();
        self.save_detail = None;
        self.open_save = None;
        self.detail_local_mod = None;
        self.session.detail = Some(OpenDetail {
            platform: self.session.platform,
            kind: self.session.kind,
            id: id.clone(),
            installed_files: Vec::new(),
        });
        self.detail = None;
        self.detail_installed = None;
        self.detail_versions.clear();
        self.detail_versions_loading = false;
        self.detail_versions_error = None;
        self.picker = VersionPickerState::default();
        self.incompatible_confirm = IncompatibleConfirmState::default();
        self.detail_loading = true;
        self.detail_sections.clear();
        self.detail_body_images.clear();
        self.detail_body_images_loading.clear();
        self.detail_operating = false;
        self.detail_task_id = -1;
        self.detail_progress = 0.0;
        self.detail_progress_max = 0.0;
        self.detail_progress_text.clear();
        self.detail_seq += 1;
        let seq = self.detail_seq;
        let platform = self.session.platform;

        let owned = id.clone();
        let page = Task::perform(
            async move { detail::load(platform, &owned).await },
            move |result| Message::DetailLoaded {
                seq,
                result: Box::new(result),
            },
        );

        let versions = self.fetch_detail_versions();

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
            Some(installed) => Task::batch([page, versions, installed]),
            None => Task::batch([page, versions]),
        }
    }

    fn open_local_mod_detail(&mut self, path: &str) {
        let Some(mods) = self.cache.mods(&self.session.instance_id) else {
            return;
        };
        let Some(mod_info) = mods
            .iter()
            .find(|item| item.path.to_string_lossy() == path)
            .cloned()
        else {
            return;
        };
        let (icon, icon_loading) = match self.local_mods.cards.iter().find(|card| card.id == path) {
            Some(card) if card.icon_loading => (None, true),
            Some(card) => (card.icon.clone().or_else(unknown_icon), false),
            None => (unknown_icon(), false),
        };

        self.cancel_detail_close();
        self.save_detail = None;
        self.open_save = None;
        self.session.detail = None;
        self.detail = None;
        self.detail_installed = None;
        self.detail_versions.clear();
        self.detail_versions_loading = false;
        self.detail_versions_error = None;
        self.picker = VersionPickerState::default();
        self.incompatible_confirm = IncompatibleConfirmState::default();
        self.detail_loading = false;
        self.detail_sections.clear();
        self.detail_body_images.clear();
        self.detail_body_images_loading.clear();
        self.detail_operating = false;
        self.detail_task_id = -1;
        self.detail_progress = 0.0;
        self.detail_progress_max = 0.0;
        self.detail_progress_text.clear();
        self.detail_seq += 1;

        self.detail_local_mod = Some(LocalModDetail {
            path: mod_info.path,
            name: mod_info.name,
            description: mod_info.description.unwrap_or_default(),
            version: mod_info.version.unwrap_or_default(),
            icon,
            icon_loading,
            disabled: mod_info.disabled,
        });
    }

    fn fetch_detail_versions(&mut self) -> Task<Message> {
        let Some(detail) = self.session.detail.clone() else {
            return Task::none();
        };
        let instance_id = self.session.instance_id.clone();
        let seq = self.detail_seq;
        self.detail_versions_loading = true;
        self.detail_versions_error = None;

        Task::perform(
            async move {
                let runtime = match instance::get_instance_by_id(&instance_id).await {
                    Some(inst) => RuntimeConstraint {
                        instance_name: inst.config.name,
                        minecraft: (!inst.config.runtime.minecraft.is_empty())
                            .then_some(inst.config.runtime.minecraft),
                        loader: inst
                            .config
                            .runtime
                            .mod_loader_type
                            .map(|loader| loader.to_string().to_lowercase()),
                    },
                    None => RuntimeConstraint::default(),
                };
                let result = crate::overlays::content::versions::fetch_versions(
                    detail.platform,
                    detail.kind,
                    &detail.id,
                    &runtime,
                )
                .await;
                (runtime, result)
            },
            move |(runtime, result)| Message::DetailVersionsLoaded {
                seq,
                runtime,
                result,
            },
        )
    }

    fn open_version_picker(&mut self, mode: PickerMode) -> Task<Message> {
        if self.session.detail.is_none() || self.detail_operating {
            return Task::none();
        }
        self.picker.open = true;
        self.picker.closing = None;
        self.picker.generation = self.picker.generation.wrapping_add(1);
        self.picker.mode = mode;
        self.picker.search.clear();
        self.picker.channel = ChannelFilter::All;
        self.picker.compatible_only = true;
        self.picker.scroll_y = 0.0;

        let reset_scroll = iced::widget::operation::scroll_to(
            iced::widget::Id::new(VERSION_LIST_ID),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        );

        if self.detail_versions.is_empty() && !self.detail_versions_loading {
            Task::batch([reset_scroll, self.fetch_detail_versions()])
        } else {
            reset_scroll
        }
    }

    pub(crate) fn close_version_picker(&mut self) -> Task<Message> {
        if !self.picker.open {
            return Task::none();
        }
        self.picker.open = false;
        self.picker.generation = self.picker.generation.wrapping_add(1);
        let generation = self.picker.generation;
        self.picker.closing = Some(generation);
        let duration = crate::overlays::content::version_picker::EXIT_DURATION;
        Task::perform(
            async move {
                tokio::time::sleep(duration).await;
                generation
            },
            Message::VersionPickerSettled,
        )
    }

    fn handle_picker_message(&mut self, msg: PickerMessage) -> Task<Message> {
        match msg {
            PickerMessage::Close => self.close_version_picker(),
            PickerMessage::SearchChanged(query) => {
                self.picker.search = query;
                self.picker.scroll_y = 0.0;
                iced::widget::operation::scroll_to(
                    iced::widget::Id::new(VERSION_LIST_ID),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(0.0),
                    },
                )
            }
            PickerMessage::ChannelChanged(channel) => {
                self.picker.channel = channel;
                self.picker.scroll_y = 0.0;
                iced::widget::operation::scroll_to(
                    iced::widget::Id::new(VERSION_LIST_ID),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(0.0),
                    },
                )
            }
            PickerMessage::CompatibleOnlyToggled(only) => {
                self.picker.compatible_only = only;
                self.picker.scroll_y = 0.0;
                iced::widget::operation::scroll_to(
                    iced::widget::Id::new(VERSION_LIST_ID),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(0.0),
                    },
                )
            }
            PickerMessage::ClearFilters => {
                self.picker.search.clear();
                self.picker.channel = ChannelFilter::All;
                self.picker.compatible_only = false;
                self.picker.scroll_y = 0.0;
                iced::widget::operation::scroll_to(
                    iced::widget::Id::new(VERSION_LIST_ID),
                    iced::widget::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(0.0),
                    },
                )
            }
            PickerMessage::Retry => self.fetch_detail_versions(),
            PickerMessage::PickVersion(_) => Task::none(),
            PickerMessage::Scrolled {
                content_y,
                viewport_height,
            } => {
                self.picker.scroll_y = content_y;
                self.picker.viewport_height = viewport_height;
                Task::none()
            }
        }
    }

    pub(crate) fn version_by_id(&self, id: &str) -> Option<RemoteVersion> {
        self.detail_versions.iter().find(|v| v.id == id).cloned()
    }

    pub(crate) fn version_needs_incompatible_warning(&self, version: &RemoteVersion) -> bool {
        let Some(detail) = self.session.detail.as_ref() else {
            return false;
        };
        !version.compatible && self.detail_runtime.has_filter(detail.kind)
    }

    pub(crate) fn open_incompatible_confirm(&mut self, version: RemoteVersion) {
        self.incompatible_confirm.open = true;
        self.incompatible_confirm.closing = None;
        self.incompatible_confirm.generation = self.incompatible_confirm.generation.wrapping_add(1);
        self.incompatible_confirm.pending = Some(version);
    }

    pub(crate) fn close_incompatible_confirm(&mut self) -> Task<Message> {
        if !self.incompatible_confirm.open {
            return Task::none();
        }
        self.incompatible_confirm.open = false;
        self.incompatible_confirm.generation = self.incompatible_confirm.generation.wrapping_add(1);
        let generation = self.incompatible_confirm.generation;
        self.incompatible_confirm.closing = Some(generation);
        let duration = crate::overlays::dialogs::popup_dialog::EXIT_DURATION;
        Task::perform(
            async move {
                tokio::time::sleep(duration).await;
                generation
            },
            Message::IncompatibleConfirmSettled,
        )
    }

    pub(crate) fn take_pending_incompatible_version(&mut self) -> Option<RemoteVersion> {
        self.incompatible_confirm.pending.clone()
    }

    pub(crate) fn open_installed_folder(&self) {
        let path = if let Some(local) = self.detail_local_mod.as_ref() {
            Some(local.path.to_string_lossy().into_owned())
        } else {
            self.session
                .detail
                .as_ref()
                .and_then(|detail| detail.installed_files.first())
                .map(|file| file.path.to_string_lossy().into_owned())
        };
        if let Some(path) = path
            && let Err(error) = reveal_in_dir(&path)
        {
            log::warn!("failed to reveal {path}: {error}");
        }
    }

    pub(crate) fn apply_local_mod_disabled(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        disabled: bool,
    ) {
        if let Some(local) = self.detail_local_mod.as_mut() {
            if let Some(new_path) = paths.into_iter().next() {
                local.path = new_path;
            }
            local.disabled = disabled;
        } else if let Some(detail) = self.session.detail.as_mut() {
            for (file, new_path) in detail.installed_files.iter_mut().zip(paths) {
                file.path = new_path;
                file.disabled = disabled;
            }
        }
    }

    /// Re-reads the open save's details, which is what a parse landing while its
    /// panel is up has to do.
    fn refresh_save_detail(&mut self) {
        if self.open_save.is_none() {
            return;
        }
        let icon = self
            .save_detail
            .as_ref()
            .filter(|detail| Some(&detail.folder) == self.open_save.as_ref())
            .and_then(|detail| detail.icon.clone());
        self.save_detail = self.build_save();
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

    fn open_path(&mut self, id: &str) {
        let path = match self.session.targets.get(id) {
            Some(CardTarget::Path(path)) | Some(CardTarget::LocalMod { path, .. }) => {
                Some(path.clone())
            }
            // A save's target is its folder name, not a path: the instance the
            // grid was read for is what turns it into one.
            Some(CardTarget::Save(folder)) => {
                content::saves::get_save_path(&self.session.instance_id, folder).ok()
            }
            _ if self.open_save.as_deref() == Some(id) => {
                content::saves::get_save_path(&self.session.instance_id, id).ok()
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

    /// The Minecraft release list and the platform's categories, each asked for at
    /// most once per session.
    fn ensure_filters(&mut self) -> Task<Message> {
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
        self.push_search();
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
    fn push_search(&mut self) {
        let form = &self.session.form;
        let kind = self.session.kind;
        let platform = self.session.platform;

        self.search.placeholder = search_placeholder(kind).to_string();
        self.search.version_chips = self
            .session
            .version_options
            .iter()
            .map(|option| ChipView {
                value: option.clone(),
                // A version is not in any table; it reads as itself.
                label: option.clone(),
                selected: form.versions.iter().any(|chosen| chosen == option),
                accent: FilterAccent::MinecraftVersion,
            })
            .collect();

        let mut rows: Vec<FilterRowView> = Vec::new();
        if kind.has_loaders() {
            rows.push(FilterRowView {
                label: crate::localization::content::content_text::loader(),
                chips: [
                    LoaderKind::Fabric,
                    LoaderKind::Forge,
                    LoaderKind::Neoforge,
                    LoaderKind::Quilt,
                ]
                .iter()
                .map(|loader| ChipView {
                    value: loader.key().to_string(),
                    label: loader.name().to_string(),
                    selected: form.loaders.iter().any(|chosen| chosen == loader.key()),
                    accent: loader_accent(*loader),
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
                label: crate::localization::content::content_text::version(),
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
                label: chip_label(kind, platform, &option.label_key, &option.name),
                selected: form.categories.iter().any(|chosen| chosen == &option.value),
                accent: FilterAccent::Lavender,
            })
            .collect();
        categories.push(ChipView {
            value: "favorites".to_string(),
            label: crate::localization::content::content_text::favorites().to_string(),
            selected: form.favorites_only,
            accent: FilterAccent::Favorites,
        });
        rows.push(FilterRowView {
            label: crate::localization::content::content_text::category(),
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
        let is_version = self
            .session
            .version_options
            .iter()
            .any(|option| option == value);
        let form = &mut self.session.form;
        if LoaderKind::from_key(value).is_some() {
            toggle(&mut form.loaders, value);
        } else if is_version {
            toggle(&mut form.versions, value);
        } else if value == "favorites" {
            form.favorites_only = !form.favorites_only;
        } else {
            form.favorites_only = false;
            toggle(&mut form.categories, value);
        }
        self.push_search();
        self.run_search(text, 1)
    }

    /// Whether the active remote list can load another page on scroll.
    fn can_load_more(&self) -> bool {
        if self.session.source == ContentSource::Local
            || self.remote_loading
            || self.remote_loading_more
            || self.remote_failed
            || self.remote_offline
            || self.search.loading
            || self.search.failed
            || self.remote.cards.is_empty()
        {
            return false;
        }
        let (loaded, total) = self.page();
        loaded < total
    }

    /// Fetches the next page of the active remote list for infinite scroll.
    fn load_next_page(&mut self, text: &Text) -> Task<Message> {
        let (loaded, total) = self.page();
        if loaded >= total {
            return Task::none();
        }
        self.run_search(text, loaded + 1)
    }

    /// One page of one list: from the cache when it has been seen, and from the
    /// platform when it has not.
    fn run_search(&mut self, text: &Text, page: usize) -> Task<Message> {
        // The request is identified, and every earlier request for this list is
        // invalidated, before anything else happens.
        self.session.form.page = page;
        let list = list_key(self.session.kind, self.session.source);
        let request = request_key_of(&self.session, page);
        let entry = self.session.lists.entry(list.clone()).or_default();
        entry.token += 1;
        let token = entry.token;

        if page == 1 {
            self.session.pages.entry(list.clone()).or_insert((1, 0)).0 = 1;
            self.remote_failed = false;
            self.remote_offline = false;
            self.remote_loading_more = false;
            self.scroll_back.reset();
        }

        // The cache is read *before* the loading flag is raised, so a page that has
        // been seen is drawn without the spinner a fresh request shows.
        let cached = self
            .session
            .lists
            .get(&list)
            .and_then(|entry| entry.cache.get(&request))
            .cloned();
        if let Some((cards, total)) = cached {
            if page == 1 {
                let reset = self.reset_open_scroll();
                let show =
                    self.show_results(text, &list, self.session.platform, page, cards, total);
                return Task::batch([reset, show]);
            }
            return self.append_results(text, &list, self.session.platform, page, cards, total);
        }

        // The request is composed from a snapshot: the task runs on another thread
        // and may not reach the state.
        let platform = self.session.platform;
        let kind = self.session.kind;
        let form = self.session.form.clone();
        let generation = self.session.source_generation;
        if page == 1 {
            self.remote_loading = true;
            self.remote_loading_more = false;
        } else {
            self.remote_loading_more = true;
        }

        let reset = if page == 1 {
            self.reset_open_scroll()
        } else {
            Task::none()
        };

        let reply_list = list.clone();
        let fetch = Task::perform(
            async move { search(platform, kind, form).await },
            move |result| Message::Searched {
                list: reply_list.clone(),
                page,
                generation,
                token,
                result,
            },
        );
        Task::batch([reset, fetch])
    }

    fn reset_open_scroll(&self) -> Task<Message> {
        let Some(panel) = self.panel else {
            return Task::none();
        };
        iced::widget::operation::scroll_to(
            crate::overlays::content::panel_scroll_id(panel),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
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
        // An answer for a request the user has switched away from is dropped
        // before caching.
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
                if page > 1 {
                    self.remote_loading_more = false;
                    // Stop auto-triggering additional pages on scroll until a
                    // new search resets the page counter.
                    let loaded = page.saturating_sub(1);
                    self.session.pages.insert(list, (loaded, loaded));
                    return Task::none();
                }
                self.session.targets.clear();
                self.session.pages.insert(list, (page, 0));
                let cards = self.set_cards(Grid::Remote, Vec::new());
                self.remote_loading = false;
                match failure.kind {
                    FailureKind::Network => self.remote_offline = true,
                    FailureKind::Other => self.remote_failed = true,
                }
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
        if page == 1 {
            self.show_results(text, &list, platform, page, cards, total)
        } else {
            self.append_results(text, &list, platform, page, cards, total)
        }
    }

    /// Whether `list` is the remote list on screen. A local source has no remote
    /// list, even though `platform` still names the last remote one.
    fn list_is_open(&self, list: &str) -> bool {
        self.session.source != ContentSource::Local
            && list_key(self.session.kind, self.session.source) == list
    }

    /// Draws the first page of results — from the cache or straight off the wire.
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
        let cards = self.filter_favorites(cards);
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
        self.remote_loading_more = false;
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
            Grid::Remote,
            cards.into_iter().map(|built| built.card).collect(),
        );
        self.apply_translations();
        Task::batch([drawn, self.ensure_translations(text, platform, ids)])
    }

    /// Appends a subsequent page (`page > 1`) of results to the existing grid.
    fn append_results(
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
        let cards = self.filter_favorites(cards);
        let total_pages = total.div_ceil(page_size(platform)).max(1);
        let mut new_cards = Vec::with_capacity(cards.len());
        let mut new_ids = Vec::with_capacity(cards.len());
        for built in cards {
            if let CardTarget::Remote { id, .. } = &built.target {
                if self.session.targets.contains_key(id) {
                    continue;
                }
                self.session
                    .targets
                    .insert(id.clone(), built.target.clone());
                new_ids.push(id.clone());
            }
            new_cards.push(built.card);
        }
        self.session
            .pages
            .insert(list.to_string(), (page, total_pages));
        self.remote_loading_more = false;
        let drawn = self.append_remote_cards(new_cards);
        self.apply_translations();
        Task::batch([drawn, self.ensure_translations(text, platform, new_ids)])
    }

    fn filter_favorites(&self, cards: Vec<BuiltCard>) -> Vec<BuiltCard> {
        if self.session.form.favorites_only {
            cards
                .into_iter()
                .filter(|built| match &built.target {
                    CardTarget::Remote { platform, id } => self.session.is_favorited(*platform, id),
                    _ => true,
                })
                .collect()
        } else {
            cards
        }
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
        if grid == Grid::LocalMods
            && let Some(local) = self.detail_local_mod.as_mut()
        {
            let local_path = local.path.to_string_lossy();
            if rows.iter().any(|(_, id)| id == local_path.as_ref()) {
                local.icon.clone_from(&icon);
                local.icon_loading = false;
            }
        }
    }

    /// Redraws the page the overlay shows when a parse of its kind lands.
    ///
    /// Only the open one: a grid is laid out at the width of the panel showing it,
    /// and projecting into a closed one would take over the grid a window resize
    /// re-lays out.
    fn repanel(&mut self, instance: &str, grid: Grid) -> Task<Message> {
        if instance != self.session.instance_id {
            return Task::none();
        }
        if self.panel.and_then(Panel::grid) != Some(grid) {
            return Task::none();
        }
        self.project_local(grid)
    }

    /// Starts a parse of one local kind. `deduped` is [`Content::ensure`]'s case —
    /// it runs on every game screen apply, so a search keystroke must not start a
    /// second parse over the same folder; a write passes `false`.
    fn start_parse(&mut self, instance: &str, grid: Grid, deduped: bool) -> Option<Task<Message>> {
        if !grid.local() {
            return None;
        }
        // A fresh entry answers on its own, and so does one already being parsed. A
        // refresh is exempt from the first because it has just invalidated the
        // entry on purpose — that is the whole of what it is for.
        if deduped && (self.cache.fresh(instance, grid) || self.cache.parsing(instance, grid)) {
            return None;
        }
        let seq = self.cache.begin_parse(instance, grid);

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
    // Modpacks create a new instance, so their search starts with no preselected
    // filters from the current instance.
    if session.kind == RemoteKind::Packs {
        return;
    }
    if session.kind.has_loaders()
        && let Some(loader) = &runtime.mod_loader_type
    {
        session.form.loaders.push(loader.to_string().to_lowercase());
    }
    if !runtime.minecraft.is_empty() {
        session.form.versions.push(runtime.minecraft.clone());
    }
}

fn platform_of_source(source: ContentSource) -> Option<Platform> {
    match source {
        ContentSource::Local => None,
        ContentSource::Modrinth => Some(Platform::Modrinth),
        ContentSource::CurseForge => Some(Platform::CurseForge),
    }
}

fn source_for_platform(platform: Platform) -> ContentSource {
    match platform {
        Platform::Modrinth => ContentSource::Modrinth,
        Platform::CurseForge => ContentSource::CurseForge,
    }
}

/// The key one list's page state is filed under. It is the *source*
/// (`"local" | "modrinth" | "curseforge"`), not the platform: the local lists have
/// no platform of their own.
fn list_key(kind: RemoteKind, source: ContentSource) -> String {
    format!("{}:{}", kind.key(), source.key())
}

/// `(1, 0)` for a list that has not searched yet, which hides its page bar.
fn pages_of(
    pages: &HashMap<String, (usize, usize)>,
    kind: RemoteKind,
    source: ContentSource,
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::overlays::content::remote::{
        MODRINTH_PAGE_SIZE, curseforge_search_params, effective_search_loaders, modrinth_facets,
        request_key,
    };

    #[test]
    fn an_empty_grid_is_given_the_room_below_the_title_bar() {
        let mut content = Content::new();
        content.panel_height = 620.0;

        content.show_grid(Grid::Saves);

        assert_eq!(content.grid(Grid::Saves).height, 620.0 - TITLE_BAR_HEIGHT);
    }

    #[test]
    fn a_list_only_ever_reads_its_own_pages() {
        let mut pages = HashMap::new();
        pages.insert(
            list_key(RemoteKind::Mods, ContentSource::Modrinth),
            (1, 247),
        );
        pages.insert(
            list_key(RemoteKind::Mods, ContentSource::CurseForge),
            (3, 158),
        );

        assert_eq!(
            pages_of(&pages, RemoteKind::Mods, ContentSource::Local),
            (1, 0)
        );
        assert_eq!(
            pages_of(&pages, RemoteKind::Mods, ContentSource::Modrinth),
            (1, 247)
        );
        assert_eq!(
            pages_of(&pages, RemoteKind::Mods, ContentSource::CurseForge),
            (3, 158)
        );
        assert_eq!(
            pages_of(&pages, RemoteKind::ResourcePacks, ContentSource::CurseForge),
            (1, 0)
        );
    }

    #[test]
    fn the_carousel_steps_by_the_chips_before_its_page() {
        let mut content = Content::new();
        content.session.version_options = [
            "1.21.1", "1.21", "1.20.6", "1.20.4", "1.20.1", "1.19.4", "1.19.2", "1.18.2",
        ]
        .iter()
        .map(|version| (*version).to_string())
        .collect();

        content.push_search();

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
        let mut content = Content::new();
        content.grid_width = 1000.0;
        content.session.kind = RemoteKind::Mods;
        content.session.platform = Platform::Modrinth;

        content.push_search();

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
    fn the_page_pair_of_a_new_list_hides_its_bar() {
        let content = Content::new();

        assert_eq!(content.page(), (1, 0));
        assert!(!content.remote_loading_more());
        assert_eq!(content.panel(), None);
    }

    #[test]
    fn infinite_scroll_appends_deduplicated_pages_and_stops_at_total() {
        let mut content = Content::new();
        content.panel = Some(Panel::Mods);
        content.session.kind = RemoteKind::Mods;
        content.session.platform = Platform::Modrinth;
        content.session.source = ContentSource::Modrinth;
        content.grid_width = 800.0;
        content.panel_height = 600.0;

        let text = Text { locale: "en_us" };
        let list = list_key(RemoteKind::Mods, ContentSource::Modrinth);
        let built = |id: &str| BuiltCard {
            card: PendingCard {
                id: id.to_string(),
                title: id.to_string(),
                ..PendingCard::default()
            },
            target: CardTarget::Remote {
                platform: Platform::Modrinth,
                id: id.to_string(),
            },
        };

        let _ = content.show_results(
            &text,
            &list,
            Platform::Modrinth,
            1,
            vec![built("a"), built("b")],
            MODRINTH_PAGE_SIZE + 1,
        );
        assert_eq!(content.remote.cards.len(), 2);
        assert!(content.can_load_more());

        let _ = content.append_results(
            &text,
            &list,
            Platform::Modrinth,
            2,
            vec![built("b"), built("c")],
            MODRINTH_PAGE_SIZE + 1,
        );
        assert_eq!(content.remote.cards.len(), 3);
        assert_eq!(content.remote.cards[2].id, "c");
        assert!(!content.can_load_more());
    }

    #[test]
    fn back_to_top_appears_only_past_threshold() {
        let mut content = Content::new();
        assert!(!content.scroll_back().shown());

        content.scroll_back.update(100.0, 600.0, 2000.0);
        assert!(!content.scroll_back().shown());

        content.scroll_back.update(240.0, 600.0, 2000.0);
        assert!(content.scroll_back().shown());
    }

    #[test]
    fn initialize_list_leaves_modpack_filters_empty() {
        let mut packs_session = ContentSession {
            kind: RemoteKind::Packs,
            ..Default::default()
        };
        initialize_list(
            &mut packs_session,
            "packs:modrinth",
            &instance::InstanceRuntime {
                minecraft: "1.21.1".into(),
                mod_loader_type: Some(instance::ModLoaderType::Fabric),
                mod_loader_version: Some("0.16.0".into()),
            },
        );
        assert!(packs_session.form.loaders.is_empty());
        assert!(packs_session.form.versions.is_empty());
        assert!(packs_session.form.categories.is_empty());
        assert!(!packs_session.form.favorites_only);
    }

    #[test]
    fn initialize_list_seeds_only_instance_loader_and_queries_expand_compatible_loaders() {
        let mut quilt_session = ContentSession {
            kind: RemoteKind::Mods,
            ..Default::default()
        };
        initialize_list(
            &mut quilt_session,
            "mods:modrinth",
            &instance::InstanceRuntime {
                minecraft: "1.21.1".into(),
                mod_loader_type: Some(instance::ModLoaderType::Quilt),
                mod_loader_version: Some("0.26.0".into()),
            },
        );
        assert_eq!(quilt_session.form.loaders, vec!["quilt"]);
        assert_eq!(
            modrinth_facets(RemoteKind::Mods, &quilt_session.form),
            vec![
                vec!["project_type:mod".to_string()],
                vec![
                    "categories:quilt".to_string(),
                    "categories:fabric".to_string()
                ],
                vec!["versions:1.21.1".to_string()],
            ]
        );
        assert_eq!(
            curseforge_search_params(RemoteKind::Mods, &quilt_session.form)["modLoaderTypes"],
            json!("[5,4]")
        );
        // Modpacks stay strict even when Quilt is selected.
        assert_eq!(
            modrinth_facets(RemoteKind::Packs, &quilt_session.form),
            vec![
                vec!["project_type:modpack".to_string()],
                vec!["categories:quilt".to_string()],
                vec!["versions:1.21.1".to_string()],
            ]
        );
        // Selecting both Quilt and Fabric deduplicates to the same effective query key.
        let mut quilt_and_fabric = quilt_session.form.clone();
        quilt_and_fabric.loaders.push("fabric".into());
        assert_eq!(
            request_key(RemoteKind::Mods, Platform::Modrinth, 1, &quilt_session.form),
            request_key(RemoteKind::Mods, Platform::Modrinth, 1, &quilt_and_fabric)
        );

        // NeoForge expands to include Forge only when the version filter is exactly 1.20.1.
        let neoforge_1201 = SearchForm {
            loaders: vec!["neoforge".into()],
            versions: vec!["1.20.1".into()],
            ..Default::default()
        };
        assert_eq!(
            effective_search_loaders(RemoteKind::Mods, &neoforge_1201),
            vec!["neoforge", "forge"]
        );
        assert_eq!(
            curseforge_search_params(RemoteKind::Mods, &neoforge_1201)["modLoaderTypes"],
            json!("[6,1]")
        );

        let neoforge_multi_version = SearchForm {
            loaders: vec!["neoforge".into()],
            versions: vec!["1.20.1".into(), "1.21.1".into()],
            ..Default::default()
        };
        assert_eq!(
            effective_search_loaders(RemoteKind::Mods, &neoforge_multi_version),
            vec!["neoforge"]
        );

        let neoforge_unfiltered = SearchForm {
            loaders: vec!["neoforge".into()],
            versions: Vec::new(),
            ..Default::default()
        };
        assert_eq!(
            effective_search_loaders(RemoteKind::Mods, &neoforge_unfiltered),
            vec!["neoforge"]
        );

        let neoforge_1211 = SearchForm {
            loaders: vec!["neoforge".into()],
            versions: vec!["1.21.1".into()],
            ..Default::default()
        };
        assert_eq!(
            effective_search_loaders(RemoteKind::Mods, &neoforge_1211),
            vec!["neoforge"]
        );
    }

    #[test]
    fn detail_without_icon_falls_back_to_unknown_server_icon() {
        let mut content = Content::new();
        let mut shared = Shared::new(config::Config::default());
        content.session.detail = Some(OpenDetail {
            platform: Platform::Modrinth,
            kind: RemoteKind::Mods,
            id: "badoptimizations".into(),
            installed_files: Vec::new(),
        });
        content.detail_seq = 1;
        content.detail_loading = true;

        let fetched = crate::overlays::content::detail::Fetched {
            title: "BadOptimizations".into(),
            icon_url: None,
            project_url: "https://modrinth.com/mod/badoptimizations".into(),
            source_url: String::new(),
            source_label: String::new(),
            source_is_github: false,
            downloads: "1M".into(),
            followers: "1K".into(),
            has_followers: true,
            description: "Optimization mod".into(),
            body: None,
            gallery_urls: Vec::new(),
        };

        let _ = content.update(
            &mut shared,
            Message::DetailLoaded {
                seq: 1,
                result: Box::new(Ok(fetched)),
            },
        );

        let loaded = content.detail.as_ref().expect("loaded detail");
        assert!(!loaded.icon_loading);
        assert_eq!(loaded.icon, unknown_icon());
    }

    #[test]
    fn detail_images_load_asynchronously_with_loading_state_and_settle() {
        let mut content = Content::new();
        let mut shared = Shared::new(config::Config::default());
        content.session.detail = Some(OpenDetail {
            platform: Platform::Modrinth,
            kind: RemoteKind::Mods,
            id: "sodium".into(),
            installed_files: Vec::new(),
        });
        content.detail_seq = 2;
        content.detail_loading = true;

        let fetched = crate::overlays::content::detail::Fetched {
            title: "Sodium".into(),
            icon_url: Some("https://example.invalid/icon.png".into()),
            project_url: "https://modrinth.com/mod/sodium".into(),
            source_url: String::new(),
            source_label: String::new(),
            source_is_github: false,
            downloads: "10M".into(),
            followers: "10K".into(),
            has_followers: true,
            description: "Renderer".into(),
            body: Some("![shot](https://example.invalid/readme.png)".into()),
            gallery_urls: vec![
                "https://example.invalid/shot-ok.png".into(),
                "https://example.invalid/shot-fail.png".into(),
            ],
        };

        let _ = content.update(
            &mut shared,
            Message::DetailLoaded {
                seq: 2,
                result: Box::new(Ok(fetched)),
            },
        );

        let loaded = content.detail.as_ref().expect("loaded detail");
        assert!(loaded.icon_loading);
        assert!(loaded.icon.is_none());
        assert_eq!(loaded.gallery.len(), 2);
        assert!(loaded.gallery.iter().all(|shot| shot.image.is_none()));
        assert!(
            content
                .detail_body_images_loading
                .contains("https://example.invalid/readme.png")
        );

        // Icon failure settles loading and falls back to unknown-server.
        let _ = content.update(
            &mut shared,
            Message::DetailIcon {
                seq: 2,
                image: None,
            },
        );
        let loaded = content.detail.as_ref().expect("loaded detail");
        assert!(!loaded.icon_loading);
        assert_eq!(loaded.icon, unknown_icon());

        // Successful gallery image fills in with its aspect ratio; failed one is removed.
        let _ = content.update(
            &mut shared,
            Message::DetailGalleryImage {
                seq: 2,
                url: "https://example.invalid/shot-ok.png".into(),
                image: Some(PendingImage {
                    key: "https://example.invalid/shot-ok.png".into(),
                    width: 4,
                    height: 2,
                    rgba: vec![255; 4 * 2 * 4],
                }),
            },
        );
        let _ = content.update(
            &mut shared,
            Message::DetailGalleryImage {
                seq: 2,
                url: "https://example.invalid/shot-fail.png".into(),
                image: None,
            },
        );
        let loaded = content.detail.as_ref().expect("loaded detail");
        assert_eq!(loaded.gallery.len(), 1);
        assert!(loaded.gallery[0].image.is_some());
        assert_eq!(loaded.gallery[0].ratio, 2.0);

        // README body image clears loading state once settled.
        let _ = content.update(
            &mut shared,
            Message::DetailBodyImage {
                seq: 2,
                url: "https://example.invalid/readme.png".into(),
                image: None,
            },
        );
        assert!(content.detail_body_images_loading.is_empty());
    }

    #[test]
    fn detail_icon_shows_loading_until_settled_then_falls_back_on_failure() {
        let mut content = Content::new();
        content.session.detail = Some(OpenDetail {
            platform: Platform::Modrinth,
            kind: RemoteKind::Mods,
            id: "pending-mod".into(),
            installed_files: Vec::new(),
        });
        content.detail_loading = true;

        // While the detail request is still in flight, do not prematurely fall
        // back to the unknown-server icon.
        let loading_card = content.open_card().expect("open card");
        assert!(loading_card.icon_loading);
        assert!(loading_card.icon.is_none());

        // A local mod detail opened while its card's icon is still decoding
        // stays in icon_loading until place_icon settles it (falling back on failure).
        let path = "/tmp/example.jar";
        content.open_grid = Some(Grid::LocalMods);
        content.local_mods.cards.push(ContentCard {
            id: path.into(),
            icon: None,
            icon_loading: true,
            ..ContentCard::default()
        });
        content.detail_local_mod = Some(LocalModDetail {
            path: std::path::PathBuf::from(path),
            name: "Example".into(),
            description: String::new(),
            version: "1.0.0".into(),
            icon: None,
            icon_loading: true,
            disabled: false,
        });

        content.place_icon(Grid::LocalMods, &[(0, path.into())], None);

        let local = content.local_mod_detail().expect("local mod detail");
        assert!(!local.icon_loading);
        assert_eq!(local.icon, unknown_icon());
    }

    #[test]
    fn mounted_panel_survives_close_until_settled() {
        let mut content = Content::new();
        let mut shared = Shared::new(config::Config::default());

        let _ = content.open("inst", Panel::Mods);
        assert_eq!(content.panel(), Some(Panel::Mods));
        assert_eq!(content.mounted_panel(), Some(Panel::Mods));

        let _ = content.update(&mut shared, Message::Close);
        assert_eq!(content.panel(), None);
        assert_eq!(content.mounted_panel(), Some(Panel::Mods));

        content.clear_mounted_panel();
        assert_eq!(content.mounted_panel(), None);

        let _ = content.open_packs("inst");
        assert_eq!(content.mounted_panel(), Some(Panel::Packs));
        let _ = content.update(&mut shared, Message::Close);
        assert_eq!(content.mounted_panel(), Some(Panel::Packs));
    }
}
