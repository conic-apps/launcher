# Conic Launcher — Agent Guide

Read [ARCHITECTURE.md](./ARCHITECTURE.md) first for the project layout and data flow.

The app is native **iced 0.14** + Rust, using a forked iced submodule at `framework/`. Before changing
widget code, read [app/src/graphics/README.md](./app/src/graphics/README.md) and check APIs against
`framework/` (most material online targets iced 0.13 and is outdated).

## Contributions

Anything contribution-facing (issues, PRs, maintainer replies) must follow
[AI_POLICY.md](./AI_POLICY.md), which forbids AI-written prose to maintainers. Do not draft issue/PR
bodies, comments, or replies on the user's behalf: state that the policy forbids it and stop. You
may provide raw technical facts (files, line numbers, observed behavior, reproduction steps), never
draft prose.

## Quick start

```bash
cargo run            # debug build and run
cargo run --release  # release build and run
cargo build --release
```

- [tools/README.md](./tools/README.md) — scripts for committed icon sets, merged font, and updater
  signing (none run during `cargo build`).
- [packaging/README.md](./packaging/README.md) — per-platform payloads and packaging scripts.

## Verification (matching `check-rust.yml`)

```bash
cargo fmt --all -- --check
cargo check
cargo clippy --all-targets --release -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
cargo shear   # unused deps; install with `cargo binstall cargo-shear`
cargo test
```

## Rust conventions

- Edition 2024, `rust-version = "1.95"`, resolver 3.
- `#![cfg_attr(not(test), deny(clippy::unwrap_used))]` in `app/src/main.rs` forbids `.unwrap()`
  across all non-test code in `app`.
- Declare shared external deps and local crates in root `Cargo.toml` `[workspace.dependencies]` and
  consume them with `workspace = true`. Keep platform-gated deps (`winit`, `zbus`, `objc2`,
  `windows`) in the crate that needs them.
- Release profile uses `panic = "abort"`, `lto`, `codegen-units = 1`, `opt-level = "z"`, and
  `strip` (builds are intentionally slow).
- File header:

  ```rust
  // Conic Launcher
  // Copyright 2022-2026 ConicMC developers. All rights reserved.
  // SPDX-License-Identifier: GPL-3.0-only
  ```

## Comments

- Explain _why_ (intent, constraints, rejected alternatives, subtle consequences), not _what_. If a
  comment just restates the code, rename or simplify the code instead.
- Doc comments describe usage of the function, module, or crate — not implementation details.
- Fix or delete comments that disagree with the code.
- Keep comments local and concise. Do not narrate change history, leave commented-out code, sign
  comments, or add headers to trivial private helpers.
- `// TODO` may mark known work, not justify broken code.
- The copyright/SPDX file header is the only non-code comment.

## Testing

- Test behavior, not declarations: cover parsing, on-disk/wire format compatibility, state machines
  and controllers, edge cases, error handling, concurrency, and regressions. Do not write tests that
  only assert design constants/pixel literals, default field values, builder setter storage, or
  restate a `match` table.
- Do not write `view()` smoke tests that build an iced `Element` only to assert `size_hint()` (e.g.
  `Length::Fill`) or that it does not panic. Verify visual layout by running the app.
- Do not test std or third-party crate behavior, and avoid tautological tests that recompute the
  expected value with the same formula as the implementation.
- Never add `#[cfg(test)]`-only fields or setters to production structs just to drive a test;
  extract pure logic into a helper function instead.

## UI conventions

- Widgets live in `app/src/graphics/widgets/` and hold no application state. Screens, overlays,
  controllers, shell wiring, and services live directly under `app/src/`.
- **Never** set `Interaction::Pointer` on non-control areas (or buttons — the iced fork keeps the
  arrow cursor on buttons).
- A `view` cannot measure layout, hold a timer, abort a `Task`, or dim an arbitrary subtree without
  renderer groups. See [app/src/graphics/README.md](./app/src/graphics/README.md) for the approved
  alternatives.
- Return `Element<'a, Message>` when a widget struct borrows `'a` data, or
  `Element<'static, Message>` when it owns everything — not `Element<'_, _>` tied to `&self`, which
  callers building widgets per frame cannot compose.
- Keep all user-visible text in `app/src/localization/` (one module per area, all twelve bundled
  languages). Each string exposes a no-arg accessor for the active language (add an `_in(Lang)`
  variant only when a caller needs an explicit language), and localization modules must not
  cross-reference one another; pass `&str` into widgets rather than hardcoding text.
- Feature controllers live alongside their screen/overlay under `app/src/screens/` and
  `app/src/overlays/`; cross-surface controllers live in `app/src/services/`; cross-surface
  orchestration and message routing live in `app/src/shell/` (never depend on `shell/` from
  `screens/`, `overlays/`, `window/`, or `services/`, and never depend on `screens/` from
  `overlays/`). Controllers project domain state into `Shared` or their owning surface, never hold
  `&mut App`, and never put transient UI state (focus, scroll, hover) in `Shared`.
- Set window attributes and platform hooks only in `app/src/main.rs` and `app/src/native/`.
- Upgrading the `framework/` iced fork is a major UI change requiring a visual pass.

## License

GPL-3.0-only with GPLv3 §7 additional terms (modified distributions must rename the software, keep
copyright notices, and not hold the authors jointly liable). Because SPDX cannot express those extra
terms, packages install the full `LICENSE` text. `app/Cargo.toml` spells `license` out as a plain
string because `cargo-rpm` cannot parse `license.workspace = true`.
