// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Process, OS and text plumbing shared by the app's layers. `usecases/` and the
//! frontend may both use it, and it uses neither.

pub(crate) mod formatting;
pub(crate) mod html_to_markdown;

pub(crate) mod json;
pub(crate) mod logs;
pub(crate) mod process;
pub(crate) mod runtime;
