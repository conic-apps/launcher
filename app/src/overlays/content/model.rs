// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! UI-neutral data for the content browser: cards, tags, search bookkeeping and session state.

use std::collections::{HashMap, HashSet};

use content::remote::{ContentKind, InstalledFile, RemotePlatform};

/// The action column a card draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ActionKind {
    #[default]
    None,
    Favorite,
    File,
}

/// The mod loaders the content lists recognise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LoaderKind {
    Fabric,
    Forge,
    Quilt,
    Neoforge,
    LiteLoader,
}

impl LoaderKind {
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Fabric => "fabric",
            Self::Forge => "forge",
            Self::Quilt => "quilt",
            Self::Neoforge => "neoforge",
            Self::LiteLoader => "liteloader",
        }
    }

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Fabric => "Fabric",
            Self::Forge => "Forge",
            Self::Quilt => "Quilt",
            Self::Neoforge => "NeoForge",
            Self::LiteLoader => "LiteLoader",
        }
    }

    pub(crate) const fn from_key(key: &str) -> Option<Self> {
        match key.as_bytes() {
            b"fabric" => Some(Self::Fabric),
            b"forge" => Some(Self::Forge),
            b"quilt" => Some(Self::Quilt),
            b"neoforge" => Some(Self::Neoforge),
            b"liteloader" => Some(Self::LiteLoader),
            _ => None,
        }
    }

    pub(crate) const fn curseforge_type(self) -> Option<i64> {
        match self {
            Self::Forge => Some(1),
            Self::Fabric => Some(4),
            Self::Quilt => Some(5),
            Self::Neoforge => Some(6),
            Self::LiteLoader => None,
        }
    }

    /// Returns the loaders an instance running `self` on `minecraft` can load,
    /// ordered from native to compatible fallback.
    pub(crate) fn compatible_loaders(self, minecraft: Option<&str>) -> &'static [LoaderKind] {
        match self {
            Self::Quilt => &[Self::Quilt, Self::Fabric],
            // NeoForge 47 (1.20.1) kept Forge mod compatibility before 1.20.2 broke it.
            Self::Neoforge if minecraft == Some("1.20.1") => &[Self::Neoforge, Self::Forge],
            Self::Fabric => &[Self::Fabric],
            Self::Forge => &[Self::Forge],
            Self::Neoforge => &[Self::Neoforge],
            Self::LiteLoader => &[Self::LiteLoader],
        }
    }
}

/// A save's game mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl GameMode {
    pub(crate) const fn from_game_type(game_type: Option<i32>) -> Option<Self> {
        match game_type {
            Some(0) => Some(Self::Survival),
            Some(1) => Some(Self::Creative),
            Some(2) => Some(Self::Adventure),
            Some(3) => Some(Self::Spectator),
            _ => None,
        }
    }
}

/// The kind of a card tag, which decides its pill and colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CardTagKind {
    #[default]
    Plain,
    Version,
    Loader(LoaderKind),
    GameMode(GameMode),
    CommandEnabled,
    LastPlayed,
}

/// The relative-time bucket a save's last-played tag names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum RelativeTimeKind {
    #[default]
    Never,
    JustNow,
    HoursAgo,
    Yesterday,
    MonthDay,
    YearMonthDay,
}

/// The kind of remote list showing; only one list is ever open.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RemoteKind {
    Mods,
    ResourcePacks,
    Packs,
}

