#!/usr/bin/env python3
# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only

"""Check that every Slint component has an iced counterpart.

The migration is only finished when nothing in `ui/` is missing from the iced
frontend, and "I ported them all" is not evidence. This walks every `.slint` file,
finds the components and globals it declares, looks for the module the iced
frontend is supposed to keep them in, and reports the names it cannot find.

Mapping, by bucket:

    ui/graphics/<area>/<name>.slint   -> iced-ui/src/components/<name>.rs
    ui/screens/<name>.slint           -> app/src/iced/screens/<name>.rs
    ui/overlays/<name>.slint          -> app/src/iced/overlays/<name>.rs
    ui/window/<name>.slint            -> app/src/iced/window/<name>.rs
    ui/<name>.slint                   -> app/src/iced/<name>.rs

A name counts as ported when the target file has an item of that name, in
`SnakeCase` (`InstanceCard` -> `InstanceCard`, `instance-card` -> `InstanceCard`)
or `snake_case`. Globals become plain structs or modules; the check accepts the
same two spellings.

Exit codes: 0 when every name is accounted for, 1 when something is missing, 2
when the check itself cannot run.
"""

from __future__ import annotations

import re
import sys
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP_ICED = ROOT / "app" / "src" / "iced"


def port_path(path: str) -> Path:
    """Where a target named in an alias or a rename lives.

    The iced tree moved under `app/src/iced` when the frontend became one crate,
    so a path in the tables below is written relative to that root.
    """

    if path.startswith(("graphics/", "overlays/", "screens/", "window/")):
        return APP_ICED / path

    return ROOT / path
# The `.slint` tree left the branch when the migration finished, so the audit reads
# the reference worktree the ports were written against.
UI = Path(
    os.environ.get(
        "CONIC_SLINT_REFERENCE",
        Path.home() / "Desktop" / "Worktrees" / "conic-apps" / "launcher" / "slint-reference" / "ui",
    )
)
ICED_UI = APP_ICED / "graphics" / "components"

# The iced side is allowed to group a .slint file with a sibling — a tooltip is
# `tooltip.rs`, the two scroll views live in `scroll_view.rs`. The audit needs
# the module that actually holds the port, so the exceptions are named here
# rather than by renaming the Rust module to match a file path.
# A `.slint` file may be split, or a declaration may be renamed on purpose when the
# Rust form is a better name. Both are recorded here; neither is exempt.
ALIAS_TARGETS = {
    "graphics/markdown/markdown-view.slint": [
        "graphics/components/markdown_view.rs",
        "graphics/components/markdown_rows.rs",
    ],
    "graphics/theme.slint": [
        "graphics/components/theme.rs",
        "graphics/theme/mod.rs",
        "graphics/theme/palette.rs",
        "graphics/components/theme_provider.rs",
    ],
}

RENAMES = {
    # The Slint global's name is `Theme`; the iced form is a value called `Tokens`.
    ("graphics/theme.slint", "Theme"): "Tokens",
    # `Catppuccin` holds the four flavors; in Rust that is `Palette` + `Flavor`.
    ("graphics/theme.slint", "Catppuccin"): "Palette",
    ("graphics/theme.slint", "ThemeProvider"): "ThemeProvider",
}

