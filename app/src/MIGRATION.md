# The iced migration

The interface is being ported from Slint to iced. This file is the plan and the
progress record. `tools/check-iced-parity.py` was the gate that said whether it was
done.

```bash
# (retired with `ui/`: every declaration it counted has a counterpart)
```

## What is ported where

| Slint | iced |
| ----- | ---- |
| `ui/*.slint` | `app/src/` (screens, overlays, window) and `app/src/graphics/widgets/` (the design system) |
| `app/src/ui/` (31,016 lines, the adapter) | `app/src/` |
| `crates/*` (24 domain crates), `app/src/usecases/` | **unchanged** — they hold no framework type, and the parity check never looks at them |
| `ui/build.rs` (icons, translations) | `app/build.rs` (icons) plus the static `app/src/i18n/` tables |
| `ui/graphics/theme.slint` | `app/src/graphics/theme/` |
| `slint-lsp format` CI job | to be replaced by `cargo fmt` once `ui/` is gone |

`tools/check-iced-parity.py` reports 272 declarations across 169 files: 217
components (146 of them exported) and 55 globals.

## The contract every component follows

`app/src/graphics/README.md` states it. In short: a struct whose fields are the `.slint`
component's properties, a `new(tokens, …)`, builder methods named after those
properties, and either `impl Widget` (when the `.slint` file animates) or a
`view()` function (when it does not). `app/src/graphics/widgets/controls/button.rs` is the
reference; its low-level `button` behaviour comes directly from the fork.

## State

Slint's 55 globals are not "global state" in iced; they are fields of values
passed by reference. The split:

| Kind | iced home |
| ---- | --------- |
| pure helpers and constants (`Theme`, `Catppuccin`, `Icons`, `MarkdownColors`, `Licenses`) | plain functions and `const`s, not state |
| the seven `*Text` globals (translation lookups) | the i18n runtime |
| `Navigation`, `SettingsShell`, `OverlayShadow`, `TooltipState`, `CommandPaletteState`, `WindowDrag` | `App::shell` |
| the eight dialog states plus `Dialogs` visibility | one `Option<Dialog>` tagged union |
| per-screen state (`GameState`, `LaunchState`, `NewsState`, `ContentState`, …) | the screen's own struct in `app/src/screens/` |
| `FocusManager`, `ScrollInput`, `Dropdown` | gone: iced widgets own focus, scrolling and menus |
| `AppConfig` | a copy of `config::Config`, which still owns loading and saving |

Rules that keep it honest: a screen's `update` gets `&mut self` and a `&mut Shared`,
never `&mut App`; `view` takes a narrow view model, not `&App`; transient UI state
(pointer, focus, scroll) never enters `App`.

## Capability gaps and what fills them

| Slint | iced | Filled by |
| ----- | ---- | --------- |
| `transform-scale` on any element | `iced_widget::Scaled` (fork) | `iced::widget::Scaled`, and each animated component's own `State` |
| `opacity` on any element | renderer groups (patched iced) | `iced::widget::Faded` and `iced::widget::Animate` (fork) |
| `animate` | `Animation<T>` + `RedrawRequested` | the widget's `State`, asking for frames while in flight |
| `@tr()` + bundled gettext | none | i18n runtime choice is open (section below) |
| `@image-url` SVG at build time | `svg` widget (resvg at runtime) or `canvas::Path` | icons go through `app/src/graphics/build.rs` + `canvas`; user SVGs need the `svg` feature |
| `.slint` component accessibility | iced reports from its own widgets | custom widgets must implement `operate`; tracked, see below |

### Gaps found while porting (each one tracked, none dropped silently)

* **`transform-scale`** — filled by `iced::widget::Scaled` from the fork and per-widget `State`.
* **`opacity`** — filled by the forked renderer's groups (`framework/PATCHES.md`)
  and the `Faded` / `Animate` wrappers from the fork, which flatten a subtree into one picture
  before applying the opacity.
* **`animation-tick()`** — each animated widget derives its phase from its own
  origin `Instant`, so two spinners are no longer phase-locked.
* **`overflow: elide`** — no ellipsis shaping in iced; text is clipped instead.
* **`TitleBarActionButton`'s 120ms background ease** — the four fills are exact,
  the transition between them snaps until the widget owns an animation like
  `Button` does.
* **`<details>` sections and images in markdown** — `iced::widget::markdown`
  parses neither; sections are built around the widget from the adapter's own
  `section-index`/`open_sections` split, images render through iced's `image`.

## Where a port lives, and why it matters for build times

