// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Remote catalogue search and category fetching for Modrinth and CurseForge.

use serde_json::{Value, json};

use crate::kind::RemotePlatform;

pub const MODRINTH_PAGE_SIZE: usize = 100;
pub const CURSEFORGE_PAGE_SIZE: usize = 50;

const KNOWN_LOADERS: [&str; 4] = ["fabric", "forge", "quilt", "neoforge"];

/// The remote catalogue being searched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SearchKind {
    Mods,
    ResourcePacks,
    Packs,
}

impl SearchKind {
    /// CurseForge's `classId`.
    pub const fn curseforge_class(self) -> i64 {
        match self {
            Self::Mods => 6,
            Self::ResourcePacks => 12,
            Self::Packs => 4471,
        }
    }

    /// The Modrinth `project_type` facet.
    pub const fn modrinth_type(self) -> &'static str {
        match self {
            Self::Mods => "mod",
            Self::ResourcePacks => "resourcepack",
            Self::Packs => "modpack",
        }
    }

    /// Whether the kind carries loader tags and filters by loader.
    pub const fn has_loaders(self) -> bool {
        matches!(self, Self::Mods | Self::Packs)
    }
}

/// Parameters for one paginated remote catalogue query.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchQuery {
    pub query: String,
    pub versions: Vec<String>,
    pub loaders: Vec<String>,
    pub categories: Vec<String>,
    pub page: usize,
    pub page_size: usize,
}

/// One project hit returned by a remote catalogue search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub id: String,
    pub url: String,
    pub title: String,
    pub author: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
}

/// One page of remote search results and the total hit count reported by the platform.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchPage {
    pub hits: Vec<SearchHit>,
    pub total: usize,
}

/// One category option offered by a remote platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteCategory {
    /// What the API filters by: a Modrinth slug or a CurseForge numeric id.
    pub value: String,
    /// The canonical slug used to look up localized labels.
    pub slug: String,
    /// The platform's display name, used when no localized label exists.
    pub fallback: String,
}

/// Failure modes for remote search and category fetching.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SearchError {
    #[error("remote search platform is not configured")]
    NotConfigured,
    #[error("{0}")]
    Network(String),
    #[error("{0}")]
    Failed(String),
}

/// How many results one page of `platform`'s list carries.
pub const fn page_size(platform: RemotePlatform) -> usize {
    match platform {
        RemotePlatform::Modrinth => MODRINTH_PAGE_SIZE,
        RemotePlatform::CurseForge => CURSEFORGE_PAGE_SIZE,
    }
}

/// CurseForge files a few entries among a class's top level that are not a
/// category of it: one event's tag, one pack's own name, and two tool or service
/// names. They are dropped rather than listed as filters.
pub fn is_noise_category(slug: &str) -> bool {
    matches!(
        slug,
        "modjam-2025" | "rlcraft" | "mc-creator" | "twitch-integration"
    )
}

/// Parses the categories one endpoint answer offers, in the order the platform
/// lists them. Returns `None` when the answer does not carry a list at all.
pub fn parse_categories(
    kind: SearchKind,
    platform: RemotePlatform,
    answer: &Value,
) -> Option<Vec<RemoteCategory>> {
    match platform {
        RemotePlatform::Modrinth => {
            let tags = answer.as_array()?;
            // A resource pack's resolutions are the other facet its list filters by,
            // and Modrinth files them under the same tag endpoint; they go after the
            // categories, which is where the list reads them.
            let mut headers = vec!["categories"];
            if kind == SearchKind::ResourcePacks {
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
                            let name = tag.get("name").and_then(Value::as_str)?;
                            Some(RemoteCategory {
                                value: name.to_string(),
                                slug: name.to_string(),
                                fallback: name.to_string(),
                            })
                        }),
                );
            }
            Some(options)
        }
        RemotePlatform::CurseForge => {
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
                    let slug = entry.get("slug").and_then(Value::as_str)?.to_string();
                    Some(RemoteCategory {
                        value: id.to_string(),
                        slug,
                        fallback: json_str(entry, "name"),
                    })
                })
                .collect();
            Some(options)
        }
    }
}

/// Fetches the available categories for `kind` on `platform`.
pub async fn fetch_categories(
    platform: RemotePlatform,
    kind: SearchKind,
) -> Result<Vec<RemoteCategory>, SearchError> {
    let answer = match platform {
        RemotePlatform::Modrinth => modrinth::get_categories()
            .await
            .map_err(map_modrinth_error)?,
        RemotePlatform::CurseForge => curseforge::get_categories(kind.curseforge_class())
            .await
            .map_err(map_curseforge_error)?,
    };
    parse_categories(kind, platform, &answer)
        .ok_or_else(|| SearchError::Failed("category response did not contain a list".into()))
}

