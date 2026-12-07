# Arch Linux package

`PKGBUILD` builds Conic Launcher from **this checkout**, on `x86_64` or `aarch64` (Arch Linux ARM).
There is no source download and no checksum: the recipe reads the version from `app/Cargo.toml` and
compiles the tree it sits in. A Cargo version of `0.1.0-alpha.11` becomes the Arch package version
`0.1.0alpha.11`, because `pkgver` may not contain a hyphen.

## Build and install

Install the standard Arch build tools:

```bash
sudo pacman -Syu --needed base-devel
```

From the repository root, run as a regular user:

```bash
cd packaging/arch
makepkg -si
```

That installs the declared dependencies, fetches the Cargo crates, compiles, and installs the
resulting `.pkg.tar.zst`. Compilation requires Rust 1.95 or newer; Arch's `rust` package is far
ahead of that.

The executable lands in `packaging/arch/` rather than `target/package/`, because `makepkg` keeps its
own output beside its `PKGBUILD`.

The build **refuses to run on an uncommitted working tree**. The version is derived, so a
half-finished tree would produce a package claiming to be a release while containing something else,
and nothing downstream would notice.

There is no Node.js or pnpm step: the app is a Slint/Rust binary, and
`cargo build --release --locked` is the whole build. The `.deb`, `.rpm` and `.AppImage` that
`packaging/linux/package.sh` produces are not used here — Arch takes a native package.

Launch **Conic Launcher** from the application menu or run `conic-launcher`. The package also
installs the icons and the `conic-launcher://` URL handler.

Java is optional at installation time: the launcher can download a suitable runtime for Minecraft,
or use an installed `java-runtime` provider.

For authenticated access to the official CurseForge API, supply your own key when building:

```bash
CURSEFORGE_API_KEY='your-key' makepkg -si
```

The key is embedded in the compiled executable. Without it, the official CurseForge API is
unauthenticated.

Update this installation through rebuilt packages. The package installs `update-policy` as
`package-manager`, which is what tells the launcher to grey out its own updater instead of
overwriting files pacman owns — so an update is always `makepkg -si` against the newer checkout.

## The payload

The desktop entry and the icon set live in `packaging/linux/` at the repository root, shared with
the deb, the rpm and the AppImage — one product, one set of files. `package()` installs from there;
the icon ladder is regenerated with `python3 tools/generate-icons.py` and committed, so no Python or
Pillow is needed to build this package.

The full upstream license, including its additional terms, is installed in
`/usr/share/licenses/conic-launcher/LICENSE`. That file is not incidental: the GPLv3 §7 additional
terms are the text itself.

## Why there is no `.SRCINFO`

`.SRCINFO` exists for exactly one reader, the AUR, and this recipe cannot go there: an AUR package
is a lone `PKGBUILD` with no tree around it, while this one builds `packaging/arch/../..`. Publishing
would mean a second recipe that downloads a release archive — and at that point `.SRCINFO` comes
back, generated with `makepkg --printsrcinfo` rather than written by hand, because a hand-written one
is the copy that goes stale.

## What a release changes here

Nothing. `pkgver` follows `app/Cargo.toml`, the dependency list only moves when dependencies move,
and the payload is `packaging/linux/`'s. `pkgrel` stays `1`; bump it only for a packaging-only fix
that has to ship without an upstream release.

## Building it where `makepkg` does not exist

`makepkg` is part of pacman, so CI builds this in an `archlinux` container rather than on its Ubuntu
runner — see the `build-arch` job in `.github/workflows/build.yml`. The container is started with
`pacman-key --init`, a non-root `builder` user (`makepkg` refuses root), and `--syncdeps`, which also
proves the `depends` list resolves against the real repositories.
