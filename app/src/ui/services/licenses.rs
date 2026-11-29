// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Fills the `Licenses` global from the credits list `tools/generate-licenses.py`
//! writes into `ui/assets/licenses.json`.

use serde::Deserialize;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::slint_backend::{App, LicenseEntry, Licenses};

/// The shape `tools/generate-licenses.py` writes.
#[derive(Deserialize)]
struct Document {
    crates: Vec<Row>,
    fonts: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    name: String,
    version: String,
    license: String,
    url: String,
}

fn model(rows: Vec<Row>) -> ModelRc<LicenseEntry> {
    let entries: Vec<LicenseEntry> = rows
        .into_iter()
        .map(|row| LicenseEntry {
            name: row.name.into(),
            version: row.version.into(),
            license: row.license.into(),
            url: row.url.into(),
        })
        .collect();
    ModelRc::new(VecModel::from(entries))
}

/// Fills the list once, at startup: it is static data baked into the binary.
pub fn setup(ui: &App) {
    let document: Document = match serde_json::from_str(conic_ui::assets::LICENSES_JSON) {
        Ok(document) => document,
        // The list is a credits page, not something to hold the app ransom for.
        Err(error) => {
            log::error!("ui/assets/licenses.json is not readable: {error}");
            return;
        }
    };
    let licenses = ui.global::<Licenses>();
    licenses.set_crates(model(document.crates));
    licenses.set_fonts(model(document.fonts));
}
