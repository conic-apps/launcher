# macOS packaging

Committed payload and scripts used by `package.sh` (requires only `codesign`, `hdiutil`, `lipo`,
and `python3`) to build the `.app` bundle and `.dmg` installer. One payload serves both `arm64` and
`x86_64`.

## `conic-launcher.icns`

Regenerate with `python3 tools/generate-icns.py` from `app/src/assets/logo.png` (do not hand-edit
`conic-launcher.iconset/` — it is regenerated each run and committed for diffability).

- **Do not use `app/src/assets/images/app-icon.png`:** it is only 512px, so the 512×512@2x slot
  would be upscaled. It is only for unpackaged runs.
- **Keep the artwork bare on a transparent canvas:** starting in macOS 26, IconServices wraps legacy
  `.icns` artwork inside its own rounded container (light/dark aware). Baking a rounded tile into the
  image produces a double border.
- **Do not override the Dock icon inside a bundle:** `app/src/native/macos/dock_icon.rs` only calls
  `setApplicationIconImage:` when unpackaged; replacing a bundled app's icon strips the system
  container and flashes during launch/close animations.

## `Info.plist`

Template with `@VERSION@` placeholders filled by `PlistBuddy`:
- `CFBundleShortVersionString` — three dot-separated integers (no pre-release suffix).
- `CFBundleVersion` — full version string including any pre-release suffix.
- `CFBundleIdentifier` — `app.conicmc.launcher` (must match `APP_ID` in `app/src/main.rs` and Linux
  app ID; changing it orphans TCC permissions, notification identity, and single-instance sockets).

## `dmg/`

- `background.svg` — source artwork (edit this file).
- `background.png` — committed 144 dpi raster (Finder cannot use SVG backgrounds). Regenerate with
  `python3 packaging/macos/render-dmg-background.py` (needs `fontTools`, `rsvg-convert` or `resvg`,
  and Pillow). Text is converted to `<path>` outlines because the embedded `Comfortaa Nunito` font
  is not installed on the system.
- `ds-store.py` — writes `.DS_Store` using Python's stdlib only (no `dmgbuild`/`ds_store` dep).
  Reads window size and `#applications-icon-cell` directly from `background.svg`, and sets icon
  labels to `10pt` (the minimum Finder accepts; `9pt` or smaller silently discards `icvp`).
  Verify SVG/PNG alignment with:

  ```bash
  python3 packaging/macos/ds-store.py --check
  ```

## Builds and signing

- **CI builds natively** on `macos-26` (arm64) and `macos-26-intel` (x86_64) rather than
  cross-compiling, so `cc`-based build scripts (like `aws-lc-rs`) run on their target host.
  `--universal` remains available for local builds.
- **`x86_64` `BOOL` quirk:** `objc-sys` maps Objective-C `BOOL` to `bool` on arm64 and `i8` on
  x86_64. `app/src/native/macos/traffic_lights.rs` returns `i8` to compile on both.
- **Ad-hoc signing only:** `codesign -s -` enables execution on arm64, without notarization (users
  must clear Gatekeeper quarantine manually). In CI, validate with
  `codesign --verify --deep --strict` — `spctl --assess` passes unconditionally when Gatekeeper is
  disabled on runners.
