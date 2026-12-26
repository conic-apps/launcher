# Linux packaging payload

Shared non-binary payload installed by all four Linux package formats: desktop entry, hicolor icons,
and `update-policy` (which marks package-manager installs so the in-app updater disables itself).

| Consumer | Reads |
| -------- | ----- |
| `cargo deb` (`app/Cargo.toml` `[package.metadata.deb]`) | Files in this directory, relative to `app/` |
| `cargo rpm` (`app/Cargo.toml` `[package.metadata.rpm]`) | Staged copy under `app/.rpm/usr/` (populated by `package.sh`) |
| AppImage (`package.sh`) | Same files laid out under `AppDir/` |
| `packaging/arch/PKGBUILD` | `package()`, relative to repo root |

`app/.rpm/conic-launcher.spec` is committed; its `%files` section defines which staged paths the RPM
owns.

## `icons/`

Committed freedesktop hicolor ladder (`16x16` … `512x512` plus `scalable.svg`) installed to
`usr/share/icons/hicolor/<size>/apps/conic-launcher.<ext>`.

- Regenerate with `python3 tools/generate-icons.py` (uses `app/src/assets/logo.png` and
  `app/src/assets/logo-flat.svg`).
- Every size must be installed as **`conic-launcher.<ext>`** to match `Icon=conic-launcher` in the
  desktop file and the glob in `app/.rpm/conic-launcher.spec`.

## `app.conicmc.launcher.desktop`

Installed to `/usr/share/applications/app.conicmc.launcher.desktop`. Load-bearing keys:
- `Icon=conic-launcher` — matches the installed icon basename.
- `Exec=conic-launcher %U` — `%U` registers the `conic-launcher://` URL handler (`MimeType`).
- `StartupWMClass=app.conicmc.launcher` — matches iced's `application_id` (`APP_ID` in
  `app/src/main.rs`) and the Wayland app id basename.

### Localized `Comment`

`Comment` is localized for all 12 languages using the taglines from `docs/readme/README.<locale>.md`:
- The bare `Comment=` key is the English default (no `Comment[en_US]` needed).
- Freedesktop lookup tries `lang_COUNTRY` → `lang` → default. Use bare language codes unless text
  genuinely differs by region (`pt_BR`, `zh_CN`, `zh_TW`).
- Nothing fails the build when a new language is added without a `Comment` entry — keep it in sync
  with `app/src/localization/` during review.

Validate edits with `desktop-file-validate` (also run by `PKGBUILD`'s `check()` and CI).

## deb / rpm gotchas

- In `[package.metadata.deb]` `assets`, `target/release/` is a literal marker telling `cargo-deb`
  to package the freshly built binary (not a real path).
- In `app/Cargo.toml`, `license` must be a plain string (not `license.workspace = true`), or
  `cargo-rpm` fails with `invalid type: map, expected a string for key 'package'`.
- `dlopen`ed runtime libraries (Vulkan loader, xkbcommon, X11, Wayland) do not appear in ELF
  `NEEDED` entries, so `$auto` / `find-requires` miss them; they must be listed manually.
