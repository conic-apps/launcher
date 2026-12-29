// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

fn main() {
    icons();
    licenses();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=../packaging/windows/conic-launcher.ico");

    // The icon is cosmetic, so a host without `rc.exe` may still cross-compile;
    // a resource the compiler rejects fails the build either way.
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("failed to embed the Windows icon resource");
}

// The icon table: reads the icon SVGs with `usvg`.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use usvg::tiny_skia_path::PathSegment;
use usvg::{Node, Tree};

/// Where the icon SVGs live, relative to this crate's manifest.
///
/// `src/assets/icons/` holds the icon set proper and is read whole; `src/assets/images/`
/// is the loose artwork and only the two brand marks are taken from it, named
/// explicitly. Everything else in there is a bitmap, or a logo drawn by an
/// `@image-url` rather than by `AppIcon`, and must not reach the table. The list
/// is `ui/build.rs`'s, verbatim: the two tables have to cover the same names.
const ICON_SOURCES: &[(&str, &str)] = &[
    ("src/assets/icons", ""),
    ("src/assets/images", "modrinth,curseforge"),
];

struct Icon {
    stroke: String,
    fill: String,
    stroke_width: Option<f32>,
    viewbox: i32,
}

fn icons() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut icons: BTreeMap<String, Icon> = BTreeMap::new();

    for (directory, only) in ICON_SOURCES {
        let directory = manifest.join(directory);
        println!("cargo:rerun-if-changed={}", directory.display());
        let only: Vec<&str> = only.split(',').filter(|name| !name.is_empty()).collect();

        let entries = fs::read_dir(&directory)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", directory.display()));
        for entry in entries {
            let path = entry.expect("failed to read a directory entry").path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("svg") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if !only.is_empty() && !only.contains(&name) {
                continue;
            }
            if icons.contains_key(name) {
                continue;
            }
            icons.insert(name.to_owned(), parse_icon(&path));
        }
    }

    assert!(
        !icons.is_empty(),
        "no icon SVGs found; the table would be empty"
    );

    let source = render(&icons);
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set")).join("icons.rs");
    fs::write(&out, source)
        .unwrap_or_else(|error| panic!("failed to write {}: {error}", out.display()));
}

fn parse_icon(path: &Path) -> Icon {
    let data =
        fs::read(path).unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    let tree = Tree::from_data(&data, &usvg::Options::default()).unwrap_or_else(|error| {
        panic!("failed to parse {}: {error}", path.display());
    });

    let size = tree.size();
    assert!(
        (size.width() - size.height()).abs() < f32::EPSILON,
        "{}: view box is {}x{}; `AppIcon` assumes a square one",
        path.display(),
        size.width(),
        size.height()
    );

    let mut icon = Icon {
        stroke: String::new(),
        fill: String::new(),
        stroke_width: None,
        viewbox: (size.width().round() as i32).max(1),
    };
    collect_group(tree.root(), &mut icon, path);
    icon
}

fn collect_group(group: &usvg::Group, icon: &mut Icon, path: &Path) {
    for node in group.children() {
        match node {
            Node::Group(child) => collect_group(child, icon, path),
            Node::Path(shape) => collect_shape(shape, icon, path),
            // Neither of these is a shape `AppIcon` can draw. Skipping them
            // silently would turn an icon that is only one of them into an
            // empty table entry, so the build says so instead.
            Node::Image(image) => println!(
                "cargo:warning={}: ignoring <image> ({}); an icon must be vector geometry",
                path.display(),
                image.id()
            ),
            Node::Text(text) => println!(
                "cargo:warning={}: ignoring <text id={}>; an icon must be vector geometry",
                path.display(),
                text.id()
            ),
        }
    }
}

/// Split one shape into the pass its own paint calls for, exactly as
/// `ui/build.rs` does: `usvg` has already resolved CSS inheritance, so a shape
/// with `fill="none"` is the only kind that is not filled.
fn collect_shape(shape: &usvg::Path, icon: &mut Icon, path: &Path) {
    if !shape.is_visible() {
        return;
    }
    let Some(data) = shape.data().clone().transform(shape.abs_transform()) else {
        return;
    };
    let commands = serialize(&data);
    if commands.is_empty() {
        return;
    }
    if shape.fill().is_some() {
        icon.fill.push_str(&commands);
    }
    if let Some(stroke) = shape.stroke() {
        icon.stroke.push_str(&commands);
        let width = stroke.width().get();
        match icon.stroke_width {
            Some(existing) if (existing - width).abs() > f32::EPSILON => panic!(
                "{}: stroked shapes disagree on stroke-width ({existing} and {width}), which \
                 `AppIcon` cannot express -- it scales a single value.",
                path.display()
            ),
            _ => icon.stroke_width = Some(width),
        }
    }
}

