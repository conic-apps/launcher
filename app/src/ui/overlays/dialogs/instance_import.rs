// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Drag-and-drop import: a modpack archive (CurseForge, Modrinth, Prism/MultiMC,
//! MCBBS, HMCL) or another launcher's instance folder. `instance_import::inspect`
//! decides what the dropped path is.
//!
//! The drop opens a confirmation dialog and resolves the source in the
//! background; confirming imports it as a task-centre card, so progress survives
//! the dialog closing. A failed lookup keeps the dialog open so the source name
//! and the typed instance name are not lost.
//!
//! This is the drop router's fallback target: it claims every path the mod
//! target left, and `inspect` is what rejects the ones that are not imports.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use shared::{
    Sink,
    notification::{Notice, NoticeKind, NoticeSink},
    task::{TaskKind, TaskSpec, TaskTarget},
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};

use crate::slint_backend::{App, GameState, InstanceImportState, Navigation};
use crate::support::runtime;
use crate::ui::services::{drop, report};

/// The import dialog and the state its drop needs.
pub(crate) struct ImportDrop {
    weak: Weak<App>,
    notices: NoticeSink,
    /// One import at a time, from the drop until the task finishes. A drop on
    /// the launch screen is rejected separately: a launch or install is already
    /// running there.
    busy: Arc<AtomicBool>,
    pending: Arc<Mutex<Option<instance_import::ImportPlan>>>,
    inspection: Arc<Mutex<Option<instance_import::ImportSource>>>,
    resolving: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
    /// A resolve that finishes after its dialog was cancelled (or replaced by a
    /// new drop) must not write its plan or change the new dialog's state.
    generation: Arc<AtomicU64>,
}

pub(crate) fn setup(
    ui: &App,
    config: Rc<RefCell<config::Config>>,
    notices: NoticeSink,
) -> Rc<ImportDrop> {
    let import = Rc::new(ImportDrop {
        weak: ui.as_weak(),
        notices,
        busy: Arc::new(AtomicBool::new(false)),
        pending: Arc::new(Mutex::new(None)),
        inspection: Arc::new(Mutex::new(None)),
        resolving: Arc::new(Mutex::new(None)),
        generation: Arc::new(AtomicU64::new(0)),
    });

    {
        let import = Rc::clone(&import);
        ui.global::<InstanceImportState>()
            .on_cancel(move || import.cancel());
    }
    {
        let import = Rc::clone(&import);
        ui.global::<InstanceImportState>()
            .on_confirm(move || import.confirm(&config));
    }
    {
        let import = Rc::clone(&import);
        ui.global::<InstanceImportState>()
            .on_retry(move || import.retry());
    }

    import
}

