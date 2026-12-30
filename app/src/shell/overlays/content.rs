// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Shell bridge between [`App`] and the content manager, world map, and
//! background install/import tasks.

use iced::Task;

use crate::overlays::content::controller::Message as ContentMessage;
use crate::overlays::content::model::{OpenDetail, RemoteKind};
use crate::overlays::content::projection::{Grid, Panel};
use crate::overlays::content::version_picker::Message as PickerMessage;
use crate::overlays::content::versions::RemoteVersion;
use crate::shell::{App, Message, OverlayMessage};

impl App {
    /// Reports the content panel's own size to its controller. The panels sit
    /// below the title bar and 150px inside the window.
    pub(in crate::shell) fn resize_content(&mut self, size: iced::Size) -> Task<Message> {
        let width = (size.width - 150.0).max(0.0);
        let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
        let task = self
            .overlays
            .content
            .update(&mut self.shared, ContentMessage::Resized { width, height });

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Keeps the content browser's instance in step with the game screen's and
    /// warms its local lists.
    pub(in crate::shell) fn sync_content_instance(&mut self) -> Task<Message> {
        let Some(id) = self
            .screens
            .game_binding
            .list
            .current_id()
            .map(str::to_owned)
        else {
            return Task::none();
        };
        let changed = self.overlays.content.sync_instance(&id);
        let task = if changed {
            self.overlays.content.ensure(&id)
        } else {
            Task::none()
        };

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Re-warms the content browser after the instance listing was re-read.
    pub(in crate::shell) fn warm_content_lists(&mut self) -> Task<Message> {
        let Some(id) = self
            .screens
            .game_binding
            .list
            .current_id()
            .map(str::to_owned)
        else {
            return Task::none();
        };
        self.overlays.content.sync_instance(&id);
        self.overlays.content.clear();
        let task = self.overlays.content.ensure(&id);

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Resets a content panel's scroller when the panel opens.
    pub(in crate::shell) fn reset_content_scroll(panel: Panel) -> Task<Message> {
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
    pub(in crate::shell) fn content_message(&mut self, inner: ContentMessage) -> Task<Message> {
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
            let instance = self.overlays.content.current_instance().to_owned();
            self.overlays
                .dialogs
                .open_delete_save(&mut self.shared, &instance, &folder, &name);
            return Task::none();
        }

        if matches!(&inner, ContentMessage::Close) {
            self.overlays.content_open = false;
        } else if matches!(&inner, ContentMessage::CloseDetail) {
            self.overlays.content_open = self.overlays.content.panel().is_some();
        }

        if let Some(version_id) = picked_version {
            let Some(version) = self.overlays.content.version_by_id(&version_id) else {
                return Task::none();
            };
            if self
                .overlays
                .content
                .version_needs_incompatible_warning(&version)
            {
                self.overlays.content.open_incompatible_confirm(version);
                return Task::none();
            }
            let close = self
                .overlays
                .content
                .close_version_picker()
                .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
            let download = self.start_content_version_download(version);
            return Task::batch([close, download]);
        }
        if confirm_incompatible {
            let Some(version) = self.overlays.content.take_pending_incompatible_version() else {
                return Task::none();
            };
            let close_confirm = self
                .overlays
                .content
                .close_incompatible_confirm()
                .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
            let close_picker = self
                .overlays
                .content
                .close_version_picker()
                .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
            let download = self.start_content_version_download(version);
            return Task::batch([close_confirm, close_picker, download]);
        }
        if cancel_incompatible {
            return self
                .overlays
                .content
                .close_incompatible_confirm()
                .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
        }
        if upgrade {
            let Some(version) = self.overlays.content.detail_upgrade_target().cloned() else {
                return Task::none();
            };
            return self.start_content_version_download(version);
        }
        if toggle_disabled {
            return self.toggle_mod_disabled();
        }
        if remove {
            return self.remove_content();
        }
        if request_cancel {
            let id = self.overlays.content.detail_task_id();
            if id >= 0 {
                return self.cancel_task(id);
            }
            return Task::none();
        }
        let gesture = match &inner {
            ContentMessage::Map(gesture) => Some(*gesture),
            _ => None,
        };
        let task = self
            .overlays
            .content
            .update(&mut self.shared, inner)
            .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));

        if (detail_settled || open_detail) && self.overlays.content.save_detail.is_none() {
            self.overlays.world_map.close();
        }

        if opened {
            self.open_save_map();
            return task;
        }

        if let Some(gesture) = gesture {
            let task = self.overlays.world_map.gesture(gesture);

            return task.map(|inner| Message::Overlays(OverlayMessage::WorldMap(inner)));
        }

        task
    }

    /// Queues a specific user-selected version for download (or version switch /
    /// upgrade) through the task centre. Modpacks are imported directly as new
    /// instances instead of being downloaded into a content folder.
    fn start_content_version_download(&mut self, version: RemoteVersion) -> Task<Message> {
        let Some((detail, instance)) = self.overlays.content.open_detail_info() else {
            return Task::none();
        };
        if self.overlays.content.detail_operating() {
            return Task::none();
        }
        if detail.kind == RemoteKind::Packs {
            return self.start_modpack_import(detail, instance, version);
        }
        let replace_files: Vec<std::path::PathBuf> = detail
            .installed_files
            .iter()
            .map(|file| file.path.clone())
            .collect();
        let title = self.overlays.content.open_detail_title();
        let context = self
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
        let centre = std::sync::Arc::clone(&self.services.centre);
        let runner = std::sync::Arc::clone(&self.services.centre);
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
        self.overlays
            .content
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
    ) -> Task<Message> {
        let title = self.overlays.content.open_detail_title();
        let subject = if title.is_empty() {
            detail.id.clone()
        } else {
            title.clone()
        };
        let config = self.shared.config.clone();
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
        let centre = std::sync::Arc::clone(&self.services.centre);
        let runner = std::sync::Arc::clone(&self.services.centre);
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
        self.overlays.active_pack_imports.insert(key, id);
        self.overlays
            .content
            .set_detail_task(true, id, 0.0, 0.0, String::new());

        Task::none()
    }

    /// Toggles the open installed mod between enabled (`.jar`) and disabled
    /// (`.jar.disabled`), then refreshes the local mods grid.
    fn toggle_mod_disabled(&mut self) -> Task<Message> {
        let instance = self.overlays.content.current_instance().to_owned();
        let next_disabled = !self.overlays.content.detail_mod_disabled();
        let files: Vec<std::path::PathBuf> =
            if let Some(local) = self.overlays.content.local_mod_detail() {
                vec![local.path.clone()]
            } else if let Some((detail, _)) = self.overlays.content.open_detail_info() {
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
                self.overlays
                    .content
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
    fn remove_content(&mut self) -> Task<Message> {
        if let Some(local) = self.overlays.content.local_mod_detail().cloned() {
            let instance = self.overlays.content.current_instance().to_owned();
            let files = vec![local.path.to_string_lossy().to_string()];
            return match ::content::remote::remove_content_files(&instance, files) {
                Ok(()) => {
                    let close = self
                        .overlays
                        .content
                        .begin_close_detail()
                        .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
                    Task::batch([close, self.reload_content_kind(&instance, RemoteKind::Mods)])
                }
                Err(error) => {
                    log::error!("failed to remove local mod: {error}");
                    Task::none()
                }
            };
        }

        let Some((detail, instance)) = self.overlays.content.open_detail_info() else {
            return Task::none();
        };
        self.overlays.content.set_detail_operating(true);
        let files: Vec<String> = detail
            .installed_files
            .iter()
            .map(|file| file.path.to_string_lossy().to_string())
            .collect();
        match ::content::remote::remove_content_files(&instance, files) {
            Ok(()) => {
                let refresh = self
                    .overlays
                    .content
                    .refresh_installed()
                    .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
                self.overlays.content.set_detail_operating(false);
                Task::batch([refresh, self.reload_content_kind(&instance, detail.kind)])
            }
            Err(error) => {
                log::error!("failed to remove content: {error}");
                self.overlays.content.set_detail_operating(false);
                Task::none()
            }
        }
    }

    /// Re-reads one instance-content list after a write.
    pub(in crate::shell) fn reload_content_kind(
        &mut self,
        instance: &str,
        kind: RemoteKind,
    ) -> Task<Message> {
        let grid = match kind {
            RemoteKind::Mods => Grid::LocalMods,
            RemoteKind::ResourcePacks => Grid::LocalResourcePacks,
            RemoteKind::Packs => return Task::none(),
        };
        let task = self.overlays.content.refresh(instance, grid);

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Projects the active content download or modpack import into the open
    /// detail panel.
    pub(in crate::shell) fn sync_content_detail_task(&mut self) {
        self.overlays
            .active_pack_imports
            .retain(|_, task_id| self.services.centre.is_active(*task_id));

        let Some((detail, instance)) = self.overlays.content.open_detail_info() else {
            return;
        };
        if detail.kind == RemoteKind::Packs {
            let Some(&id) = self
                .overlays
                .active_pack_imports
                .get(&(detail.platform, detail.id.clone()))
            else {
                self.overlays
                    .content
                    .set_detail_task(false, -1, 0.0, 0.0, String::new());
                return;
            };
            let item = u64::try_from(id).ok().and_then(|shared_id| {
                self.shared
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
                    self.overlays
                        .content
                        .set_detail_task(true, id, item.value, item.max, text);
                }
                None => {
                    self.overlays
                        .content
                        .set_detail_task(true, id, 0.0, 0.0, String::new());
                }
            }
            return;
        }
        let active =
            self.services
                .tasks
                .active_content_download(&self.shared, &instance, &detail.id);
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
                self.overlays
                    .content
                    .set_detail_task(true, id, item.value, item.max, text);
            }
            None => self
                .overlays
                .content
                .set_detail_task(false, -1, 0.0, 0.0, String::new()),
        }
    }

    pub(super) fn world_map_message(
        &mut self,
        inner: crate::overlays::content::world_map_data::Message,
    ) -> Task<Message> {
        let task = self.overlays.world_map.update(inner);

        task.map(|inner| Message::Overlays(OverlayMessage::WorldMap(inner)))
    }

    /// The save whose details just opened, and its map with it.
    fn open_save_map(&mut self) {
        let Some(detail) = self.overlays.content.save_detail.as_ref() else {
            return;
        };
        if !detail.map_supported {
            self.overlays.world_map.close();

            return;
        }

        let spawn = detail.has_spawn.then_some((detail.spawn_x, detail.spawn_z));
        self.overlays
            .world_map
            .open(&detail.instance_id, &detail.folder, spawn);
    }
}
