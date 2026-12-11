# app

The application crate, `conic-launcher` — the binary every package ships. `iced_main.rs` is its
composition root: it loads the config, installs the platform hooks and starts the iced runtime.
`assets.rs` embeds the two files that are not icons, and `build.rs` embeds `app.rc`, the Windows icon
resource behind the logo Explorer draws for the executable. The layer chain is drawn in
[ARCHITECTURE.md](../ARCHITECTURE.md#architecture-map); this file says what each layer holds.

## Layering

- **`support/`** — process and OS plumbing with no UI counterpart: the runtime's reporting, logging,
  the JSON and formatting helpers.
- **`usecases/`** — the app's use cases: UI-neutral orchestration over the domain crates. A use case
  reports progress through a `shared::Sink<T>` port and staleness through
  `usecases::generation::{Gate, Token}`.
- **`iced/`** — the frontend. `app.rs` is the shell, `screens/` the three screens, `overlays.rs` the
  app-root layers in z order, `window/` the chrome, `platform/` what only the OS can answer, and
  `bindings/` the layer that projects a domain into `Shared` — one module per area the Slint
  frontend used to wire with a `setup` of its own. `shared.rs` is the state those projections write
  and the screens read.

The Markdown renderer is iced's `markdown` feature, which `app/src/iced/graphics` enables: the content panels and
the news body hand it a document and it draws the whole flow. The HTML a changelog arrives as is
reduced to markdown first, because the widget drops raw HTML blocks — see
`bindings/html_to_markdown.rs` and the gaps it lists.
