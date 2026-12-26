# tools

Scripts that maintain what the build consumes: the icon sets, the embedded font and the credits
list, plus the release-time updater signer. None of them runs during `cargo build`, and every file
the scripts write is **committed** — a clone builds and packages the launcher without any of this
tooling. Nothing verifies that output either, so a regenerated file is a change to review like any
other.

Assembling the release artifacts is not this directory's job: each platform directory under
[`../packaging/`](../packaging/) holds its payload and the script that packages it.

## Updater signing

`update-sign/` is a Rust binary in the workspace, built on the release machine by the packaging
scripts:

```bash
cargo run --release --locked -p update-sign -- <bundle>...
cargo run --release --locked -p update-sign -- generate
```

The secret key comes from `CONIC_UPDATE_SIGNING_KEY` (base64 of the minisign secret key box,
optionally encrypted with `CONIC_UPDATE_SIGNING_KEY_PASSWORD`), so it never reaches a command line
or the repository. It writes `<bundle>.sig` next to each bundle and never ships with the launcher;
the app verifies with `minisign-verify`.

## Icons

`generate-icons.py` writes `packaging/linux/icons/`, `generate-icns.py` writes
`packaging/macos/conic-launcher.icns` and `generate-ico.py` writes
`packaging/windows/conic-launcher.ico`. All three downsample `app/src/assets/logo.png` — the 4267px
master, which is installed nowhere — into the ladder each platform asks for; Pillow is what they
share, and `generate-icns.py` additionally needs `iconutil`, so it only runs on macOS.

The Windows `.ico` reaches the executable as well as the MSI: `app/app.rc` embeds it as the icon
group Explorer draws, so regenerating it is a change to the binary's icon too.

Two traps the generators keep out of a human's hands are written up in the platform READMEs: the
`.icns` must not come from `app/src/assets/images/app-icon.png`
([`macos/`](../packaging/macos/README.md)), and the `.ico`'s frames have to be BMPs rather than PNGs
([`windows/`](../packaging/windows/README.md)).

## The merged font

The app embeds one merged face rather than layering a digits-only face under the text face at
runtime — Comfortaa and Nunito's digits are welded into one variable font instead:

```bash
python3 tools/merge-digit-font.py            # writes app/src/assets/fonts/ComfortaaNunito.ttf
python3 tools/merge-digit-font.py --verify   # then render-compares every weight
```

Inputs are `fonts/Comfortaa-Latin.woff2` and `fonts/Nunito-Digits.woff2` beside this README; the
merge needs `fontTools` and `numpy`, and `--verify` (through `verify_merge.py`) adds Pillow.

## The credits list

```bash
python3 tools/generate-licenses.py            # writes app/src/assets/licenses.json
python3 tools/generate-licenses.py --check    # what CI runs
```

Settings → About → "Open source projects" renders this file: the direct dependencies of every
workspace crate, resolved through `cargo metadata`, plus the two typefaces the UI embeds, which no
Cargo command can discover and which therefore live as a table in the script. Transitive crates are
left out on purpose — the dialog is a credits page, not a notices set.

The JSON is committed, like every other generated artifact here, so a build needs neither Python nor
a populated registry. `--check` regenerates it in memory and fails when `Cargo.toml` or `Cargo.lock`
moved without it, which is why the file may never be edited by hand. `cargo metadata` wants the
registry index, and clones the workspace's git dependencies; it resolves only, so it never builds.

## Icon names

An `AppIcon` (or any `name:`/`icon:` binding) names an SVG under `app/src/assets/icons/`; the build
script turns those SVGs into the icon table and `icons::glyph` returns `None` for a name the set does
not have, which is the one way an icon goes missing with nothing logged.
