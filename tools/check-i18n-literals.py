#!/usr/bin/env python3
# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only
"""Find sentences the iced frontend spells out instead of asking for.

`tools/update-i18n.py` asks whether a catalogue sentence is *asked for anywhere*,
which cannot see a `const X: &str = "Data storage"` in one file while another file
asks for the same sentence: the check passes and the drawer prints English. This
script asks the narrower question — does *this* file draw a sentence it never asked
for — and so catches that case.

A string is reported when all of these hold:

* it is a `msgid` in the catalogue, so it is a sentence the interface shows;
* the file it sits in never passes it to `tr`/`tr_args`;
* it is not the context argument of a `tr` call (the namespace, not the text);
* it is not in ALLOWED, which lists the values that are keys rather than text: an
  account kind, a feed's key, a settings section's name.

Usage:

    python3 tools/check-i18n-literals.py [--list]

Exits 1 when a file spells a sentence out, so it can gate a change.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
I18N = ROOT / "i18n"
DOMAIN = "conic-ui"
# Every bundled language has the same msgids; one is enough to know a sentence.
LANGUAGE = "en_US"
ICED = ROOT / "app" / "src" / "iced"

# Values that are keys, not text a view draws. Each is named by what reads it.
ALLOWED = {
    # `Account::kind()` and the two overlays' match arms over it.
    "Microsoft",
    "Offline",
    "Yggdrasil",
    # `NewsKind::key()`, the session's own vocabulary.
    "news",
    "changelog",
    # `Theme.active` and the palette's names.
    "Mocha",
    "Macchiato",
    "Frappe",
    "Latte",
    # `ContentState.source`, the content manager's own vocabulary.
    "local",
    "modrinth",
    "curseforge",
}

CALL = re.compile(r'\btr?(?:_args)?\s*\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"')


def catalogue() -> set[str]:
    """The sentences the catalogues carry, contexts dropped."""
    path = I18N / LANGUAGE / "LC_MESSAGES" / f"{DOMAIN}.po"
    body = path.read_text(encoding="utf-8")
    pairs = re.findall(r'msgctxt "((?:[^"\\]|\\.)*)"\nmsgid "((?:[^"\\]|\\.)*)"', body)
    return {msgid for _context, msgid in pairs}


def without_comments(body: str) -> str:
    return "\n".join("" if line.lstrip().startswith("//") else line for line in body.split("\n"))


def spelled_out(path: Path, sentences: set[str]) -> list[str]:
    """The catalogue sentences `path` draws but never asks for."""
    body = without_comments(path.read_text(encoding="utf-8").split("#[cfg(test)]")[0])
    asked = set(CALL.findall(body))
    literals = {
        literal.replace('\\"', '"')
        for literal in re.findall(r'"((?:[^"\\]|\\.){8,})"', body)
    }
    drawn = literals & sentences
    # A `tr` call's first argument is the namespace, which is a literal too.
    contexts = {match.group(1) for match in CALL.finditer(body)}
    return sorted(drawn - contexts - {msgid for _context, msgid in asked} - ALLOWED)


def main() -> int:
    listing = "--list" in sys.argv
    sentences = catalogue()
    found = 0
    for path in sorted(ICED.rglob("*.rs")):
        missing = spelled_out(path, sentences)
        if not missing:
            continue
        found += len(missing)
        where = path.relative_to(ICED.parent.parent)
        print(f"{len(missing):3} {where}")
        if listing:
            for sentence in missing:
                print(f"      {sentence}")

    if found:
        print(f"sentences a file draws without asking: {found}")

    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