`tools/check-iced-parity.py` accepts a counterpart in either place:

| Kind of port | Home | Why |
| ------------ | ---- | --- |
| a reusable widget (the design system, most overlays, the window chrome) | `app/src/graphics/widgets/` | the design system does not depend on Slint, so checking it stays cheap and does not touch the old frontend |
| a screen, or anything that reads the app state | `app/src/` | it needs `Shared` and the shell's messages |

## A build-time cost of the current layout

The iced frontend is a second bin in the `app` package
(`--bin conic-launcher-iced`), which keeps the boot sequence and `support/`
shared with the Slint one. The cost is that a cold `cargo check` of that bin also
compiles Slint: the package depends on it for its other bin, and Cargo builds a
package's dependencies once. Measured here: ~4-5 minutes cold, ~2 minutes once the
tree is warm.

The second cost is a link, not just a compile: the binding layer needs
`crate::usecases` — the task centre, the account flows, the content installs — and
`usecases` reaches the Slint backend through `crate::support`. So
`app/src/main.rs` declares the same `mod support; mod usecases;` the Slint bin does,
and the iced binary links Slint for as long as the two frontends coexist. That is
a property of the current layout, not of the port: the modules in question are the
ones `ui/`'s deletion keeps, and the dependency on Slint is what goes with it.

When `ui/` is deleted both costs disappear together. If the two frontends have to
coexist for longer than this migration, the iced one should become its own crate
depending on the domain crates and `usecases` — the same shape `ui/` has — rather
than a second bin in `app`.

## Decisions

The three that were open, decided — each the option that keeps the migration's
"nothing is dropped" rule, with its cost written down rather than hidden.

1. **User SVG backgrounds: kept.** `app/src/ui/services/picker.rs` allows `.svg`,
   and the iced frontend cannot draw one without iced's `svg` feature, which is
   already on in the workspace manifest. The cost is the ~0.96 MiB the feature's
   `resvg`/`usvg` chain brings to the binary, and it is accepted: dropping the
   format would be a deletion, not a port.
2. **i18n: static Rust tables, one module per interface area.** The `.po`
   catalogues and the extraction tool are gone; each interface area has a
   `app/src/i18n/<area>.rs` module holding its sentences as `[&str; Lang::COUNT]`
   tables, with a named accessor reading the active language and an `_in(Lang)`
   variant for an explicit one. A missing language is a compile-time hole rather
   than an English fallback at runtime, and there is no build-time code generation
   in the chain.
3. **Accessibility: implemented, not assumed.** Every ported widget that takes a
   press or holds a value gets `Widget::operate` — `Button`,
   `TitleBarActionButton`, `QuickActionButton`, `TitleBarAccountButton`, the
   checkbox, the toggler and the slider — so `iced_accessibility` sees them. iced
   reports for its own widgets already; a hand-written `impl Widget` that skipped
   this would be the one part of the UI a screen reader could not reach.

## The binding layer

The components are ported; what is left is the layer that fed them.
`app/src/ui/` is 31k lines of Slint binding, and the iced frontend reaches the same
domains through one module per area — the seams `main.rs` already had, one
`setup(&ui, shared)` each:

| Area | Slint side | What it joins |
| ---- | ---------- | ------------- |
| config | `ui/services/app_config.rs` | `AppConfig` and the theme's tokens |
| accounts | `ui/services/accounts.rs` | the account list, the two account overlays |
| sessions | `ui/services/sessions.rs` | who is logged in, the avatar |
| tasks | `ui/services/tasks.rs` | `TaskState`, the footer and the notification centre |
| notifications | `ui/services/notifications.rs` | `NotificationState` |
| news | `ui/overlays/news/` | the fetch, the cards, the detail |
| content | `ui/overlays/content/` | the four grids, the filters, the detail panels |
| music | `ui/overlays/music_player/` | the player and the analyser |
| command palette | `ui/overlays/command_palette/` | the modes, the search, the keyboard |
| settings | `ui/overlays/settings/` | the drawer's eight sections and what each writes |
| instance settings / menu | `ui/overlays/instance_settings/` | the per-instance drawer |
| multiplayer | `ui/overlays/multiplayer/` | the peers and the download |
| crash | `ui/overlays/crash/` | the log, the report |
| dialogs | `ui/overlays/dialogs/` | the fourteen confirmations |
| game screen | `ui/screens/game/` | instances, rows, the summary |
| launch screen | `ui/screens/launch/` | the launch's progress |
| setup screen | `ui/screens/setup/` | the wizard's steps and their writes |
| background | `ui/components/background/` | the sky, the world's wgpu render, the parallax |
| markdown | `ui/components/markdown/` | **replaced**, not ported: `iced::widget::markdown` |

