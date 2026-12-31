# FreeBSD Packaging

Supports **FreeBSD 14.x+** on **`amd64` (`x86_64`)** and **`arm64` (`aarch64`)**.

## Build & Runtime Dependencies

Install via `pkg`:

```sh
pkg install rust pkgconf alsa-lib fontconfig vulkan-loader libxkbcommon wayland \
    libX11 libxcb libXcursor libXi libXrender xdg-utils ca_root_nss \
    glfw openal-soft openjdk21
```

For older Minecraft versions, also install `openjdk17` and/or `openjdk8` via `pkg` (the launcher
automatically scans `/usr/local/openjdk*`).

## Portable Tarball

```sh
sh packaging/freebsd/package.sh
```

Produces `target/package/conic-launcher_<version>_freebsd_<amd64|arm64>.tar.gz` (plus `.sig` when
`CONIC_UPDATE_SIGNING_KEY` is set). The portable tarball includes `update-policy` set to `portable`,
allowing in-place self-updates.

## Ports Template

`Makefile` and `pkg-plist` provide a starting point for a FreeBSD port (`games/conic-launcher`).
Port installs place `update-policy` (`package-manager`) under
`/usr/local/share/conic-launcher/update-policy`, disabling the built-in self-updater in favour of
`pkg`.
