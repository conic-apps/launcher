// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Remote search queries, category/version filter fetching, and Modrinth /
//! CurseForge response parsing.

use iced::Task;
use serde_json::{Value, json};

use super::controller::Message;
use super::projection::plain_tag;
use crate::overlays::content::model::{
    ActionKind, BuiltCard, CardTagKind, CardTarget, CategoryOption, ContentSession, LoaderKind,
    PendingCard, PendingTag, Platform, RemoteKind, SearchForm,
};
use crate::support::json;

pub(crate) const MODRINTH_PAGE_SIZE: usize = 100;
pub(crate) const CURSEFORGE_PAGE_SIZE: usize = 50;

pub(crate) const LOADER_SLUGS: [LoaderKind; 4] = [
    LoaderKind::Fabric,
    LoaderKind::Forge,
    LoaderKind::Quilt,
    LoaderKind::Neoforge,
];

/// How many results one page of `platform`'s list carries.
pub(crate) fn page_size(platform: Platform) -> usize {
    match platform {
        Platform::Modrinth => MODRINTH_PAGE_SIZE,
        Platform::CurseForge => CURSEFORGE_PAGE_SIZE,
    }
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

pub(crate) async fn search(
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
pub(crate) fn modrinth_facets(kind: RemoteKind, form: &SearchForm) -> Vec<Vec<String>> {
    let mut facets = vec![vec![format!("project_type:{}", kind.modrinth_type())]];
    let loaders = effective_search_loaders(kind, form);
    if !loaders.is_empty() {
        facets.push(
            loaders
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
                .map(str::trim)
                .filter(|url| !url.is_empty())
                .map(str::to_string),
            action_kind: ActionKind::Favorite,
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
                .any(|category| category.as_str() == Some(loader.key()))
        })
        .map(|loader| plain_tag(loader.name(), CardTagKind::Loader(*loader)))
        .collect()
}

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
pub(crate) fn curseforge_search_params(kind: RemoteKind, form: &SearchForm) -> Value {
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
    let loaders = effective_search_loaders(kind, form);
    if !loaders.is_empty() {
        let types: Vec<i64> = loaders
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
        tags.push(plain_tag(version, CardTagKind::Version));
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
                .map(str::trim)
                .filter(|url| !url.is_empty())
                .map(str::to_string),
            action_kind: ActionKind::Favorite,
            ..PendingCard::default()
        },
        target: CardTarget::Remote {
            platform: Platform::CurseForge,
            id: project_id,
        },
    })
}

fn curseforge_loader_type(loader: &str) -> Option<i64> {
    LoaderKind::from_key(loader).and_then(LoaderKind::curseforge_type)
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

    /// A page steps by its own source's bound, so the next one neither overlaps the
    /// previous page nor leaves a gap.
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
    fn a_categories_answer_that_carries_no_list_is_a_failure() {
        assert!(parse_categories(RemoteKind::Mods, Platform::Modrinth, &json!({})).is_none());
        assert!(parse_categories(RemoteKind::Mods, Platform::CurseForge, &json!({})).is_none());
    }

    #[test]
    fn empty_or_missing_icon_url_falls_back_without_spinning() {
        let modrinth_hit = json!({
            "project_id": "badoptimizations",
            "slug": "badoptimizations",
            "project_type": "mod",
            "title": "BadOptimizations",
            "author": "thosea",
            "description": "Optimization mod",
            "icon_url": "",
        });
        let built = modrinth_card(&modrinth_hit, RemoteKind::Mods).expect("modrinth card");
        assert!(built.card.icon_url.is_none());

        let finished = finish_card(false, built.card);
        assert!(!finished.icon_loading);
        assert_eq!(finished.icon, unknown_icon());

        let curseforge_entry = json!({
            "id": 12345,
            "name": "NoIcon",
            "summary": "No logo",
            "logo": { "url": "   " },
        });
        let cf_built = curseforge_card(&curseforge_entry).expect("curseforge card");
        assert!(cf_built.card.icon_url.is_none());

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