Two of those are not like-for-like. `ui/components/markdown/` is 6.2k lines of a
comrak pipeline the `markdown` feature replaces, so it is retired rather than
ported. `ui/components/background/` is 4.1k lines and *is* ported: the world's
picture is drawn by a wgpu program, which in iced is a `shader` widget holding the
same camera and the same tile lookup.

The state these areas write is in `app/src/shared.rs`, split by the ledger in
`tools/iced-globals.tsv`: what more than one surface reads is a field there, and
everything else stays with the screen or overlay that owns it.

### Where the binding layer stands

Twenty modules, 20,294 lines — two thirds of `app/src/ui/`'s 31,016. Every domain
the `.slint` side wired has a module, and the shell drives the ones that take their
own state: the music player, the settings drawer, the crash prompt, the dialog
layer, the per-instance drawer, the wizard, the notification centre, the news
browser, the game screen and the window background.

What that leaves, in the order it should be taken:

1. **The five remaining conversions.** An overlay reports its component's message
   and its binding takes its own; the settings drawer is joined end to end, and the
   palette, the music player, the news browser, the notification centre and the
   crash prompt each need the same mapping. It is mechanical now that one exists to
   copy.
2. **The GPU program.** `gpu.rs` is 1,034 lines of wgpu pipeline and WGSL. The
   rasteriser draws the same two calls and is what runs today, so the picture is
   complete and only its cost is not.
3. **The launch controller.** Its presenter is ported and tested; the flow that
   takes the exclusive lane, holds the run's token and stops the session on cancel
   is documented in `screens/launch/controller.rs` and not written.
4. **M7.** Delete `ui/`, drop Slint from the package, take out the `slint-format`
   CI job, update `AGENTS.md`'s UI conventions, and measure the binary on macOS and
   in a Windows VM. None of it can start before 1 and 3 land.

## M7: the Slint frontend is gone

The migration's last step, done: `ui/` (the `.slint` tree and its crate), `app/src/ui/` (the
31k-line adapter), `app/src/main.rs` (the Slint bin), `app/src/support/native/` (its platform hooks)
and `crates/window` (its window operations) are deleted, the Slint dependencies are out of both
manifests, and the binary the packages ship is the iced one.

What moved rather than died:

* `ui/assets/` → `app/src/assets/`, with `assets/mod.rs` exporting the embedded bytes. Eleven tools
  and packaging scripts had their paths updated with it.
* `ui/i18n/` → `app/src/i18n/`, first as `.po` catalogues and later as static Rust tables, one module
  per interface area.
* `app-icon.png` and the default skins → `app/src/assets/`, so nothing in the binary has to know the
  Slint crate existed.

What retired with it: `tools/check-iced-parity.py` and `tools/check-icon-names.py` (both compared
against the `.slint` tree), and the `slint-format` CI job. Their work is now the design system's own
tests: the design system's `every_icon_parses` proves every icon name resolves, and the parity the gate
counted was 221 of 221 when the tree went.

## Where it ended

| Measure | Value |
| ------- | ----- |
| `.slint` declarations with an iced counterpart | 221 of 221 when the tree was deleted |
| Global state audited | 51 of 51 |
| Design system | the design system: 22 modules, 375 + 278 tests |
| Feature controllers | controllers under `app/src/screens/`, `app/src/overlays/` and `app/src/services/`: 20,294 lines against the Slint adapter's 31,016 |
| Release binary, stripped, macOS arm64 | 11.04 MiB |
| Gates | `cargo fmt --check`, `clippy --workspace --all-targets --release -- -D warnings`, 51 test binaries, `rustdoc -D warnings`, `cargo shear` — all clean |

### The instrument, and the false alarm it caused

`CONIC_SCREENSHOT` photographs the frame the compositor drew last, not the interface as it
stands: `iced::window::screenshot` re-renders the *current primitives*, and those are
whatever the last `present` recorded. The listing arrives about two seconds after the first
frame, so a capture taken at 1.2s photographed an empty list — and everything built on top
of that reading (a "rounding" of bisections, a hunt through widgets, layers and fonts) was
chasing a photograph of the wrong moment.

The helper now takes two frames, 400ms apart, and the second is the one to read. With
that, the launcher draws its game screen in full: the summary card with its name, chips
and launch pill, the quick-join panel, the parallax world behind them, the instance list
with its three groups and their accent colours, and the footer.

