# Packaging

Each subdirectory holds one platform's payload and packaging script:

- [linux/](./linux/README.md) — desktop entry, hicolor icons, and `update-policy` (shared by deb,
  rpm, AppImage, Arch, and FreeBSD)
- [freebsd/](./freebsd/README.md) — portable `.tar.gz` script and FreeBSD Ports template
- [macos/](./macos/README.md) — `.icns`, `Info.plist` template, DMG backdrop, and layout scripts
- [windows/](./windows/README.md) — `.wxs` MSI recipe and `.ico`
- [arch/](./arch/README.md) — `PKGBUILD` (builds this checkout; reuses `linux/` payload)

## Commands

Run from the repository root. Outputs land in `<target-dir>/package/` (except `makepkg`, which
writes `.pkg.tar.zst` to `packaging/arch/`):

```bash
packaging/linux/package.sh              # deb + rpm + AppImage (Linux only)
packaging/linux/package.sh deb rpm      # subset
packaging/linux/package.sh --target armv7-unknown-linux-gnueabihf deb portable

sh packaging/freebsd/package.sh         # portable .tar.gz (FreeBSD amd64 / arm64)

packaging/macos/package.sh              # .app + .dmg (native arch)
packaging/macos/package.sh --universal  # universal binary (local only; CI builds natively)

pwsh packaging/windows/package.ps1      # .exe + .msi (native arch)
pwsh packaging/windows/package.ps1 msi  # subset
```

| Format | Recipe |
| ------ | ------ |
| `.exe` / `.msi` | `packaging/windows/package.ps1` + `conic-launcher.wxs` |
| `.deb` | `[package.metadata.deb]` in `app/Cargo.toml` |
| `.rpm` | `[package.metadata.rpm]` + `app/.rpm/conic-launcher.spec` |
| `.AppImage` | AppDir built by `packaging/linux/package.sh` + `appimagetool` |
| `.app` / `.dmg` | Bundle built by `packaging/macos/package.sh` + `hdiutil` + `macos/ds-store.py` |
| Arch | `packaging/arch/PKGBUILD` (`makepkg -si`) |

`packaging/linux/package.sh` requires Linux (`dpkg-deb`, `rpmbuild`, `dpkg-shlibdeps`,
`appimagetool`).

## Version spelling by format

Never hardcode artifact filenames — each format encodes pre-release versions differently. For
example, `0.1.0-alpha.2` becomes:

| Format | Version | Notes |
| ------ | ------- | ----- |
| `.deb` | `0.1.0~alpha.2-1` | `cargo-deb` maps `-` to `~` (Debian allows only one `-`) |
| `.rpm` | `Version: 0.1.0`, `Release: 0.alpha.2` | `cargo-rpm` splits on the first `-` |
| macOS `.app` | `0.1.0` / `0.1.0-alpha.2` | `CFBundleShortVersionString` must be dotted integers |
| Windows `.msi` | `0.1.0` (filename keeps suffix) | Full version is encoded in filename and derived `ProductCode` |
| AppImage / `.dmg` | `0.1.0-alpha.2` | Verbatim |
| Arch | `0.1.0alpha.2` | `pkgver` forbids hyphens; derived from `app/Cargo.toml` |

## Linux build dependencies

Install these manually (missing packages fail at link time):

```text
pkg-config  libfontconfig1-dev  libasound2-dev  libudev-dev
```

- `fontconfig` (via `fontique`) and `ALSA` (via `cpal`) are linked at build time.
- Vulkan, xkbcommon, X11, and Wayland are opened at runtime (`dlopen`) and listed manually in deb/rpm
  metadata — see [linux/README.md](./linux/README.md).
- At runtime the app also shells out to `xdg-open` and `dbus-send`, and uses `xdg-desktop-portal`
  (via `rfd`) for file/folder pickers.
