#!/usr/bin/env python3
# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only

"""Write `ui/assets/licenses.json`: the third-party credits list the About
dialog shows, and that `ui/src/assets.rs` embeds into the binary.

Two kinds of entry, kept apart because they are not the same claim:

  * `crates` -- the *direct* dependencies of every workspace member, resolved
                 through `cargo metadata`. Transitive crates are deliberately
                 left out: the dialog is a credits list, not a legal notice
                 set, and a few hundred rows of crates nobody names would
                 drown the ones that matter. Notices are a packaging concern.
  * `fonts`  -- the typefaces the UI embeds. They come from outside Cargo, so
                 they are a table here; nothing can discover them.

Only a normal dependency counts (`kind == null`): a dev-dependency is not
shipped, and a build-dependency runs on the developer's machine rather than in
the binary. Sibling workspace crates are skipped too -- this is the credits
list for *other* projects, and the launcher's own code is the GPL-3.0-only
`LICENSE` beside it.

Run:  python3 tools/generate-licenses.py           # rewrite the file
      python3 tools/generate-licenses.py --check   # CI: fail if it is stale

`--check` is what keeps the list honest when `Cargo.toml` or `Cargo.lock`
moves. The output is sorted and carries no timestamps, so an unchanged
dependency set regenerates byte-identically.
"""

from __future__ import annotations

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "ui/assets/licenses.json"

# Upstream projects of `ui/assets/fonts/ComfortaaNunito.ttf`, which
# `tools/merge-digit-font.py` builds from `tools/fonts/*.woff2`. No version is
# listed: the merged face is the launcher's own build product, and the two
# variable sources do not carry versions a user could act on.
FONTS = [
    {
        "name": "Comfortaa",
        "version": "",
        "license": "OFL-1.1",
        "url": "https://github.com/googlefonts/comfortaa",
    },
    {
        "name": "Nunito",
        "version": "",
        "license": "OFL-1.1",
        "url": "https://github.com/googlefonts/nunito",
    },
]


def metadata() -> dict:
    """The full `cargo metadata` document, resolution included."""
    # `--offline` first: a warm registry is the normal case and the check
    # should not reach the network when it does not have to.
    last: subprocess.CompletedProcess | None = None
    for extra in (["--offline"], []):
        last = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", *extra],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if last.returncode == 0:
            return json.loads(last.stdout)
    sys.exit(f"cargo metadata failed:\n{last.stderr if last else ''}")


def url_of(package: dict) -> str:
    """Where a user should land when the row is clicked."""
    for key in ("repository", "homepage"):
        if package.get(key):
            return package[key]
    return f"https://crates.io/crates/{package['name']}"


def license_of(package: dict) -> str:
    """The SPDX expression as declared, or `""` when the crate has none.

    `license_file` is not an expression -- the text is inside the crate, not in
    its manifest -- so a crate that only ships a file is reported as undeclared
    rather than guessed at. The dialog renders the empty string as "License not
    declared".
    """
    return package.get("license") or ""


def entry(package: dict) -> dict:
    return {
        "name": package["name"],
        "version": package["version"],
        "license": license_of(package),
        "url": url_of(package),
    }


def direct_crates(document: dict) -> list[dict]:
    packages = {package["id"]: package for package in document["packages"]}
    members = {
        package["id"] for package in document["packages"] if package["source"] is None
    }

    # Keyed on name and version because one crate can be pulled in twice: a
    # workspace that resolves 0.8 and 0.9 of the same crate is two rows, and
    # the dialog says which is which.
    found: dict[tuple[str, str], dict] = {}
    for node in document["resolve"]["nodes"]:
        if node["id"] not in members:
            continue
        for dependency in node["deps"]:
            kinds = dependency["dep_kinds"]
            if not any(kind.get("kind") is None for kind in kinds):
                continue
            package = packages[dependency["pkg"]]
            if package["source"] is None:
                continue
            found[(package["name"], package["version"])] = package

    ordered = sorted(found.items(), key=lambda item: item[0][0].casefold())
    return [entry(package) for _, package in ordered]


def main() -> int:
    document = {"crates": direct_crates(metadata()), "fonts": FONTS}
    text = json.dumps(document, indent=2, ensure_ascii=False) + "\n"

    if "--check" in sys.argv[1:]:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != text:
            print(
                f"{OUTPUT.relative_to(ROOT)} is out of date with Cargo.lock; "
                "run python3 tools/generate-licenses.py",
                file=sys.stderr,
            )
            return 1
        print(f"{OUTPUT.relative_to(ROOT)} is up to date")
        return 0

    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(text, encoding="utf-8")
    print(
        f"wrote {OUTPUT.relative_to(ROOT)}: "
        f"{len(document['crates'])} crates, {len(document['fonts'])} fonts"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
