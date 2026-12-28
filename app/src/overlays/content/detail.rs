// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Remote project detail fetching and parsing for Modrinth and CurseForge.

use iced::widget::image::Handle;
use serde_json::Value;

use crate::graphics::widgets::markdown::markdown_view::MarkdownDocument;
use crate::overlays::content::details_panel::DetailShot;
use crate::overlays::content::model::Platform;
use crate::support::html_to_markdown;

/// Placeholder aspect ratio for a gallery shot before its image finishes loading.
pub(crate) const DEFAULT_GALLERY_RATIO: f32 = 16.0 / 9.0;

/// One project's detail page, as it crosses off the fetch.
///
/// The body travels as the Markdown text rather than as a parsed document: iced's
/// `MarkdownDocument` holds a `RefCell`, so it is neither `Send` nor `Sync` and
/// cannot be a `Task`'s output. [`Fetched::into_detail`] parses it on the event
/// loop, where the document is allowed to live.
#[derive(Debug, Clone)]
pub struct Fetched {
    pub title: String,
    pub icon_url: Option<String>,
    pub project_url: String,
    pub source_url: String,
    /// The source as it is printed: `owner/repo` for a GitHub link, the URL
    /// otherwise.
    pub source_label: String,
    pub source_is_github: bool,
    pub downloads: String,
    pub followers: String,
    /// A project's follower count is drawn only when the server reports one, and a
    /// mod's thumbs-up only when it is non-zero.
    pub has_followers: bool,
    pub description: String,
    /// The body as Markdown, already reduced from HTML where it started as that.
    /// `None` is a project with no description at all, which the panel draws as an
    /// empty box on Modrinth and as nothing on CurseForge.
    pub body: Option<String>,
    pub gallery_urls: Vec<String>,
}

impl Fetched {
    /// The page with its body parsed, which is what a panel draws.
    pub fn into_detail(self) -> LoadedDetail {
        let body = self
            .body
            .as_deref()
            .filter(|body| !body.trim().is_empty())
            .map(MarkdownDocument::parse);
        let gallery = self
            .gallery_urls
            .into_iter()
            .map(|url| DetailShot {
                url,
                image: None,
                ratio: DEFAULT_GALLERY_RATIO,
            })
            .collect();

        LoadedDetail {
            title: self.title,
            icon: None,
            icon_loading: self.icon_url.is_some(),
            project_url: self.project_url,
            source_url: self.source_url,
            source_label: self.source_label,
            source_is_github: self.source_is_github,
            downloads: self.downloads,
            followers: self.followers,
            has_followers: self.has_followers,
            description: self.description,
            body,
            gallery,
        }
    }
}

/// One project's detail page, parsed and ready to draw.
#[derive(Debug)]
pub struct LoadedDetail {
    pub title: String,
    pub icon: Option<Handle>,
    pub icon_loading: bool,
    pub project_url: String,
    pub source_url: String,
    pub source_label: String,
    pub source_is_github: bool,
    pub downloads: String,
    pub followers: String,
    pub has_followers: bool,
    pub description: String,
    pub body: Option<MarkdownDocument>,
    pub gallery: Vec<DetailShot>,
}

pub async fn load(platform: Platform, id: &str) -> Result<Fetched, String> {
    match platform {
        Platform::Modrinth => modrinth_detail(id).await,
        Platform::CurseForge => curseforge_detail(id).await,
    }
}

