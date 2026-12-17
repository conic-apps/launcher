# The Conic Launcher Architecture

## Architecture map

Each layer calls the one below it and nothing else.

```text
   app/src/main.rs        composition root: loads the config, installs the platform hooks, starts iced
          |
   app/src/               the frontend: the shell, the screens, their controllers, the window chrome
          |
   app/src/usecases/      UI-neutral orchestration — no file here mentions a widget
          |
   crates/*               domain crates, one capability each, independent of the UI
```

`app/src/` is where a `.slint` file's port lives, and it is split the way the `.slint` tree was:

```text
   app/src/                          came from                      role
   --------------------------------  -----------------------------  ----------------------------------
   screens/<screen>.rs               screens/<screen>.slint         the navigation destinations
   screens/<screen>/*.rs             screens/<screen>/*.slint       their parts
   screens/<screen>/controller.rs    the screen's Rust wiring       its state and domain projection
   overlays.rs                       app.slint                      the app-root layers, in z order
   overlays/<area>/controller.rs     the overlay's Rust wiring      its state and domain projection
   overlays/content/overlay.rs       app-level content composition  the content manager's composed view
   services/<area>.rs                app/src/ui/<area> (shared)     shell-scoped state and controllers
   window/<part>.rs                  window/<part>.slint            the window's own chrome
   native/                           app/src/support/native/        what only the OS can answer
```

The design system is a module of its own, `app/src/graphics/`, which is what `ui/graphics/` was: it holds no
application state, so it can be checked on its own and does not depend on `app`. The assets
(`app/src/assets/`) and the static translation tables (`app/src/i18n/`, one module per interface
area) sit inside the frontend: `assets/mod.rs` exports the embedded bytes, and `i18n/mod.rs` exports
`Lang` and the lookups. `build.rs` reads the icon SVGs from `app/src/assets/` at build time.

A widget reports what happened and its feature controller decides what it means: a screen's
`Message` is its own, the controller that owns the state behind it takes its own, and the shell joins
the two. That is the direction the `.slint` side had reversed — a global could be written from
anywhere, and here only what is given a `&mut Shared` can write anything at all.

## Crate map

| Crate             | Purpose                                                                                                                      |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `account`         | Microsoft / offline / Authlib / Yggdrasil accounts, the store they live in, and `authcode`                                   |
| `config`          | App config load/save, background image                                                                                       |
| `content`         | Saves, datapacks, resourcepacks, screenshots, mods                                                                           |
| `curseforge`      | CurseForge API client (`CURSEFORGE_API_KEY` at build time)                                                                   |
| `download`        | Generic downloader tasks                                                                                                     |
| `storage`         | Data directory layout (`LOCATIONS`)                                                                                          |
| `install`         | Minecraft + loader installation                                                                                              |
| `instance`        | Instance CRUD, playtime                                                                                                      |
| `java-discovery`  | Java discovery/parsing                                                                                                       |
| `launch`          | Game launch with progress reporting                                                                                          |
| `modrinth`        | Modrinth API client                                                                                                          |
| `instance-import` | Importing an instance from a modpack archive or another launcher: sources, file resolution, copy and install                 |
| `multiplayer`     | Conic Nexus cross-LAN multiplayer                                                                                            |
| `music`           | Local music files + playback                                                                                                 |
| `news`            | Mojang launcher-content client: the news feed and the Java changelogs                                                        |
| `platform`        | OS detection                                                                                                                 |
| `shared`          | Common types/utilities (the shared `HTTP_CLIENT`, the `Sink` ports, the notification `Notice` request and the task contract) |
| `single-instance` | One instance per machine                                                                                                     |
| `tilemap`         | World-map tile source port (`TileSource`) and its plain data                                                                 |
| `statistics`      | Playtime statistics                                                                                                          |
| `version`         | Minecraft version metadata                                                                                                   |
| `window`          | Window operations and the winit backend hook                                                                                 |

## Data Location

Three roots are resolved at startup under `storage::LOCATIONS`: the launcher's own data, the shared
Minecraft install and the instances. The root is platform and packaging dependent —
`~/Library/Application Support/app.conicmc.launcher` on macOS, `$XDG_DATA_HOME/conic` (falling back
to `~/.local/share/conic`) on Linux, and `%APPDATA%\conic` on Windows — except a single-file
portable Windows build, which keeps everything in `.minecraft-conic` next to the executable. Debug
builds append `-debug` to the folder name.

`Settings → General → Data storage` redirects each root; the choice is written to a `locations.toml`
bootstrap file at the platform anchor and applied on each start.

Inside the launcher root, `config.toml` is the settings and `states/` the reconstructible session
state — the selected instance, the saved track, the version reminder, the staged-update records.
`states/` may be deleted at any time to get the defaults back; everything else there (`accounts.json`,
`cache/`, `logs/`, `music/`, `native/`, `favorites.json`, `statistics.json`) is data the user would
miss.

A first run (`Config.setup_completed` is `false`) opens the setup wizard, whose storage step offers
the same three roots; finishing writes the config into the chosen root, moves the data there and
restarts. Closing the wizard keeps the defaults and marks it done. Delete the debug folder by hand
to reset a debug install.

## Directory

- **`app/`** — the application crate (`conic-launcher`), the binary everything ships. Its layers and
  the Markdown/HTML renderer are in [`app/README.md`](./app/README.md).
