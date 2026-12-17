# The design system

The iced frontend's design system: the resolved theme, the widget styles every
surface draws with, and the widgets iced does not ship.

It was a crate of its own while the frontend was two — the Slint `ui/` needed one
because the `.slint` build could not share a module tree with the Rust around it.
With one frontend it is a directory, organised the way `ui/graphics/` was.

It may depend on iced; nothing in it may reach a domain crate — a `view` takes
plain data and returns an `iced::Element`.

## Layout

| Path | Holds |
| ---- | ----- |
| `theme/palette.rs` | the 26 Catppuccin colors of each flavor, extracted from `ui/graphics/theme.slint` |
| `theme/mod.rs` | `Flavor` and `Tokens`: every semantic token `theme.slint` derives |
| `styles.rs` | per-widget styles as methods on `Tokens`, with the classes the design system uses |
| `widgets/scaled.rs` | `Scaled`, the stand-in for Slint's `transform-scale` |
| `components/` | one module per `ui/graphics/` file, ported 1:1 |

## Porting a component

A component is a **struct with the `.slint` component's properties as fields**, a
`new(tokens, …)` constructor, builder methods named after those properties, and
either `impl Widget` (when it animates) or a `fn view(&self) -> Element`
(when it does not).

Rules that keep the port faithful:

- Property names, default values, sizes, radii, colors, durations and easings
  come from the `.slint` file, not from taste. When the `.slint` file has a
  comment explaining why a value is what it is, the port keeps that reason.
- Every color is read from `Tokens` or from a caller override. A literal `Color`
  in a component is a porting bug unless the `.slint` file has the literal.
- Animation state (anything the `.slint` file `animate`s) lives in the widget's
  own `State`, advanced from `Event::Window(window::Event::RedrawRequested(_))`
  and asking for another frame with `shell.request_redraw()` while in flight.
  Hoisting it into the screen's state is not an option — 400 buttons would each
  need their own entry.
- `components/button.rs` is the reference for all of the above; copy its shape.

## Facts about iced 0.14, not 0.13

The API changed between releases and most material online is for 0.13. When in
doubt, read the vendored source at `~/.cargo/registry/src/*/iced-*/src`. The
traps this crate has already hit:

- `iced::application(new, update, view)` is a function, not an `Application` impl.
- `checkbox(bool).label("…")`, not `checkbox("label", bool)`.
- `progress_bar(range, value)` has no `.width()`; wrap it in a `container`.
- `renderer::Style` has only `text_color`.
- `Animation::easing` takes a `lilt::Easing`; `Easing::Custom(fn)` carries an
  arbitrary curve.
