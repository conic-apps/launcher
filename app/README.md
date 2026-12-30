# app

The `conic-launcher` binary crate shipped by every package. `src/main.rs` loads config, installs
platform hooks, and starts the iced runtime. `build.rs` compiles `src/assets/icons/*.svg` into an
icon geometry table (via `usvg`), generates the third-party crate credits table from
`cargo metadata`, and on Windows embeds `app.rc`.

See [ARCHITECTURE.md](../ARCHITECTURE.md) for the overall layer diagram and crate map.

## Module layout (`src/`)

| Path | Contents |
| ---- | -------- |
| `shell/` | `App`, top-level `Message` routing, cross-surface orchestration, subscriptions, and root view |
| `screens/` | The three screens (`Setup`, `Game`, `Launch`), their views, and controllers |
| `overlays/` | App-root overlays in z-order (settings, content, news, dialogs, tooltips, etc.) |
| `services/` | Cross-surface controllers (accounts, background, config, tasks, music, notifications, updates) |
| `window/` | Window controller, shortcuts, background, and custom title bar |
| `native/` | OS-specific hooks (macOS, Windows) |
| `support/` | UI-neutral helpers: runtime, logging, JSON, formatting, HTML→Markdown, `EventChannel`, `process`, `Gate`/`Token` |
| `graphics/` | Stateless design system: tokens, styles, icons, motion, widgets ([README](./src/graphics/README.md)) |
| `localization/` | Static Rust translation tables across 12 languages (`Lang`, active-language accessors, placeholders; no cross-module references) |
| `assets/` | Embedded fonts, images, skins, build-time license table, and icon SVGs read by `build.rs` |
| `shared.rs` | Cross-surface `Shared` state and screen navigation types (`Screen`, `Navigation`) |

## Markdown and HTML rendering

Content panels and news articles render Markdown through iced's `markdown` feature. Incoming HTML
changelogs are reduced to Markdown first via `src/support/html_to_markdown.rs`, which documents the
HTML constructs it drops (tables, `<details>`/`<summary>`, inline images, deep list nesting, inline
styles, `sup`/`sub`).
