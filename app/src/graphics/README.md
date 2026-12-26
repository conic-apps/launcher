# Design System (`app/src/graphics`)

Stateless theme tokens, widget styles, and reusable widgets for the iced frontend. It may depend on
iced, never on domain crates — views take plain data and return `iced::Element`.

## Layout

| Path | Holds |
| ---- | ----- |
| `theme/palette.rs` | 26 Catppuccin colors per flavor |
| `theme/mod.rs` | `Flavor` and semantic `Tokens` derived from the palette |
| `theme/provider.rs` | `ThemeProvider` and `ThemeTransition` for easing between token sets |
| `styles.rs` | Per-widget style methods and classes on `Tokens` |
| `fonts.rs` | Embedded font families and bytes |
| `motion.rs` | CSS `ease` curve and cubic-bezier helper |
| `icons.rs` | Generated SVG icon table and cached handles |
| `layout.rs` | Width-estimating wrapping row helper |
| `widgets/` | Reusable widgets (re-exported from `widgets/mod.rs`) |
| `widgets/containers/` | Layout, reveal, and transition containers |
| `widgets/controls/` | Buttons, inputs, selectors, and interactive controls |
| `widgets/display/` | Avatars, icons, headers, cards, and display elements |
| `widgets/markdown/` | Markdown renderer and row types |
| `widgets/settings/` | Settings groups, items, and collapse surfaces |

Import widgets either from their category (`widgets::controls::button`) or from the root
(`widgets::Button`).

**Boundary with `framework/`:** Generic, token-free capabilities (animation, opacity, scaling,
positioning, deadlines) belong in `framework/widget` and are used via `iced::widget`. This directory
owns launcher tokens, styles, motion/layout policy, and widgets composed from them. Promote shared
launcher UI patterns here instead of duplicating them inside screens or overlays.

## Writing a widget

A widget is a struct holding its data with `new(tokens, …)`, builder methods, and either:
- `impl Widget` when it owns state (such as animations), or
- `fn view(&self) -> Element` when stateless (returning `Element<'a, Message>` / `Element<'static, Message>`, never tied to `&self`).

Rules:
- Use `Tokens` or documented design values for all sizes, radii, colors, durations, and easings (no
  hardcoded `Color` literals unless required by design).
- Keep animation state in the widget's own `State`, advanced on
  `Event::Window(window::Event::RedrawRequested(_))` with `shell.request_redraw()` while active — do
  not hoist per-widget animation state into screen state.
- Follow `widgets/controls/button.rs` as the reference pattern.

## iced limitations and workarounds

- **No per-widget opacity or subtree transform:** Disabled controls bake alpha into their colors.
  Subtree fades and transforms go through the fork's `iced::widget::Faded`, `Animate`, and `Scaled`.
- **No layout measurement in `view`:** Pass explicit sizes from the caller, or estimate wrapping
  width via `layout.rs`.
- **No text ellipsis (`overflow: elide`):** Long text clips at its bounds.
- **`Shadow`:** Single linear blur radius, no spread — cannot exactly match softer CSS falloffs.
- **Sliders:** No press event is reported; pausing on change and resuming on release requires a
  press-release cycle to recover if a change occurs without a press.
- **Tooltips:** Appear/disappear immediately on hover with no reveal animation; text is fixed when
  built.
- **Button style closures:** Only receive status (no animation progress), so animated fills require
  a widget holding an `Animation` in `State`.
- **Markdown widget:** No table-header styling and drops raw HTML (`<details>` sections must be split
  before parsing).
- **`image`:** Cannot be measured or blurred; apply border radius on the image and place any shadow
  behind it as a separate element.

## iced 0.14 gotchas (vs 0.13)

Most online examples target iced 0.13. Verify APIs against `framework/`:
- `iced::application(new, update, view)` is a function, not an `Application` trait impl.
- `checkbox(bool).label("…")`, not `checkbox("label", bool)`.
- `progress_bar(range, value)` has no `.width()` — wrap it in a `container`.
- `renderer::Style` has only `text_color`.
- `Animation::easing` takes `lilt::Easing`; `Easing::Custom(fn)` accepts arbitrary curves.
