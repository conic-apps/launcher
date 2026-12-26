# Windows packaging payload

Committed payload for building the `.msi` installer (`wix build`) and standalone `.exe` via
`package.ps1`.

| Consumer | Reads |
| -------- | ----- |
| `wix build` (`conic-launcher.wxs`) | `conic-launcher.ico` and preprocessor `-d` variables |
| `app/app.rc` | `conic-launcher.ico` (embedded as the executable icon) |
| Standalone `.exe` artifact | Built binary only |

## `conic-launcher.wxs`

Shared WiX v4+ schema recipe (`http://wixtoolset.org/schemas/v4/wxs`, **not** EOL WiX v3) for both
`x64` and `arm64`. `package.ps1` passes these `-d` variables:

| Variable | Source |
| -------- | ------ |
| `ProductVersion` | Cargo version without pre-release suffix |
| `ProductCode` | UUIDv5 of `"conic-launcher\|<cargo version>\|<arch>"` using `UpgradeCode` as namespace |
| `ExeFile` | `<target-dir>/release/conic-launcher.exe` |
| `LicenseFile` | Repo root `LICENSE` |
| `IconFile` | `conic-launcher.ico` |

WiX 6 requirements (build errors otherwise):
- Use `Package/@ProductCode`, not `@PackageCode`.
- Use `<SummaryInformation Description="…" Manufacturer="…" />`, not v3 child elements.
- Keep `<MajorUpgrade AllowSameVersionUpgrades="yes" DowngradeErrorMessage="…">` paired (omitting
  `DowngradeErrorMessage` without `AllowDowngrades="yes"` fails, and `AllowDowngrades="yes"`
  rejects `AllowSameVersionUpgrades`).

## Script and CI

- **PowerShell, not bash:** avoids Git-Bash path mangling when invoking `wix`, `msiexec`, and
  `dotnet`.
- **Pinned WiX 6.0.2:** installed via `dotnet tool install` on both runners (`windows-2025` ships
  WiX v3.14.1, `windows-11-arm` ships none).
- **`WixToolset.UI.wixext` is required:** without it the MSI builds and installs silently with no UI.
- **Native CI builds:** no `--target` flag; architecture comes from `rustc -vV`.
- **Install/uninstall smoke test:** CI runs `msiexec` to verify architecture compatibility and that
  the packaged binary matches the build.

## Versions and identities

MSI versions allow only three integers (`0.1.0-alpha.2` → `0.1.0`). The pre-release suffix is kept
in the filename (`conic-launcher_0.1.0-alpha.2_x64_en-US.msi`) and in the derived `ProductCode`.
`AllowSameVersionUpgrades="yes"` lets `alpha.2` → `alpha.3` → `0.1.0` upgrade in place (note:
Windows Installer cannot prevent an older `0.1.0-*` pre-release from installing over a newer one).

Fixed committed GUIDs (never change after release):
- `Package/@UpgradeCode` — identifies the product line across both architectures.
- `Component/@Guid` (×3: exe, license, shortcut) — identifies each installed item across upgrades.

## Naming and paths

- Architectures are spelled **`x64`** and **`arm64`** (matching WiX and Windows conventions).
- Installed paths: `%ProgramFiles%\Conic Launcher\{conic-launcher.exe, LICENSE}` and a Start menu
  `Conic Launcher` folder.
- **Always use `ProgramFiles64Folder`**, not `ProgramFilesFolder` (which resolves to
  `C:\Program Files (x86)` even in x64 packages).

## `conic-launcher.ico`

Regenerate with `python3 tools/generate-ico.py` from `app/src/assets/logo.png` (not the 512px
`app/src/assets/images/app-icon.png`).

**Frames must be BMPs (`BITMAPINFOHEADER` DIBs), not PNGs.** Pillow defaults to PNG and WiX does not
validate it, causing broken installer icons. The generator enforces `bitmap_format="bmp"` and
verifies the output.

## `VCRUNTIME140.dll` dependency

The executable links 31 Windows system DLLs plus `VCRUNTIME140.dll` (Visual C++ Redistributable),
which bare Windows installs may lack. Open distribution options:
1. Link CRT statically (`-C target-feature=+crt-static` for `*-pc-windows-msvc` in
   `.cargo/config.toml`) — zero prerequisites, slightly larger binary.
2. Wrap the MSI in a WiX Burn bundle chaining `vc_redist.<arch>.exe` — requires signing/publishing
   a second artifact.
3. Ship the DLL app-local — discouraged by Microsoft and breaks the single-file portable build.

## Known gaps

- **Unsigned:** SmartScreen warns on both `.exe` and `.msi`.
- **No `VERSIONINFO` resource:** `app.rc` only embeds the icon, so File Properties Details is empty.
- **English-only installer:** `Language="1033"` (localization requires a `.wxl`).
