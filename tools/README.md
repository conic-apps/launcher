# tools

Scripts that maintain what the build consumes: the icon sets, the embedded font, the `.po`
catalogues. None of them runs during `cargo build`, and every file they write is **committed** — a
clone builds and packages the launcher without any of this tooling. Nothing verifies that output
either, so a regenerated file is a change to review like any other.

Assembling the release artifacts is not this directory's job: each platform directory under
[`../packaging/`](../packaging/) holds its payload and the script that packages it.

## Icons

`generate-icons.py` writes `packaging/linux/icons/`, `generate-icns.py` writes
`packaging/macos/conic-launcher.icns` and `generate-ico.py` writes
`packaging/windows/conic-launcher.ico`. All three downsample `assets/logo.png` — the 4267px
master, which is installed nowhere — into the ladder each platform asks for; Pillow is what they
share, and `generate-icns.py` additionally needs `iconutil`, so it only runs on macOS.

The Windows `.ico` reaches the executable as well as the MSI: `app/app.rc` embeds it as the icon
group Explorer draws, so regenerating it is a change to the binary's icon too.

Two traps the generators keep out of a human's hands are written up in the platform READMEs: the
`.icns` must not come from `assets/images/app-icon.png`
([`macos/`](../packaging/macos/README.md)), and the `.ico`'s frames have to be BMPs rather than PNGs
([`windows/`](../packaging/windows/README.md)).

## The merged font

Slint has no CSS `unicode-range` fallback, so a digits-only face cannot be layered under the text
face at runtime — Comfortaa and Nunito's digits are welded into one variable font instead:

```bash
python3 tools/merge-digit-font.py            # writes assets/fonts/ComfortaaNunito.ttf
python3 tools/merge-digit-font.py --verify   # then render-compares every weight
```

Inputs are `fonts/Comfortaa-Latin.woff2` and `fonts/Nunito-Digits.woff2` beside this README; the
merge needs `fontTools` and `numpy`, and `--verify` (through `verify_merge.py`) adds Pillow.

## The credits list

```bash
python3 tools/generate-licenses.py            # writes assets/licenses.json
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

## i18n catalogues

```bash
find ui -name '*.slint' | xargs slint-tr-extractor -o messages.pot
python3 tools/update-i18n.py messages.pot
python3 tools/update-i18n.py          # the iced frontend's call sites alone
```

`update-i18n.py` takes the `(context, msgid)` pairs from two places and the translations from a table
inside itself, and rewrites the twelve catalogues. The pairs are the extractor's `.pot` and the
`t("Context", "Sentence")` calls under `app/src/iced/` — the same strings and the same contexts,
once ported — and a pair the table does not translate is reported and left out rather than written
as an identity. A pair the iced frontend asks for that no catalogue ends up with is reported too: at
runtime it reads as English in all twelve, with nothing logged, so it would otherwise be found only
by a reader of that language. The `.pot` is optional and the iced call sites are what the tree will
be run on once `ui/` is gone; the script is standard library only, and `slint-tr-extractor`,
released alongside `slint`, is needed for the `.pot` half alone. The crash dialog's labels sit next
to it in `crash-i18n.tsv`, one row per string and one column per language in the order the settings
picker lists them; `en_US` has no column because an ASCII msgid is its own English translation.

## Icon names in the Slint tree

`python3 tools/check-icon-names.py` (retired with `ui/`) exited 1 when an `AppIcon { name: … }` or an `icon: …` binding
names an SVG that is not under `assets/icons/`. That is the one way an icon goes missing with
nothing logged — `Icons` returns `""` and the `Path` draws nothing — so it is worth running after
moving or renaming an asset. Standard library only, and nothing runs it in CI.