impl ImportDrop {
    fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut handle) = self.resolving.lock()
            && let Some(handle) = handle.take()
        {
            handle.abort();
        }
        if let Ok(mut slot) = self.pending.lock() {
            *slot = None;
        }
        if let Ok(mut slot) = self.inspection.lock() {
            *slot = None;
        }
        self.busy.store(false, Ordering::SeqCst);
        if let Some(ui) = self.weak.upgrade() {
            let state = ui.global::<InstanceImportState>();
            state.set_checking(false);
            state.set_failed(false);
            state.set_error_message("".into());
            state.set_visible(false);
        }
    }

    fn confirm(&self, config: &Rc<RefCell<config::Config>>) {
        let Some(ui) = self.weak.upgrade() else {
            return;
        };
        // The button is hidden while checking/failed, but a click from a stale
        // frame must not install a plan that is not there.
        if ui.global::<InstanceImportState>().get_checking()
            || ui.global::<InstanceImportState>().get_failed()
        {
            return;
        }
        let name = ui
            .global::<InstanceImportState>()
            .get_instance_name()
            .to_string();
        let Some(plan) = self.pending.lock().ok().and_then(|mut slot| slot.take()) else {
            let state = ui.global::<InstanceImportState>();
            state.set_checking(false);
            state.set_visible(false);
            self.busy.store(false, Ordering::SeqCst);
            return;
        };
        if let Ok(mut slot) = self.inspection.lock() {
            *slot = None;
        }
        let state = ui.global::<InstanceImportState>();
        state.set_checking(false);
        state.set_visible(false);

        let config = config.borrow().clone();
        let busy_task = Arc::clone(&self.busy);
        let service = crate::ui::services::tasks::service();
        let subject = ui
            .global::<InstanceImportState>()
            .get_source_name()
            .to_string();
        let spec = TaskSpec {
            kind: TaskKind::InstanceImport,
            subject,
            context: name.clone(),
            target: TaskTarget::None,
        };
        // The instance is created inside the import, so the task keeps its
        // `None` target until the crate reports the new id; the exclusive
        // lane is what holds every other import and game install back
        // meanwhile.
        let work: crate::usecases::tasks::TaskWork = {
            let weak = self.weak.clone();
            let busy_task = Arc::clone(&busy_task);
            let busy_cancel = Arc::clone(&self.busy);
            Box::new(move |task| {
                let completion = task.clone();
                let id = completion.id();
                let weak = weak.clone();
                let on_created: Sink<String> = {
                    let weak = weak.clone();
                    Arc::new(move |instance_id: String| {
                        report::report(&weak, move |ui| {
                            ui.global::<GameState>()
                                .invoke_refresh_selecting(instance_id.into());
                        });
                    })
                };
                let handle = runtime::spawn(async move {
                    let result = crate::usecases::instance_import::import(
                        plan,
                        &name,
                        config,
                        completion.clone(),
                        on_created,
                    )
                    .await;
                    match result {
                        Ok(()) => completion.succeed(),
                        Err(error) => {
                            log::error!("import failed: {error}");
                            completion.fail(error.to_string());
                        }
                    }
                    report::report(&weak, |ui| {
                        ui.global::<GameState>().invoke_refresh();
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
            })
        };
        service.submit(spec, work);
    }

    fn retry(&self) {
        let Some(ui) = self.weak.upgrade() else {
            return;
        };
        let Some(inspection) = self.inspection.lock().ok().and_then(|slot| slot.clone()) else {
            let state = ui.global::<InstanceImportState>();
            state.set_checking(false);
            state.set_failed(false);
            state.set_visible(false);
            self.busy.store(false, Ordering::SeqCst);
            return;
        };
        if let Ok(mut slot) = self.pending.lock() {
            *slot = None;
        }
        let state = ui.global::<InstanceImportState>();
        state.set_checking(true);
        state.set_failed(false);
        state.set_error_message("".into());
        state.set_files(ModelRc::from(Rc::new(VecModel::from(
            Vec::<SharedString>::new(),
        ))));
        self.start_resolve(inspection);
    }

    fn start(&self, path: &Path) {
        let Some(ui) = self.weak.upgrade() else {
            return;
        };
        log::info!("import: dropped {}", path.display());
        if ui.global::<Navigation>().get_current_screen() == "launch" {
            log::warn!("import: ignoring the drop while the launch screen is open");
            (self.notices)(
                Notice::new(NoticeKind::TaskFailed).with_arg("another install is already running"),
            );
            return;
        }
        if self.busy.swap(true, Ordering::SeqCst) {
            log::warn!("import: ignoring the drop while another import is running");
            (self.notices)(
                Notice::new(NoticeKind::TaskFailed).with_arg("another install is already running"),
            );
            return;
        }

        // The manifest read is a few milliseconds; showing the prompt before
        // the network call is what lets the user name the instance while
        // CurseForge is being asked for the file list.
        let inspection = match instance_import::inspect(path) {
            Ok(inspection) => inspection,
            Err(error) => {
                log::error!("the import could not start: {error}");
                (self.notices)(Notice::new(NoticeKind::TaskFailed).with_arg(error.to_string()));
                self.busy.store(false, Ordering::SeqCst);
                return;
            }
        };
        if let Ok(mut slot) = self.pending.lock() {
            *slot = None;
        }
        if let Ok(mut slot) = self.inspection.lock() {
            *slot = Some(inspection.clone());
        }

        let state = ui.global::<InstanceImportState>();
        state.set_importing_instance(matches!(
            inspection.kind(),
            instance_import::ImportKind::Instance
        ));
        state.set_source_name(inspection.name().into());
        state.set_minecraft_version(inspection.minecraft().into());
        state.set_has_loader(inspection.loader_type().is_some());
        state.set_loader_type(
            inspection
                .loader_type()
                .map(std::string::ToString::to_string)
                .unwrap_or_default()
                .into(),
        );
        state.set_loader_version(inspection.loader_version().unwrap_or_default().into());
        state.set_instance_name(inspection.name().into());
        state.set_files(ModelRc::from(Rc::new(VecModel::from(
            Vec::<SharedString>::new(),
        ))));
        state.set_checking(true);
        state.set_failed(false);
        state.set_error_message("".into());
        state.set_visible(true);

        self.start_resolve(inspection);
    }

    /// Resolves an import and writes the outcome into the open dialog.
    ///
    /// Success stores the plan and enables Install; failure keeps the dialog open
    /// with the error and the import still in `inspection`, so Retry can run the
    /// same lookup again without re-reading the dropped path.
    fn start_resolve(&self, inspection: instance_import::ImportSource) {
        let run = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let weak = self.weak.clone();
        let inspection_slot = Arc::clone(&self.inspection);
        let pending = Arc::clone(&self.pending);
        let generation = Arc::clone(&self.generation);
        let handle = runtime::spawn(async move {
            match instance_import::resolve(inspection).await {
                Ok(plan) => {
                    if generation.load(Ordering::SeqCst) != run {
                        return;
                    }
                    let files: Vec<SharedString> = plan
                        .unavailable()
                        .iter()
                        .map(|file| {
                            let scope = if file.required() {
                                "required"
                            } else {
                                "optional"
                            };
                            format!(
                                "{} — {} ({scope}): {}",
                                file.file_name(),
                                file.reference(),
                                file.reason()
                            )
                            .into()
                        })
                        .collect();
                    if let Ok(mut slot) = pending.lock() {
                        *slot = Some(plan);
                    }
                    if let Ok(mut slot) = inspection_slot.lock() {
                        *slot = None;
                    }
                    report::report(&weak, move |ui| {
                        let state = ui.global::<InstanceImportState>();
                        state.set_failed(false);
                        state.set_error_message("".into());
                        state.set_files(ModelRc::from(Rc::new(VecModel::from(files))));
                        state.set_checking(false);
                    });
                }
                Err(error) => {
                    if generation.load(Ordering::SeqCst) != run {
                        return;
                    }
                    log::error!("import file resolution failed: {error}");
                    report::report(&weak, move |ui| {
                        let state = ui.global::<InstanceImportState>();
                        state.set_checking(false);
                        state.set_failed(true);
                        state.set_error_message(error.to_string().into());
                    });
                }
            }
        });
        if let Ok(mut slot) = self.resolving.lock() {
            if let Some(previous) = slot.take() {
                previous.abort();
            }
            *slot = Some(handle);
        }
    }
}

impl drop::Target for ImportDrop {
    /// Everything the previous targets left: `inspect` is what decides whether a
    /// path is an import, and it has to say no before the user hears about it.
    fn claims(&self, _path: &Path) -> bool {
        true
    }

    fn receive(&self, paths: Vec<PathBuf>) {
        for path in paths {
            self.start(&path);
        }
    }
}
