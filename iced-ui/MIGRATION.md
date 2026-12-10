# The iced migration

The interface is being ported from Slint to iced. This file is the plan and the
progress record; `tools/check-iced-parity.py` is the gate that says whether it is
done.

```bash
python3 tools/check-iced-parity.py   # every .slint declaration needs an iced counterpart
```

## What is ported where

| Slint | iced |
| ----- | ---- |
| `ui/*.slint` | `app/src/iced/` (screens, overlays, window) and `iced-ui/src/components/` (the design system) |
| `app/src/ui/` (31,016 lines, the adapter) | `app/src/iced/` |
| `crates/*` (24 domain crates), `app/src/usecases/` | **unchanged** — they hold no framework type, and the parity check never looks at them |
| `ui/build.rs` (icons, translations) | `iced-ui/build.rs` (icons) plus an i18n runtime (see below) |
| `ui/graphics/theme.slint` | `iced-ui/src/theme/` |
| `slint-lsp format` CI job | to be replaced by `cargo fmt` once `ui/` is gone |

`tools/check-iced-parity.py` reports 272 declarations across 169 files: 217
components (146 of them exported) and 55 globals.

## The contract every component follows

`iced-ui/README.md` states it. In short: a struct whose fields are the `.slint`
component's properties, a `new(tokens, …)`, builder methods named after those
properties, and either `impl Widget` (when the `.slint` file animates) or a
`view()` function (when it does not). `iced-ui/src/components/button.rs` is the
reference.

## State

Slint's 55 globals are not "global state" in iced; they are fields of values
passed by reference. The split:

| Kind | iced home |
| ---- | --------- |
| pure helpers and constants (`Theme`, `Catppuccin`, `Icons`, `MarkdownColors`, `Licenses`) | plain functions and `const`s, not state |
| the seven `*Text` globals (translation lookups) | the i18n runtime |
| `Navigation`, `SettingsShell`, `OverlayShadow`, `TooltipState`, `CommandPaletteState`, `WindowDrag` | `App::shell` |
| the eight dialog states plus `Dialogs` visibility | one `Option<Dialog>` tagged union |
| per-screen state (`GameState`, `LaunchState`, `NewsState`, `ContentState`, …) | the screen's own struct in `app/src/iced/screens/` |
| `FocusManager`, `ScrollInput`, `Dropdown` | gone: iced widgets own focus, scrolling and menus |
| `AppConfig` | a copy of `config::Config`, which still owns loading and saving |

Rules that keep it honest: a screen's `update` gets `&mut self` and a `&mut Shared`,
never `&mut App`; `view` takes a narrow view model, not `&App`; transient UI state
(pointer, focus, scroll) never enters `App`.

## Capability gaps and what fills them

| Slint | iced | Filled by |
| ----- | ---- | --------- |
| `transform-scale` on any element | none | `iced-ui/src/widgets/scaled.rs`, and each animated component own `State` |
| `opacity` on any element | none | colors carry the alpha (see `tokens.button(.., enabled = false, ..)`) |
| `animate` | `Animation<T>` + `RedrawRequested` | the widget's `State`, asking for frames while in flight |
| `@tr()` + bundled gettext | none | i18n runtime choice is open (section below) |
| `@image-url` SVG at build time | `svg` widget (resvg at runtime) or `canvas::Path` | icons go through `iced-ui/build.rs` + `canvas`; user SVGs need the `svg` feature |
| `.slint` component accessibility | iced reports from its own widgets | custom widgets must implement `operate`; tracked, see below |

### Gaps found while porting (each one tracked, none dropped silently)

* **`transform-scale`** — filled by `widgets/scaled.rs` and per-widget `State`.
* **`opacity`** — no iced equivalent at all (`with_layer` only clips). Colours
  carry the alpha instead; for a full-subtree fade (the screen transitions) the
  fade is a gap and belongs to the shell, where the backdrop colour is known.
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
| a reusable widget (the design system, most overlays, the window chrome) | `iced-ui/src/components/` (or `components/overlays/`) | `iced-ui` does not depend on Slint, so checking it stays cheap and does not touch the old frontend |
| a screen, or anything that reads the app state | `app/src/iced/` | it needs `Shared` and the shell's messages |

## A build-time cost of the current layout

The iced frontend is a second bin in the `app` package
(`--bin conic-launcher-iced`), which keeps the boot sequence and `support/`
shared with the Slint one. The cost is that a cold `cargo check` of that bin also
compiles Slint: the package depends on it for its other bin, and Cargo builds a
package's dependencies once. Measured here: ~4-5 minutes cold, ~2 minutes once the
tree is warm.

When `ui/` is deleted the cost disappears by itself. If the two frontends have to
coexist for longer than this migration, the iced one should become its own crate
depending on the domain crates and `usecases` — the same shape `ui/` has — rather
than a second bin in `app`.

## Open decisions

1. **User SVG backgrounds.** `app/src/ui/services/picker.rs` allows `.svg`, which
   Slint decodes with `resvg`. iced's `svg` feature costs ~0.96 MiB; without it
   the picker must drop `svg`. Not decided.
2. **i18n runtime.** The 12 catalogues are `.po`; `tools/update-i18n.py` reads the
   `.pot` `slint-tr-extractor` produces. Porting needs a runtime (`gettext-rs`,
   `rust-i18n`, or a small reader) plus a new extractor for the iced call sites.
   Not decided.
3. **Accessibility of custom widgets.** iced's built-in widgets report through
   `iced_accessibility`; a hand-written `impl Widget` does not unless it
   implements it. The ported `Button` is in that position. Decide before the
   screens land, not after.

## Order

| Wave | Scope | State |
| ---- | ----- | ----- |
| M0 | measurement spike: does the migration pay, and what does iced cost | done |
| M1 | `iced-ui` foundation: tokens, styles, `Scaled`, fonts, icon pipeline | done |
| M2 | design system: 29 `ui/graphics/` files | **done — every `ui/graphics/` declaration has an iced counterpart**: button, app_icon, checkbox, switch, input, select, dropdown, progress, loading, scroll_view ×2, list_item, tooltip_area, pill_face, scrim, empty_state, loading_state |
| M3 | `app/src/iced/` composition root: window, theme resolution, i18n, navigation | not started |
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

## Where the audit stands

`tools/check-iced-parity.py` reports 221 components across 170 files, of which
120 are ported and 101 missing. What is left, by bucket:

| Bucket | Left | Becomes |
| ------ | ---- | ------- |
| `ui/graphics/` | 0 | done |
| `ui/window/` | 2 | the title bar and the window background, which need the app state |
| `ui/screens/` | 2 | `app/src/iced/screens/` (`launch-screen`, and the game screen's toolbar) |
| `ui/overlays/` | 97 | `app/src/iced/overlays/` |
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
