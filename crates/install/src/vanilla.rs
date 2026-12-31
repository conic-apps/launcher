// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Mojang version manifest and the vanilla download list.

use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use download::{Checksum, DownloadTask, DownloadTaskType};
use shared::HTTP_CLIENT;
use storage::MinecraftLocation;
use version::{
    self, AssetIndex, AssetIndexFile, ResolvedLibrary, ResolvedVersion, resolve_version,
};

use crate::error::*;

#[derive(Clone, Deserialize, Serialize)]
pub struct VersionManifest {
    pub latest: LatestVersion,
    pub versions: Vec<VersionInfo>,
}

impl VersionManifest {
    pub async fn new() -> Result<VersionManifest> {
        // The source is fixed to avoid a tampered manifest.
        Ok(HTTP_CLIENT
            .get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
            .send()
            .await?
            .json()
            .await?)
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct LatestVersion {
    pub release: String,
    pub snapshot: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub id: String,
    pub r#type: String,
    pub url: String,
    pub time: String,
    pub release_time: String,
    pub sha1: String,
    pub compliance_level: u8,
}

/// Builds the download list for a Minecraft version — the client JAR, the
/// libraries and the assets — and saves the version metadata.
pub async fn generate_download_info(
    version_id: &str,
    minecraft_location: MinecraftLocation,
) -> Result<Vec<DownloadTask>> {
    crate::natives::refresh_manifest().await;
    let raw_version_json = get_version_json(version_id).await?;
    let resolved_version = resolve_version(
        &version::Version::from_str(&raw_version_json)?,
        &minecraft_location,
        &[],
    )?;
    let resolved_version_id = &resolved_version.id;

    save_version_json(&minecraft_location, resolved_version_id, &raw_version_json).await?;

    let client_download_task =
        generate_client_download_task(&minecraft_location, &resolved_version)?;
    let libraries_download_task =
        generate_libraries_downloads(&minecraft_location, &resolved_version.libraries);
    let asset_index = resolved_version
        .asset_index
        .clone()
        .ok_or(Error::InvalidVersionJson("assetIndex".to_string()))?;
    let assets_download_task = generate_assets_downloads(&minecraft_location, &asset_index).await?;

    let mut download_info = vec![];
    download_info.push(client_download_task);
    download_info.extend(libraries_download_task);
    download_info.extend(assets_download_task);

    override_log4j2_configuration_file(&minecraft_location, &resolved_version).await?;

    Ok(download_info)
}

async fn get_version_json(version_id: &str) -> Result<String> {
    let versions = VersionManifest::new().await?.versions;
    let filtered_version_metadata = versions
        .into_iter()
        .filter(|v| v.id == version_id)
        .collect::<Vec<_>>();
    let version_metadata = filtered_version_metadata
        .first()
        .ok_or(Error::VersionMetadataNotfound)?;
    Ok(HTTP_CLIENT
        .get(version_metadata.url.clone())
        .send()
        .await?
        .text()
        .await?)
}

async fn save_version_json(
    minecraft_location: &MinecraftLocation,
    resolved_version_id: &str,
    raw_version_json: &str,
) -> Result<()> {
    let version_json_path = minecraft_location
        .versions
        .join(format!("{resolved_version_id}/{resolved_version_id}.json"));
    if let Some(parent) = version_json_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::write(&version_json_path, raw_version_json.as_bytes()).await?;
    Ok(())
}

fn generate_client_download_task(
    minecraft_location: &MinecraftLocation,
    resolved_version: &ResolvedVersion,
) -> Result<DownloadTask> {
    let downloads = resolved_version.downloads.clone();
    let client = downloads
        .get("client")
        .ok_or(Error::InvalidVersionJson("client".to_string()))?;
    let id = &resolved_version.id;
    Ok(DownloadTask {
        url: format!(
            "https://piston-data.mojang.com/v1/objects/{}/client.jar",
            client.sha1
        ),
        file: minecraft_location.versions.join(format!("{id}/{id}.jar")),
        size_bytes: Some(client.size),
        checksum: Checksum::Sha1(client.sha1.to_string()),
        task_type: DownloadTaskType::Unknown,
    })
}

pub fn generate_libraries_downloads(
    minecraft_location: &MinecraftLocation,
    resolved_libraries: &[ResolvedLibrary],
) -> Vec<DownloadTask> {
    resolved_libraries
        .iter()
        .map(|library| {
            let library_download_info = match library {
                ResolvedLibrary::Native(download_info) => download_info,
                ResolvedLibrary::Common(download_info) => download_info,
            };
            DownloadTask {
                url: library_download_info.url.clone(),
                file: minecraft_location
                    .libraries
                    .join(library_download_info.path.clone()),
                checksum: match library_download_info.sha1.clone() {
                    None => Checksum::None,
                    Some(sha1) => Checksum::Sha1(sha1),
                },
                size_bytes: library_download_info.size,
                task_type: DownloadTaskType::Libraries,
            }
        })
        .collect()
}

/// Generates download entries for every asset in the index, plus the index file
/// itself.
pub async fn generate_assets_downloads(
    minecraft_location: &MinecraftLocation,
    asset_index: &AssetIndex,
) -> Result<Vec<DownloadTask>> {
    let asset_index_raw = HTTP_CLIENT
        .get(&asset_index.url)
        .send()
        .await?
        .text()
        .await?;
    let asset_index_file: AssetIndexFile = serde_json::from_str(asset_index_raw.as_ref())?;
    let mut assets: Vec<_> = asset_index_file
        .objects
        .into_iter()
        .map(|obj| DownloadTask {
            url: format!(
                "https://resources.download.minecraft.net/{}/{}",
                &obj.1.hash[0..2],
                obj.1.hash
            ),
            file: minecraft_location
                .assets
                .join("objects")
                .join(&obj.1.hash[0..2])
                .join(&obj.1.hash),
            size_bytes: Some(obj.1.size),
            checksum: Checksum::Sha1(obj.1.hash),
            task_type: DownloadTaskType::Unknown,
        })
        .collect();
    assets.push(DownloadTask {
        url: asset_index.url.clone(),
        file: minecraft_location.get_assets_index(&asset_index.id),
        size_bytes: Some(asset_index.size),
        checksum: Checksum::None,
        task_type: DownloadTaskType::Unknown,
    });
    Ok(assets)
}

pub const LOF4J2_CONFIGURATION: &[u8] = include_bytes!("./log4j2.xml");

/// The directory to launch the game with, which is what both `${game_assets}`
/// and `${assets_root}` become.
///
/// Indexes from before the hashed asset store name their objects by asset path,
/// so the files have to be reachable that way: `assets/virtual/<index>` always,
/// and the game directory's `resources` for the indexes that predate it
/// (`"map_to_resources"`), which is where those versions read from and write
/// into. An index that is neither keeps the hashed layout and gets the assets
/// root back without anything being written.
pub async fn materialize_legacy_assets(
    minecraft_location: &MinecraftLocation,
    run_directory: &Path,
    asset_index_id: Option<&str>,
) -> PathBuf {
    let assets_root = minecraft_location.assets.clone();
    let Some(asset_index_id) = asset_index_id else {
        return assets_root;
    };
    let index_path = minecraft_location.get_assets_index(asset_index_id);
    let index = match tokio::fs::read_to_string(&index_path).await {
        Ok(raw) => match serde_json::from_str::<AssetIndexFile>(&raw) {
            Ok(index) => index,
            Err(error) => {
                log::warn!("{} is not an asset index: {error}", index_path.display());
                return assets_root;
            }
        },
        Err(error) => {
            log::debug!("no asset index at {}: {error}", index_path.display());
            return assets_root;
        }
    };
    if !index.r#virtual && !index.map_to_resources {
        return assets_root;
    }

    let virtual_root = assets_root.join("virtual").join(asset_index_id);
    let resources_root = run_directory.join("resources");
    let mut placed = 0;
    for (name, object) in &index.objects {
        // The index is a file on disk rather than something this launcher wrote,
        // so a hash too short to name a directory is skipped instead of sliced.
        let Some(hash_prefix) = object.hash.get(..2) else {
            log::warn!(
                "the asset {name} of {asset_index_id} has the unusable hash {:?}",
                object.hash
            );
            continue;
        };
        let object_path = assets_root
            .join("objects")
            .join(hash_prefix)
            .join(&object.hash);
        if !tokio::fs::try_exists(&object_path).await.unwrap_or(false) {
            continue;
        }
        placed += 1;
        place(&object_path, &virtual_root.join(name), true).await;
        if index.map_to_resources {
            // The game writes fetched resources into this directory, so it gets a
            // copy rather than a link into the verified object store.
            place(&object_path, &resources_root.join(name), false).await;
        }
    }
    // Pointing the game at a nearly empty directory is worse than leaving it on
    // the hashed layout, which at least names the objects that are installed.
    if placed * 10 < index.objects.len() {
        log::warn!(
            "only {placed} of {} assets of {asset_index_id} are installed; the game keeps the \
             hashed assets directory",
            index.objects.len()
        );
        return assets_root;
    }
    log::debug!(
        "the flat layout of {asset_index_id} is at {}",
        virtual_root.display()
    );
    virtual_root
}

/// Puts `source` at `target` unless it is already there. `link` asks for a hard
/// link first, which is only right where the target shares a filesystem with the
/// object store and nothing writes to it; a copy is the fallback.
async fn place(source: &Path, target: &Path, link: bool) {
    if tokio::fs::try_exists(target).await.unwrap_or(false) {
        return;
    }
    if let Some(parent) = target.parent()
        && let Err(error) = tokio::fs::create_dir_all(parent).await
    {
        log::warn!("could not create {}: {error}", parent.display());
        return;
    }
    let mut link_failure = String::new();
    if link {
        match tokio::fs::hard_link(source, target).await {
            Ok(()) => return,
            Err(error) => link_failure = format!(" after a failed hard link ({error})"),
        }
    }
    if let Err(error) = tokio::fs::copy(source, target).await {
        log::warn!(
            "could not place {} at {}{link_failure}: {error}",
            source.display(),
            target.display()
        );
    }
}

pub async fn override_log4j2_configuration_file(
    minecraft_location: &MinecraftLocation,
    version: &ResolvedVersion,
) -> Result<()> {
    tokio::fs::write(
        minecraft_location.get_log_config(version.id.clone()),
        LOF4J2_CONFIGURATION,
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch layout, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let path = std::env::temp_dir().join(format!("conic-legacy-assets-{name}"));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("scratch directory");
            Scratch(path)
        }

        fn minecraft(&self) -> MinecraftLocation {
            MinecraftLocation::new(self.0.join("minecraft"))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write_object(minecraft: &MinecraftLocation, hash: &str, content: &str) {
        let path = minecraft.assets.join("objects").join(&hash[..2]).join(hash);
        std::fs::create_dir_all(path.parent().expect("object parent")).expect("object directory");
        std::fs::write(path, content).expect("object");
    }

    fn write_index(minecraft: &MinecraftLocation, id: &str, body: serde_json::Value) {
        let path = minecraft.get_assets_index(id);
        std::fs::create_dir_all(path.parent().expect("index parent")).expect("index directory");
        std::fs::write(path, body.to_string()).expect("index");
    }

    #[cfg(unix)]
    fn inode(path: &Path) -> u64 {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).expect("metadata").ino()
    }

    #[tokio::test]
    async fn a_mapped_index_is_flattened_and_copied_into_the_game_directory() {
        let scratch = Scratch::new("mapped");
        let minecraft = scratch.minecraft();
        write_object(&minecraft, "aabb01", "lang");
        write_index(
            &minecraft,
            "pre-1.6",
            serde_json::json!({
                "map_to_resources": true,
                "objects": { "lang/en_US.lang": { "hash": "aabb01", "size": 4 } },
            }),
        );

        let run_directory = scratch.0.join("instance");
        let assets = materialize_legacy_assets(&minecraft, &run_directory, Some("pre-1.6")).await;

        let flat = minecraft.assets.join("virtual/pre-1.6/lang/en_US.lang");
        assert_eq!(assets, minecraft.assets.join("virtual/pre-1.6"));
        assert_eq!(std::fs::read_to_string(&flat).expect("flat copy"), "lang");
        let resources = run_directory.join("resources/lang/en_US.lang");
        assert_eq!(
            std::fs::read_to_string(&resources).expect("resources"),
            "lang"
        );
        #[cfg(unix)]
        {
            // The flat layout is the same file, the game's own directory is not:
            // old versions write fetched resources into it.
            assert_eq!(
                inode(&flat),
                inode(&minecraft.assets.join("objects/aa/aabb01"))
            );
            assert_ne!(inode(&resources), inode(&flat));
        }
    }

    #[tokio::test]
    async fn a_virtual_index_is_flattened_without_a_copy_in_the_game_directory() {
        let scratch = Scratch::new("virtual");
        let minecraft = scratch.minecraft();
        write_object(&minecraft, "ccdd02", "icon");
        write_index(
            &minecraft,
            "legacy",
            serde_json::json!({
                "virtual": true,
                "objects": { "icons/icon_16x16.png": { "hash": "ccdd02", "size": 4 } },
            }),
        );

        let run_directory = scratch.0.join("instance");
        let assets = materialize_legacy_assets(&minecraft, &run_directory, Some("legacy")).await;

        assert_eq!(assets, minecraft.assets.join("virtual/legacy"));
        assert!(
            minecraft
                .assets
                .join("virtual/legacy/icons/icon_16x16.png")
                .is_file()
        );
        assert!(!run_directory.join("resources").exists());
    }

    #[tokio::test]
    async fn a_hashed_index_stays_on_the_assets_root() {
        let scratch = Scratch::new("hashed");
        let minecraft = scratch.minecraft();
        write_object(&minecraft, "eeff03", "sound");
        write_index(
            &minecraft,
            "1.20.1",
            serde_json::json!({
                "objects": { "minecraft/sounds/a.ogg": { "hash": "eeff03", "size": 5 } },
            }),
        );

        let assets =
            materialize_legacy_assets(&minecraft, &scratch.0.join("instance"), Some("1.20.1"))
                .await;

        assert_eq!(assets, minecraft.assets);
        assert!(!minecraft.assets.join("virtual").exists());
    }

    #[tokio::test]
    async fn a_mostly_uninstalled_index_leaves_the_game_on_the_hashed_layout() {
        let scratch = Scratch::new("sparse");
        let minecraft = scratch.minecraft();
        write_object(&minecraft, "112204", "only");
        let objects = (0..11)
            .map(|index| {
                let name = format!("sound/{index}.ogg");
                let hash = if index == 0 { "112204" } else { "000000" };
                (name, serde_json::json!({ "hash": hash, "size": 4 }))
            })
            .collect::<serde_json::Map<_, _>>();
        write_index(
            &minecraft,
            "pre-1.6",
            serde_json::json!({ "map_to_resources": true, "objects": objects }),
        );

        let assets =
            materialize_legacy_assets(&minecraft, &scratch.0.join("instance"), Some("pre-1.6"))
                .await;

        assert_eq!(assets, minecraft.assets);
    }

    #[tokio::test]
    async fn a_version_without_an_index_gets_the_assets_root() {
        let scratch = Scratch::new("absent");
        let minecraft = scratch.minecraft();

        let assets = materialize_legacy_assets(&minecraft, &scratch.0.join("instance"), None).await;

        assert_eq!(assets, minecraft.assets);
    }
}
