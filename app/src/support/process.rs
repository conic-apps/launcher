// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Process-level operations shared by the app's surfaces.

/// Starts the next run, carrying the flag that tells it to wait for this
/// process's single-instance claim.
pub(crate) fn relaunch() -> bool {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            log::error!("failed to restart: {error}");
            return false;
        }
    };
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();

    match std::process::Command::new(exe)
        .args(args)
        .env("CONIC_RELAUNCH", "1")
        .spawn()
    {
        Ok(_) => true,
        Err(error) => {
            log::error!("failed to restart: {error}");
            false
        }
    }
}