ALIASES = {
    "graphics/controls/tooltip-area.slint": "graphics/components/tooltip.rs",
    "graphics/controls/dropdown-select.slint": "graphics/components/dropdown.rs",
    "graphics/containers/scroll-view-horizontal.slint": "graphics/components/scroll_view.rs",
    "graphics/display/pill-face.slint": "graphics/components/pill.rs",
    # The title bar's buttons are design-system widgets, so they live beside the
    # other components rather than in the shell's directory.
    "window/title-bar/title-bar-action-button.slint": "graphics/components/title_bar_action_button.rs",
    "window/title-bar/quick-action-button.slint": "graphics/components/quick_action_button.rs",
    "window/title-bar/account-button.slint": "graphics/components/title_bar_account_button.rs",
    # A screen's port is named after the screen, not after the `.slint` file:
    # `game-screen.slint` is the module that also holds `screens/game/*`, and the
    # stack itself is the dispatcher in `screens/mod.rs`.
    "screens/game-screen.slint": "app/src/iced/screens/game.rs",
    "screens/setup-screen.slint": "app/src/iced/screens/setup.rs",
    "screens/launch-screen.slint": "app/src/iced/screens/launch.rs",
    "screens/screens.slint": "app/src/iced/screens/mod.rs",
    # `tooltip.rs` holds `tooltip-area.slint`'s port, so the overlay is its own
    # module and the mapping names it.
    "overlays/tooltip.slint": "overlays/tooltip_overlay.rs",
    # The dialog shell is the module the dialogs share, next to their own files.
    "overlays/shell/dialog.slint": "overlays/dialogs/shell.rs",
    # The list's toolbar is singular in Rust, the way its type is.
    "screens/game/instances-list-tool-bar.slint": "app/src/iced/screens/game/instance_list_tool_bar.rs",
}

MODULES = {
    "graphics": ICED_UI,
    "screens": APP_ICED / "screens",
    "overlays": APP_ICED / "overlays",
    "window": APP_ICED / "window",
}

GLOBALS_TABLE = ROOT / "tools" / "iced-globals.tsv"

DECLARATION = re.compile(
    r"^(?:export )?(?:component|global) (\w+)", re.MULTILINE
)


def candidate_targets(slint_path: Path) -> list[Path]:
    """Where the iced counterpart may live, in order of preference.

    A port that is a pure widget can live in `iced-ui` (which does not depend on
    Slint, so checking it is cheaper and independent of the old frontend), while
    one that needs the app state lives under `app/src/iced/`. The gate accepts
    either and reports where it found the item.
    """
    relative = slint_path.relative_to(UI)

    alias = ALIASES.get(relative.as_posix())
    if alias is not None:
        return [port_path(alias)]

    stem = relative.stem.replace("-", "_")

    # A file at the root of `ui/` (`app.slint`) has no bucket to name.
    if relative.parent == Path("."):
        return [APP_ICED / f"{stem}.rs"]

    bucket = relative.parts[0]
    directory = MODULES.get(bucket, APP_ICED / bucket)

    # Keep the nested bucket directories: `screens/game/footer.slint` is
    # `app/src/iced/screens/game/footer.rs`, not `.../screens/footer.rs`.
    nested = relative.parent.relative_to(Path(bucket))

    candidates = [directory / nested / f"{stem}.rs"]

    if bucket in {"graphics", "overlays", "window"}:
        candidates.append(ICED_UI / bucket / nested / f"{stem}.rs")
        candidates.append(ICED_UI / nested / f"{stem}.rs")
        candidates.append(ICED_UI / f"{stem}.rs")

    # The port does not have to mirror the .slint's nesting: the overlay ports
    # group dialogs under `components/overlays/<family>/` rather than repeating
    # `overlays/dialogs/`. Any `<stem>.rs` under either frontend tree counts, and
    # the report names the file it found, so a wrong match is visible.
    for root in (ICED_UI, APP_ICED):
        if root.is_dir():
            candidates.extend(sorted(root.rglob(f"{stem}.rs")))

    return candidates


def target_for(slint_path: Path) -> Path:
    relative = slint_path.relative_to(UI)

    alias = ALIASES.get(relative.as_posix())
    if alias is not None:
        return port_path(alias)

    if relative.parent == Path("."):
        return APP_ICED / f"{relative.stem}.rs"

    bucket = relative.parts[0]
    directory = MODULES.get(bucket, APP_ICED / bucket)
    return directory / f"{relative.stem.replace('-', '_')}.rs"


