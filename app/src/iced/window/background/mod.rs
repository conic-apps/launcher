// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/components/background/`: the sky, the 3D world and the pictures the user
//! chose, composited under every screen.
//!
//! It is the one part of the port that is a *move* as much as a port. The Slint
//! side is 4,146 lines across seven files, and what they depend on decides what
//! happens to each:
//!
//! | File | Depends on | In this port |
//! | ---- | ---------- | ------------ |
//! | `scene.rs` | nothing (`HashSet`) | **moved verbatim**: it is geometry, not UI |
//! | `raster.rs`, `sky.rs`, `world.rs` | Slint's `SharedPixelBuffer` | ported onto `image::RgbaImage` |
//! | `gpu.rs` | Slint's renderer integration | an iced `shader` program |
//! | `controller.rs` | the `.slint` globals | the binding module beside this one |
//!
//! `scene.rs` is here unchanged, including its tests, because nothing in it knows
//! what draws it: it walks the world, culls faces and fills vertex and index
//! buffers. Rewriting it to look "natively iced" would have been a rename with a
//! chance of a transcription error.

#[allow(dead_code)] // the sky and the world draw into it once they are ported
pub mod gpu;
#[allow(dead_code)] // the rasteriser draws by default; see gpu.rs's note
pub mod raster;
#[allow(dead_code)] // the shader program that draws it is the next step
pub mod scene;
pub mod shaders;
#[allow(dead_code)] // the controller that draws it is the last step
pub mod sky;
#[allow(dead_code)] // likewise
pub mod world;
