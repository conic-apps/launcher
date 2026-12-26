# Arch Linux package

`PKGBUILD` builds Conic Launcher directly from **this checkout** on `x86_64` or `aarch64` (no
remote source download or checksum). `pkgver` is derived from `app/Cargo.toml` with hyphens removed
(e.g. `0.1.0-alpha.12` → `0.1.0alpha.12`).

## Build and install

```bash
sudo pacman -Syu --needed base-devel
cd packaging/arch
makepkg -si
```

- Requires Rust 1.95+ and a **clean working tree** (`makepkg` refuses uncommitted changes so the
  derived version stays honest).
- Runs `cargo build --release --locked` directly (no Node/pnpm, no deb/rpm/AppImage).
- Outputs `.pkg.tar.zst` in `packaging/arch/` (not `target/package/`).
- Installs the desktop entry, icons, `conic-launcher://` URL handler, and full license
  (`/usr/share/licenses/conic-launcher/LICENSE`, including GPLv3 §7 terms).
- Java is optional at install time; the launcher can download a runtime or use a `java-runtime`
  package.

To embed a CurseForge API key at build time:

```bash
CURSEFORGE_API_KEY='your-key' makepkg -si
```

## Updates

The package installs `packaging/linux/update-policy` (`package-manager`), disabling the in-app
updater so pacman keeps ownership of installed files. Update by pulling newer commits and running
`makepkg -si` again.

## Shared payload and `.SRCINFO`

- Icons and desktop entry come from [../linux/](../linux/README.md) (committed, no Python/Pillow
  needed during `makepkg`).
- **No `.SRCINFO`:** `.SRCINFO` is only for AUR packages, and this `PKGBUILD` builds `../..` instead
  of a standalone release tarball. An AUR recipe would be separate and generate `.SRCINFO` with
  `makepkg --printsrcinfo`.
- **Releases:** `pkgver` tracks `app/Cargo.toml` automatically. Keep `pkgrel=1` unless shipping a
  packaging-only fix.

## CI

Built in an `archlinux` container (`.github/workflows/build.yml`, `build-arch` job) with
`pacman-key --init`, a non-root `builder` user, and `--syncdeps` to verify dependency resolution.
