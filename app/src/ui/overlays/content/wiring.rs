// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Every content-overlay callback, registered on the `ContentState` /
//! `ContentSearch` / `GameState` globals.

use super::*;

pub fn setup(ui: &App) {
    push_grid_models(ui);
    setup_open_content(ui);
    setup_open_packs(ui);
    setup_source_switch(ui);
    setup_close(ui);

    setup_card_selection(ui);
    setup_detail_body(ui);
    setup_save_deletion(ui);
    setup_favorite_toggle(ui);

    setup_search_form(ui);
    setup_version_carousel(ui);
    setup_save_details(ui);
    setup_detail_actions(ui);
    setup_grid_resize(ui);

    load_favorites(ui);
}

/// The grids are pushed into the globals once.
///
/// The controller keeps the `VecModel` handles so a relayout can rewrite a row
/// in place; replacing the model instead would destroy and re-create every card
/// element, losing its hover and its decoded icon.
pub(crate) fn push_grid_models(ui: &App) {
    let state = controller();
    let state = state.borrow();
    let ui_state = ui.global::<ContentState>();
    ui_state.set_saves(ModelRc::from(Rc::clone(&state.saves)));
    ui_state.set_local_mods(ModelRc::from(Rc::clone(&state.local_mods)));
    ui_state.set_local_resourcepacks(ModelRc::from(Rc::clone(&state.local_resourcepacks)));
    ui_state.set_remote_cards(ModelRc::from(Rc::clone(&state.remote)));
}

/// `GameState.open-content(kind)` — the footer's content entries.
pub(crate) fn setup_open_content(ui: &App) {
    let weak = ui.as_weak();
    ui.global::<GameState>().on_open_content(move |kind| {
        let Some(ui) = weak.upgrade() else { return };
        let kind = kind.to_string();
        let remote_kind = {
            let state = controller();
            let mut state = state.borrow_mut();
            state.sync_instance(&ui);
            state.kind = RemoteKind::from_key(&kind);
            state.source = "local".into();
            state.source_generation += 1;
            state.form = SearchForm::default();
            state.targets.clear();
            if kind == "resourcepacks" {
                // The list the row opened carries its kind; the packs panel
                // is only reachable from the footer.
                state.kind = RemoteKind::ResourcePacks;
            }
            state.kind
        };
        // The detail header and the search row are drawn from this mirror, so
        // it has to follow the list being opened; a stale one titled a mod's
        // details "Modpack info".
        let ui_state = ui.global::<ContentState>();
        ui_state.set_open_panel(SharedString::from(kind.as_str()));
        ui_state.set_source(SharedString::from("local"));
        ui_state.set_remote_kind(SharedString::from(remote_kind.key()));
        // The pagination bar is drawn from the list's own `totalPages`, so
        // opening a panel shows whatever that list had — nothing, the first
        // time.
        push_pages(&ui);
        // The local list is projected from the shared cache, which the game
        // screen already asked for when the instance was selected, so there is
        // nothing to load here. The projection is repeated anyway: the model
        // holds whichever panel was last drawn in it, and this one has to.
        match kind.as_str() {
            "saves" => {
                show_grid(&ui, Grid::Saves);
                project_saves(&ui);
            }
            "resourcepacks" => {
                show_grid(&ui, Grid::LocalResourcePacks);
                project_local_resourcepacks(&ui);
            }
            "mods" => {
                show_grid(&ui, Grid::LocalMods);
                project_local_mods(&ui);
            }
            _ => {}
        }
    });
}

