// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Remote search queries, category/version filter fetching, and Modrinth /
//! CurseForge response parsing.

use content::remote::search::{SearchError, SearchHit, SearchKind, SearchQuery};
use iced::Task;

use super::controller::Message;
use super::projection::plain_tag;
use crate::overlays::content::model::{
    ActionKind, BuiltCard, CardTagKind, CardTarget, CategoryOption, ContentSession, LoaderKind,
    PendingCard, Platform, RemoteKind, SearchForm,
};

#[cfg(test)]
pub(crate) use content::remote::search::MODRINTH_PAGE_SIZE;

pub(crate) const LOADER_SLUGS: [LoaderKind; 4] = [
    LoaderKind::Fabric,
    LoaderKind::Forge,
    LoaderKind::Quilt,
    LoaderKind::Neoforge,
];

/// How many results one page of `platform`'s list carries.
pub(crate) fn page_size(platform: Platform) -> usize {
    content::remote::search::page_size(remote_api(platform))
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

/// The content crate's own spelling of a platform, which its remote calls take.
pub(crate) fn remote_api(platform: Platform) -> content::remote::RemotePlatform {
    match platform {
        Platform::Modrinth => content::remote::RemotePlatform::Modrinth,
        Platform::CurseForge => content::remote::RemotePlatform::CurseForge,
    }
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
pub(crate) fn request_key_of(session: &ContentSession, page: usize) -> String {
    request_key(session.kind, session.platform, page, &session.form)
}

/// Expands selected loaders with compatible fallback loaders for mod searches
/// (deduplicated, preserving order). Modpack searches stay strict.
pub(crate) fn effective_search_loaders(kind: RemoteKind, form: &SearchForm) -> Vec<String> {
    if !kind.has_loaders() {
        return Vec::new();
    }
    if kind != RemoteKind::Mods {
        return form.loaders.clone();
    }
    let exact_mc = (form.versions.len() == 1).then(|| form.versions[0].as_str());
    let mut loaders = Vec::with_capacity(form.loaders.len());
    let mut push_unique = |value: &str| {
        if !loaders.iter().any(|existing: &String| existing == value) {
            loaders.push(value.to_string());
        }
    };
    for loader in &form.loaders {
        match LoaderKind::from_key(&loader.to_ascii_lowercase()) {
            Some(loader_kind) => {
                for compat in loader_kind.compatible_loaders(exact_mc) {
                    push_unique(compat.key());
                }
            }
            None => push_unique(loader),
        }
    }
    loaders
}

pub(crate) fn request_key(
    kind: RemoteKind,
    platform: Platform,
    page: usize,
    form: &SearchForm,
) -> String {
    let loaders = effective_search_loaders(kind, form);
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        kind.key(),
        platform.key(),
        page,
        form.query.trim(),
        loaders.join(","),
        form.versions.join(","),
        form.categories.join(","),
    )
}

pub(crate) fn chip_label(
    kind: RemoteKind,
    platform: Platform,
    key: &str,
    fallback: &str,
) -> String {
    if key == "favorites" {
        return crate::localization::content::content_text::favorites().to_string();
    }
    if let Some(loader) = LoaderKind::from_key(key) {
        return loader.name().to_string();
    }
    match category(kind, platform, key) {
        Some(label) => label.to_string(),
        None if fallback.is_empty() => key.to_string(),
        None => fallback.to_string(),
    }
}

/// Every category slug the catalogues carry a label for.
///
/// The table is data rather than a chain of `if`s because a lookup is what it is;
/// the context travels with the row so a translator's `msgctxt` stays stable.
// i18n-keys-begin: these are catalogue category labels, not text a `view`
// draws — `category()` looks each one up in the catalogue when it is shown.
type CategoryText = fn() -> &'static str;
type Category = (&'static str, &'static str, &'static str, CategoryText);

const CATEGORIES: &[Category] = &[
    (
        "mods",
        "curseforge",
        "adventure-rpg",
        crate::localization::content::category_mods_curseforge::adventure_rpg,
    ),
    (
        "mods",
        "curseforge",
        "armor-weapons-tools",
        crate::localization::content::category_mods_curseforge::armor_tools_weapons,
    ),
    (
        "mods",
        "curseforge",
        "world-gen",
        crate::localization::content::category_mods_curseforge::world_generation,
    ),
    (
        "mods",
        "curseforge",
        "technology",
        crate::localization::content::category_mods_curseforge::technology,
    ),
    (
        "mods",
        "curseforge",
        "magic",
        crate::localization::content::category_mods_curseforge::magic,
    ),
    (
        "mods",
        "curseforge",
        "storage",
        crate::localization::content::category_mods_curseforge::storage,
    ),
    (
        "mods",
        "curseforge",
        "library-api",
        crate::localization::content::category_mods_curseforge::library_api,
    ),
    (
        "mods",
        "curseforge",
        "map-information",
        crate::localization::content::category_mods_curseforge::maps_info,
    ),
    (
        "mods",
        "curseforge",
        "utility-qol",
        crate::localization::content::category_mods_curseforge::utility_qol,
    ),
    (
        "mods",
        "curseforge",
        "server-utility",
        crate::localization::content::category_mods_curseforge::server_utility,
    ),
    (
        "mods",
        "curseforge",
        "mc-food",
        crate::localization::content::category_mods_curseforge::food,
    ),
    (
        "mods",
        "curseforge",
        "performance",
        crate::localization::content::category_mods_curseforge::performance,
    ),
    (
        "mods",
        "curseforge",
        "bug-fixes",
        crate::localization::content::category_mods_curseforge::bug_fixes,
    ),
    (
        "mods",
        "curseforge",
        "redstone",
        crate::localization::content::category_mods_curseforge::redstone,
    ),
    (
        "mods",
        "curseforge",
        "cosmetic",
        crate::localization::content::category_mods_curseforge::cosmetic,
    ),
    (
        "mods",
        "curseforge",
        "mc-miscellaneous",
        crate::localization::content::category_mods_curseforge::miscellaneous,
    ),
    (
        "mods",
        "curseforge",
        "education",
        crate::localization::content::category_mods_curseforge::education,
    ),
    (
        "mods",
        "curseforge",
        "mc-addons",
        crate::localization::content::category_mods_curseforge::addons,
    ),
    (
        "mods",
        "curseforge",
        "creativemode",
        crate::localization::content::category_mods_curseforge::creative_mode,
    ),
    (
        "mods",
        "curseforge",
        "horror",
        crate::localization::content::category_mods_curseforge::horror,
    ),
    (
        "mods",
        "modrinth",
        "adventure",
        crate::localization::content::category_mods_modrinth::adventure,
    ),
    (
        "mods",
        "modrinth",
        "cursed",
        crate::localization::content::category_mods_modrinth::cursed,
    ),
    (
        "mods",
        "modrinth",
        "decoration",
        crate::localization::content::category_mods_modrinth::decoration,
    ),
    (
        "mods",
        "modrinth",
        "economy",
        crate::localization::content::category_mods_modrinth::economy,
    ),
    (
        "mods",
        "modrinth",
        "equipment",
        crate::localization::content::category_mods_modrinth::equipment,
    ),
    (
        "mods",
        "modrinth",
        "food",
        crate::localization::content::category_mods_modrinth::food,
    ),
    (
        "mods",
        "modrinth",
        "game-mechanics",
        crate::localization::content::category_mods_modrinth::game_mechanics,
    ),
    (
        "mods",
        "modrinth",
        "library",
        crate::localization::content::category_mods_modrinth::library,
    ),
    (
        "mods",
        "modrinth",
        "magic",
        crate::localization::content::category_mods_modrinth::magic,
    ),
    (
        "mods",
        "modrinth",
        "management",
        crate::localization::content::category_mods_modrinth::management,
    ),
    (
        "mods",
        "modrinth",
        "minigame",
        crate::localization::content::category_mods_modrinth::minigame,
    ),
    (
        "mods",
        "modrinth",
        "mobs",
        crate::localization::content::category_mods_modrinth::mobs,
    ),
    (
        "mods",
        "modrinth",
        "optimization",
        crate::localization::content::category_mods_modrinth::optimization,
    ),
    (
        "mods",
        "modrinth",
        "social",
        crate::localization::content::category_mods_modrinth::social,
    ),
    (
        "mods",
        "modrinth",
        "storage",
        crate::localization::content::category_mods_modrinth::storage,
    ),
    (
        "mods",
        "modrinth",
        "technology",
        crate::localization::content::category_mods_modrinth::technology,
    ),
    (
        "mods",
        "modrinth",
        "transportation",
        crate::localization::content::category_mods_modrinth::transportation,
    ),
    (
        "mods",
        "modrinth",
        "utility",
        crate::localization::content::category_mods_modrinth::utility,
    ),
    (
        "mods",
        "modrinth",
        "worldgen",
        crate::localization::content::category_mods_modrinth::world_generation,
    ),
    (
        "resourcepacks",
        "curseforge",
        "miscellaneous",
        crate::localization::content::category_resourcepacks_curseforge::miscellaneous,
    ),
    (
        "resourcepacks",
        "curseforge",
        "traditional",
        crate::localization::content::category_resourcepacks_curseforge::traditional,
    ),
    (
        "resourcepacks",
        "curseforge",
        "photo-realistic",
        crate::localization::content::category_resourcepacks_curseforge::photorealistic,
    ),
    (
        "resourcepacks",
        "curseforge",
        "animated",
        crate::localization::content::category_resourcepacks_curseforge::animated,
    ),
    (
        "resourcepacks",
        "curseforge",
        "steampunk",
        crate::localization::content::category_resourcepacks_curseforge::steampunk,
    ),
    (
        "resourcepacks",
        "curseforge",
        "modern",
        crate::localization::content::category_resourcepacks_curseforge::modern,
    ),
    (
        "resourcepacks",
        "curseforge",
        "mod-support",
        crate::localization::content::category_resourcepacks_curseforge::mod_support,
    ),
    (
        "resourcepacks",
        "curseforge",
        "font-packs",
        crate::localization::content::category_resourcepacks_curseforge::font_packs,
    ),
    (
        "resourcepacks",
        "curseforge",
        "data-packs",
        crate::localization::content::category_resourcepacks_curseforge::data_packs,
    ),
    (
        "resourcepacks",
        "curseforge",
        "medieval",
        crate::localization::content::category_resourcepacks_curseforge::medieval,
    ),
    (
        "resourcepacks",
        "modrinth",
        "combat",
        crate::localization::content::category_resourcepacks_modrinth::combat,
    ),
    (
        "resourcepacks",
        "modrinth",
        "cursed",
        crate::localization::content::category_resourcepacks_modrinth::cursed,
    ),
    (
        "resourcepacks",
        "modrinth",
        "decoration",
        crate::localization::content::category_resourcepacks_modrinth::decoration,
    ),
    (
        "resourcepacks",
        "modrinth",
        "modded",
        crate::localization::content::category_resourcepacks_modrinth::modded,
    ),
    (
        "resourcepacks",
        "modrinth",
        "realistic",
        crate::localization::content::category_resourcepacks_modrinth::realistic,
    ),
    (
        "resourcepacks",
        "modrinth",
        "simplistic",
        crate::localization::content::category_resourcepacks_modrinth::simplistic,
    ),
    (
        "resourcepacks",
        "modrinth",
        "themed",
        crate::localization::content::category_resourcepacks_modrinth::themed,
    ),
    (
        "resourcepacks",
        "modrinth",
        "tweaks",
        crate::localization::content::category_resourcepacks_modrinth::tweaks,
    ),
    (
        "resourcepacks",
        "modrinth",
        "utility",
        crate::localization::content::category_resourcepacks_modrinth::utility,
    ),
    (
        "resourcepacks",
        "modrinth",
        "vanilla-like",
        crate::localization::content::category_resourcepacks_modrinth::vanilla_like,
    ),
    (
        "packs",
        "curseforge",
        "tech",
        crate::localization::content::category_packs_curseforge::technology,
    ),
    (
        "packs",
        "curseforge",
        "magic",
        crate::localization::content::category_packs_curseforge::magic,
    ),
    (
        "packs",
        "curseforge",
        "sci-fi",
        crate::localization::content::category_packs_curseforge::sci_fi,
    ),
    (
        "packs",
        "curseforge",
        "adventure-and-rpg",
        crate::localization::content::category_packs_curseforge::adventure_rpg,
    ),
    (
        "packs",
        "curseforge",
        "exploration",
        crate::localization::content::category_packs_curseforge::exploration,
    ),
    (
        "packs",
        "curseforge",
        "mini-game",
        crate::localization::content::category_packs_curseforge::minigame,
    ),
    (
        "packs",
        "curseforge",
        "quests",
        crate::localization::content::category_packs_curseforge::quests,
    ),
    (
        "packs",
        "curseforge",
        "hardcore",
        crate::localization::content::category_packs_curseforge::hardcore,
    ),
    (
        "packs",
        "curseforge",
        "map-based",
        crate::localization::content::category_packs_curseforge::map_based,
    ),
    (
        "packs",
        "curseforge",
        "small-light",
        crate::localization::content::category_packs_curseforge::lightweight,
    ),
    (
        "packs",
        "curseforge",
        "extra-large",
        crate::localization::content::category_packs_curseforge::extra_large,
    ),
    (
        "packs",
        "curseforge",
        "combat-pvp",
        crate::localization::content::category_packs_curseforge::combat_pvp,
    ),
    (
        "packs",
        "curseforge",
        "multiplayer",
        crate::localization::content::category_packs_curseforge::multiplayer,
    ),
    (
        "packs",
        "curseforge",
        "ftb-official-pack",
        crate::localization::content::category_packs_curseforge::ftb_modpacks,
    ),
    (
        "packs",
        "curseforge",
        "skyblock",
        crate::localization::content::category_packs_curseforge::skyblock,
    ),
    (
        "packs",
        "curseforge",
        "vanilla",
        crate::localization::content::category_packs_curseforge::vanilla_plus,
    ),
    (
        "packs",
        "curseforge",
        "horror",
        crate::localization::content::category_packs_curseforge::horror,
    ),
    (
        "packs",
        "curseforge",
        "expert",
        crate::localization::content::category_packs_curseforge::expert,
    ),
    (
        "packs",
        "modrinth",
        "adventure",
        crate::localization::content::category_packs_modrinth::adventure,
    ),
    (
        "packs",
        "modrinth",
        "challenging",
        crate::localization::content::category_packs_modrinth::challenging,
    ),
    (
        "packs",
        "modrinth",
        "combat",
        crate::localization::content::category_packs_modrinth::combat,
    ),
    (
        "packs",
        "modrinth",
        "kitchen-sink",
        crate::localization::content::category_packs_modrinth::kitchen_sink,
    ),
    (
        "packs",
        "modrinth",
        "lightweight",
        crate::localization::content::category_packs_modrinth::lightweight,
    ),
    (
        "packs",
        "modrinth",
        "magic",
        crate::localization::content::category_packs_modrinth::magic,
    ),
    (
        "packs",
        "modrinth",
        "multiplayer",
        crate::localization::content::category_packs_modrinth::multiplayer,
    ),
    (
        "packs",
        "modrinth",
        "optimization",
        crate::localization::content::category_packs_modrinth::optimization,
    ),
    (
        "packs",
        "modrinth",
        "quests",
        crate::localization::content::category_packs_modrinth::quests,
    ),
    (
        "packs",
        "modrinth",
        "technology",
        crate::localization::content::category_packs_modrinth::technology,
    ),
];

/// The translated category name for `key`, if the table has one.
fn category(kind: RemoteKind, platform: Platform, key: &str) -> Option<&'static str> {
    CATEGORIES
        .iter()
        .find(|(category_kind, category_platform, slug, _)| {
            *category_kind == kind.key() && *category_platform == platform.key() && *slug == key
        })
        .map(|(_, _, _, text)| text())
}

/// The Minecraft release list, newest first. Settles either way: a failure is the
/// panel's own to show, not a reason to wait for an answer that is not coming.
pub(crate) fn fetch_versions() -> Task<Message> {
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
pub(crate) fn fetch_categories(key: String, kind: RemoteKind, platform: Platform) -> Task<Message> {
    let reply_key = key.clone();
    Task::perform(
        async move {
            match content::remote::search::fetch_categories(remote_api(platform), search_kind(kind))
                .await
            {
                Ok(categories) => Some(
                    categories
                        .into_iter()
                        .map(|category| CategoryOption {
                            value: category.value,
                            label_key: category.slug,
                            name: category.fallback,
                        })
                        .collect(),
                ),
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

fn search_kind(kind: RemoteKind) -> SearchKind {
    match kind {
        RemoteKind::Mods => SearchKind::Mods,
        RemoteKind::ResourcePacks => SearchKind::ResourcePacks,
        RemoteKind::Packs => SearchKind::Packs,
    }
}

fn to_search_query(platform: Platform, kind: RemoteKind, form: &SearchForm) -> SearchQuery {
    SearchQuery {
        query: form.query.clone(),
        versions: form.versions.clone(),
        loaders: effective_search_loaders(kind, form),
        categories: form.categories.clone(),
        page: form.page,
        page_size: page_size(platform),
    }
}

pub(crate) async fn search(
    platform: Platform,
    kind: RemoteKind,
    form: SearchForm,
) -> Result<(Vec<BuiltCard>, usize), RequestFailure> {
    let query = to_search_query(platform, kind, &form);
    content::remote::search::search(remote_api(platform), search_kind(kind), &query)
        .await
        .map(|page| {
            let cards = page
                .hits
                .into_iter()
                .map(|hit| hit_to_card(platform, kind, hit))
                .collect();
            (cards, page.total)
        })
        .map_err(|error| match error {
            SearchError::Network(message) => RequestFailure {
                kind: FailureKind::Network,
                message,
            },
            SearchError::NotConfigured | SearchError::Failed(_) => RequestFailure {
                kind: FailureKind::Other,
                message: error.to_string(),
            },
        })
}

fn hit_to_card(platform: Platform, kind: RemoteKind, hit: SearchHit) -> BuiltCard {
    let tags = match platform {
        Platform::Modrinth if kind.has_loaders() => hit
            .loaders
            .iter()
            .filter_map(|slug| LoaderKind::from_key(slug))
            .map(|loader| plain_tag(loader.name(), CardTagKind::Loader(loader)))
            .collect(),
        Platform::Modrinth => Vec::new(),
        Platform::CurseForge => hit
            .game_versions
            .first()
            .map(|version| vec![plain_tag(version, CardTagKind::Version)])
            .unwrap_or_default(),
    };
    BuiltCard {
        card: PendingCard {
            id: hit.id.clone(),
            link: hit.url,
            title: hit.title,
            subtitle: format!("by {}", hit.author),
            has_subtitle: true,
            description: hit.description,
            tags,
            icon: None,
            icon_url: hit.icon_url,
            action_kind: ActionKind::Favorite,
            ..PendingCard::default()
        },
        target: CardTarget::Remote {
            platform,
            id: hit.id,
        },
    }
}

#[cfg(test)]
pub(crate) fn modrinth_facets(kind: RemoteKind, form: &SearchForm) -> Vec<Vec<String>> {
    content::remote::search::modrinth_facets(
        search_kind(kind),
        &to_search_query(Platform::Modrinth, kind, form),
    )
}

#[cfg(test)]
pub(crate) fn curseforge_search_params(kind: RemoteKind, form: &SearchForm) -> serde_json::Value {
    content::remote::search::curseforge_search_params(
        search_kind(kind),
        &to_search_query(Platform::CurseForge, kind, form),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlays::content::icons::unknown_icon;
    use crate::overlays::content::projection::finish_card;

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

    #[test]
    fn a_chip_reads_the_catalogues_word_for_its_slug() {
        assert_eq!(
            chip_label(RemoteKind::Mods, Platform::CurseForge, "technology", ""),
            "Technology"
        );
        // The lists answer with their own set: a slug with no entry reads as the
        // platform's own name for it, and with neither, as the slug itself.
        assert_eq!(
            chip_label(
                RemoteKind::Mods,
                Platform::CurseForge,
                "brand-new",
                "Brand New"
            ),
            "Brand New"
        );
        assert_eq!(
            chip_label(RemoteKind::Mods, Platform::Modrinth, "brand-new", ""),
            "brand-new"
        );
        // Loaders and the favourites chip name themselves.
        assert_eq!(
            chip_label(RemoteKind::Mods, Platform::Modrinth, "neoforge", ""),
            "NeoForge"
        );
        assert_eq!(
            chip_label(RemoteKind::Mods, Platform::Modrinth, "favorites", ""),
            "Favorites"
        );
    }

    #[test]
    fn empty_or_missing_icon_url_falls_back_without_spinning() {
        let hit = SearchHit {
            id: "badoptimizations".into(),
            url: "https://modrinth.com/mod/badoptimizations".into(),
            title: "BadOptimizations".into(),
            author: "thosea".into(),
            description: "Optimization mod".into(),
            icon_url: None,
            loaders: vec!["fabric".into()],
            game_versions: vec!["1.20.1".into()],
        };
        let built = hit_to_card(Platform::Modrinth, RemoteKind::Mods, hit);
        assert!(built.card.icon_url.is_none());

        let finished = finish_card(false, built.card);
        assert!(!finished.icon_loading);
        assert_eq!(finished.icon, unknown_icon());

        // Even if a PendingCard arrives with an empty icon_url directly, it must
        // settle on the fallback icon instead of spinning indefinitely.
        let direct = finish_card(
            false,
            PendingCard {
                id: "direct".into(),
                icon_url: Some("   ".into()),
                ..PendingCard::default()
            },
        );
        assert!(!direct.icon_loading);
        assert_eq!(direct.icon, unknown_icon());
    }
}
