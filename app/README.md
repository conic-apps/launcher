# app

The application crate, `conic-launcher` — the binary every package ships. `main.rs` is its
composition root: it declares the module tree, loads the config, installs the platform hooks and
starts the iced runtime. `assets/` holds the images, fonts and icon set the binary reads and embeds,
and `build.rs` turns the icon SVGs into the icon table and embeds `app.rc`, the Windows icon resource
behind the logo Explorer draws for the executable. The layer chain is drawn in
[ARCHITECTURE.md](../ARCHITECTURE.md#architecture-map); this file says what each layer holds.

## Layering

- **`support/`** — process and OS plumbing with no UI counterpart: the runtime's reporting, logging,
  the JSON and formatting helpers.
- **`usecases/`** — the app's use cases: UI-neutral orchestration over the domain crates. A use case
  reports progress through a `shared::Sink<T>` port and staleness through
  `usecases::generation::{Gate, Token}`.
- **`app.rs`** — the shell. `screens/` holds the three screens, `overlays/` the app-root layers in
  z order, `window/` the chrome, `platform/` what only the OS can answer, and `bindings/` the layer
  that projects a domain into `Shared` — one module per area the Slint frontend used to wire with a
  `setup` of its own. `shared.rs` is the state those projections write and the screens read.
- **`graphics/`** — the design system: tokens, styles and widgets with no application state.
- **`i18n/`** — the interface's text: one static-Rust module per interface area, each holding a
  table per sentence across all twelve bundled languages. `Lang` and the `_in(lang)` accessors carry
  the language; the no-argument accessors read the active one for components that cannot take it.
- **`assets/`** — the icon SVGs, images, fonts and default skins, with `assets/mod.rs` exporting the
  bytes the binary embeds. The icon set is read by `build.rs` at build time.

The Markdown renderer is iced's `markdown` feature, which `Cargo.toml` enables: the content panels
and the news body hand it a document and it draws the whole flow. The HTML a changelog arrives as is
reduced to markdown first, because the widget drops raw HTML blocks — see
`bindings/html_to_markdown.rs` and the gaps it lists.
