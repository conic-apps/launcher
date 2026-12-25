# The design system

The iced frontend's design system: the resolved theme, the widget styles every
surface draws with, and the reusable widgets.

It may depend on iced; nothing in it may reach a domain crate — a `view` takes
plain data and returns an `iced::Element`.

## Layout

| Path | Holds |
| ---- | ----- |
| `theme/palette.rs` | the 26 Catppuccin colors of each flavor |
| `theme/mod.rs` | `Flavor` and `Tokens`: every semantic token derived from the palette |
| `theme/provider.rs` | `ThemeProvider` and `ThemeTransition`: the easing between two token sets |
| `styles.rs` | per-widget styles as methods on `Tokens`, with the classes the design system uses |
| `fonts.rs` | the embedded font families and bytes |
| `motion.rs` | the design system's CSS `ease` curve and the cubic-bezier solver |
| `icons.rs` | the generated SVG icon set and cached handles |
| `layout.rs` | the width-estimating wrapping row helper |
| `widgets/` | every reusable widget; the types are re-exported from `widgets/mod.rs` |
| `widgets/containers/` | layout, reveal and transition containers |
| `widgets/controls/` | buttons, inputs, selectors and other interactive controls |
| `widgets/display/` | avatars, icons, headers, cards and other display pieces |
| `widgets/markdown/` | the Markdown renderer and its row types |
| `widgets/settings/` | the settings groups, items and collapse surfaces |

Callers can import a widget from its category (`widgets::controls::button`) or
from the `widgets` root (`widgets::Button`).

The boundary with the iced fork is architectural: a generic widget or capability
with no design tokens — animation, opacity, scaling, positioning, deadlines —
belongs in `framework/widget` and is used through `iced::widget`. This directory
owns the design system's tokens, styles, motion and layout policy, and the
widgets composed from them. Launcher-specific behaviour does not go into a
screen or overlay as a one-off; it becomes a design-system widget or helper.

## Writing a widget

A widget is a **struct holding its data**, with a `new(tokens, …)` constructor,
builder methods for its options, and either `impl Widget` (when it needs its own
state, such as an animation) or a `fn view(&self) -> Element` (when it does not).

Rules that keep the design system coherent:

- Sizes, radii, colors, durations and easings are tokens or documented design
  values. A literal `Color` in a widget is a bug unless the design calls for
  that exact value.
- Every color is read from `Tokens` or from a caller override.
- Animation state lives in the widget's own `State`, advanced from
  `Event::Window(window::Event::RedrawRequested(_))` and asking for another frame
  with `shell.request_redraw()` while in flight. Hoisting it into the screen's
  state is not an option — 400 buttons would each need their own entry.
- `widgets/controls/button.rs` is the reference for all of the above; copy its shape.

## What iced cannot express

The design system works around these in one place rather than at call sites:

- **No per-widget opacity or subtree transform.** A layer clips, it does not blend.
  A disabled control's colours carry the alpha themselves, a subtree fade goes
  through the forked renderer's groups (`iced::widget::Faded`, `Animate`), and a
  press/hover scale lives in `iced::widget::Scaled` or the widget's own `State`.
- **No measuring.** A `view` cannot measure its window, a sibling or a text run.
  Sizes a widget must state are passed in by the caller; wrapping rows are
  estimated from the label (`layout.rs`) or laid out by iced itself.
- **No ellipsis (`overflow: elide`).** Overlong text is clipped at its box.
- **`Shadow` has one blur radius and no spread**, and it ramps linearly, so a
  softer CSS-like falloff cannot be reproduced exactly.
- **Sliders report no press.** A slider change pauses the transport and a
  release resumes it; a change with no press needs a press-release to recover.
- **Tooltips appear and disappear on the frame the pointer arrives or leaves.**
  Their reveal cannot be animated, and a tooltip's text is fixed when the element
  is built.
- **A button's status is all a style closure sees** — no progress — so a fill
  transition needs a widget that owns an `Animation` in its `State`.
- **The markdown widget** hides a table row's cells (no header surface styling)
  and drops raw HTML; `<details>` sections are split out before parsing.
- **An `image` cannot be measured or blurred**; a rounded head is rounded by the
  image's own border radius and its shadow is a separate element behind it.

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
