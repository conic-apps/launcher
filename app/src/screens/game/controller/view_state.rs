// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The instance list's own state, kept between runs: the selected instance, the
//! sort order, its grouping and the groups left open.
//!
//! Reading is forgiving: an unknown `sort` or `group_mode` falls back to that
//! setting's default instead of discarding the whole file.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use storage::LOCATIONS;

fn state_file() -> PathBuf {
    LOCATIONS.launcher.states.join("instance_view.json")
}

/// How the list is ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortMode {
    Name,
    Version,
    #[default]
    Playtime,
    LastPlay,
}

impl SortMode {
    /// Parses a saved sort key, falling back to the default for anything else.
    pub fn from_key(key: &str) -> Self {
        match key {
            "name" => Self::Name,
            "version" => Self::Version,
            "lastplay" => Self::LastPlay,
            _ => Self::default(),
        }
    }

    /// The key this mode is saved under.
    pub fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Version => "version",
            Self::Playtime => "playtime",
            Self::LastPlay => "lastplay",
        }
    }
}

impl Serialize for SortMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for SortMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let key = String::deserialize(deserializer)?;
        Ok(Self::from_key(&key))
    }
}

/// How the list is grouped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupMode {
    #[default]
    None,
    Loader,
}

impl GroupMode {
    /// Parses a saved group key, falling back to the default for anything else.
    pub fn from_key(key: &str) -> Self {
        match key {
            "loader" => Self::Loader,
            _ => Self::default(),
        }
    }

    /// The key this mode is saved under.
    pub fn key(self) -> &'static str {
        match self {
            Self::Loader => "loader",
            Self::None => "none",
        }
    }
}

impl Serialize for GroupMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for GroupMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let key = String::deserialize(deserializer)?;
        Ok(Self::from_key(&key))
    }
}

/// The saved values.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct InstanceViewState {
    /// The selected instance's id, `""` when there is none.
    #[serde(default)]
    pub current_id: String,
    #[serde(default)]
    pub sort: SortMode,
    #[serde(default)]
    pub group_mode: GroupMode,
    /// Which groups were left open. Only the groups the list actually shows are
    /// in here; the rest are left to their default.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub expanded: BTreeMap<String, bool>,
}

impl InstanceViewState {
    pub fn sort_mode(&self) -> SortMode {
        self.sort
    }

    pub fn group(&self) -> GroupMode {
        self.group_mode
    }

    /// Parses a saved file. A `serde_json` error anywhere in it costs the
    /// defaults.
    pub fn from_slice(raw: &[u8]) -> Self {
        serde_json::from_slice(raw).unwrap_or_default()
    }
}

/// Writes the state. A failure is logged and otherwise ignored.
pub fn save(state: &InstanceViewState) {
    let path = state_file();
    let Ok(bytes) = serde_json::to_vec_pretty(state) else {
        log::warn!("the instance view state could not be serialised; it is not being saved");
        return;
    };
    if let Err(error) = std::fs::write(&path, bytes) {
        log::warn!(
            "could not save the instance view state to {}: {error}",
            path.display()
        );
    }
}

/// Reads the state back, or the defaults when there is none to read or it does
/// not parse.
pub fn load() -> InstanceViewState {
    let Ok(raw) = std::fs::read(state_file()) else {
        return InstanceViewState::default();
    };
    InstanceViewState::from_slice(&raw)
}