The lesson is written here because it will be needed again: a capture that disagrees with
the code is a broken instrument until proven otherwise. Two frames that differ prove it.

### The parity pass over the running app

A session driving every surface and reading it against the `.slint` sources found
five faults worth recording, each fixed in place:

* **The icon box.** `AppIcon` created its canvas at the glyph's own size and then
  translated the glyph into the centre of the box it was handed, so the clip was
  the glyph's box while the glyph had been pushed out of it: every icon in a
  larger tile (the title bar's 18px glyphs in 28px tiles, the setting rows' 26px
  icons) was cut on two sides. The frame is now the whole box and the offset
  centres the glyph inside it.
* **`Color.mix`.** Slint's `a.mix(b, f)` weighs `a` by `f`; every ported helper had
  been written as `a + (b - a) * f`, so each call site was inverted. The account
  summary, the account details page and the panels that tint with lavender were
  drawing 90% lavender instead of 10%. One `graphics::slint_mix` now carries the
  exact sass-style formula (alphas included) and the call sites keep the `.slint`'s
  own numbers.
* **The settings drawer** was mounted mirrored — sidebar on the right, body to its
  left — because the row ended with the sidebar. It is sidebar, body, spacer.
* **The pointer.** The house rule is an arrow everywhere (`TouchArea`'s default);
  the `.slint` asks for a hand in three places (a markdown link, the slider rail,
  the world map's drag). iced's `button` reports a hand on hover with no switch, so
  the fork's `widget/src/button.rs` reports the arrow directly and the design
  system's own widgets do the same. The three exceptions keep theirs.
* **The setting row's title** was centred over the whole row instead of sitting at
  the top of the text column, which read a description's title down into the
  description underneath it.

**The wiring the components were waiting for.** `DialogRoot` was mounted empty and
`InstanceSettingsRoot` was never mounted at all, so the nine ported prompts and the
per-instance drawer could not open; the game screen's `SelectInstance`,
`ToggleGroup`, `OpenFolder`, `ToggleStarred`, `NewInstance`, `OpenPacks`,
`QuickJoin` and `VisualizerResized` all fell through to a log line. Each now
routes: the prompts mount from `DialogState::view`, the drawer from
`InstanceSettings::config` with its four requests (pick, logs, repair, delete)
carried out, and the game screen's presses reach the binding, the file manager, the
starred group, the content manager and the launch flow's quick-join target. The
quick-join panel's worlds and servers are read per selection.

**The create-instance dialog** is ported and wired: `overlays/create_instance/controller.rs`
fetches the manifest and the four loader lists, holds the form, runs the step
machine's two beats and writes the instance, and the footer's button and the
palette both open it on `DialogRoot`'s first layer.

**The empty state's glyph** was every caller passing `Space::new()` for the 64px
icon; the component now draws its own `about` / `cloud-offline-outline` the way the
`.slint` did, through `icons::draw_glyph` — which `SettingItem`'s icon column uses
too.

**The account summary** was drawn window-tall because its scroll area filled the
panel; it shrinks to its content and caps at the window, like
`min(content.preferred-height, …)`.

**The news panel's width** is `OverlayPanel::panel_width` — the window less 150px —
which is what `news-root.slint` hands both its panels, not a 420px constant.

**The panel entrance.** `graphics/widgets/containers/slide_in.rs` draws the travel
`OverlayPanel` could not: the container slides up from two window heights over
800ms `ease-out-quint`, clipped to its own box. The exit half and the four leading
bands are still owed (iced unmounts a layer when it stops being asked for).

### The second pass over the running app

A run of the release build turned up a fault the screenshot harness could not
show, and a handful of layout and routing mistakes around it:

* **Every press froze the app.** `GameScreen::update` (and the launch screen's
  `Cancel`) republished the message they had just received as a task, and
  `App::route` fed that task's message straight back into the same screen's
  `update`: `Message::Game` re-emitted `Message::Game` forever. The event loop
  never went idle again (the process sat at a full core) and no further press was
  handled — the symptom was "no button works". The screens now own no
  re-dispatch, and `App::route_game` is the one place a game press is applied
  (`screens::game::controller` for select and group, `route_game_shell` for the rest).
* **A button's content was parked at its top-left.** iced's `button` lays its
  content out from the padding box's corner; every `.slint` button centres its
  label. the fork's `button` layout now resolves the inner box to fill its limits
  and aligns the content centre. (The first attempt re-positioned the laid-out
  content node; the inner button hands its content a minimum size of the whole
  padded box, so the node already filled it and there was nothing to centre.)
* **The instance summary was 172px wide instead of 388.** Its third row was
  `Length::Fill`, so with the card shrinking to its content it collapsed to the
  pill plus the icons, and the action icons never got room. `row3` is the
  `.slint`'s fixed 360px now, the left column shrinks to the summary's own width
  so the quick-join panel takes it (as `quick-join-wrap: width:
  instance-summary.width` says), and the list's left edge is `window.width - 360`
  rather than a constant that only happens to match an 840px window.
* **The footer block was 48px tall instead of 56.** The tiles are 56px sitting on
  the window's bottom edge; a 48px slot pushed them 8px past it.
* **The hotkey chip was drawn at the top of the window.** `QuickActionButton`
  painted the chip's quad at the field-local `(26 - 17) / 2 = 4.5`, but a quad's
  bounds are in window coordinates: the chip is offset by `bounds.y` now.
* **The instance menu** had three faults. Its items acted on the current
  instance instead of the right-clicked one (`InstanceMenu.target` in the
  `.slint`); the routing now uses `instance_menu_key` for all of them, with
  "Instance settings" selecting the target first and the primary row dispatching
  by state (stop confirms, download and launch both open the launch flow). Its
  dismiss area listened for a release, which let the press through to the screen
  below; it takes a press now. And its 200ms reveal is
  `graphics/widgets/containers/reveal.rs`: a clipped band growing from the anchor (pinned to
  the bottom edge when the menu flipped up), with the panel kept at its final
  size behind it. The same animation's `panel-opacity` fade is not drawn (no
  per-subtree opacity in iced); the shell keeps the layer mounted for the closing
  half with an [`InstanceMenuSettled`] message 220ms later.
* **The keyboard had no shortcuts.** `app.slint`'s `FocusScope` binds `⌘/`,
  `⌘W`, Escape and Up/Down, and none of them were wired. `App::subscription` now
  listens to `keyboard::listen()` with `on_key`: `⌘/` toggles the palette, `⌘W`
  and `⌘Q` run the close flow (as does `window::close_requests()`, with
  `exit_on_close_request: false` so the frame's button goes through the
  confirm-quit prompt first), Escape hands off to the palette while it is open and
  otherwise returns home, and the arrows walk the visible cards. `⌘Q` stays bound
  here as well as on AppKit's terminate hook because an unpackaged run has no
  application menu to give it to.

### The third pass

* **Every left press was swallowed.** `overlays/dialogs/shell.rs::Dialog::view`
  returned its dim wrapped in `mouse_area(...).on_press(Close)` whenever the
  dialog was `dismissible`, including when it was **closed**. The create-instance
  dialog is built every frame with `dismissible(!creating)` and `visible(open)`, so
  at rest a full-window mouse area sat in the dialogs layer above everything and
  captured every left button press — buttons, cards, title bar, all of it. Only
  right-clicks got through, which is why the instance menu still opened. The
  shell now mirrors `shell/dialog.slint`: a closed dialog draws nothing and takes
  no press, a shown one swallows presses with a plain `opaque` scrim, and only a
  `dismissible` one reports the press.
* **The instance menu's reveal** now uses the `.slint`'s `ease`
  (`cubic-bezier(0.25, 0.1, 0.25, 1)`), and its drop shadow is cast from the
  revealed band by `Reveal::shadow` instead of from the panel inside the clipped
  layer, where the clip cut it off. The `panel-opacity` fade is still not drawn.
* **The screenshot harness and the `CONIC_OPEN`/`CONIC_SCREEN`/`CONIC_FAKE_LAUNCH`
  audit hooks are gone.** They photographed the frame and never a press, which is
  how the swallowed left button survived them; a run with no harness now looks
  like the application. `CONIC_LOCALE`, `CONIC_RELAUNCH` and `CONIC_CONTENT_SOURCE`
  are still read: those are the interface's own switches, not test scaffolding.

### What is left

~~**The instance list's toolbar.**~~ Closed: the game screen builds the 400×112
search-and-filter panel above the list from its own projection, wires the search
query, sort and grouping through the binding, shows the empty state when there is
nothing to list, and centres the current card on landing and selection through
`InstancesList::scroll_to_current`. The list's cards are drawn with the `.slint`
punched-out frame path, own their hover/press/current animations, and the whole
game screen uses `Animate`/`Faded` renderer groups for its opacity, stagger and
transition work. Still owed there: the launch pill's width animation and the
action icons' slide, the list's FLIP/scroll smoothing and the scrollbar thumb's
hover widening.

~~**The account-add overlay.**~~ Closed. The centered dialog is replaced by a
top-right overlay with the account summary's panel style and height/opacity
entrance. `overlays/account_add/controller.rs` drives the Microsoft browser and
device-code flows, the Yggdrasil API-root lookup, credentials and profile
chooser, and the offline form. Its first page gates third-party and offline
profiles behind a stored Microsoft account, matching the launch restriction.

**The settings drawer's entrance** follows osu's settings panel: the drawer fades
in over 300ms while the sidebar and body slide in from the left over 600ms, both
`ease-out-quint`; the notification centre matches with a 600ms slide and 300ms
fade.

**Overlays that still mount a bare component.** Half the layers mounted
`Component::new()` and nothing else, because their projection was never handed over: the
settings drawer drew eight headings over nothing, the palette drew a `Space`, the music card
was empty, the notification centre had no rows. Those four are fixed by building each from
its binding and handing the layer the result (`SettingsBinding::view`,
`command_palette::palette`, `Music::overlay`, and the centre's items and previews).

~~**The remote project page**~~ Closed. `overlays/content/detail.rs` fetches a
Modrinth README (Markdown, with a gallery) or a CurseForge description (HTML,
reduced by the shared reducer), and the disk's `check_installed` answers the
"Installed: X" line on its own clock. The panel draws the title, the icon, the
source, the two counts, the description, the body and the gallery.

~~**The 3D background**~~ Removed by request. The hyperbola sky, the world
renderer, the GPU shader program and the camera are gone — `window/background/`
with them — and the window now draws the user's picture or its own colour. What
stayed is everything the picture needed: the two slots and their 400ms smoothstep
cross-fade, the burst/debounce rule, the composited dim, and the 1.12 wrapper the
pointer moves by up to 4px, while the open settings and notification overlays push
the whole screen aside by 5% of their width. The camera row in Appearance stays where the `.slint`
had it and greys out, exactly as the original did on a machine with no OpenGL.

~~**The world map**~~ Closed. `overlays/content/world_map_data.rs` carries `world_map/`'s three
modules — the tile cache, the render queue, the eviction order and the sequence
that drops a tile belonging to a world the reader has left — with tiles rendered on
the blocking pool. The map reports hover, press, release, wheel travel and precise
scroll: the binding drags by pointer delta, pans from a trackpad, and glides a
wheel zoom about the pointer on an 8ms timer. Tiles fade in over 100ms on first
arrival and magnify nearest-neighbour; pinch remains without an iced event.

~~**The content manager's filter form**~~ Closed: `Overlays::set_filter_panel` mounts the
projection and the three platform panels take it. What the remote lists still cannot show is
their results, which need the network: `CONIC_CONTENT_SOURCE=modrinth` opens the form and the
cards stay empty on a machine with no route out.

~~**Account details**~~ Closed. `overlays/account_details/controller.rs` carries what the store does
not — the cape faces cut out of their textures, the one-year launch window with its month
captions, and the last thirty launches with their instance names — and the shell mounts a
root built from it every frame. Three notes worth keeping:

* `has-skin`, `skin-model`, `can-save-skin`, `can-set-skin`, `can-clear-skin` and the
  `skin-action` callback are **not** ported: `ui/overlays/account_details/skins.rs` wrote all
  six and no `.slint` file read any of them, so the model composition they fed was never
  drawn. What is ported is `cape_image`, which the picker does draw.
* The month captions keep the `.slint`'s own arithmetic — `.rem_euclid(12) + 1` over a
  `year * 12 + month` key, which answers the month *after* the column's — because the
  objective is parity, not correction. A one-line fix would shift every caption back.
* `OverlayPanel::panel_width` was 150px too narrow for every full-window panel: the `.slint`
  is `max(0px, root.width - 150px)` at `x: 0`, 150 off in total and flush left. The account
  page is where it showed.

~~**The Conic Nexus dialog**~~ Closed: `overlays/multiplayer/controller.rs` drives the four
screens, the session, the peer clock and the extension's download. What it cannot
show on this machine is a *live* session — with no node to reach, the dialog sits
on `waiting`, or on its download screen when the library is missing, which are the
`.slint`'s own two answers.

Fixed since: account summary, crash prompt, instance menu and news browser.
The first four have no projection in their controllers at all. The account summary needs a
decision first: its `SummaryAccount` and `CurrentAccountCard` hold `&'a str` and a row is
rebuilt every frame from the account store, so either those components take owned strings or
the shell keeps the projection alive as long as the element. An attempt at the former spread
a `'static` bound through `AccountAvatar` and the title bar's chip, and was reverted rather
than half-applied.

Two more things, and neither is a piece of the UI that went missing:

1. ~~**Three OS window details.**~~ Closed without a fork. iced's `window::run` hands the
   native window to a callback on the event loop thread, which is what `native::attach_window`
   uses: the macOS traffic lights use the full Slint metric route (plus its frame-writing
   fallback and fullscreen observer), and the Windows caption takes the palette's colours and
   dark-mode flag through DWM. The Windows CJK font turned out not to need anything: `.slint`
   patched `fontique` because that build loaded only the embedded faces, while iced's text
   stack calls `load_system_fonts` and falls back per script.

2. **The GPU world, unexercised.** `window/background/gpu.rs` builds the two world
   passes as an iced shader primitive — its own colour and depth targets, then a
   composite — and compiles, with the WGSL the Slint renderer used. It has not run on a
   device, because the environment this was written in has no window, so `USE_GPU` is
   false and the rasteriser draws: the same two calls, only the cost differs. Turning it
   on is that one flag and a session on a real machine.

Everything else the `.slint` tree drew is ported and reachable: the three screens, the
app-root layers, the content manager with its four grids and both detail panels, the
account menu and page, the per-instance drawer, the wizard, the news browser, the music
player, the task centre and the window chrome.

## Order

| Wave | Scope | State |
| ---- | ----- | ----- |
| M0 | measurement spike: does the migration pay, and what does iced cost | done |
| M1 | the design system foundation: tokens, styles, `iced::widget::Scaled`, fonts, icon pipeline | done |
| M2 | design system: 29 `ui/graphics/` files | **done — every `ui/graphics/` declaration has an iced counterpart**: button, app_icon, checkbox, switch, input, select, dropdown, progress, loading, scroll_view ×2, tooltip_area, pill_face, scrim, empty_state, loading_state (list_item was later co-located in `overlays/dialogs/licenses/row.rs`) |
| M3 | `app/src/` composition root: window, theme resolution, i18n, navigation | not started |
| M4 | 24 screens | not started |
| M5 | 78 overlays | not started |
| M6 | window chrome (`ui/window/`, `crates/window`, `support/native/`) and the wgpu-27 world background | not started |
| M7 | delete `ui/`, the Slint adapter and iced's gate entries; re-measure the binary | not started |

M2 is fanned out over worktrees, one per group of components; each owns its own
files and commits on its own branch, and the branches merge into
`feat/iced-frontend` one at a time.

Lessons from the first fan-out, for the next one:

* Three of six agents hit the 30-minute ceiling. Two of them had *finished*
  their files but never committed, so the work sat in a dirty worktree. A brief
  must say: **commit as soon as the crate compiles, then keep iterating** — a
  timeout then costs only the polish, not the port.
* Agents in different worktrees cannot see each other's helpers, so two of them
  wrote their own `css_ease`. That is acceptable (module-private, and they
  diverge), but the second wave should be told that `widgets/` is where a shared
  curve belongs if a third needs it.
* Renaming a component away from its `.slint` name (`Pill` for `PillFace`,
  `Dropdown` for `DropdownSelect`) breaks the audit for no gain: the gate treats
  the `.slint` name as authoritative.

## Component parity, one by one

The reference tree can be rendered offline — `slint-viewer --screenshot` draws a
component, or the whole `App`, to a PNG without a display — so a component is
compared by putting both frontends at the same size and reading the two pictures
against a 10px ruler. Three differences found that way were systemic rather than
local:

| Found | Effect |
| ----- | ------ |
| `AppIcon` drew at its parent's box | every icon in the app ~40% too large |
| Layers mounted at `y: 0` | the drawer's first section, the crash prompt, the news/music/notification panels all started under the bar |
| `custom_a`/`custom_b` never decoded | the picture background never drew at all |

Checked against their `.slint` after that, constant by constant and behaviour by
behaviour (duration, easing, hover/press state, alpha, radius):

| Component | Result |
| --------- | ------ |
| `button` | 30px, ±16px padding, 11px label, 150ms ease, 1.02/0.97 scale: match |
| `switch` | 44x16, 32x16 track at x6, 10.5px thumb 3→19, 300ms cubic-bezier: match |
| `checkbox` | 18px, 4px radius, 1.5px hairline, 150ms, 0.5 disabled: match |
| `select` | 22px cells, 8px cell padding, 12px label, 0.9 alpha, 0.4 disabled: match |
| `progress` | 1px track, 3px bar, 1.25s smoothstep sweep, 300ms width: match |
| `scroll-view` | 6px track, 8px thumb, 8/4px insets, 0.35/0.55 alphas: match |
| `setting-item` | 10/14/16px padding, 40x28 icon box, 13px title, 50ms hover, 0.6 disabled: match |
| `setting-group` | title size, paddings, 8px radius, danger hairline: match |
| `list-item` | 54/53px, 12/10px padding, 28px icon, 100ms ease: match (later co-located in `overlays/dialogs/licenses/row.rs`) |
| `empty-state` | 150px block, 380px body, 64px icon, 350ms spring: match |
| `header-bar` | 52px, 32px padding, 16px title, 32px switcher: match |
| `pill-face` | 24px side padding, 4px spacing, 15px label: match |
| `instance-card` | 60px, 16px frame inset, 8/6px radii, 0.8/0.4 alphas: match |
| `input` | 30px, 13px text, 1.3 line height, 8px inset, 17px spinner: match |
| `slider-bar` | 300x20, 3.5px rail, 12px thumb, 0.6 disabled: match |
| `tooltip` | 400ms hover, 8px radius, 0.8 alpha, 12px label: match |
| `command-palette` | 4px top, 12/11px radii, 600px minimum, alphas: match |
| `title-bar` actions | 28px tile, 6px radius, 18px glyph, 1.125 stroke: match, after the icon fix |
| `card` (content) | 8px radius, 2px icon border, 12/16px paddings, 14/11/10px lines, 0.4 alpha, `[Disabled]` strike: match |
| `card-grid` | 32px inset, 16px top, 72px icon default: match |
| `pagination` | 30px cells, 6px radius, 12px label, 82px bar: match |
| `panel-loading` / `panel-failure` | 64px box/icon, 8px radius, 32px spinner, 380px body, 52px bar: match |
| `dialog` shell | 16px padding, 1px border, radius, shadow, 20px margin clamp: match |
| `markdown-view` | 14px, 1.6 line, headings 2/1.5/1.25/1/0.83/0.67, 16px blocks, 28px list indent: match |
| `slide-transition` | 80px travel, 80ms leave / 250ms enter, per-phase curves: match |
| `dropdown-overlay` | 18px padding, 26px rows, 4px spacing, 1px border, 12px label: match |
| `loading` | 48 view box, 1.9s period, 4-unit stroke, 0.9 alpha: match |

**Not expressible, and therefore owed rather than done**: the entrance and exit
*fades*. `dialog` (alpha 0→1 + scale 0.9→1 over 300ms), `command-palette` (150ms
alpha + scale), `dropdown-overlay` (200ms height + alpha) and `slide-transition`'s
opacity half all animate a subtree's opacity, and iced 0.14 has none — only images
and SVGs take an alpha, and `with_layer` clips without compositing. The scale half
of each is expressible and the opacity half is not, so animating only the scale
would replace a snap with a different wrong picture; each component's module doc
says so and names the two durations.

## Where the audit stands

`tools/check-iced-parity.py` reports 221 components across 170 files, of which
120 are ported and 101 missing. What is left, by bucket:

| Bucket | Left | Becomes |
| ------ | ---- | ------- |
| `ui/graphics/` | 0 | done |
| `ui/window/` | 2 | the title bar and the window background, which need the app state |
| `ui/screens/` | 2 | `app/src/screens/` (`launch-screen`, and the game screen's toolbar) |
| `ui/overlays/` | 97 | `app/src/overlays/` |
| `ui/globals/` | 51 | **not types**: fields of `Shared` or a screen's struct, per the table above |

**What the gate does not measure**: that a port is *composed*. It asks whether a
declaration has a counterpart of that name in the module the mapping names, which
is why a screen counts as ported while its `view` still draws a placeholder. The
placeholders were all gone by the time the two screens were assembled, but the
rule is worth stating: the number is a floor, not the finish line.

The gate learns about deliberate renames (`Theme` -> `Tokens`, `Catppuccin` ->
`Palette`) and about files that were split (`markdown-view.slint` -> the view and
its row types) through `RENAMES`/`ALIAS_TARGETS`, so neither is silently exempt.
The 51 globals are audited against `tools/iced-globals.tsv`: one row per global
naming what it becomes (state, a function, a constant, or a widget's own state),
where it lives and whether it has landed. The gate reports them separately from
the components, so a global can be accounted for without pretending it is a type
— 51 of 51 are accounted for, 0 unaccounted.