- **`app/src/graphics/`** — the design system: the tokens, the styles and the
  widgets, with no application state. `app/build.rs` turns `app/src/assets/icons/` into a geometry table
  with `usvg`, so an icon is a file drop rather than a transcription. [`app/src/graphics/README.md`](./app/src/graphics/README.md)
  describes the layout and [`app/src/MIGRATION.md`](./app/src/MIGRATION.md) records what came from
  where and what iced cannot express.
- **`app/src/assets/`** — the icon set, the images, the fonts and the default skins. `assets/mod.rs`
  exports the bytes the binary embeds; the icon SVGs are read by `app/build.rs`, not shipped as
  files.
- **`app/src/i18n/`** — the twelve languages as static Rust tables, one module per interface area;
  `i18n/mod.rs` holds `Lang`, the active-language lookup and placeholder filling.
- **`crates/*/`** — Rust domain crates, one per capability, independent of the UI. The interface
  talks to them directly; there is no IPC layer.
- **`packaging/`** — see [`packaging/README.md`](./packaging/README.md).

## Task centre

The notification centre also shows running work. A task is not a notice: it is live, cancellable and
removed when it ends, while a notice is the record of something that already happened. The two share
one panel but not a model.

The centre is a **scheduler**, not a registry. `submit` hands it a description and the work; nothing
starts until the centre admits the task, which one rule decides: the **lane** (`TaskKind::lane`).
`GameInstall` and `ModpackInstall` share one exclusive lane of capacity 1, so no two of them ever
run at once, while content and library downloads run in a parallel lane beside it. The queue is FIFO
and scanned rather than read from the front, so a task waiting for the exclusive lane does not hold
up a download submitted after it, and `started_at` is stamped at admission, so the ten-second
confirmation grace measures the run and not the wait. Tasks are runtime-only: they are not persisted
across restarts, and self-update stays out of the section because it is a silent startup check.

A launch is **not** a task. It has a screen and a cancel button, so a card in the queue would be a
second, worse copy of the same thing. It waits for the centre to go idle and then takes the lane
(`TaskCenter::reserve_exclusive`) for as long as the flow runs, which keeps the invariant the lane
exists for — no install under a launching instance — without scheduling the launch. Sessions are
separate again: a game outlives the flow that started it, so `ui/services/sessions.rs` owns the
app's **one** subscription (`running::subscribe` keeps a single slot) and fans the events out to the
crash overlay and the game screen; a second `subscribe` would silently replace the first.

- `crates/shared/src/task.rs` — the UI-neutral contract: ids, kinds (with their lane), states,
  stages, progress, targets, `TaskEvent` and the `TaskSink`/`TaskCancel` ports.
- `app/src/usecases/tasks.rs` — `TaskCenter`: `submit`, the admission scan, the reservation for work
  it does not schedule, `update`/`retarget`, `succeed`/`fail` and `request_cancel`, which asks after
  ten seconds unless the task has not started at all.
- `app/src/usecases/progress.rs` — the one mapping from `DownloadSnapshot` and `InstallProgress` to
  `TaskProgress`/`TaskStage`.
- `app/src/services/tasks.rs` — the projection: it turns the centre's events into the rows and
  the toasts `Shared::tasks` holds, resolves each row's two sentences once, keeps the card's targets
  in a memory of its own, and answers `activate`/`cancel_requested` while the submit and cancel
  decisions stay with the shell. The centre reports through a channel this module owns, because a
  `Subscription` is built from a function rather than from something the app holds.
- `app/src/services/notifications.rs` and `app/src/overlays/notifications.rs` —
  the "Active tasks" section above the notices, its 4px bottom progress strip, the queued card and
  the ten-second confirmation.

### Install and launch are separate

Installing is not a step inside a launch. The game screen's button is the whole story — a
**Download** when the instance has no `.install.lock`, a **Launch** when it does, **Cancel** while
an install is queued or running, and the purple **Stop** while the instance's game process is alive
(behind `confirm-stop-game.slint`, because a stop loses unsaved progress):

- `app/src/screens/game/install.rs` turns an instance id into a `GameInstall` task and mirrors
  its progress into the strip beside the button. It is also the repair path: instance settings drops
  the lock and submits the same task, which then only installs.
- `app/src/screens/launch/controller.rs`'s `request` is the only way to start a launch. It opens the
  screen at once and starts `usecases::launch::run` when `reserve_exclusive` hands it the lane; a
  cancel from the screen or from leaving it stops a process the flow has already spawned, but only
  sessions whose pid was not running when the request was made, so leaving the screen never kills an
  older game of the same instance. iced cannot abort a `Task`, so the run's `Gate`/`Token` is what
  drops a late report instead.
- `screens/launch/ports.rs` runs on a worker thread and reaches the UI only through
  `deliver`/`report`. The controller is a thread-local, so a terminal report settles it on the event
  loop; settling it in the sink itself panics there and leaks the lane reservation.
- The startup wait ends on a start marker, on the process exiting without one
  (`Error::FailedBeforeStart`, reported as `Finished`: back to the instance list, no error screen,
  no quit, the crash notice carries the reason), or on its twenty-second timeout.
- `usecases/launch.rs` refuses an uninstalled instance rather than installing it.
- `GameState.current-task`/`task-id` and `current-running` are the projections the button reads,
  re-derived from the centre and the session registry after every event, so the UI never keeps a
  second copy of state.
