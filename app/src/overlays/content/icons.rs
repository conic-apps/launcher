// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Icon fetching, base64/image decoding, and thread-local decoded handle caches
//! for the content browser and command palette.

use std::cell::RefCell;
use std::collections::HashMap;

use futures::{StreamExt, stream};
use iced::Task;
use iced::widget::image::Handle;

use super::controller::Message;
use super::projection::Grid;
use crate::overlays::content::model::PendingImage;

pub(crate) const ICON_FETCH_CONCURRENCY: usize = 16;

const DECODED_IMAGE_LIMIT: usize = 500;

/// One decoded icon paired with the `(row, id)` targets sharing its URL.
pub(crate) type IconDelivery = (Vec<(usize, String)>, Option<PendingImage>);

thread_local! {
    /// Decoded icons, by URL. A card is rebuilt on every relayout, so without this
    /// a resize would re-make every icon on screen.
    static ICONS: RefCell<HashMap<String, Handle>> = RefCell::new(HashMap::new());
    /// The world a card shows when it has no icon of its own, decoded once.
    static UNKNOWN_ICON: RefCell<Option<Handle>> = const { RefCell::new(None) };
}

/// Drops cached `data:` URL icons when switching instances so local pack/mod
/// icons from the previous instance do not linger in memory.
pub(crate) fn clear_data_url_icons() {
    ICONS.with(|icons| {
        icons
            .borrow_mut()
            .retain(|url, _| !url.starts_with("data:"));
    });
}

/// Fetches the icons a freshly delivered grid is still missing, dropping each one
/// in as it arrives, so a grid is on screen before a single icon has been fetched.
pub(crate) fn load_icons(grid: Grid, icons: Vec<(String, Vec<(usize, String)>)>) -> Task<Message> {
    if icons.is_empty() {
        return Task::none();
    }

    Task::stream(
        stream::iter(icons)
            .map(move |(url, rows)| async move {
                let image = fetch_icon(&url).await;
                (rows, image)
            })
            .buffer_unordered(ICON_FETCH_CONCURRENCY)
            .ready_chunks(16)
            .map(move |items| Message::Icons { grid, items }),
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

/// Decodes a `data:` URL base64 payload, accepting both `STANDARD` and
/// `STANDARD_NO_PAD` (as produced for mods and resource packs).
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
