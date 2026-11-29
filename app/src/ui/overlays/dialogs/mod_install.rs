// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The mod prompt and the drop it answers to: a dropped jar is read before the
//! prompt so it can name the mod rather than the file, then copied into the
//! selected instance's `mods` folder as a task-centre card.
//!
//! The prompt needs an instance to install into and that instance needs a mod
//! loader, so both are checked before it opens; a drop that cannot be installed
//! is a notice, not a prompt the user would only cancel.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use shared::{
    notification::{Notice, NoticeKind, NoticeSink},
    task::{TaskKind, TaskSpec, TaskTarget},
};
use slint::{ComponentHandle, ModelRc, VecModel, Weak};

use crate::slint_backend::{App, GameState, ModFileItem, ModInstallState};
use crate::support::runtime;
use crate::ui::services::{drop, report};

/// What the open prompt copies once it is confirmed.
struct Request {
    instance_id: String,
    instance_name: String,
    /// The task card's subject: the mod's own name, or the count when several
    /// were dropped.
    subject: String,
    files: Vec<PathBuf>,
}

/// The mod prompt and the state its drop needs.
pub(crate) struct ModDrop {
    weak: Weak<App>,
    notices: NoticeSink,
    /// One drop at a time, from the drop until the copy has finished.
    busy: Arc<AtomicBool>,
    request: Arc<Mutex<Option<Request>>>,
}

pub(crate) fn setup(ui: &App, notices: NoticeSink) -> Rc<ModDrop> {
    let drop = Rc::new(ModDrop {
        weak: ui.as_weak(),
        notices,
        busy: Arc::new(AtomicBool::new(false)),
        request: Arc::new(Mutex::new(None)),
    });

    {
        let drop = Rc::clone(&drop);
        ui.global::<ModInstallState>()
            .on_cancel(move || drop.cancel());
    }
    {
        let drop = Rc::clone(&drop);
        ui.global::<ModInstallState>()
            .on_confirm(move || drop.install());
    }

    drop
}

impl ModDrop {
    fn cancel(&self) {
        if let Ok(mut slot) = self.request.lock() {
            *slot = None;
        }
        self.busy.store(false, Ordering::SeqCst);
        if let Some(ui) = self.weak.upgrade() {
            ui.global::<ModInstallState>().set_visible(false);
        }
    }

    fn read(&self, paths: Vec<PathBuf>) {
        let Some(ui) = self.weak.upgrade() else {
            return;
        };
        if self.busy.swap(true, Ordering::SeqCst) {
            log::warn!("mod: ignoring the drop while the prompt is already open");
            (self.notices)(
                Notice::new(NoticeKind::TaskFailed)
                    .with_arg("finish or cancel the install already on screen first"),
            );
            return;
        }
        let instance_id = ui.global::<GameState>().get_current_id().to_string();
        if instance_id.is_empty() {
            log::warn!("mod: ignoring the drop with no instance selected");
            self.busy.store(false, Ordering::SeqCst);
            (self.notices)(
                Notice::new(NoticeKind::TaskFailed).with_arg(
                    "select an instance before dropping a mod: the file has nowhere to go",
                ),
            );
            return;
        }

        let weak = self.weak.clone();
        let request = Arc::clone(&self.request);
        let busy = Arc::clone(&self.busy);
        let notices = self.notices.clone();
        runtime::spawn(async move {
            match inspect(&instance_id, paths).await {
                Ok((prompt, rows, skipped)) => {
                    let instance_name = prompt.instance_name.clone();
                    if let Ok(mut slot) = request.lock() {
                        *slot = Some(prompt);
                    }
                    report::report(&weak, move |ui| {
                        let state = ui.global::<ModInstallState>();
                        state.set_instance_name(instance_name.into());
                        state.set_files(ModelRc::from(Rc::new(VecModel::from(rows))));
                        state.set_visible(true);
                    });
                    if !skipped.is_empty() {
                        notices(Notice::new(NoticeKind::TaskFailed).with_arg(format!(
                            "these files are not mods and were left out: {}",
                            skipped.join(", ")
                        )));
                    }
                }
                Err(reason) => {
                    log::error!("mod: the drop could not be read: {reason}");
                    busy.store(false, Ordering::SeqCst);
                    notices(Notice::new(NoticeKind::TaskFailed).with_arg(reason));
                }
            }
        });
    }