pub(crate) fn setup_open_packs(ui: &App) {
    let weak = ui.as_weak();
    ui.global::<GameState>().on_open_packs(move || {
        let Some(ui) = weak.upgrade() else { return };
        let (instance_id, generation) = {
            let state = controller();
            let mut state = state.borrow_mut();
            state.sync_instance(&ui);
            state.kind = RemoteKind::Packs;
            state.platform = Platform::Modrinth;
            state.source = "modrinth".into();
            state.source_generation += 1;
            state.form = SearchForm::default();
            (state.instance_id.clone(), state.source_generation)
        };
        // The lists are seeded from the instance's own loader and version, so
        // `instance.toml` is read on the runtime before the panel is filled in.
        let weak = weak.clone();
        crate::support::runtime::spawn(async move {
            let runtime = instance_runtime(&instance_id).await;
            crate::ui::services::report::report(&weak, move |ui| {
                if controller().borrow().source_generation != generation {
                    return;
                }
                {
                    let state = controller();
                    let mut state = state.borrow_mut();
                    let list = list_key(state.kind, state.platform.key());
                    initialize_list(&mut state, &list, &runtime);
                    state.targets.clear();
                }
                let ui_state = ui.global::<ContentState>();
                ui_state.set_open_panel(SharedString::from("packs"));
                ui_state.set_source(SharedString::from("modrinth"));
                ui_state.set_remote_kind(SharedString::from(RemoteKind::Packs.key()));
                ensure_filters(&ui);
                push_search(&ui);
                show_grid(&ui, Grid::Remote);
                run_search(&ui, 1);
            });
        });
    });
}

pub(crate) fn setup_source_switch(ui: &App) {
    let weak = ui.as_weak();
    ui.global::<ContentState>().on_set_source(move |source| {
        let Some(ui) = weak.upgrade() else { return };
        let source = source.to_string();
        let (instance_id, generation) = {
            let state = controller();
            let mut state = state.borrow_mut();
            state.sync_instance(&ui);
            state.source = source.clone();
            state.source_generation += 1;
            if source != "local" {
                state.platform = if source == "modrinth" {
                    Platform::Modrinth
                } else {
                    Platform::CurseForge
                };
                // A source switch resets the query, the page and the
                // selections — the filters it seeds come back only if this list
                // has not already been opened on this instance.
                state.form = SearchForm::default();
            }
            (state.instance_id.clone(), state.source_generation)
        };
        // The remote lists are seeded from the instance's own loader and
        // version, so `instance.toml` is read on the runtime before the
        // panel is filled in. A local list has nothing to seed.
        let source = source.clone();
        let weak = weak.clone();
        crate::support::runtime::spawn(async move {
            let runtime = instance_runtime(&instance_id).await;
            crate::ui::services::report::report(&weak, move |ui| {
                if controller().borrow().source_generation != generation {
                    return;
                }
                if source != "local" {
                    let state = controller();
                    let mut state = state.borrow_mut();
                    let list = list_key(state.kind, state.platform.key());
                    initialize_list(&mut state, &list, &runtime);
                    state.targets.clear();
                }
                let ui_state = ui.global::<ContentState>();
                ui_state.set_remote_failed(false);
                ui_state.set_remote_offline(false);
                ui_state.set_source(SharedString::from(source.as_str()));
                // The list being shown is the grid a resize re-lays out from
                // here on, and it is re-laid out now — the local list in
                // particular was loaded while another source was open, at
                // whatever width the panel had then.
                show_grid(
                    &ui,
                    if source == "local" {
                        if controller().borrow().kind == RemoteKind::Mods {
                            Grid::LocalMods
                        } else {
                            Grid::LocalResourcePacks
                        }
                    } else {
                        Grid::Remote
                    },
                );
                // A source switch shows the other list's own page state, which
                // for a list that has not searched yet is a hidden bar.
                push_pages(&ui);
                match source.as_str() {
                    "modrinth" | "curseforge" => {
                        ensure_filters(&ui);
                        push_search(&ui);
                        run_search(&ui, 1);
                    }
                    _ => {
                        // Back to the local list, which is a projection of the
                        // cache rather than a load — the same projection the
                        // panel drew when it opened, so switching away and back
                        // costs nothing.
                        let kind = controller().borrow().kind;
                        match kind {
                            RemoteKind::Mods => project_local_mods(&ui),
                            RemoteKind::ResourcePacks => project_local_resourcepacks(&ui),
                            RemoteKind::Packs => {}
                        }
                    }
                }
            });
        });
    });
}

