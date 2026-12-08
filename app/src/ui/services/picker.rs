// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The native file pickers.
//!
//! None of them waits on the dialog. `rfd`'s blocking entry points run a nested
//! modal loop on macOS, and an event that arrives while that loop is up — a
//! resize of our window, a redraw — is delivered to winit while it is still
//! inside the handler of the click that opened the dialog, which it aborts on
//! ("tried to handle event while another event is currently being handled").
//! The asynchronous entry points leave the waiting to the platform — a sheet on
//! macOS, a thread of its own elsewhere — so the event loop keeps running.
//!
//! Opening the dialog is not deferred with the wait: it builds the platform's
//! own panel, so it happens where `pick_*` is called, on the event loop's
//! thread. What comes back is a future to await from the runtime, whose answer
//! reaches the UI through [`super::report`].

use std::{
    cell::Cell,
    future::Future,
    path::{Path, PathBuf},
    pin::Pin,
};

use i_slint_backend_winit::WinitWindowAccessor;
use rfd::{AsyncFileDialog, FileHandle};
use slint::ComponentHandle;

use crate::slint_backend::App;

/// The dialog's answer: the chosen path, or `None` when it was cancelled.
///
/// Send, so it can be awaited from the runtime; the dialog itself was opened
/// before this was handed out, so nothing here needs the event loop.
pub(crate) type Picked = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>>;

/// Bare extensions: `rfd` builds each platform's own pattern list from them.
const IMAGE_EXTENSIONS: [&str; 9] = [
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "avif", "svg", "ico",
];

/// Opens a picker for one image file.
pub(crate) fn pick_image_file(ui: &App) -> Picked {
    pick_image_file_named(ui, "Select an image")
}

/// As [`pick_image_file`], with the filter's name for the platforms that show
/// one.
pub(crate) fn pick_image_file_named(ui: &App, name: &str) -> Picked {
    let dialog = sheet(
        ui,
        AsyncFileDialog::new().add_filter(name, &IMAGE_EXTENSIONS),
    );
    path_of(dialog.pick_file())
}

/// Opens a save dialog proposing `default_name`.
pub(crate) fn save_file_named(ui: &App, prompt: &str, default_name: &str) -> Picked {
    let dialog = sheet(
        ui,
        AsyncFileDialog::new()
            .set_title(prompt)
            .set_file_name(default_name),
    );
    path_of(dialog.save_file())
}

/// Opens a folder chooser starting at `current`.
pub(crate) fn pick_directory(ui: &App, prompt: &str, current: &Path) -> Picked {
    let dialog = sheet(
        ui,
        AsyncFileDialog::new()
            .set_title(prompt)
            .set_directory(current),
    );
    path_of(dialog.pick_folder())
}

/// Drops the handle `rfd` answers a file dialog with; only its path is wanted.
fn path_of(future: impl Future<Output = Option<FileHandle>> + Send + 'static) -> Picked {
    Box::pin(async move { future.await.map(|file| file.path().to_path_buf()) })
}

/// Ties `dialog` to the app window, which is what makes the platform show it as
/// a sheet over that window instead of a panel it has to find a parent for.
///
/// The dialog travels through a `Cell` because attaching it borrows the
/// platform window, which only `with_winit_window` can lend, and that call
/// cannot hand the dialog back out. A window that is not on screen yet leaves
/// the dialog unattached, and the platform picks the parent itself.
fn sheet(ui: &App, dialog: AsyncFileDialog) -> AsyncFileDialog {
    let slot = Cell::new(Some(dialog));
    let _ = ui.window().with_winit_window(|window| {
        slot.set(slot.take().map(|dialog| dialog.set_parent(window)));
    });
    // The callback is the only writer, and it puts the dialog back.
    slot.into_inner().unwrap_or_default()
}
