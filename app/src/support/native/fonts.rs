// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A symbol font behind the Han fallback, so Han text keeps its font and only its
//! missing characters reach a symbol font.

use slint::fontique_012::fontique::{Collection, FallbackKey, FamilyId, Script};

/// Symbol families, best first; every installed one is appended.
#[cfg(target_os = "macos")]
const SYMBOLS: &[&str] = &["Apple Symbols"];

#[cfg(target_os = "windows")]
const SYMBOLS: &[&str] = &["Segoe UI Symbol", "Cambria Math"];

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const SYMBOLS: &[&str] = &[
    "Noto Sans Symbols 2",
    "Noto Sans Symbols",
    "DejaVu Sans",
    "Symbola",
];

/// The fallback slot the Han chain is registered under. A nil locale is the slot
/// Slint's shaping asks for, whatever the UI language.
pub(crate) fn hani_key() -> FallbackKey {
    FallbackKey::new(Script::from_bytes(*b"Hani"), None)
}

/// Appends the installed symbol families behind `families`, skipping the ones
/// already there. Returns how many were added.
pub(crate) fn append_symbols(collection: &mut Collection, families: &mut Vec<FamilyId>) -> usize {
    let mut resolved = 0;
    let mut added = 0;

    for name in SYMBOLS {
        let Some(id) = collection.family_id(name) else {
            log::debug!(target: "app", "the symbol family {name:?} is not installed");
            continue;
        };
        resolved += 1;
        if families.contains(&id) {
            continue;
        }
        families.push(id);
        added += 1;
    }

    if resolved == 0 {
        log::warn!(
            target: "app",
            "no symbol font among {SYMBOLS:?}; missing symbols keep rendering as .notdef"
        );
    } else if added > 0 {
        log::debug!(target: "app", "the Han chain gained {added} symbol family/families");
    }

    added
}

/// Appends the symbols behind the OS's own answer for the Han script, for the
/// platform whose answer the app keeps.
///
/// Reading the answer back is all this can do — `shared_collection` hands out a
/// clone, whose fallback cache may hold the answer from before the locale was
/// applied — and that is tolerable only here, where the value read and the value
/// written agree.
pub(crate) fn apply_to_os_chain() {
    let mut collection = slint::fontique_012::shared_collection();
    let key = hani_key();

    // Collected because the iterator borrows the collection `family_id` needs.
    let mut families: Vec<FamilyId> = collection.fallback_families(key).collect();
    if append_symbols(&mut collection, &mut families) > 0 {
        collection.set_fallbacks(key, families.iter().copied());
    }
}
