#!/bin/sh
# Conic Launcher
# Copyright 2022-2026 ConicMC developers. All rights reserved.
# SPDX-License-Identifier: GPL-3.0-only

# Build the FreeBSD portable tarball (and optionally sign it for self-updates).
#
# Usage:
#   packaging/freebsd/package.sh
#   packaging/freebsd/package.sh --target x86_64-unknown-freebsd
#
# Outputs land in `<target-dir>/package/`.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
CRATE=conic-launcher
APP_ID=app.conicmc.launcher
PAYLOAD="$ROOT/packaging/linux"

cd "$ROOT"

die() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

step() {
    printf '\n==> %s\n' "$*"
}

CARGO_TARGET=""
while [ $# -gt 0 ]; do
    case "$1" in
        --target)
            [ $# -ge 2 ] || die "--target requires a Rust target triple"
            CARGO_TARGET="$2"
            shift 2
            ;;
        *)
            die "unknown argument '$1' (expected: --target <triple>)"
            ;;
    esac
done

if [ -n "$CARGO_TARGET" ]; then
    case "$CARGO_TARGET" in
        x86_64-*-freebsd*) ARCH="amd64" ;;
        aarch64-*-freebsd*) ARCH="arm64" ;;
        *) die "unsupported FreeBSD target '$CARGO_TARGET'" ;;
    esac
else
    [ "$(uname -s)" = "FreeBSD" ] ||
        die "FreeBSD packages must be built on FreeBSD unless --target is given (this host is $(uname -s))"
    MACHINE="$(uname -m)"
    case "$MACHINE" in
        amd64 | x86_64) ARCH="amd64" ;;
        arm64 | aarch64) ARCH="arm64" ;;
        *) die "unsupported FreeBSD architecture '$MACHINE'" ;;
    esac
fi

metadata="$(cargo metadata --no-deps --format-version 1)"
TARGET_DIR="$(printf '%s' "$metadata" |
    sed -n 's|.*"target_directory":"\([^"]*\)".*|\1|p' | head -n 1)"
VERSION="$(printf '%s' "$metadata" |
    sed -n "s|.*\"name\":\"$CRATE\",\"version\":\"\([^\"]*\)\".*|\1|p" | head -n 1)"

[ -n "$TARGET_DIR" ] || die "could not read target_directory from cargo metadata"
[ -n "$VERSION" ] || die "could not read the version of $CRATE from cargo metadata"

OUT="$TARGET_DIR/package"
mkdir -p "$OUT"

step "Building $CRATE $VERSION for FreeBSD ($ARCH)"
if [ -n "$CARGO_TARGET" ]; then
    cargo build --release --verbose --locked -p "$CRATE" --target "$CARGO_TARGET"
    BIN="$TARGET_DIR/$CARGO_TARGET/release/$CRATE"
else
    cargo build --release --verbose --locked -p "$CRATE"
    BIN="$TARGET_DIR/release/$CRATE"
fi
[ -f "$BIN" ] || die "$BIN was not produced"

step "Building FreeBSD portable tarball"
STAGE="$OUT/.portable-freebsd"
TARBALL="$OUT/${CRATE}_${VERSION}_freebsd_${ARCH}.tar.gz"
rm -rf "$STAGE"
mkdir -p "$STAGE/share/applications" "$STAGE/share/icons/hicolor/256x256/apps"

install -m 755 "$BIN" "$STAGE/$CRATE"
printf 'portable\n' > "$STAGE/update-policy"
install -m 644 "$ROOT/LICENSE" "$STAGE/LICENSE"
install -m 644 "$PAYLOAD/$APP_ID.desktop" "$STAGE/share/applications/$APP_ID.desktop"
install -m 644 "$PAYLOAD/icons/256x256.png" "$STAGE/share/icons/hicolor/256x256/apps/$CRATE.png"

rm -f "$TARBALL"
tar -C "$STAGE" -czf "$TARBALL" "$CRATE" update-policy LICENSE share
rm -rf "$STAGE"
ls -lh "$TARBALL"

if [ -n "${CONIC_UPDATE_SIGNING_KEY:-}" ]; then
    step "Signing FreeBSD portable tarball"
    env -u PKG_CONFIG_ALLOW_CROSS -u PKG_CONFIG_SYSROOT_DIR -u PKG_CONFIG_LIBDIR -u PKG_CONFIG_PATH \
        cargo run --release --locked -p update-sign -- "$TARBALL" ||
        die "failed to sign FreeBSD portable tarball"
else
    printf '    CONIC_UPDATE_SIGNING_KEY is unset; the tarball is unsigned.\n'
fi

step "Done"
printf '    package in %s\n' "$OUT"
