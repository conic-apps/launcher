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
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
UI = ROOT / "ui"
ICED_UI = ROOT / "iced-ui" / "src" / "components"
APP_ICED = ROOT / "app" / "src" / "iced"

MODULES = {
    "graphics": ICED_UI,
    "screens": APP_ICED / "screens",
    "overlays": APP_ICED / "overlays",
    "window": APP_ICED / "window",
}

DECLARATION = re.compile(
    r"^(?:export )?(?:component|global) (\w+)", re.MULTILINE
)


def target_for(slint_path: Path) -> Path:
    relative = slint_path.relative_to(UI)
    if relative.parent == Path("."):
        return APP_ICED / f"{relative.stem}.rs"

    bucket = relative.parts[0]
    directory = MODULES.get(bucket, APP_ICED / bucket)
    return directory / f"{relative.stem.replace('-', '_')}.rs"


def declared_names(slint_path: Path) -> list[str]:
    return [
        name
        for name in DECLARATION.findall(slint_path.read_text())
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


def main() -> int:
    if not UI.is_dir():
        print(f"error: {UI} is not a directory", file=sys.stderr)
        return 2

    slint_files = sorted(UI.rglob("*.slint"))
    missing: list[tuple[str, str, str]] = []
    ported = 0

    for slint_path in slint_files:
        names = declared_names(slint_path)
        if not names:
            continue

        target = target_for(slint_path)
        source = target.read_text() if target.is_file() else ""

        for name in names:
            if source and has_item(source, name):
                ported += 1
            else:
                missing.append(
                    (str(slint_path.relative_to(ROOT)), name, str(target.relative_to(ROOT)))
                )

    total = ported + len(missing)
    print(f"slint files: {len(slint_files)}")
    print(f"declarations: {total}  ported: {ported}  missing: {len(missing)}")

    for slint_file, name, target in missing:
        print(f"  missing {name}  ({slint_file} -> {target})")

    return 0 if not missing else 1


if __name__ == "__main__":
    sys.exit(main())
