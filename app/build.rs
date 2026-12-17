// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

fn main() {
    icons();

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

// The icon table, `ui/build.rs`'s geometry reading with `usvg`: the same crate the
// old Slint build used, so the two frontends could not disagree about an icon.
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