pub(crate) fn setup_close(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_close(move || {
            let Some(ui) = weak.upgrade() else { return };
            controller().borrow_mut().source_generation += 1;
            let ui_state = ui.global::<ContentState>();
            ui_state.set_open_panel(SharedString::default());
            ui_state.set_open_detail(SharedString::default());
            // The details layers sit above the list and are closed with it.
            close_save_detail(&ui);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_close_detail(move || {
            let Some(ui) = weak.upgrade() else { return };
            ui.global::<ContentState>()
                .set_open_detail(SharedString::default());
            controller().borrow_mut().detail = None;
        });
    }
}

/// A remote card opens its detail panel, and a card's folder button reveals it.
/// A local card has no detail view and carries only the folder and delete
/// buttons.
pub(crate) fn setup_card_selection(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_select_card(move |id| {
            let Some(ui) = weak.upgrade() else { return };
            let id = id.to_string();
            let Some(CardTarget::Remote { platform, id }) =
                controller().borrow().targets.get(&id).cloned()
            else {
                return;
            };
            open_detail(&ui, platform, id);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_open_path(move |id| {
            let Some(_ui) = weak.upgrade() else { return };
            let target = controller().borrow().targets.get(id.as_str()).cloned();
            let Some(path) = (match target {
                Some(CardTarget::Path(path)) => Some(path),
                // A save's target is its folder name, not a path: the instance
                // the grid was read for is what turns it into one.
                Some(CardTarget::Save(folder)) => {
                    let instance = controller().borrow().instance_id.clone();
                    content::saves::get_save_path(&instance, &folder).ok()
                }
                _ => None,
            }) else {
                return;
            };
            // The file manager opens with the file selected, which
            // `open_external` would not do — it launches it.
            if let Err(error) = crate::ui::services::app_config::reveal_in_dir(&path) {
                log::warn!("failed to reveal {path}: {error}");
            }
        });
    }
}

pub(crate) fn setup_detail_body(ui: &App) {
    {
        // The view reports the width it was given rather than waiting to be
        // asked, because a document is a function of its width and a width
        // nobody is told about is a document that never re-wraps.
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_body_resized(move |width| {
            let Some(ui) = weak.upgrade() else { return };
            layout_detail_body(&ui, width);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>()
            .on_body_section_toggled(move |id| {
                let Some(ui) = weak.upgrade() else { return };
                toggle_detail_section(&ui, id as u32);
            });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_open_url(move |url| {
            let Some(_ui) = weak.upgrade() else { return };
            if let Err(error) = crate::ui::services::app_config::open_external(&url) {
                log::warn!("failed to open {url}: {error}");
            }
        });
    }
}

/// Deleting a save: the direct action and the confirmation dialog that guards
/// it (`ConfirmDeleteSave`, so a mis-click cannot lose a world).
pub(crate) fn setup_save_deletion(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_delete_save(move |folder| {
            let Some(ui) = weak.upgrade() else { return };
            let folder = folder.to_string();
            let instance = controller().borrow().instance_id.clone();
            // The event loop is reached through a weak handle: a strong `App`
            // may not cross into the spawned task.
            let weak = ui.as_weak();
            crate::support::runtime::spawn(async move {
                if let Err(error) = content::saves::delete_save(&instance, &folder).await {
                    log::error!("failed to delete the save {folder}: {error}");
                    return;
                }
                crate::ui::services::report::report(&weak, move |ui| {
                    // The deleted world is a quick-join target too; re-read the
                    // panel rather than leaving a row that starts into nothing.
                    crate::ui::screens::game::quick_join::invalidate(&instance);
                    crate::ui::screens::game::quick_join::ensure(&ui, &instance);
                    reload(&ui, Kind::Saves);
                });
            });
        });
    }
    {
        // The saves grid's trash button. It opens `ConfirmDeleteSave` rather than
        // deleting — the dialog is the only thing standing between a mis-click
        // and a lost world.
        let weak = ui.as_weak();
        ui.global::<ContentState>()
            .on_request_delete_save(move |folder, level_name| {
                let Some(ui) = weak.upgrade() else { return };
                {
                    let state = ui.global::<DeleteSaveState>();
                    state.set_folder(folder);
                    state.set_level_name(level_name);
                    // A delete cannot be left half-done from a previous one.
                    state.set_deleting(false);
                }
                ui.global::<Dialogs>().set_confirm_delete_save_visible(true);
            });
    }
    {
        let weak = ui.as_weak();
        ui.global::<DeleteSaveState>().on_cancel(move || {
            let Some(ui) = weak.upgrade() else { return };
            ui.global::<Dialogs>()
                .set_confirm_delete_save_visible(false);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<DeleteSaveState>().on_confirm(move || {
            let Some(ui) = weak.upgrade() else { return };
            let folder = ui.global::<DeleteSaveState>().get_folder();
            if folder.is_empty() {
                return;
            }
            ui.global::<DeleteSaveState>().set_deleting(true);
            let instance = controller().borrow().instance_id.clone();
            let weak = ui.as_weak();
            crate::support::runtime::spawn(async move {
                let result = content::saves::delete_save(&instance, &folder).await;
                crate::ui::services::report::report(&weak, move |ui| {
                    ui.global::<DeleteSaveState>().set_deleting(false);
                    // A failure is logged and the dialog left open, so a save
                    // that could not be removed is still there to be retried.
                    if let Err(error) = result {
                        log::error!("failed to delete the save {folder}: {error}");
                        return;
                    }
                    ui.global::<Dialogs>()
                        .set_confirm_delete_save_visible(false);
                    // The world is gone, so the count on the summary behind this
                    // dialog is wrong until the same re-read that redraws the
                    // list redraws it.
                    reload(&ui, Kind::Saves);
                });
            });
        });
    }
}

/// Favourites. Updated optimistically and rolled back if the write fails.
pub(crate) fn setup_favorite_toggle(ui: &App) {
    let weak = ui.as_weak();
    ui.global::<ContentState>().on_toggle_favorite(move |id| {
        let Some(ui) = weak.upgrade() else { return };
        let Some(CardTarget::Remote { platform, id }) =
            controller().borrow().targets.get(id.as_str()).cloned()
        else {
            return;
        };
        let kind = controller().borrow().kind.key();
        let key = favorite_key(platform.key(), kind, &id);
        let added = {
            let state = controller();
            let mut state = state.borrow_mut();
            let added = !state.favorites.contains(&key);
            if added {
                state.favorites.insert(key.clone());
            } else {
                state.favorites.remove(&key);
            }
            added
        };
        let write = if added {
            content::favorites::add_favorite(platform.key().into(), kind.into(), id)
        } else {
            content::favorites::remove_favorite(platform.key().into(), kind.into(), id)
        };
        if let Err(error) = write {
            log::error!("failed to write favorites: {error}");
            let state = controller();
            let mut state = state.borrow_mut();
            if added {
                state.favorites.remove(&key);
            } else {
                state.favorites.insert(key);
            }
        }
        refresh_favorite_flags(&ui);
    });
}

pub(crate) fn setup_search_form(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentSearch>().on_search(move || {
            let Some(ui) = weak.upgrade() else { return };
            controller().borrow_mut().form.query =
                ui.global::<ContentSearch>().get_query().to_string();
            run_search(&ui, 1);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentSearch>().on_chip_clicked(move |value| {
            let Some(ui) = weak.upgrade() else { return };
            toggle_chip(&ui, value.as_ref());
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentSearch>().on_go_to_page(move |page| {
            let Some(ui) = weak.upgrade() else { return };
            // With no result yet the count is 0, so every page is out of range
            // and nothing is requested.
            let (_, total_pages) = {
                let state = controller();
                let state = state.borrow();
                list_pages(&state)
            };
            let page = page.max(1) as usize;
            if page > total_pages {
                return;
            }
            run_search(&ui, page);
        });
    }
    {
        // The panel's failure face: whatever could not be fetched is forgotten
        // and asked for again, then the first page is requested once more.
        let weak = ui.as_weak();
        ui.global::<ContentSearch>().on_retry(move || {
            let Some(ui) = weak.upgrade() else { return };
            {
                let state = controller();
                let mut state = state.borrow_mut();
                state.filters_failed = false;
                let key = category_key(state.kind, state.platform);
                // An empty answer is how a failure was filed, so it is dropped
                // rather than kept as "this list has no categories".
                if state
                    .categories
                    .get(&key)
                    .is_some_and(|options| options.is_empty())
                {
                    state.categories.remove(&key);
                }
                if state.version_options.is_empty() {
                    state.versions_settled = false;
                }
            }
            let ui_state = ui.global::<ContentState>();
            ui_state.set_remote_offline(false);
            ui_state.set_remote_failed(false);
            ensure_filters(&ui);
            run_search(&ui, 1);
        });
    }
}

/// The version carousel: chip widths are what its offset is summed from, and
/// the pagers step it. An index would land the other rows' widths on the
/// version slots, so every chip reports its value.
pub(crate) fn setup_version_carousel(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentSearch>()
            .on_chip_measured(move |value, width| {
                let Some(ui) = weak.upgrade() else { return };
                let (moved, recorded) = {
                    let state = controller();
                    let mut state = state.borrow_mut();
                    // A version chip moves the carousel's track; every other
                    // chip is one of the wrapping rows, which are laid out from
                    // these widths.
                    let moved = match state
                        .version_options
                        .iter()
                        .position(|option| option == value.as_str())
                    {
                        Some(index) => {
                            if state.version_widths.len() <= index {
                                state.version_widths.resize(index + 1, 0.0);
                            }
                            let previous = state.version_widths[index];
                            state.version_widths[index] = width;
                            // Only a chip inside the current page's prefix
                            // moves the track; a later one just has its width
                            // recorded.
                            previous != width
                                && index < (state.version_page + 1) * VERSIONS_PER_PAGE
                        }
                        None => false,
                    };
                    let recorded =
                        state.filter_widths.insert(value.to_string(), width) != Some(width);
                    (moved, recorded)
                };
                if moved {
                    let state = controller();
                    let state = state.borrow();
                    ui.global::<ContentSearch>()
                        .set_version_offset(version_offset(&state));
                }
                if recorded {
                    relayout_filters(&ui);
                }
                // The last width to arrive is what lets the panel be shown: the
                // heights and the carousel's page are all sums over these.
                settle_filters(&ui);
            });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentSearch>().on_version_page_prev(move || {
            let Some(ui) = weak.upgrade() else { return };
            {
                let state = controller();
                let mut state = state.borrow_mut();
                state.version_page = state.version_page.saturating_sub(1);
            }
            push_version(&ui);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentSearch>().on_version_page_next(move || {
            let Some(ui) = weak.upgrade() else { return };
            {
                let state = controller();
                let mut state = state.borrow_mut();
                let last = version_page_count(&state).saturating_sub(1);
                state.version_page = (state.version_page + 1).min(last);
            }
            push_version(&ui);
        });
    }
}

pub(crate) fn setup_save_details(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_open_save(move |folder| {
            let Some(ui) = weak.upgrade() else { return };
            open_save_detail(&ui, folder.as_ref());
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<SaveDetailState>().on_close(move || {
            let Some(ui) = weak.upgrade() else { return };
            close_save_detail(&ui);
        });
    }
}

/// Reads the stored favourites into the controller once at startup, since every
/// panel shares them.
pub(crate) fn load_favorites(ui: &App) {
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        let favorites = content::favorites::list_favorites().unwrap_or_default();
        let keys: HashSet<String> = favorites
            .into_iter()
            .map(|favorite| {
                favorite_key(
                    &favorite.platform,
                    &favorite.content_type,
                    &favorite.project_id,
                )
            })
            .collect();
        crate::ui::services::report::report(&weak, move |ui| {
            controller().borrow_mut().favorites = keys;
            refresh_favorite_flags(&ui);
        });
    });
}

pub(crate) fn setup_detail_actions(ui: &App) {
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_download(move || {
            let Some(ui) = weak.upgrade() else { return };
            let Some(detail) = controller().borrow().detail.clone() else {
                return;
            };
            if ui.global::<ContentState>().get_detail_operating() {
                return;
            }
            let instance = controller().borrow().instance_id.clone();
            let subject = ui.global::<ContentState>().get_detail_title().to_string();
            let context = ui.global::<GameState>().get_current_name().to_string();
            let service = crate::ui::services::tasks::service();
            let spec = shared::task::TaskSpec {
                kind: shared::task::TaskKind::ContentDownload,
                subject: if subject.is_empty() {
                    detail.id.clone()
                } else {
                    subject
                },
                context,
                target: shared::task::TaskTarget::Content {
                    instance_id: instance.clone(),
                    kind: detail.kind.key().into(),
                    platform: detail.platform.key().into(),
                    project_id: detail.id.clone(),
                },
            };
            ui.global::<ContentState>().set_detail_operating(true);
            let work: crate::usecases::tasks::TaskWork = {
                let weak = ui.as_weak();
                Box::new(move |task| {
                    let completion = task.clone();
                    let id = completion.id();
                    let instance = instance.clone();
                    let detail = detail.clone();
                    let weak_outer = weak.clone();
                    let handle = crate::support::runtime::spawn(async move {
                        let outcome =
                            crate::usecases::content_install::install(&instance, &detail, task)
                                .await;
                        match &outcome {
                            Ok(()) => completion.succeed(),
                            Err(error) => {
                                completion.fail(error.clone());
                                log::error!("failed to download content: {error}");
                            }
                        }
                        crate::ui::services::report::report(&weak_outer, move |ui| {
                            let state = ui.global::<ContentState>();
                            state.set_detail_operating(false);
                            state.set_detail_task_id(-1);
                            state.set_detail_progress(0.0);
                            state.set_detail_progress_max(0.0);
                            state.set_detail_progress_text("".into());
                            match outcome {
                                Ok(()) => {
                                    refresh_installed(&ui);
                                    // What landed is stale now — for this panel *and*
                                    // for the count on the summary behind it, which is
                                    // drawn from the same list. One re-read keeps the
                                    // two from disagreeing.
                                    if let Some(kind) = installed_kind(detail.kind) {
                                        reload(&ui, kind);
                                    }
                                }
                                Err(error) => log::error!("failed to download content: {error}"),
                            }
                        });
                    });
                    crate::ui::services::tasks::service()
                        .attach_cancel(id, std::sync::Arc::new(move || handle.abort()));
                })
            };
            service.submit(spec, work);
        });
    }
    {
        let weak = ui.as_weak();
        ui.global::<ContentState>().on_remove(move || {
            let Some(ui) = weak.upgrade() else { return };
            let Some(detail) = controller().borrow().detail.clone() else {
                return;
            };
            ui.global::<ContentState>().set_detail_operating(true);
            let files: Vec<String> = detail
                .installed_files
                .iter()
                .map(|file| file.path.to_string_lossy().to_string())
                .collect();
            let instance = controller().borrow().instance_id.clone();
            match content::remote::remove_content_files(&instance, files) {
                Ok(()) => {
                    refresh_installed(&ui);
                    if let Some(kind) = installed_kind(detail.kind) {
                        reload(&ui, kind);
                    }
                }
                Err(error) => log::error!("failed to remove content: {error}"),
            }
            ui.global::<ContentState>().set_detail_operating(false);
        });
    }
}

/// Re-reads one kind of the current instance after a write, invalidating that
/// kind's cache entry: the summary's count and this panel both come back from the
/// one re-parse, so they cannot drift apart. The other three kinds are left alone,
/// which is why this takes a [`Kind`].
fn reload(ui: &App, kind: Kind) {
    let instance = ui.global::<GameState>().get_current_id().to_string();
    refresh(ui, &instance, kind);
}

/// The kind an install of `kind` lands in, if it lands in the instance at all.
///
/// A modpack is installed to the launcher's own directory, so there is nothing
/// in the summary to re-read — refreshing the mods for it would put a second
/// parse on the disk for no reason.
fn installed_kind(kind: RemoteKind) -> Option<Kind> {
    match kind {
        RemoteKind::Mods => Some(Kind::Mods),
        RemoteKind::ResourcePacks => Some(Kind::ResourcePacks),
        RemoteKind::Packs => None,
    }
}

/// A grid reports the width it has to lay out in, so the open panel re-lays
/// itself out when the window resizes.
pub(crate) fn setup_grid_resize(ui: &App) {
    let weak = ui.as_weak();
    ui.global::<ContentState>()
        .on_grid_resized(move |width, height| {
            let Some(ui) = weak.upgrade() else { return };
            // The panels' placeholders read the height back from the global,
            // because they centre themselves in it. The report is the only
            // channel that carries it, so it has to be written here — leaving it
            // at its `0px` default collapsed the empty local blocks to a negative
            // height and pushed their body up over the title bar.
            ui.global::<ContentState>().set_panel_height(height);
            {
                let state = controller();
                let mut state = state.borrow_mut();
                state.grid_width = width as i32;
                state.panel_height = height as i32;
            }
            // The search panel's rows wrap at the panel's width, so a resize
            // changes how many lines each of them takes — and with it the
            // panel's height. The row heights were computed for the old width,
            // and the rows then sat too close together (or too far apart) until
            // something else re-measured them.
            relayout_filters(&ui);
            relayout(&ui);
        });
}

/// The instance's loader and Minecraft version, read off `instance.toml` on the
/// runtime, since the remote lists are seeded from it. An instance that cannot be
/// read seeds nothing.
pub(crate) async fn instance_runtime(instance_id: &str) -> InstanceRuntime {
    instance::get_instance_by_id(instance_id)
        .await
        .map(|instance| instance.config.runtime)
        .unwrap_or_default()
}

/// The loader and version the list opens on, seeded from the instance's
/// runtime. It happens once per instance per list, so a list that is switched
/// away from and back is *not* re-seeded.
pub(crate) fn initialize_list(
    state: &mut ContentController,
    list: &str,
    runtime: &InstanceRuntime,
) {
    let key = format!(
        "{}|{}",
        runtime
            .mod_loader_type
            .as_ref()
            .map(|loader| loader.to_string())
            .unwrap_or_default(),
        runtime.minecraft
    );
    let entry = state.lists.entry(list.to_string()).or_default();
    if entry.initialized_for.as_deref() == Some(key.as_str()) {
        return;
    }
    entry.initialized_for = Some(key);
    seed_filters(state, runtime);
}

pub(crate) fn seed_filters(state: &mut ContentController, runtime: &InstanceRuntime) {
    if state.kind.has_loaders()
        && let Some(loader) = &runtime.mod_loader_type
    {
        // `ModLoaderType` displays as "Fabric"/"NeoForge"; the API and the
        // filter chips use the lower-case key.
        state.form.loaders.push(loader.to_string().to_lowercase());
    }
    if !runtime.minecraft.is_empty() {
        state.form.versions.push(runtime.minecraft.clone());
    }
}