impl RemoteKind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Mods => "mods",
            Self::ResourcePacks => "resourcepacks",
            Self::Packs => "packs",
        }
    }

    /// CurseForge's `classId`.
    pub(crate) fn curseforge_class(self) -> i64 {
        match self {
            Self::Mods => 6,
            Self::ResourcePacks => 12,
            Self::Packs => 4471,
        }
    }

    /// The Modrinth `project_type` facet.
    pub(crate) fn modrinth_type(self) -> &'static str {
        match self {
            Self::Mods => "mod",
            Self::ResourcePacks => "resourcepack",
            Self::Packs => "modpack",
        }
    }

    /// Whether the kind's cards carry loader tags and use the loader filter.
    pub(crate) fn has_loaders(self) -> bool {
        matches!(self, Self::Mods | Self::Packs)
    }

    /// The instance content folder this kind writes into. Modpacks become
    /// their own instances instead of landing in a content folder.
    pub(crate) fn folder(self) -> Option<&'static str> {
        match self {
            Self::Mods => Some("mods"),
            Self::ResourcePacks => Some("resourcepacks"),
            Self::Packs => None,
        }
    }

    /// The content kind this remote list installs. A modpack is not instance
    /// content, so it has no shared installed-content scope.
    pub(crate) fn content_kind(self) -> Option<ContentKind> {
        match self {
            Self::Mods => Some(ContentKind::Mods),
            Self::ResourcePacks => Some(ContentKind::ResourcePacks),
            Self::Packs => None,
        }
    }

    pub(crate) fn from_key(key: &str) -> Self {
        match key {
            "resourcepacks" => Self::ResourcePacks,
            "packs" => Self::Packs,
            _ => Self::Mods,
        }
    }

    pub(crate) fn from_target(kind: shared::task::TaskContentKind) -> Self {
        match kind {
            shared::task::TaskContentKind::Mods => Self::Mods,
            shared::task::TaskContentKind::ResourcePacks => Self::ResourcePacks,
            shared::task::TaskContentKind::Packs => Self::Packs,
        }
    }

    pub(crate) fn target(self) -> shared::task::TaskContentKind {
        match self {
            Self::Mods => shared::task::TaskContentKind::Mods,
            Self::ResourcePacks => shared::task::TaskContentKind::ResourcePacks,
            Self::Packs => shared::task::TaskContentKind::Packs,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Platform {
    Modrinth,
    CurseForge,
}

impl Platform {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Modrinth => "modrinth",
            Self::CurseForge => "curseforge",
        }
    }

    pub(crate) fn api(self) -> RemotePlatform {
        match self {
            Self::Modrinth => RemotePlatform::Modrinth,
            Self::CurseForge => RemotePlatform::CurseForge,
        }
    }

    pub(crate) fn from_api(platform: RemotePlatform) -> Self {
        match platform {
            RemotePlatform::Modrinth => Self::Modrinth,
            RemotePlatform::CurseForge => Self::CurseForge,
        }
    }

    pub(crate) fn from_key(key: &str) -> Self {
        match key {
            "curseforge" => Self::CurseForge,
            _ => Self::Modrinth,
        }
    }

    pub(crate) fn from_target(platform: shared::task::TaskPlatform) -> Self {
        match platform {
            shared::task::TaskPlatform::Modrinth => Self::Modrinth,
            shared::task::TaskPlatform::CurseForge => Self::CurseForge,
        }
    }

    pub(crate) fn target(self) -> shared::task::TaskPlatform {
        match self {
            Self::Modrinth => shared::task::TaskPlatform::Modrinth,
            Self::CurseForge => shared::task::TaskPlatform::CurseForge,
        }
    }
}

/// A card as the background work builds it: plain data, and an icon as a
/// [`PendingImage`], so it can cross threads.
#[derive(Clone, Default)]
pub(crate) struct PendingCard {
    pub(crate) id: String,
    pub(crate) link: String,
    pub(crate) title: String,
    pub(crate) subtitle: String,
    pub(crate) has_subtitle: bool,
    pub(crate) description: String,
    pub(crate) tags: Vec<PendingTag>,
    /// The icon, when it is already decoded — a `data:` URL, which costs nothing
    /// to decode, or an image this same background pass produced.
    pub(crate) icon: Option<PendingImage>,
    /// Where the icon comes from, when it has not been decoded yet: a local
    /// `data:` URL or a remote `https:` one. Also the card's loading state: with
    /// no icon at all the card shows the unknown-server texture, while this one
    /// shows a spinner until the fetch lands or fails.
    pub(crate) icon_url: Option<String>,
    pub(crate) action_kind: ActionKind,
    pub(crate) mod_disabled: bool,
}

/// An image on its way to the UI thread: a plain buffer. The decode happens on the
/// background thread; building the UI handle from the buffer is a copy.
#[derive(Clone)]
pub(crate) struct PendingImage {
    /// The URL or path it came from, which is also its cache key.
    pub(crate) key: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
}

/// One tag.
#[derive(Clone)]
pub(crate) struct PendingTag {
    pub(crate) text: String,
    pub(crate) label: String,
    pub(crate) kind: CardTagKind,
    pub(crate) time: Option<(RelativeTimeKind, i32, i32, i32, i32)>,
}

/// What a card's id stands for, so a callback carrying only the id can find the
/// thing behind it. Rebuilt whenever a list is loaded.
#[derive(Clone)]
pub(crate) enum CardTarget {
    Remote {
        platform: Platform,
        id: String,
    },
    /// A local mod jar, with its resolved remote project when known.
    LocalMod {
        path: String,
        remote: Option<(Platform, String)>,
    },
    /// A local file — a resource pack — whose folder the card opens.
    Path(String),
    /// A save folder.
    Save(String),
}

/// The open remote list's query and selections, the same shape for all six
/// lists.
#[derive(Clone, Default)]
pub(crate) struct SearchForm {
    pub(crate) query: String,
    pub(crate) loaders: Vec<String>,
    pub(crate) versions: Vec<String>,
    /// Modrinth category slugs, or CurseForge category ids as strings.
    pub(crate) categories: Vec<String>,
    pub(crate) favorites_only: bool,
    pub(crate) page: usize,
}

/// A card and the targets its callbacks need, which only the search knows.
#[derive(Clone)]
pub(crate) struct BuiltCard {
    pub(crate) card: PendingCard,
    pub(crate) target: CardTarget,
}

