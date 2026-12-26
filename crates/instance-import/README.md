# instance-import

Imports a dropped modpack archive or foreign-launcher instance folder into a new Conic Launcher
instance. `ImportSource::kind()` tells the frontend whether the source is a modpack or an existing
instance.

## Modules

- `source.rs` — resolves pack files from a zip or extracted folder (root at top level or nested one
  directory deep).
- `pack/` — five modpack format parsers returning common `Metadata` plus format-specific data.
- `launcher/` — foreign-launcher instance parsers.
- `import.rs` — creates the instance, emits `Progress::InstanceCreated(id)` before install starts
  (so the UI can select it and bind the task card), installs Minecraft/Java/loader, downloads files,
  and copies trees. (`crates/install` only installs into an already-created instance.)
- `files.rs` — copies file trees while reporting copied bytes for live progress bars.
- `settings.rs` — maps source launch/JVM/window settings into `Plan::settings`, written to the new
  instance config (disabling automatic heap allocation when a source specifies a heap size).

## Supported sources

| Source | Marker | Downloads | Copied |
| ------ | ------ | --------- | ------ |
| CurseForge | `manifest.json` | `projectID`/`fileID` via `curseforge` client | `overrides/` |
| Modrinth | `modrinth.index.json` | Index URLs/hashes (SHA-1 lookup only if `downloads` is empty) | `overrides/`, then `client-overrides/` |
| Prism / MultiMC | `mmc-pack.json`, `instance.cfg` | None | `.minecraft/` (excl. `logs/`, `crash-reports/`) |
| MCBBS | `mcbbs.packmeta`, or `manifest.json` with `addons` | Missing `addon` entries via `fileApi`; `curse` entries via CurseForge | `overrides/` |
| HMCL | `modpack.json` | None | `minecraft/` (excl. `pack.json` and launcher-managed files) |
| Version-isolated instance | `<folder>/<folder>.json` | None | Folder (excl. `versions/`, `libraries/`, `assets/`, logs, launcher files) |

## Notes

- **Detection order:** `mmc-pack.json` and `modrinth.index.json` are checked before `manifest.json`
  (converted packs often leave stale manifests behind). A `manifest.json` with an `addons` array is
  treated as MCBBS, not CurseForge.
- **Prism / MultiMC:** exported packs and live instance folders share the same layout and reader.
  `patches/` and `jarmods/` patch the game jar directly and are skipped with a warning log.
