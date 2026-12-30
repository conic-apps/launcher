// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell bridge between `Overlays` and the content controller, world map, and
//! background install/import tasks.

use iced::Task;

use super::controller::Message as ContentMessage;
use super::projection::{Grid, Panel};
use crate::overlays::content::model::{OpenDetail, RemoteKind};
use crate::overlays::content::version_picker::Message as PickerMessage;
use crate::overlays::content::versions::RemoteVersion;
use crate::overlays::state::{Message as OverlayMessage, OverlayContext, Overlays};
use crate::shell::Message as ShellMessage;

impl Overlays {
    /// Reports the content panel's own size to its controller. The panels sit
    /// below the title bar and 150px inside the window.
    pub(crate) fn resize_content(
        &mut self,
        size: iced::Size,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let width = (size.width - 150.0).max(0.0);
        let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
        let task = self
            .content
            .update(&mut *cx.shared, ContentMessage::Resized { width, height });

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Keeps the content browser's instance in step with the game screen's and
    /// warms its local lists.
    pub(crate) fn sync_content_instance(
        &mut self,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let Some(id) = cx.screens.game_binding.list.current_id().map(str::to_owned) else {
            return Task::none();
        };
        let changed = self.content.sync_instance(&id);
        let task = if changed {
            self.content.ensure(&id)
        } else {
            Task::none()
        };

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Re-warms the content browser after the instance listing was re-read.
    pub(crate) fn warm_content_lists(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        let Some(id) = cx.screens.game_binding.list.current_id().map(str::to_owned) else {
            return Task::none();
        };
        self.content.sync_instance(&id);
        self.content.clear();
        let task = self.content.ensure(&id);

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Resets a content panel's scroller when the panel opens.
    pub(crate) fn reset_content_scroll(panel: Panel) -> Task<ShellMessage> {
        iced::widget::operation::scroll_to(
            crate::overlays::content::panel_scroll_id(panel),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        )
    }

    /// The content manager's own messages, plus the world map and install task
    /// they drive.
    pub(crate) fn content_message(
        &mut self,
        inner: ContentMessage,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let opened = matches!(&inner, ContentMessage::OpenSave(_));
        let detail_settled = matches!(&inner, ContentMessage::DetailSettled(_));
        let open_detail = matches!(&inner, ContentMessage::OpenDetail(_));
        let request_delete = match &inner {
            ContentMessage::RequestDeleteSave { folder, name } => {
                Some((folder.clone(), name.clone()))
            }
            _ => None,
        };
        let upgrade = matches!(&inner, ContentMessage::Upgrade);
        let toggle_disabled = matches!(&inner, ContentMessage::ToggleDisabled);
        let picked_version = match &inner {
            ContentMessage::VersionPicker(PickerMessage::PickVersion(id)) => Some(id.clone()),
            _ => None,
        };
        let confirm_incompatible = matches!(&inner, ContentMessage::ConfirmIncompatible);
        let cancel_incompatible = matches!(&inner, ContentMessage::CancelIncompatible);
        let remove = matches!(&inner, ContentMessage::Remove);
        let request_cancel = matches!(&inner, ContentMessage::RequestCancel);

        if let Some((folder, name)) = request_delete {
            let instance = self.content.current_instance().to_owned();
            self.dialogs
                .open_delete_save(&mut *cx.shared, &instance, &folder, &name);
            return Task::none();
        }

        if matches!(&inner, ContentMessage::Close) {
            self.content_open = false;
        } else if matches!(&inner, ContentMessage::CloseDetail) {
            self.content_open = self.content.panel().is_some();
        }

        if let Some(version_id) = picked_version {
            let Some(version) = self.content.version_by_id(&version_id) else {
                return Task::none();
            };
            if self.content.version_needs_incompatible_warning(&version) {
                self.content.open_incompatible_confirm(version);
                return Task::none();
            }
            let close = self
                .content
                .close_version_picker()
                .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
            let download = self.start_content_version_download(version, cx);
            return Task::batch([close, download]);
        }
        if confirm_incompatible {
            let Some(version) = self.content.take_pending_incompatible_version() else {
                return Task::none();
            };
            let close_confirm = self
                .content
                .close_incompatible_confirm()
                .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
            let close_picker = self
                .content
                .close_version_picker()
                .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
            let download = self.start_content_version_download(version, cx);
            return Task::batch([close_confirm, close_picker, download]);
        }
        if cancel_incompatible {
            return self
                .content
                .close_incompatible_confirm()
                .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
        }
        if upgrade {
            let Some(version) = self.content.detail_upgrade_target().cloned() else {
                return Task::none();
            };
            return self.start_content_version_download(version, cx);
        }
        if toggle_disabled {
            return self.toggle_mod_disabled(cx);
        }
        if remove {
            return self.remove_content(cx);
        }
        if request_cancel {
            let id = self.content.detail_task_id();
            if id >= 0 {
                return self.cancel_task(id, cx);
            }
            return Task::none();
        }
        let gesture = match &inner {
            ContentMessage::Map(gesture) => Some(*gesture),
            _ => None,
        };
        let task = self
            .content
            .update(&mut *cx.shared, inner)
            .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));

        if (detail_settled || open_detail) && self.content.save_detail.is_none() {
            self.world_map.close();
        }

        if opened {
            self.open_save_map();
            return task;
        }

        if let Some(gesture) = gesture {
            let task = self.world_map.gesture(gesture);

            return task.map(|inner| ShellMessage::Overlays(OverlayMessage::WorldMap(inner)));
        }

        task
    }

    /// Queues a specific user-selected version for download (or version switch /
    /// upgrade) through the task centre. Modpacks are imported directly as new
    /// instances instead of being downloaded into a content folder.
    fn start_content_version_download(
        &mut self,
        version: RemoteVersion,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let Some((detail, instance)) = self.content.open_detail_info() else {
            return Task::none();
        };
        if self.content.detail_operating() {
            return Task::none();
        }
        if detail.kind == RemoteKind::Packs {
            return self.start_modpack_import(detail, instance, version, cx);
        }
        let replace_files: Vec<std::path::PathBuf> = detail
            .installed_files
            .iter()
            .map(|file| file.path.clone())
            .collect();
        let title = self.content.open_detail_title();
        let context = cx
            .screens
            .game_binding
            .list
            .current()
            .map(|instance| instance.config.name.clone())
            .unwrap_or_default();
        let spec = shared::task::TaskSpec {
            kind: shared::task::TaskKind::ContentDownload,
            subject: if title.is_empty() {
                detail.id.clone()
            } else {
                title
            },
            context,
            target: shared::task::TaskTarget::Content {
                instance_id: instance.clone(),
                kind: detail.kind.target(),
                platform: detail.platform.target(),
                project_id: detail.id.clone(),
            },
        };
        let centre = std::sync::Arc::clone(&cx.services.centre);
        let runner = std::sync::Arc::clone(&cx.services.centre);
        let work: crate::services::tasks::center::TaskWork = Box::new(move |task| {
            let completion = task.clone();
            let id = task.id();
            let instance = instance.clone();
            let detail = detail.clone();
            let version = version.clone();
            let replace_files = replace_files.clone();
            let handle = crate::support::runtime::spawn(async move {
                let outcome = crate::overlays::content::install::install_version(
                    &instance,
                    &detail,
                    &version,
                    replace_files,
                    task,
                )
                .await;
                match &outcome {
                    Ok(()) => completion.succeed(),
                    Err(error) => {
                        log::error!("failed to download content: {error}");
                        completion.fail(error.clone());
                    }
                }
            });
            runner.attach_cancel(id, std::sync::Arc::new(move || handle.abort()));
        });
        let id = centre.submit(spec, work);
        self.content
            .set_detail_task(true, id, 0.0, 0.0, String::new());

        Task::none()
    }

    /// Downloads a modpack version into a temporary archive and imports it
    /// directly as a new instance named after the modpack.
    fn start_modpack_import(
        &mut self,
        detail: OpenDetail,
        instance: String,
        version: RemoteVersion,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let title = self.content.open_detail_title();
        let subject = if title.is_empty() {
            detail.id.clone()
        } else {
            title.clone()
        };
        let config = cx.shared.config.clone();
        let spec = shared::task::TaskSpec {
            kind: shared::task::TaskKind::InstanceImport,
            subject,
            context: String::new(),
            target: shared::task::TaskTarget::Content {
                instance_id: instance,
                kind: detail.kind.target(),
                platform: detail.platform.target(),
                project_id: detail.id.clone(),
            },
        };
        let key = (detail.platform, detail.id.clone());
        let centre = std::sync::Arc::clone(&cx.services.centre);
        let runner = std::sync::Arc::clone(&cx.services.centre);
        let work: crate::services::tasks::center::TaskWork = Box::new(move |task| {
            let completion = task.clone();
            let id = task.id();
            let detail = detail.clone();
            let version = version.clone();
            let pack_name = title.clone();
            let config = config.clone();
            let handle = crate::support::runtime::spawn(async move {
                let outcome = crate::overlays::content::install::import_modpack_version(
                    &detail, &version, &pack_name, config, task,
                )
                .await;
                match &outcome {
                    Ok(()) => completion.succeed(),
                    Err(error) => {
                        log::error!("failed to import modpack: {error}");
                        completion.fail(error.clone());
                    }
                }
            });
            runner.attach_cancel(id, std::sync::Arc::new(move || handle.abort()));
        });
        let id = centre.submit(spec, work);
        self.active_pack_imports.insert(key, id);
        self.content
            .set_detail_task(true, id, 0.0, 0.0, String::new());

        Task::none()
    }

    /// Toggles the open installed mod between enabled (`.jar`) and disabled
    /// (`.jar.disabled`), then refreshes the local mods grid.
    fn toggle_mod_disabled(&mut self, _cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        let instance = self.content.current_instance().to_owned();
        let next_disabled = !self.content.detail_mod_disabled();
        let files: Vec<std::path::PathBuf> = if let Some(local) = self.content.local_mod_detail() {
            vec![local.path.clone()]
        } else if let Some((detail, _)) = self.content.open_detail_info() {
            if detail.kind != RemoteKind::Mods || detail.installed_files.is_empty() {
                return Task::none();
            }
            detail
                .installed_files
                .iter()
                .map(|file| file.path.clone())
                .collect()
        } else {
            return Task::none();
        };

        match ::content::remote::set_mods_disabled(&instance, &files, next_disabled) {
            Ok(updated) => {
                self.content
                    .apply_local_mod_disabled(updated, next_disabled);
                self.reload_content_kind(&instance, RemoteKind::Mods)
            }
            Err(error) => {
                log::error!("failed to toggle mod disabled state: {error}");
                Task::none()
            }
        }
    }

    /// Removes the open project's installed files and re-reads its list.
    fn remove_content(&mut self, _cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if let Some(local) = self.content.local_mod_detail().cloned() {
            let instance = self.content.current_instance().to_owned();
            let files = vec![local.path.to_string_lossy().to_string()];
            return match ::content::remote::remove_content_files(&instance, files) {
                Ok(()) => {
                    let close = self
                        .content
                        .begin_close_detail()
                        .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
                    Task::batch([close, self.reload_content_kind(&instance, RemoteKind::Mods)])
                }
                Err(error) => {
                    log::error!("failed to remove local mod: {error}");
                    Task::none()
                }
            };
        }

        let Some((detail, instance)) = self.content.open_detail_info() else {
            return Task::none();
        };
        self.content.set_detail_operating(true);
        let files: Vec<String> = detail
            .installed_files
            .iter()
            .map(|file| file.path.to_string_lossy().to_string())
            .collect();
        match ::content::remote::remove_content_files(&instance, files) {
            Ok(()) => {
                let refresh = self
                    .content
                    .refresh_installed()
                    .map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)));
                self.content.set_detail_operating(false);
                Task::batch([refresh, self.reload_content_kind(&instance, detail.kind)])
            }
            Err(error) => {
                log::error!("failed to remove content: {error}");
                self.content.set_detail_operating(false);
                Task::none()
            }
        }
    }

    /// Re-reads one instance-content list after a write.
    pub(crate) fn reload_content_kind(
        &mut self,
        instance: &str,
        kind: RemoteKind,
    ) -> Task<ShellMessage> {
        let grid = match kind {
            RemoteKind::Mods => Grid::LocalMods,
            RemoteKind::ResourcePacks => Grid::LocalResourcePacks,
            RemoteKind::Packs => return Task::none(),
        };
        let task = self.content.refresh(instance, grid);

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
    }

    /// Projects the active content download or modpack import into the open
    /// detail panel.
    pub(crate) fn sync_content_detail_task(&mut self, cx: &mut OverlayContext<'_>) {
        self.active_pack_imports
            .retain(|_, task_id| cx.services.centre.is_active(*task_id));

        let Some((detail, instance)) = self.content.open_detail_info() else {
            return;
        };
        if detail.kind == RemoteKind::Packs {
            let Some(&id) = self
                .active_pack_imports
                .get(&(detail.platform, detail.id.clone()))
            else {
                self.content
                    .set_detail_task(false, -1, 0.0, 0.0, String::new());
                return;
            };
            let item = u64::try_from(id).ok().and_then(|shared_id| {
                cx.shared
                    .tasks
                    .items
                    .iter()
                    .find(|item| item.id == shared_id)
            });
            match item {
                Some(item) => {
                    let text = if item.indeterminate {
                        String::new()
                    } else {
                        format!(
                            "{} / {}",
                            crate::support::formatting::bytes(item.value as u64),
                            crate::support::formatting::bytes(item.max as u64)
                        )
                    };
                    self.content
                        .set_detail_task(true, id, item.value, item.max, text);
                }
                // `TaskEvent::Added` arrives asynchronously through the
                // subscription; keep the cancel state active until it lands.
                None => self
                    .content
                    .set_detail_task(true, id, 0.0, 0.0, String::new()),
            }
            return;
        }
        let active = cx
            .services
            .tasks
            .active_content_download(&*cx.shared, &instance, &detail.id);
        match active {
            Some((id, item)) => {
                let text = if item.indeterminate {
                    String::new()
                } else {
                    format!(
                        "{} / {}",
                        crate::support::formatting::bytes(item.value as u64),
                        crate::support::formatting::bytes(item.max as u64)
                    )
                };
                self.content
                    .set_detail_task(true, id, item.value, item.max, text);
            }
            None => self
                .content
                .set_detail_task(false, -1, 0.0, 0.0, String::new()),
        }
    }

    pub(crate) fn world_map_message(
        &mut self,
        inner: crate::overlays::content::world_map_data::Message,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let task = self.world_map.update(inner);

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::WorldMap(inner)))
    }

    /// The save whose details just opened, and its map with it.
    pub(crate) fn open_save_map(&mut self) {
        let Some(detail) = self.content.save_detail.as_ref() else {
            return;
        };
        if !detail.map_supported {
            self.world_map.close();

            return;
        }

        let spawn = detail.has_spawn.then_some((detail.spawn_x, detail.spawn_z));
        self.world_map
            .open(&detail.instance_id, &detail.folder, spawn);
    }
}