fn serialize(path: &usvg::tiny_skia_path::Path) -> String {
    let mut out = String::new();
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(point) => {
                let _ = write!(out, "M{} {}", point.x, point.y);
            }
            PathSegment::LineTo(point) => {
                let _ = write!(out, "L{} {}", point.x, point.y);
            }
            PathSegment::QuadTo(control, point) => {
                let _ = write!(out, "Q{} {} {} {}", control.x, control.y, point.x, point.y);
            }
            PathSegment::CubicTo(from, control, point) => {
                let _ = write!(
                    out,
                    "C{} {} {} {} {} {}",
                    from.x, from.y, control.x, control.y, point.x, point.y
                );
            }
            PathSegment::Close => out.push('Z'),
        }
    }
    out
}

fn render(icons: &BTreeMap<String, Icon>) -> String {
    let mut out = String::new();
    out.push_str(
        "// Conic Launcher\n\
         // Copyright 2022-2026 ConicMC developers. All rights reserved.\n\
         // SPDX-License-Identifier: GPL-3.0-only\n\
         \n\
         // GENERATED by `app/build.rs` from the SVGs under `app/src/assets/icons/` -- do not edit.\n\
         // Edit the `.svg` (or add one to `app/src/assets/icons/`) and rebuild.\n\
         \n\
         /// One icon: its two path-data passes, its view box edge and the width its\n\
         /// stroked shapes share.\n\
         pub struct Icon {\n\
         \x20   pub name: &'static str,\n\
         \x20   pub viewbox: f32,\n\
         \x20   pub stroke_width: Option<f32>,\n\
         \x20   /// Outline sub-paths, drawn with a stroke over a transparent fill.\n\
         \x20   pub stroke: &'static str,\n\
         \x20   /// Solid sub-paths, drawn with a fill and a transparent stroke.\n\
         \x20   pub fill: &'static str,\n\
         }\n\n\
         pub static ICONS: &[Icon] = &[\n",
    );

    for (name, icon) in icons {
        let _ = write!(
            out,
            "    Icon {{\n        name: {name:?},\n        viewbox: {viewbox}.0,\n        \
             stroke_width: {width},\n        stroke: {stroke:?},\n        fill: {fill:?},\n    }},\n",
            viewbox = icon.viewbox,
            width = match icon.stroke_width {
                Some(width) => format!("Some({width}_f32)"),
                None => "None".to_owned(),
            },
            stroke = icon.stroke,
            fill = icon.fill,
        );
    }

    out.push_str("];\n");
    out
}

// The third-party credits table: reads direct workspace dependencies from
// `cargo metadata` so the binary carries no committed JSON snapshot.
use std::collections::{HashMap, HashSet};
use std::process::Command;

#[derive(serde::Deserialize)]
struct CargoMetadata {
    packages: Vec<MetadataPackage>,
    resolve: MetadataResolve,
}

#[derive(serde::Deserialize)]
struct MetadataPackage {
    id: String,
    name: String,
    version: String,
    source: Option<String>,
    manifest_path: String,
    license: Option<String>,
    #[serde(default)]
    authors: Vec<String>,
    repository: Option<String>,
    homepage: Option<String>,
}

#[derive(serde::Deserialize)]
struct MetadataResolve {
    nodes: Vec<ResolveNode>,
}

#[derive(serde::Deserialize)]
struct ResolveNode {
    id: String,
    deps: Vec<ResolveDep>,
}

#[derive(serde::Deserialize)]
struct ResolveDep {
    pkg: String,
    dep_kinds: Vec<ResolveDepKind>,
}

#[derive(serde::Deserialize)]
struct ResolveDepKind {
    kind: Option<String>,
}

