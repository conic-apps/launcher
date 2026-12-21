# app

The application crate, `conic-launcher` — the binary every package ships. `main.rs` is its
composition root: it declares the module tree, loads the config, installs the platform hooks and
starts the iced runtime. `assets/` holds the images, fonts and icon set the binary reads and embeds,
and `build.rs` turns the icon SVGs into the icon table and embeds `app.rc`, the Windows icon resource
behind the logo Explorer draws for the executable. The layer chain is drawn in
[ARCHITECTURE.md](../ARCHITECTURE.md#architecture-map); this file says what each layer holds.

## Layering

- **`support/`** — process and OS plumbing with no UI counterpart: the runtime's reporting, logging,
  the JSON and formatting helpers, and the HTML-to-Markdown reducer.
- **`usecases/`** — the app's use cases: UI-neutral orchestration over the domain crates. A use case
  reports progress through a `shared::Sink<T>` port and staleness through
  `usecases::generation::{Gate, Token}`.
- **`shell/`** — the shell: the composition root that owns the controllers, routes messages and
  lays the app-root layers out in z order. `screens/` holds the three screens and their controllers,
  `overlays/` the app-root layers and their controllers, `services/` the controllers shared across
  surfaces (accounts, tasks, notifications, background, config, music), `window/` the chrome, and
  `native/` what only the OS can answer. `shared.rs` is the state those controllers write and the
  screens read.
- **`graphics/`** — the design system: tokens, styles and widgets with no application state.
- **`i18n/`** — the interface's text: one static-Rust module per interface area, each holding a
  table per sentence across all twelve bundled languages. `Lang` and the `_in(lang)` accessors carry
  the language; the no-argument accessors read the active one for components that cannot take it.
- **`assets/`** — the icon SVGs, images, fonts and default skins, with `assets/mod.rs` exporting the
  bytes the binary embeds. The icon set is read by `build.rs` at build time.

The Markdown renderer is iced's `markdown` feature, which `Cargo.toml` enables: the content panels
and the news body hand it a document and it draws the whole flow. The HTML a changelog arrives as is
reduced to markdown first, because the widget drops raw HTML blocks — see
`support/html_to_markdown.rs` and the gaps it lists.