/// Modrinth facet groups: the project type, then one group per filter, where a
/// group is an OR and the groups are ANDed.
pub fn modrinth_facets(kind: SearchKind, query: &SearchQuery) -> Vec<Vec<String>> {
    let mut facets = vec![vec![format!("project_type:{}", kind.modrinth_type())]];
    if kind.has_loaders() && !query.loaders.is_empty() {
        facets.push(
            query
                .loaders
                .iter()
                .map(|loader| format!("categories:{loader}"))
                .collect(),
        );
    }
    if !query.versions.is_empty() {
        facets.push(
            query
                .versions
                .iter()
                .map(|version| format!("versions:{version}"))
                .collect(),
        );
    }
    if !query.categories.is_empty() {
        facets.push(
            query
                .categories
                .iter()
                .map(|category| format!("categories:{category}"))
                .collect(),
        );
    }
    facets
}

/// Maps a loader slug to CurseForge's numeric `modLoaderType`.
pub fn curseforge_loader_type(loader: &str) -> Option<i64> {
    match loader.to_ascii_lowercase().as_str() {
        "forge" => Some(1),
        "fabric" => Some(4),
        "quilt" => Some(5),
        "neoforge" => Some(6),
        _ => None,
    }
}

/// Builds the CurseForge search query parameters. List parameters are
/// JSON-encoded because CurseForge's query builder passes strings verbatim.
pub fn curseforge_search_params(kind: SearchKind, query: &SearchQuery) -> Value {
    let size = if query.page_size == 0 {
        CURSEFORGE_PAGE_SIZE
    } else {
        query.page_size
    };
    let mut params = json!({
        "gameId": curseforge::MINECRAFT_GAME_ID,
        "classId": kind.curseforge_class(),
        "index": query.page.saturating_sub(1) * size,
        "pageSize": size,
    });
    let Some(object) = params.as_object_mut() else {
        return params;
    };
    if !query.query.trim().is_empty() {
        object.insert("searchFilter".into(), json!(query.query.trim()));
    }
    if !query.versions.is_empty() {
        let versions: Vec<&String> = query.versions.iter().take(4).collect();
        object.insert(
            "gameVersions".into(),
            json!(serde_json::to_string(&versions).unwrap_or_default()),
        );
    }
    if kind.has_loaders() && !query.loaders.is_empty() {
        let types: Vec<i64> = query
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
    if !query.categories.is_empty() {
        let ids: Vec<i64> = query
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

/// Parses one Modrinth search hit, or returns `None` when it carries no project id.
pub fn parse_modrinth_hit(hit: &Value, kind: SearchKind) -> Option<SearchHit> {
    let project_id = hit.get("project_id").and_then(Value::as_str)?;
    if project_id.is_empty() {
        return None;
    }
    let loaders = if kind.has_loaders() {
        hit.get("categories")
            .and_then(Value::as_array)
            .map(|categories| {
                KNOWN_LOADERS
                    .iter()
                    .filter(|loader| {
                        categories
                            .iter()
                            .any(|category| category.as_str() == Some(**loader))
                    })
                    .map(|loader| (*loader).to_string())
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let game_versions = hit
        .get("versions")
        .and_then(Value::as_array)
        .map(|versions| {
            versions
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    Some(SearchHit {
        id: project_id.to_string(),
        url: format!(
            "https://modrinth.com/{}/{}",
            hit.get("project_type")
                .and_then(Value::as_str)
                .unwrap_or(kind.modrinth_type()),
            json_str(hit, "slug"),
        ),
        title: json_str(hit, "title"),
        author: json_str(hit, "author"),
        description: json_str(hit, "description"),
        icon_url: hit
            .get("icon_url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(str::to_string),
        loaders,
        game_versions,
    })
}

/// Parses one CurseForge search hit, or returns `None` when it carries no id.
pub fn parse_curseforge_hit(entry: &Value) -> Option<SearchHit> {
    let project_id = entry.get("id").and_then(Value::as_i64)?.to_string();
    let game_versions = entry
        .pointer("/latestFilesIndexes/0/gameVersion")
        .and_then(Value::as_str)
        .map(|version| vec![version.to_string()])
        .unwrap_or_default();
    let author = entry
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
    Some(SearchHit {
        id: project_id,
        url: entry
            .pointer("/links/websiteUrl")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        title: json_str(entry, "name"),
        author,
        description: json_str(entry, "summary"),
        icon_url: entry
            .pointer("/logo/url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(str::to_string),
        loaders: Vec::new(),
        game_versions,
    })
}

/// Searches `platform` for projects matching `kind` and `query`.
pub async fn search(
    platform: RemotePlatform,
    kind: SearchKind,
    query: &SearchQuery,
) -> Result<SearchPage, SearchError> {
    match platform {
        RemotePlatform::Modrinth => search_modrinth(kind, query).await,
        RemotePlatform::CurseForge => search_curseforge(kind, query).await,
    }
}

async fn search_modrinth(kind: SearchKind, query: &SearchQuery) -> Result<SearchPage, SearchError> {
    let facets = serde_json::to_string(&modrinth_facets(kind, query))
        .map_err(|error| SearchError::Failed(error.to_string()))?;
    let limit = if query.page_size == 0 {
        MODRINTH_PAGE_SIZE
    } else {
        query.page_size
    };
    let params = modrinth::SearchParameters {
        query: Some(query.query.trim().to_string()).filter(|query| !query.is_empty()),
        facets: Some(facets),
        index: None,
        offset: Some(query.page.saturating_sub(1) * limit),
        limit: Some(limit),
    };
    let response = modrinth::search_projects(&params)
        .await
        .map_err(map_modrinth_error)?;
    let total = response
        .get("total_hits")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let hits = response
        .get("hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .filter_map(|hit| parse_modrinth_hit(hit, kind))
                .collect()
        })
        .unwrap_or_default();
    Ok(SearchPage { hits, total })
}

async fn search_curseforge(
    kind: SearchKind,
    query: &SearchQuery,
) -> Result<SearchPage, SearchError> {
    let params = curseforge_search_params(kind, query);
    let response = curseforge::search_mods(&params)
        .await
        .map_err(map_curseforge_error)?;
    let total = response
        .pointer("/pagination/totalCount")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0) as usize;
    let hits = response
        .get("data")
        .and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(parse_curseforge_hit).collect())
        .unwrap_or_default();
    Ok(SearchPage { hits, total })
}

fn map_modrinth_error(error: modrinth::error::Error) -> SearchError {
    match &error {
        // The client files a non-2xx answer and an unreadable body under
        // `Network` too: from here they are all "no answer".
        modrinth::error::Error::Network(_)
        | modrinth::error::Error::Io(_)
        | modrinth::error::Error::Aborted(_) => SearchError::Network(error.to_string()),
        _ => SearchError::Failed(error.to_string()),
    }
}

fn map_curseforge_error(error: curseforge::error::Error) -> SearchError {
    match &error {
        curseforge::error::Error::Network(_) | curseforge::error::Error::Io(_) => {
            SearchError::Network(error.to_string())
        }
        _ => SearchError::Failed(error.to_string()),
    }
}

fn json_str(value: &Value, name: &str) -> String {
    value
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_steps_by_its_sources_bound() {
        assert_eq!(MODRINTH_PAGE_SIZE, 100);
        assert_eq!(CURSEFORGE_PAGE_SIZE, 50);
        assert_eq!(page_size(RemotePlatform::Modrinth), MODRINTH_PAGE_SIZE);
        assert_eq!(page_size(RemotePlatform::CurseForge), CURSEFORGE_PAGE_SIZE);

        let query = SearchQuery {
            page: 3,
            page_size: CURSEFORGE_PAGE_SIZE,
            ..SearchQuery::default()
        };
        let params = curseforge_search_params(SearchKind::Mods, &query);
        assert_eq!(params["pageSize"], json!(CURSEFORGE_PAGE_SIZE));
        assert_eq!(params["index"], json!(2 * CURSEFORGE_PAGE_SIZE));
    }

    #[test]
    fn a_categories_answer_that_carries_no_list_is_a_failure() {
        assert!(parse_categories(SearchKind::Mods, RemotePlatform::Modrinth, &json!({})).is_none());
        assert!(
            parse_categories(SearchKind::Mods, RemotePlatform::CurseForge, &json!({})).is_none()
        );
    }

    #[test]
    fn parse_categories_filters_headers_and_noise() {
        let modrinth_tags = json!([
            { "project_type": "resourcepack", "header": "categories", "name": "combat" },
            { "project_type": "resourcepack", "header": "resolutions", "name": "16x" },
            { "project_type": "mod", "header": "categories", "name": "magic" },
        ]);
        let rp = parse_categories(
            SearchKind::ResourcePacks,
            RemotePlatform::Modrinth,
            &modrinth_tags,
        )
        .expect("resourcepack categories");
        assert_eq!(
            rp,
            vec![
                RemoteCategory {
                    value: "combat".into(),
                    slug: "combat".into(),
                    fallback: "combat".into(),
                },
                RemoteCategory {
                    value: "16x".into(),
                    slug: "16x".into(),
                    fallback: "16x".into(),
                },
            ]
        );

        let cf_payload = json!({
            "data": [
                { "id": 1, "classId": 6, "parentCategoryId": 6, "slug": "technology", "name": "Technology" },
                { "id": 2, "classId": 6, "parentCategoryId": 6, "slug": "rlcraft", "name": "RLCraft" },
                { "id": 3, "classId": 6, "parentCategoryId": 1, "slug": "sub", "name": "Sub" },
                { "id": 4, "classId": 12, "parentCategoryId": 12, "slug": "traditional", "name": "Traditional" },
            ]
        });
        let mods = parse_categories(SearchKind::Mods, RemotePlatform::CurseForge, &cf_payload)
            .expect("curseforge mod categories");
        assert_eq!(
            mods,
            vec![RemoteCategory {
                value: "1".into(),
                slug: "technology".into(),
                fallback: "Technology".into(),
            }]
        );
    }

    #[test]
    fn modrinth_facets_and_curseforge_params_encode_filters() {
        let query = SearchQuery {
            query: "  sodium ".into(),
            versions: vec!["1.20.1".into()],
            loaders: vec!["quilt".into(), "fabric".into()],
            categories: vec!["42".into()],
            page: 2,
            page_size: CURSEFORGE_PAGE_SIZE,
        };

        assert_eq!(
            modrinth_facets(SearchKind::Mods, &query),
            vec![
                vec!["project_type:mod".to_string()],
                vec![
                    "categories:quilt".to_string(),
                    "categories:fabric".to_string(),
                ],
                vec!["versions:1.20.1".to_string()],
                vec!["categories:42".to_string()],
            ]
        );
        assert_eq!(
            modrinth_facets(SearchKind::ResourcePacks, &query),
            vec![
                vec!["project_type:resourcepack".to_string()],
                vec!["versions:1.20.1".to_string()],
                vec!["categories:42".to_string()],
            ]
        );

        let cf = curseforge_search_params(SearchKind::Mods, &query);
        assert_eq!(cf["searchFilter"], json!("sodium"));
        assert_eq!(cf["gameVersions"], json!("[\"1.20.1\"]"));
        assert_eq!(cf["modLoaderTypes"], json!("[5,4]"));
        assert_eq!(cf["categoryIds"], json!("[42]"));
        assert_eq!(cf["index"], json!(CURSEFORGE_PAGE_SIZE));
    }

    #[test]
    fn parse_hits_handle_empty_icon_urls_and_extract_metadata() {
        let modrinth_hit = json!({
            "project_id": "badoptimizations",
            "slug": "badoptimizations",
            "project_type": "mod",
            "title": "BadOptimizations",
            "author": "thosea",
            "description": "Optimization mod",
            "icon_url": "",
            "categories": ["optimization", "neoforge", "fabric"],
            "versions": ["1.20.1", "1.21.1"],
        });
        let parsed = parse_modrinth_hit(&modrinth_hit, SearchKind::Mods).expect("modrinth hit");
        assert_eq!(parsed.id, "badoptimizations");
        assert_eq!(parsed.url, "https://modrinth.com/mod/badoptimizations");
        assert_eq!(parsed.title, "BadOptimizations");
        assert_eq!(parsed.author, "thosea");
        assert!(parsed.icon_url.is_none());
        assert_eq!(parsed.loaders, vec!["fabric", "neoforge"]);
        assert_eq!(parsed.game_versions, vec!["1.20.1", "1.21.1"]);

        assert!(parse_modrinth_hit(&json!({ "project_id": "" }), SearchKind::Mods).is_none());

        let curseforge_entry = json!({
            "id": 12345,
            "name": "NoIcon",
            "summary": "No logo",
            "authors": [{ "name": "Alice" }, { "name": "Bob" }],
            "links": { "websiteUrl": "https://www.curseforge.com/minecraft/mc-mods/noicon" },
            "logo": { "url": "   " },
            "latestFilesIndexes": [{ "gameVersion": "1.21.1" }],
        });
        let cf_parsed = parse_curseforge_hit(&curseforge_entry).expect("curseforge hit");
        assert_eq!(cf_parsed.id, "12345");
        assert_eq!(
            cf_parsed.url,
            "https://www.curseforge.com/minecraft/mc-mods/noicon"
        );
        assert_eq!(cf_parsed.author, "Alice,Bob");
        assert!(cf_parsed.icon_url.is_none());
        assert_eq!(cf_parsed.game_versions, vec!["1.21.1"]);
    }
}