/// A Modrinth project: its README is Markdown, and its icon and gallery URLs
/// are fetched after the page opens so images do not delay first paint.
async fn modrinth_detail(id: &str) -> Result<Fetched, String> {
    let project = modrinth::get_project(id)
        .await
        .map_err(|error| error.to_string())?;

    let source_url = project
        .get("source_url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let github = github_repo(&source_url);

    let gallery_urls = project
        .get("gallery")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    item.get("url")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|url| !url.is_empty())
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();

    let icon_url = project
        .get("icon_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned);

    let body = string_field(&project, "body");
    let project_type = project
        .get("project_type")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("mod");
    let slug = project
        .get("slug")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(id);
    let project_url = format!("https://modrinth.com/{project_type}/{slug}");

    Ok(Fetched {
        title: string_field(&project, "title"),
        icon_url,
        project_url,
        source_label: github.clone().unwrap_or_else(|| source_url.clone()),
        source_is_github: github.is_some(),
        source_url,
        downloads: number_label(project.get("downloads").and_then(Value::as_i64)),
        followers: number_label(project.get("followers").and_then(Value::as_i64)),
        has_followers: project
            .get("followers")
            .is_some_and(|value| !value.is_null()),
        description: string_field(&project, "description"),
        body: reduce_body(&body, false),
        gallery_urls,
    })
}

/// A CurseForge mod: its description arrives as HTML, and it has no gallery.
async fn curseforge_detail(id: &str) -> Result<Fetched, String> {
    let mod_id: i64 = id
        .parse()
        .map_err(|_| "not a CurseForge mod id".to_owned())?;
    let response = curseforge::get_mod(mod_id)
        .await
        .map_err(|error| error.to_string())?;
    let info = response.get("data").cloned().unwrap_or(Value::Null);

    let source_url = info
        .pointer("/links/sourceUrl")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();

    let description =
        curseforge::get_mod_description(mod_id, &serde_json::json!({ "markup": true }))
            .await
            .map_err(|error| error.to_string())?;
    let html = description
        .get("data")
        .and_then(Value::as_str)
        .unwrap_or_default();

    // A description carrying a `<script>` or `<style>` block is refused outright
    // rather than sanitised.
    let unsafe_html = {
        let lower = html.to_lowercase();
        lower.contains("<script") || lower.contains("<style")
    };

    let icon_url = info
        .pointer("/logo/url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned);

    let thumbs_up = info.get("thumbsUpCount").and_then(Value::as_i64);
    let project_url = info
        .pointer("/links/websiteUrl")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();

    Ok(Fetched {
        title: string_field(&info, "name"),
        icon_url,
        project_url,
        source_label: source_url.clone(),
        source_is_github: github_repo(&source_url).is_some(),
        source_url,
        downloads: number_label(info.get("downloadCount").and_then(Value::as_i64)),
        followers: number_label(thumbs_up),
        // The thumbs-up entry is only drawn when it is non-zero.
        has_followers: thumbs_up.is_some_and(|count| count > 0),
        description: string_field(&info, "summary"),
        body: if unsafe_html {
            None
        } else {
            reduce_body(html.trim(), true)
        },
        gallery_urls: Vec::new(),
    })
}

/// The body as Markdown, out of whichever markup the platform sends: a CurseForge
/// description is reduced from HTML, a Modrinth README already is Markdown. An
/// empty body is `None`, which the panel draws differently from an empty one.
fn reduce_body(body: &str, is_html: bool) -> Option<String> {
    let body = body.trim();
    if body.is_empty() {
        return None;
    }

    Some(if is_html {
        html_to_markdown::reduce(body)
    } else {
        body.to_owned()
    })
}

/// A JSON string field, empty when the server sent none.
fn string_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Formats a download or follower count in compact, readable form:
/// comma-grouped below 10,000, and abbreviated (`K` / `M` / `B`) above.
fn number_label(value: Option<i64>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    if value < 0 {
        return value.to_string();
    }
    let count = value as u64;
    if count >= 1_000_000_000 {
        format_compact(count as f64 / 1_000_000_000.0, 'B')
    } else if count >= 1_000_000 {
        format_compact(count as f64 / 1_000_000.0, 'M')
    } else if count >= 10_000 {
        format_compact(count as f64 / 1_000.0, 'K')
    } else {
        with_commas(count)
    }
}

fn format_compact(value: f64, suffix: char) -> String {
    if value >= 100.0 {
        format!("{value:.0}{suffix}")
    } else {
        let formatted = format!("{value:.1}");
        let trimmed = formatted.strip_suffix(".0").unwrap_or(&formatted);
        format!("{trimmed}{suffix}")
    }
}

fn with_commas(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (len - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// `owner/repo` for a GitHub URL, since that is what the source line shows.
fn github_repo(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    if parsed.host_str() != Some("github.com") {
        return None;
    }

    let segments: Vec<&str> = parsed
        .path_segments()?
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() < 2 {
        return None;
    }

    let repo = segments[1].strip_suffix(".git").unwrap_or(segments[1]);
    Some(format!("{}/{}", segments[0], repo))
}

/// A handle's width over its height, which the gallery scales each shot by.
pub(crate) fn image_ratio(handle: &Handle) -> f32 {
    match handle {
        Handle::Rgba { width, height, .. } => {
            if *height == 0 {
                1.0
            } else {
                *width as f32 / *height as f32
            }
        }
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::{github_repo, number_label, reduce_body};

    #[test]
    fn a_github_url_is_shown_as_owner_and_repo() {
        assert_eq!(
            github_repo("https://github.com/conic-mc/launcher").as_deref(),
            Some("conic-mc/launcher")
        );
        assert_eq!(github_repo("https://example.invalid/x/y"), None);
        assert_eq!(github_repo("https://github.com/onlyowner"), None);
    }

    #[test]
    fn a_missing_count_prints_nothing() {
        assert_eq!(number_label(None), "");
        assert_eq!(number_label(Some(842)), "842");
        assert_eq!(number_label(Some(1234)), "1,234");
        assert_eq!(number_label(Some(12_345)), "12.3K");
        assert_eq!(number_label(Some(100_000)), "100K");
        assert_eq!(number_label(Some(1_500_000)), "1.5M");
        assert_eq!(number_label(Some(12_000_000)), "12M");
    }

    #[test]
    fn an_empty_body_is_no_body() {
        assert!(reduce_body("   ", false).is_none());
        assert!(reduce_body("", true).is_none());
    }

    /// `<p></p>` reduces to an empty paragraph, which is not an empty string: the
    /// panel draws it as an empty box.
    #[test]
    fn a_tag_that_reduces_to_nothing_is_still_a_body() {
        assert!(reduce_body("<p></p>", true).is_some());
    }

    #[test]
    fn a_markdown_body_is_kept_and_html_is_reduced_first() {
        assert_eq!(reduce_body("# Title", false).as_deref(), Some("# Title"));
        // The reducer turns the tags into Markdown, so the heading survives as one.
        let reduced = reduce_body("<h1>Title</h1>", true).expect("a heading");
        assert!(reduced.contains("Title"));
    }
}