    fn install(&self) {
        let Some(ui) = self.weak.upgrade() else {
            return;
        };
        let Some(request) = self.request.lock().ok().and_then(|mut slot| slot.take()) else {
            // The click came from a frame the prompt has already left.
            ui.global::<ModInstallState>().set_visible(false);
            self.busy.store(false, Ordering::SeqCst);
            return;
        };
        ui.global::<ModInstallState>().set_visible(false);

        let spec = TaskSpec {
            kind: TaskKind::ContentInstall,
            subject: request.subject.clone(),
            context: request.instance_name.clone(),
            // A dropped file has no project page to open, so the card has
            // nowhere to send the user.
            target: TaskTarget::None,
        };
        let busy_task = Arc::clone(&self.busy);
        let busy_cancel = Arc::clone(&self.busy);
        let weak = self.weak.clone();
        let work: crate::usecases::tasks::TaskWork = Box::new(move |task| {
            let completion = task.clone();
            let id = completion.id();
            let weak = weak.clone();
            let instance_id = request.instance_id;
            let handle = runtime::spawn(async move {
                let outcome = crate::usecases::content_install::install_local(
                    &instance_id,
                    content::kind::ContentKind::Mods,
                    request.files,
                    task,
                )
                .await;
                match &outcome {
                    Ok(()) => completion.succeed(),
                    Err(error) => {
                        log::error!("mod: the copy failed: {error}");
                        completion.fail(error.clone());
                    }
                }
                report::report(&weak, move |ui| {
                    // Whether the copy finished or failed partway, the folder is
                    // what it is: the panel and the summary both count it, so
                    // both are re-read from the one parse.
                    crate::ui::overlays::content::cache::refresh(
                        &ui,
                        &instance_id,
                        crate::ui::overlays::content::Kind::Mods,
                    );
                });
                busy_task.store(false, Ordering::SeqCst);
            });
            crate::ui::services::tasks::service().attach_cancel(
                id,
                Arc::new(move || {
                    busy_cancel.store(false, Ordering::SeqCst);
                    handle.abort();
                }),
            );
        });
        crate::ui::services::tasks::service().submit(spec, work);
    }
}

impl drop::Target for ModDrop {
    fn claims(&self, path: &Path) -> bool {
        path.is_file()
            && path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("jar"))
    }

    fn receive(&self, paths: Vec<PathBuf>) {
        self.read(paths);
    }
}

/// Reads the dropped jars on the blocking pool and describes them for the
/// prompt.
///
/// Returns the request the prompt will run, its rows, and the files it left out
/// because they are not mods.
async fn inspect(
    instance_id: &str,
    paths: Vec<PathBuf>,
) -> Result<(Request, Vec<ModFileItem>, Vec<String>), String> {
    let instance = instance::get_instance_by_id(instance_id)
        .await
        .ok_or("the selected instance no longer exists")?;
    if instance.config.runtime.mod_loader_type.is_none() {
        return Err(format!(
            "{} has no mod loader, so its mods folder would be ignored. Install one from the instance settings first",
            instance.config.name
        ));
    }

    let parsed = runtime::spawn_blocking(move || {
        paths
            .into_iter()
            .map(|path| {
                let mods = content::mods::parse_mod(&path);
                (path, mods)
            })
            .collect::<Vec<_>>()
    })
    .await
    .map_err(|error| error.to_string())?;

    let mut request = Request {
        instance_id: instance_id.to_string(),
        instance_name: instance.config.name.clone(),
        subject: String::new(),
        files: Vec::new(),
    };
    let mut rows = Vec::new();
    let mut skipped = Vec::new();
    let mut names = Vec::new();
    for (path, parsed) in parsed {
        let main = match parsed {
            Ok(mods) => mods.into_iter().next(),
            // Not a mod at all: copying it into `mods` would only add a file the
            // game cannot load.
            Err(content::error::Error::NotAModFile) => None,
            // A mod whose metadata could not be read still installs: the jar is
            // the user's, and the row names the file it came in.
            Err(error) => {
                log::warn!("mod: {} could not be read: {error}", path.display());
                names.push(file_name(&path));
                rows.push(unreadable_row(&path));
                request.files.push(path);
                continue;
            }
        };
        let Some(main) = main else {
            skipped.push(file_name(&path));
            continue;
        };
        names.push(main.name.clone());
        rows.push(ModFileItem {
            name: main.name.clone().into(),
            detail: detail(&main).into(),
            file_name: file_name(&path).into(),
        });
        request.files.push(path);
    }

    if request.files.is_empty() {
        return Err(format!(
            "no mod was found in {}. A jar needs mod metadata to be installed",
            skipped.join(", ")
        ));
    }
    request.subject = match names.as_slice() {
        [name] => name.clone(),
        [name, ..] => format!("{name} +{}", names.len() - 1),
        [] => String::new(),
    };
    Ok((request, rows, skipped))
}

/// The line under a mod's name: its loader and version, which is what tells two
/// builds of one mod apart.
fn detail(mod_info: &content::mods::ResolvedMod) -> String {
    let loader = crate::ui::overlays::content::loader_key(mod_info.loader);
    let loader = (!loader.is_empty()).then(|| crate::ui::overlays::content::capitalize(loader));
    let parts: Vec<String> = loader.into_iter().chain(mod_info.version.clone()).collect();
    parts.join(" ")
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The row of a jar that was read as a mod but whose metadata could not be
/// parsed: the file name is all there is to show, so the title is the name
/// without the extension and the line under it is the file as it was dropped.
fn unreadable_row(path: &Path) -> ModFileItem {
    ModFileItem {
        name: path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| file_name(path))
            .into(),
        detail: String::new().into(),
        file_name: file_name(path).into(),
    }
}