/// One remote list's search bookkeeping. A source switch destroys and re-creates
/// the list, which keeps this.
#[derive(Default)]
pub(crate) struct ListSearch {
    /// The request key → what that exact request returned: the cards and the
    /// total hit count the page count comes from. A page that has been seen is
    /// drawn without the spinner.
    pub(crate) cache: HashMap<String, (Vec<BuiltCard>, usize)>,
    /// The newest request's number. An answer that belongs to an older request
    /// is dropped rather than drawn over a newer one.
    pub(crate) token: u64,
    /// The instance runtime this list last seeded its filters from, as
    pub(crate) initialized_for: Option<String>,
}

/// One category a remote list offers, as the platform named it.
#[derive(Clone)]
pub(crate) struct CategoryOption {
    /// What the API filters by: a Modrinth slug or a CurseForge id.
    pub(crate) value: String,
    /// The key the category label is looked up under, the slug for both platforms.
    pub(crate) label_key: String,
    /// The platform's own name for it, shown when no catalogue has a label for
    /// the slug.
    pub(crate) name: String,
}

/// The key one list's category options are filed under: the kind and the
/// platform decide the class, and the two never share a table.
pub(crate) fn category_key(kind: RemoteKind, platform: Platform) -> String {
    format!("{}|{}", kind.key(), platform.key())
}

/// The detail panel that is open, and what its buttons act on.
#[derive(Clone)]
pub(crate) struct OpenDetail {
    pub(crate) platform: Platform,
    pub(crate) kind: RemoteKind,
    pub(crate) id: String,
    /// The installed files the project resolved to, for the remove button and
    /// the installed version label.
    pub(crate) installed_files: Vec<InstalledFile>,
}

pub(crate) fn favorite_key(platform: &str, kind: &str, id: &str) -> String {
    format!("{platform}:{kind}:{id}")
}

/// The content browser's session state: what list is open, its query, the search
/// cache and page numbers, the favourites and the open detail. Plain data; the
/// models and the measured layout live in the binding.
pub(crate) struct ContentSession {
    /// The game screen's current instance. Re-read whenever a panel opens.
    pub(crate) instance_id: String,
    pub(crate) favorites: HashSet<String>,
    pub(crate) targets: HashMap<String, CardTarget>,
    pub(crate) kind: RemoteKind,
    pub(crate) platform: Platform,
    pub(crate) source: crate::graphics::widgets::display::header_bar::ContentSource,
    /// Bumped whenever the source changes, so an instance-runtime lookup cannot
    /// apply after a newer switch has replaced it.
    pub(crate) source_generation: u64,
    pub(crate) form: SearchForm,
    /// The Minecraft release list, newest first. Empty until it arrives.
    pub(crate) version_options: Vec<String>,
    /// Whether that list has been answered, with versions or with a failure:
    /// the filter panel waits for it either way rather than half filling in.
    pub(crate) versions_settled: bool,
    /// [`category_key`] → the categories that list offers. A list whose request
    /// failed is present and empty, which is how a settled answer is told from
    /// one still in flight.
    pub(crate) categories: HashMap<String, Vec<CategoryOption>>,
    /// The [`category_key`]s a request is out for, so a second open does not ask
    /// twice.
    pub(crate) categories_pending: HashSet<String>,
    /// The filter data could not be fetched. The search panel answers with its
    /// failure face rather than with a form whose rows are missing.
    pub(crate) filters_failed: bool,
    /// `<kind>:<source>` → that list's `(current page, total pages)`; every list
    /// has its own pair.
    pub(crate) pages: HashMap<String, (usize, usize)>,
    /// `<kind>:<source>` → that list's own search cache and request token.
    pub(crate) lists: HashMap<String, ListSearch>,
    /// Translated project descriptions, keyed `<platform>:<id>`; only for a
    /// Chinese locale, and only for the ids that have been on screen.
    pub(crate) translations: HashMap<String, String>,
    pub(crate) detail: Option<OpenDetail>,
    /// Bumped on every open, so a slow detail response cannot overwrite a newer
    /// panel.
    pub(crate) detail_seq: u64,
}

impl Default for ContentSession {
    fn default() -> Self {
        Self {
            instance_id: String::new(),
            favorites: HashSet::new(),
            targets: HashMap::new(),
            kind: RemoteKind::Mods,
            platform: Platform::Modrinth,
            source: crate::graphics::widgets::display::header_bar::ContentSource::Local,
            source_generation: 0,
            form: SearchForm::default(),
            version_options: Vec::new(),
            versions_settled: false,
            categories: HashMap::new(),
            categories_pending: HashSet::new(),
            filters_failed: false,
            pages: HashMap::new(),
            lists: HashMap::new(),
            translations: HashMap::new(),
            detail: None,
            detail_seq: 0,
        }
    }
}

impl ContentSession {
    pub(crate) fn is_favorited(&self, platform: Platform, id: &str) -> bool {
        self.favorites
            .contains(&favorite_key(platform.key(), self.kind.key(), id))
    }
}
