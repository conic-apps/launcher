// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

#[derive(Copy, Clone)]
pub(crate) struct LibraryInfo {
    pub(crate) filename: &'static str,
    pub(crate) sha256: &'static str,
    pub(crate) size: u64,
    pub(crate) sources: &'static [&'static str],
}

#[cfg(all(target_os = "windows", target_arch = "aarch64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "conic_nexus_aarch64-pc-windows-msvc.dll",
    sha256: "8c6aad81401f7ce96615c7111dc45e560529ff480be89e115439c6ed5166ddd0",
    size: 19918336,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/conic_nexus_aarch64-pc-windows-msvc.dll",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/conic_nexus_aarch64-pc-windows-msvc.dll",
    ],
});

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "conic_nexus_x86_64-pc-windows-msvc.dll",
    sha256: "947116fdb5770e85a97eb09e8b9dadcb9a8db551aef71e43d0dd28fc94261f91",
    size: 21344256,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/conic_nexus_x86_64-pc-windows-msvc.dll",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/conic_nexus_x86_64-pc-windows-msvc.dll",
    ],
});

#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_aarch64-unknown-linux-gnu.so",
    sha256: "e36d8aeb64701a29e9fb5d0a0ca50f99268a8b98242616814df9270be97eb11e",
    size: 19091688,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_aarch64-unknown-linux-gnu.so",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_aarch64-unknown-linux-gnu.so",
    ],
});

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_x86_64-unknown-linux-gnu.so",
    sha256: "802b7fa011ca31927b786a9da50d9f9ea0a4784c803b833a3e75ee39771544fa",
    size: 24061624,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_x86_64-unknown-linux-gnu.so",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_x86_64-unknown-linux-gnu.so",
    ],
});

#[cfg(all(target_os = "linux", target_arch = "arm"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_armv7-unknown-linux-gnueabihf.so",
    sha256: "8ff05540f14102775967ea75687897a9ae0cb6c704ead8b342bd5293cd786d81",
    size: 16866588,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_armv7-unknown-linux-gnueabihf.so",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_armv7-unknown-linux-gnueabihf.so",
    ],
});

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_aarch64-apple-darwin.dylib",
    sha256: "e8860fa46a9a7c1f2becb35c47758668b6583120fa5c6c45300d297054cc987e",
    size: 14343840,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_aarch64-apple-darwin.dylib",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_aarch64-apple-darwin.dylib",
    ],
});

#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_x86_64-apple-darwin.dylib",
    sha256: "b6ed25e89d3cdfbc82bd0b44bcb984a484bf97954c318b12d6f19e25a2b4cd92",
    size: 17574136,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_x86_64-apple-darwin.dylib",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_x86_64-apple-darwin.dylib",
    ],
});

#[cfg(all(target_os = "freebsd", target_arch = "aarch64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_aarch64-unknown-freebsd.so",
    sha256: "e3f0f770a72a020cdd84fe831946f9084ae973af630c148b0bc6cde176b2f8a5",
    size: 18089528,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_aarch64-unknown-freebsd.so",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_aarch64-unknown-freebsd.so",
    ],
});

#[cfg(all(target_os = "freebsd", target_arch = "x86_64"))]
pub(crate) static LIBRARY: Option<LibraryInfo> = Some(LibraryInfo {
    filename: "libconic_nexus_x86_64-unknown-freebsd.so",
    sha256: "17a26dd105d79096332a312a5481baa319448eab3cbf1f7ad4fa8fac14c94545",
    size: 23069008,
    sources: &[
        "https://dl.conicmc.app/nexus/v0.2.0-9bfddc5/libconic_nexus_x86_64-unknown-freebsd.so",
        "https://github.com/conic-apps/conic-nexus/releases/download/v0.2.0-9bfddc5/libconic_nexus_x86_64-unknown-freebsd.so",
    ],
});

/// Platforms without a published prebuilt Conic Nexus dynamic library degrade
/// cleanly at runtime rather than failing to compile.
#[cfg(not(any(
    all(target_os = "windows", target_arch = "aarch64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "linux", target_arch = "aarch64"),
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "linux", target_arch = "arm"),
    all(target_os = "macos", target_arch = "aarch64"),
    all(target_os = "macos", target_arch = "x86_64"),
    all(target_os = "freebsd", target_arch = "aarch64"),
    all(target_os = "freebsd", target_arch = "x86_64"),
)))]
pub(crate) static LIBRARY: Option<LibraryInfo> = None;
