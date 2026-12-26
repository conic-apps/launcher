# tools

Maintenance scripts for committed build inputs (icon sets, merged font, credits JSON) and the
release-time updater signer. None run during `cargo build`; all generated outputs are committed so
normal builds need none of these tools.

For assembling release artifacts, see [packaging/README.md](../packaging/README.md).

## Overview

| Tool | Writes | Dependencies |
| ---- | ------ | ------------ |
| `update-sign/` | `<bundle>.sig` (release-time only) | Rust workspace |
| `generate-icons.py` | `packaging/linux/icons/` | Pillow |
| `generate-icns.py` | `packaging/macos/conic-launcher.icns` | Pillow, `iconutil` (macOS only) |
| `generate-ico.py` | `packaging/windows/conic-launcher.ico` | Pillow |
| `merge-digit-font.py` | `app/src/assets/fonts/ComfortaaNunito.ttf` | `fontTools`, `numpy` (`--verify` adds Pillow) |
| `generate-licenses.py` | `app/src/assets/licenses.json` | Python, `cargo metadata` |

## Updater signing

`update-sign/` is a workspace binary invoked by packaging scripts on release machines:

```bash
cargo run --release --locked -p update-sign -- <bundle>...
cargo run --release --locked -p update-sign -- generate
```

Reads the signing key from `CONIC_UPDATE_SIGNING_KEY` (base64 minisign secret key box, optionally
decrypted with `CONIC_UPDATE_SIGNING_KEY_PASSWORD`). It writes `<bundle>.sig` alongside each bundle
and never ships with the launcher; the app verifies signatures with `minisign-verify`.

## Icons

All three icon scripts downsample `app/src/assets/logo.png` (4267px master, never installed).
`packaging/windows/conic-launcher.ico` is also embedded into `conic-launcher.exe` by `app/app.rc`.

Key format traps:
- macOS `.icns` must come from `logo.png`, not `app/src/assets/images/app-icon.png` — see
  [packaging/macos/README.md](../packaging/macos/README.md).
- Windows `.ico` frames must be BMP, not PNG — see
  [packaging/windows/README.md](../packaging/windows/README.md).

At runtime, icon widgets look up SVG names compiled from `app/src/assets/icons/` by `app/build.rs`.
If a requested name is missing, `icons::glyph` returns `None` silently.

## Merged font

Combines `tools/fonts/Comfortaa-Latin.woff2` and `tools/fonts/Nunito-Digits.woff2` into a single
variable font so digits do not rely on runtime font fallback:

```bash
python3 tools/merge-digit-font.py           # writes app/src/assets/fonts/ComfortaaNunito.ttf
python3 tools/merge-digit-font.py --verify  # render-compares every weight via verify_merge.py
```

## Credits list (`licenses.json`)

```bash
python3 tools/generate-licenses.py          # writes app/src/assets/licenses.json
python3 tools/generate-licenses.py --check  # CI gate
```

Generates the data for `Settings → About → Open source projects`: direct dependencies of every
workspace crate (from `cargo metadata`, intentionally excluding transitive crates) plus the two
embedded typefaces hardcoded in the script. Never edit `licenses.json` by hand; `--check` fails if
`Cargo.toml` or `Cargo.lock` changed without regenerating it.