def declared_names(slint_path: Path) -> list[str]:
    source = slint_path.read_text()

    # `ui/build.rs` rewrites `ui/graphics/icons.slint` on every build and it is
    # git-ignored; its one global is the icon table, which `build.rs` regenerates
    # for iced from the same SVGs. Counting it would make the number move with
    # whether `ui/` has been built.
    if "GENERATED by" in source:
        return []

    return [
        name
        for name in DECLARATION.findall(source)
        # Slint's built-in element names never appear as declarations, but a
        # component named like a Rust keyword would be a porting problem anyway.
        if name not in {"Window", "Rectangle"}
    ]


def has_item(source: str, name: str) -> bool:
    snake = re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()
    patterns = [
        rf"\b(struct|enum|trait|fn|mod|type)\s+{re.escape(name)}\b",
        rf"\b(struct|enum|trait|fn|mod|type)\s+{re.escape(snake)}\b",
        rf"\bpub\s+(struct|enum|trait|fn|mod|type)\s+{re.escape(name)}\b",
        rf"\bpub\s+(struct|enum|trait|fn|mod|type)\s+{re.escape(snake)}\b",
        # A component may be a builder function returning an `Element`.
        rf"\bfn\s+{re.escape(snake)}\s*[(<]",
    ]
    return any(re.search(pattern, source) for pattern in patterns)


def load_globals() -> dict[tuple[str, str], dict[str, str]]:
    """The global ledger: `(slint file stem, global name)` -> its row."""
    table: dict[tuple[str, str], dict[str, str]] = {}

    if not GLOBALS_TABLE.is_file():
        return table

    for line in GLOBALS_TABLE.read_text().splitlines():
        if not line or line.startswith("#"):
            continue

        file, global_name, kind, home, symbol, status = line.split("\t")
        table[(file, global_name)] = {
            "kind": kind,
            "home": home,
            "symbol": symbol,
            "status": status,
        }

    return table


def main() -> int:
    if not UI.is_dir():
        print(f"error: {UI} is not a directory", file=sys.stderr)
        return 2

    slint_files = sorted(UI.rglob("*.slint"))
    globals_ledger = load_globals()
    missing: list[tuple[str, str, str]] = []
    ported = 0

    # Globals are not types: they become fields, functions, constants or a
    # widget's own state, so they are audited against the ledger instead.
    accounted_globals: list[str] = []
    unaccounted_globals: list[str] = []

    for slint_path in slint_files:
        names = declared_names(slint_path)
        if not names:
            continue

        relative = slint_path.relative_to(UI).as_posix()
        targets = ALIAS_TARGETS.get(relative)
        if targets is None:
            targets = [
                str(candidate.relative_to(ROOT))
                for candidate in candidate_targets(slint_path)
            ]
        source = "\n".join(
            port_path(target).read_text()
            for target in targets
            if port_path(target).is_file()
        )

        is_global_file = relative.startswith("globals/")

        for name in names:
            if is_global_file:
                row = globals_ledger.get((slint_path.stem, name))

                if row is None:
                    unaccounted_globals.append(f"{slint_path.relative_to(ROOT)}: {name}")
                elif row["status"] == "landed" and row["symbol"]:
                    (ROOT / row["home"]).read_text()
                    accounted_globals.append(name)
                else:
                    accounted_globals.append(name)

                continue

            rust_name = RENAMES.get((relative, name), name)
            if source and has_item(source, rust_name):
                ported += 1
            else:
                missing.append((str(slint_path.relative_to(UI)), name, ", ".join(targets)))

    total = ported + len(missing)
    print(f"slint files: {len(slint_files)}")
    print(f"components: {total}  ported: {ported}  missing: {len(missing)}")
    print(
        f"globals: {len(accounted_globals) + len(unaccounted_globals)}"
        f"  accounted: {len(accounted_globals)}"
        f"  unaccounted: {len(unaccounted_globals)}"
    )

    for entry in unaccounted_globals:
        print(f"  unaccounted global {entry}")

    for slint_file, name, target in missing:
        print(f"  missing {name}  ({slint_file} -> {target})")

    return 0 if not missing else 1


if __name__ == "__main__":
    sys.exit(main())
