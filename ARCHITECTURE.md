# Architecture

Each layer depends only on the layers below it:

```text
app/src/main.rs   composition root: loads config, installs OS hooks, starts iced
       |
app/src/          frontend: shell, screens, overlays, controllers, window chrome
       |
crates/*          UI-independent domain crates (one capability each, no IPC)
```

`app/src/` layout:

| Path | Role |
| ---- | ---- |
| `main.rs` | Composition root and `APP_ID` |
| `shared.rs` | Cross-surface state (`Shared`) and navigation routing types (`Screen`, `Navigation`) |
| `shell/` | `App`, message routing, cross-surface orchestration, subscriptions, and root view composition |
| `screens/<screen>/` | Navigation destinations (`Setup`, `Game`, `Launch`), parts, and controllers |
| `overlays/` | App-root layers rendered in z-order (`overlays/mod.rs`) and their controllers |
| `services/` | Shell-scoped controllers (accounts, background, config, tasks, music, notifications, updates) |
| `support/` | UI-neutral helpers: runtime, logging, JSON, formatting, HTML→Markdown, `EventChannel`, `process`, `Gate`/`Token` |
| `window/` | Window controller, shortcuts, background, and custom title bar |
| `native/` | Platform-specific hooks (macOS, Windows) |
| `graphics/` | Stateless design system: tokens, styles, icons, motion, widgets |
| `localization/` | Static Rust translation tables for 12 languages (`Lang`, lookups, placeholders) |
| `assets/` | Embedded fonts, images, skins, build-time license table, and icon SVGs processed by `app/build.rs` |

Widgets report events via their own `Message` enum; controllers decide what they mean and update
state; the shell wires them together. Only code receiving `&mut Shared` can mutate shared state.

## Crates

| Crate | Responsibility |
| ----- | -------------- |
| `account` | Microsoft, offline, Authlib/Yggdrasil accounts, store, and `authcode` |
| `config` | App config load/save and background image |
| `content` | Saves, datapacks, resourcepacks, screenshots, mods, and remote search queries |
| `curseforge` | CurseForge API client (`CURSEFORGE_API_KEY` at build time) |
| `download` | Generic download tasks |
| `install` | Minecraft, Java, and mod loader installation |
| `instance` | Instance CRUD and playtime |
| `instance-import` | Modpack and foreign-launcher instance import ([README](./crates/instance-import/README.md)) |
| `java-discovery` | Java runtime discovery and parsing |
| `launch` | Game launch and progress reporting |
| `modrinth` | Modrinth API client |
| `multiplayer` | Conic Nexus cross-LAN multiplayer |
| `music` | Local music library and playback |
| `news` | Mojang news feed and Java changelogs |
| `platform` | OS detection |
| `shared` | Shared types: `HTTP_CLIENT`, `Sink`, `Notice`, and task contracts |
| `statistics` | Playtime statistics |
| `storage` | On-disk directory layout (`LOCATIONS`) and directory migration |
| `tilemap` | World-map tile source port (`TileSource`) and plain data |
| `update` | Self-updater: manifest protocol, minisign verification, staged apply |
| `version` | Minecraft version metadata |

## Data locations

`storage::LOCATIONS` resolves three independent roots at startup: launcher data, shared Minecraft
install, and instances.

| Platform / build | Default root |
| ---------------- | ------------ |
| macOS | `~/Library/Application Support/app.conicmc.launcher` |
| Linux | `$XDG_DATA_HOME/conic` (fallback: `~/.local/share/conic`) |
| Windows | `%APPDATA%\conic` |
| Windows portable | `.minecraft-conic` next to the executable |
| Debug builds | Appends `-debug` to the folder name |

`Settings → General → Data storage` redirects each root via a `locations.toml` bootstrap file at the
platform anchor (read before `config.toml`).