fn licenses() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest
        .parent()
        .expect("app crate lives under the workspace root");

    let root_manifest = workspace_root.join("Cargo.toml");
    println!("cargo:rerun-if-changed={}", root_manifest.display());
    println!(
        "cargo:rerun-if-changed={}",
        workspace_root.join("Cargo.lock").display()
    );

    let metadata = load_cargo_metadata(workspace_root, &root_manifest);

    let packages: HashMap<&str, &MetadataPackage> = metadata
        .packages
        .iter()
        .map(|package| (package.id.as_str(), package))
        .collect();
    let members: HashSet<&str> = metadata
        .packages
        .iter()
        .filter(|package| package.source.is_none())
        .map(|package| {
            println!("cargo:rerun-if-changed={}", package.manifest_path);
            package.id.as_str()
        })
        .collect();

    // Keyed on case-folded name, name, and version so two resolved versions of
    // the same crate both appear in deterministic alphabetical order.
    let mut found: BTreeMap<(String, String, String), &MetadataPackage> = BTreeMap::new();
    for node in &metadata.resolve.nodes {
        if !members.contains(node.id.as_str()) {
            continue;
        }
        for dependency in &node.deps {
            if !dependency.dep_kinds.iter().any(|kind| kind.kind.is_none()) {
                continue;
            }
            let package = packages[dependency.pkg.as_str()];
            if package.source.is_none() {
                continue;
            }
            found.insert(
                (
                    package.name.to_ascii_lowercase(),
                    package.name.clone(),
                    package.version.clone(),
                ),
                package,
            );
        }
    }

    assert!(
        !found.is_empty(),
        "no third-party crates found; the credits table would be empty"
    );

    let source = render_licenses(found.values().copied());
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set")).join("licenses.rs");
    fs::write(&out, source)
        .unwrap_or_else(|error| panic!("failed to write {}: {error}", out.display()));
}

fn load_cargo_metadata(workspace_root: &Path, root_manifest: &Path) -> CargoMetadata {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut last_stderr = String::new();

    // `--offline` first: Cargo has already resolved dependencies before running
    // build scripts, so metadata should not touch the network when it can stay local.
    for extra in [&["--offline"][..], &[][..]] {
        let output = Command::new(&cargo)
            .args(["metadata", "--format-version", "1", "--manifest-path"])
            .arg(root_manifest)
            .args(extra)
            .current_dir(workspace_root)
            .output()
            .unwrap_or_else(|error| panic!("failed to invoke cargo metadata: {error}"));

        if output.status.success() {
            return serde_json::from_slice(&output.stdout)
                .unwrap_or_else(|error| panic!("failed to parse cargo metadata JSON: {error}"));
        }

        last_stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    }

    panic!("cargo metadata failed:\n{last_stderr}");
}

fn url_of(package: &MetadataPackage) -> String {
    for candidate in [package.repository.as_deref(), package.homepage.as_deref()] {
        if let Some(url) = candidate.filter(|url| !url.is_empty()) {
            return url.to_owned();
        }
    }
    format!("https://crates.io/crates/{}", package.name)
}

fn author_of(package: &MetadataPackage) -> String {
    let mut names: Vec<&str> = Vec::new();
    for author in &package.authors {
        let name = author.split('<').next().unwrap_or("").trim();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    if !names.is_empty() {
        return names.join(", ");
    }

    for candidate in [package.repository.as_deref(), package.homepage.as_deref()] {
        if let Some(owner) = candidate.and_then(url_owner) {
            return owner.to_owned();
        }
    }
    String::new()
}

fn url_owner(url: &str) -> Option<&str> {
    let after_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (_, path) = after_scheme.split_once('/')?;
    let path = path.split(['?', '#']).next().unwrap_or(path);
    path.split('/').find(|part| !part.is_empty())
}

fn render_licenses<'a>(packages: impl IntoIterator<Item = &'a MetadataPackage>) -> String {
    let mut out = String::new();
    out.push_str(
        "// Conic Launcher\n\
         // Copyright 2022-2026 ConicMC developers. All rights reserved.\n\
         // SPDX-License-Identifier: GPL-3.0-only\n\
         \n\
         // GENERATED by `app/build.rs` from `cargo metadata` -- do not edit.\n\
         \n\
         /// One entry in the third-party credits list.\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct LicenseRecord {\n\
         \x20   pub name: &'static str,\n\
         \x20   pub version: &'static str,\n\
         \x20   pub license: &'static str,\n\
         \x20   pub author: &'static str,\n\
         \x20   pub url: &'static str,\n\
         }\n\n\
         /// Direct third-party crate dependencies of the workspace, sorted by name.\n\
         pub const CRATES: &[LicenseRecord] = &[\n",
    );

    for package in packages {
        let name = package.name.as_str();
        let version = package.version.as_str();
        let license = package.license.as_deref().unwrap_or("");
        let author = author_of(package);
        let url = url_of(package);
        let _ = write!(
            out,
            "    LicenseRecord {{\n\
             \x20       name: {name:?},\n\
             \x20       version: {version:?},\n\
             \x20       license: {license:?},\n\
             \x20       author: {author:?},\n\
             \x20       url: {url:?},\n\
             \x20   }},\n",
        );
    }

    out.push_str("];\n");
    out
}
