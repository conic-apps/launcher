#!/usr/bin/env python3
# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only

"""Compare the numbers a `.slint` file states with the numbers its iced port states.

A counterpart existing is not proof of a faithful port: the padding can be gone.
The design is a set of literals — 44px of title bar, 28px controls, 8px gaps, a
0.2 alpha, a `#1e1e2e` — and the port has to state the same ones.

Usage:

    tools/check-design-parity.py --reference <slint tree>/ui [--file <substring>]
                                [--json OUT] [--top N]

For every `.slint` file it pairs with an iced module in the current tree, it
extracts each style literal and looks for that number in the iced file. A literal
that appears nowhere is reported: either the port hardcodes a different value, or
it never had one to begin with.

Exit codes: 0 when nothing is missing, 1 when something is, 2 when the check cannot
run.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRONTEND = ROOT / "app" / "src"
GRAPHICS = FRONTEND / "graphics"

# Properties worth comparing. Anything else a `.slint` file says is either a
# callback, an import or a binding about data the port keeps elsewhere.
STYLE_PROPERTIES = (
    "height",
    "width",
    "min-height",
    "min-width",
    "max-height",
    "max-width",
    "preferred-height",
    "preferred-width",
    "x",
    "y",
    "spacing",
    "padding",
    "padding-left",
    "padding-right",
    "padding-top",
    "padding-bottom",
    "border-radius",
    "border-width",
    "font-size",
    "font-weight",
    "opacity",
    "letter-spacing",
    "background",
    "border-color",
    "color",
    "drop-shadow-blur",
    "drop-shadow-offset-y",
    "cache-rendering-hint",
)

PROPERTY = re.compile(r"^\s*([a-z][a-z0-9-]*)\s*:\s*([^;]+);")

LENGTH = re.compile(r"(-?\d+(?:\.\d+)?)\s*px")
HEX_COLOR = re.compile(r"#([0-9a-fA-F]{6}|[0-9a-fA-F]{8}|[0-9a-fA-F]{3})")
# `transparentize(0.2)`, `fade-out(0.5)` and friends carry a factor the port keeps.
FACTOR = re.compile(r"(?:transparentize|opacity|fade)\w*\(([0-9.]+)\)")


# Words a port drops from a file name: `game-screen.slint` is `game/mod.rs`,
# and `settings-root` is `settings/mod.rs`, because the directory already says
# the rest.
FILLER = {"screen", "root", "overlay", "panel", "body", "list", "view", "shell", "tab"}

# Where a bucket's ports live. A port keeps the directory structure of the `.slint`
# tree closely enough that the bucket narrows the search, and the file name settles
# it; feature controllers live under screens/, overlays/ and services/, which hold
# projections, not design.
BUCKETS = {
    "screens": (FRONTEND / "screens",),
    "window": (FRONTEND / "window",),
    "overlays": (FRONTEND / "overlays", GRAPHICS / "components" / "overlays"),
    "globals": (GRAPHICS / "components", GRAPHICS / "theme", FRONTEND / "overlays"),
    "graphics": (GRAPHICS / "components", GRAPHICS / "theme", GRAPHICS / "widgets", GRAPHICS),
}

# Words a file name carries that its directory already says.
FILLER = {"screen", "root", "overlay", "panel", "body", "list", "view", "shell"}


def tokens(name: str) -> set[str]:
    return {word for word in re.split(r"[-_]", name) if word}


def module_stem(path: Path) -> str:
    return path.parent.name if path.name == "mod.rs" else path.stem


def iced_path(slint_file: Path, slint_root: Path, with_parents: bool = True) -> list[Path]:
    """Where the iced port of `slint_file` lives, or nowhere.

    The tree's shape is the strongest signal: `overlays/content/components/card`
    is the port of `overlays/content/components/card.slint` and not of the
    instance card, whatever the two names share. An exact stem wins inside the
    bucket, then the stem without the words a directory already states, then the
    file whose whole path — directories included — shares the most words.
    """
    rel = slint_file.relative_to(slint_root)
    parts = rel.parts
    wanted = tokens(rel.stem)
    stripped = wanted - FILLER
    directories = set()

    for part in parts[:-1]:
        directories |= tokens(part)

    buckets = BUCKETS.get(parts[0], (FRONTEND,))
    candidates = [file for base in buckets if base.is_dir() for file in base.rglob("*.rs")]

    if not candidates:
        return []

    def score(candidate: Path) -> tuple[int, int, int]:
        have = tokens(module_stem(candidate))
        exact = 3 if have == wanted else 0
        exact += 2 if have == stripped and stripped else 0
        shared = len(have & wanted)
        # Which directory the port sits in, so `card.rs` under `content/components`
        # beats `instance_card.rs` at the top.
        locality = len(tokens(candidate.parent.name) & directories)
        return (exact, shared, locality)

    best = max(candidates, key=score)

    if score(best)[:2] > (0, 0):
        return [best]

    # A component the tree keeps somewhere else: `quick-action-button.slint` is
    # `iced-ui/src/components/title_bar/quick_action_button.rs`, not a title-bar
    # widget of its own.
    everything = [
        file
        for base in (FRONTEND,)
        if base.is_dir()
        for file in base.rglob("*.rs")
    ]

    for name in {"_".join(wanted), rel.stem.replace("-", "_")}:
        exact = [file for file in everything if module_stem(file) == name]
        if exact:
            return exact[:1]

    # No file of its own: a small component is often drawn inside the one that
    # places it — `quick-action-button.slint` lives in `title_bar.rs`.
    for depth in range(len(parts) - 1, 0, -1) if with_parents else ():
        parent = slint_root.joinpath(*parts[:depth])
        for slint_parent in sorted(parent.glob("*.slint")):
            if slint_parent == slint_file:
                continue
            places = iced_path(slint_parent, slint_root, with_parents=False)
            if places:
                return places

    return []


def literals(text: str) -> list[tuple[str, str]]:
    """The style literals a `.slint` file states, as `(property, literal)`."""
    found: list[tuple[str, str]] = []
    for line in text.splitlines():
        # A trailing comment is not part of the value.
        line = line.split("//")[0]
        match = PROPERTY.match(line)
        if not match:
            continue
        prop, value = match.group(1), match.group(2).strip()
        if prop not in STYLE_PROPERTIES:
            continue
        for px in LENGTH.findall(value):
            found.append((prop, px))
        for hex_color in HEX_COLOR.findall(value):
            found.append((prop, hex_color.lower()))
        for factor in FACTOR.findall(value):
            found.append((prop, factor))
    return found


def rust_corpus(paths: list[Path]) -> str:
    text = "\n".join(p.read_text(errors="ignore") for p in paths if p.exists())
    # The palette, so a colour stated as a token name still counts.
    for extra in (GRAPHICS / "theme").rglob("*.rs"):
        text += "\n" + extra.read_text(errors="ignore")
    return text


# Values a port reaches by arithmetic instead of restating, because the rest of the
# geometry already fixes them. Each entry says which file and property, and why the
# port's own expression is the same number.
EQUIVALENT = {
    # A pill radius clamps to half the shorter side, so `MARKER_WIDTH / 2` on a
    # 3x16 bar draws the same cap as `9999px`.
    ("overlays/settings.slint", "border-radius", "9999"): "MARKER_WIDTH / 2.0",
    # The tiles overhang the 42px bar by 14px: `TILE_HEIGHT - BAR_HEIGHT`.
    ("screens/game/footer.slint", "y", "-14"): "TILE_HEIGHT - BAR_HEIGHT",
}

# Hex colours a port states by name, because iced ships them as constants.
NAMED = {"ffffff": ("white", "WHITE"), "000000": ("black", "BLACK")}


def appears(literal: str, prop: str, corpus: str) -> bool:
    is_color = prop in {"background", "color", "border-color"}

    # `transparentize(0.35)` and an alpha of `0.65` are the same colour, so a
    # factor counts when either spelling is there and neither is drift.
    if is_color:
        try:
            factor = float(literal)
        except ValueError:
            factor = None

        if factor is not None and 0.0 < factor < 1.0:
            keep = 1.0 - factor
            for spelling in (f"{keep}", f"{keep:g}", f"{keep:.2f}".rstrip("0").rstrip(".")):
                if re.search(rf"(?<![\d.]){re.escape(spelling)}(?![\d])", corpus):
                    return True

    if is_color:
        if literal.lower() in corpus.lower():
            return True

        for name in NAMED.get(literal.lower(), ()):
            if re.search(rf"\b{name}\b", corpus):
                return True

        return False

    # A length: `44px` reaches Rust as `44.0`, `44`, or a constant that holds it.
    bare = literal.rstrip("0").rstrip(".") if "." in literal else literal
    for spelling in {literal, f"{literal}.0", f"{bare}.0", bare}:
        if re.search(rf"(?<![\d.]){re.escape(spelling)}(?![\d])", corpus):
            return True
    return False


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--reference", required=True, type=Path)
    parser.add_argument("--file", default="")
    parser.add_argument("--json", type=Path)
    parser.add_argument("--top", type=int, default=0)
    args = parser.parse_args()

    root = args.reference
    if not root.is_dir():
        print(f"check-design-parity: no such tree: {root}", file=sys.stderr)
        return 2

    # Every literal the iced tree states anywhere, so a report tells the difference
    # between "the port of this file lost the number" and "the port keeps it in a
    # shared widget or the palette".
    everywhere = rust_corpus([f for base in (FRONTEND,) if base.is_dir() for f in base.rglob("*.rs")])

    report: dict[str, list[dict[str, str]]] = {}
    total = 0
    missing = 0

    for slint_file in sorted(root.rglob("*.slint")):
        if args.file and args.file not in str(slint_file):
            continue

        stated = literals(slint_file.read_text(errors="ignore"))
        if not stated:
            continue

        ports = iced_path(slint_file, root)
        total += len(stated)

        if not ports:
            report[str(slint_file.relative_to(root))] = [
                {
                    "property": prop,
                    "literal": literal,
                    "why": (
                        "equivalent"
                        if (str(slint_file.relative_to(root)), prop, literal) in EQUIVALENT
                        else "missing"
                    ),
                    "port": "",
                }
                for prop, literal in stated
            ]
            missing += sum(1 for _prop, _literal in stated if (
                str(slint_file.relative_to(root)), _prop, _literal) not in EQUIVALENT)
            continue

        corpus = rust_corpus(ports)
        absent = []

        for prop, literal in stated:
            if appears(literal, prop, corpus):
                continue

            # A literal the port reaches by arithmetic is recorded, not lost: the
            # entry names the expression that produces the same number.
            if (str(slint_file.relative_to(root)), prop, literal) in EQUIVALENT:
                continue

            absent.append({
                "property": prop,
                "literal": literal,
                "why": "missing" if not appears(literal, prop, everywhere) else "elsewhere",
                "port": str(ports[0].relative_to(ROOT)),
            })

        if absent:
            report[str(slint_file.relative_to(root))] = absent
            missing += sum(1 for entry in absent if entry["why"] == "missing")

    for name, miss in sorted(report.items(), key=lambda item: -len(item[1])):
        absent = [entry for entry in miss if entry["why"] == "missing"]
        print(f"{len(absent):3d} missing  {len(miss) - len(absent):3d} moved  {name}")

    moved = sum(
        1 for miss in report.values() for entry in miss if entry["why"] != "missing"
    )
    print(
        f"\n{total} style literals: {total - missing - moved} in place, "
        f"{moved} in a shared component, {missing} missing"
    )

    if args.json:
        args.json.write_text(json.dumps(report, indent=2))

    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