Inside the launcher root:
- `config.toml` — user settings
- `states/` — reconstructible session state (selected instance, saved track, version reminder, staged
  update records); safe to delete to reset defaults
- Everything else (`accounts.json`, `cache/`, `logs/`, `music/`, `native/`, `favorites.json`,
  `statistics.json`) — persistent user data

When `Config.setup_completed` is `false`, the setup wizard opens with the same three root options;
finishing writes config to the chosen root, moves data, and restarts. Closing the wizard keeps
defaults and marks setup complete.

## Related docs

- [app/README.md](./app/README.md) — application crate layering and Markdown/HTML rendering
- [app/src/graphics/README.md](./app/src/graphics/README.md) — design system, widget rules, iced limits
- [crates/instance-import/README.md](./crates/instance-import/README.md) — import formats and flow
- [framework/README.md](./framework/README.md) — forked iced 0.14 submodule and [PATCHES.md](./framework/PATCHES.md)
- [packaging/README.md](./packaging/README.md) — platform payloads and packaging scripts
- [tools/README.md](./tools/README.md) — generators and updater signing

## Task centre

The notification centre displays two distinct models in one panel:
- **Tasks** — live, cancellable work removed when finished.
- **Notices** — records of events that already happened.

`TaskCenter` is a **scheduler**, not a passive registry:
- `submit` queues work; admission depends on `TaskKind::lane()`.
  - **Exclusive lane (capacity 1):** `GameInstall`, `InstanceImport` (anything rewriting instance
    game files).
  - **Parallel lane:** `ContentDownload`, `ContentInstall`, `LibraryDownload`.
- Queue scanning is FIFO per lane, so a blocked exclusive task never stalls parallel downloads.
- `started_at` is stamped at admission, so the 10-second cancel-confirmation grace measures run time,
  not queue wait time.
- Tasks are runtime-only (not persisted). Self-update is omitted because it runs silently at startup.

### Launches and running sessions

A **launch** is not a scheduled task (it already has its own screen and cancel button). Instead it
waits for `TaskCenter` to go idle and calls `TaskCenter::reserve_exclusive()` to hold the exclusive
lane via `TaskReservation` (released on drop), preventing installs from overlapping a launch.

Running game **sessions** outlive the launch flow. `running::subscribe` has a single subscriber slot,
owned by `app/src/services/accounts.rs`, which forwards session events to the UI.

Key files:
- `crates/shared/src/task.rs` — UI-neutral task contract (`TaskKind`, `TaskLane`, `TaskState`, `TaskEvent`, sinks)
- `app/src/services/tasks/center.rs` — `TaskCenter` scheduling, admission, lane reservation, cancel confirmation
- `app/src/services/tasks/progress.rs` — mapping from download/install snapshots to `TaskProgress`/`TaskStage`
- `app/src/services/tasks/mod.rs` — event projection into `Shared::tasks` and toast previews
- `app/src/services/notifications.rs` & `app/src/overlays/notifications/` — active tasks section above notices

## Install vs launch

Installing is separate from launching:
- `app/src/screens/game/install.rs` turns an instance ID into a `GameInstall` task and mirrors its
  progress into the button state (`Idle`, `Queued`, `Running`). Repair simply drops `.install.lock`
  and submits the same task.
- `app/src/screens/launch/controller.rs` is the sole entry point for launching. It opens the launch
  screen immediately, acquires `reserve_exclusive()`, and starts `screens::launch::flow::run`.
- `screens/launch/flow.rs` refuses uninstalled instances instead of installing them.
- Because iced cannot abort a running `Task`, `app/src/support/generation.rs` (`Gate`/`Token`) drops
  stale reports. Cancelling stops only processes spawned by the current launch (skipping already
  running PIDs for the same instance).
- The startup wait ends on a start marker, process exit without one (`Error::FailedBeforeStart`), or
  the 20-second timeout.
- Button state is derived from `TaskCenter` and the session registry after every event — never
  duplicated in UI state.
