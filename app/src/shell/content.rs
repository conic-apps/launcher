use super::*;
use iced::Task;

impl Overlays {
    /// Reports the content panel's own size to its controller. The panels sit
    /// below the title bar and 150px inside the window.
    pub(crate) fn resize_content(
        &mut self,
        size: iced::Size,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        let width = (size.width - 150.0).max(0.0);
        let height = (size.height - crate::window::title_bar::HEIGHT).max(0.0);
        let mut content = std::mem::take(&mut self.content);
        let task = content.update(
            &mut *cx.shared,
            crate::overlays::content::controller::Message::Resized { width, height },
        );
        self.content = content;

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Keeps the content browser's instance in step with the game screen's and
    /// warms its local lists.
    pub(crate) fn sync_content_instance(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        let Some(id) = cx.screens.game_binding.list.current_id().map(str::to_owned) else {
            return Task::none();
        };
        let mut content = std::mem::take(&mut self.content);
        let changed = content.sync_instance(&id);
        let task = if changed {
            content.ensure(&id)
        } else {
            Task::none()
        };
        self.content = content;

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Re-warms the content browser after the instance listing was re-read.
    pub(crate) fn warm_content_lists(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        let Some(id) = cx.screens.game_binding.list.current_id().map(str::to_owned) else {
            return Task::none();
        };
        let mut content = std::mem::take(&mut self.content);
        content.sync_instance(&id);
        content.clear();
        let task = content.ensure(&id);
        self.content = content;

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Resets a content panel's scroller when the panel opens.
    pub(crate) fn reset_content_scroll(key: &str) -> Task<Message> {
        iced::widget::operation::scroll_to(
            crate::overlays::content::panel_scroll_id(key),
            iced::widget::scrollable::AbsoluteOffset {
                x: None,
                y: Some(0.0),
            },
        )
    }

    pub(crate) fn content_ignored(&mut self, _cx: &mut OverlayContext<'_>) -> Task<Message> {
        log::debug!(target: "app", "a content panel press has no binding counterpart");

        Task::none()
    }

    /// The content manager's own messages, plus the world map and install task
    /// they drive.
    pub(crate) fn content_message(
        &mut self,
        inner: crate::overlays::content::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<Message> {
        use crate::overlays::content::controller::Message as ContentMessage;

        let opened = matches!(&inner, ContentMessage::OpenSave(_));
        let detail_settled = matches!(&inner, ContentMessage::DetailSettled(_));
        let open_detail = matches!(&inner, ContentMessage::OpenDetail(_));
        let request_delete = match &inner {
            ContentMessage::RequestDeleteSave { folder, name } => {
                Some((folder.clone(), name.clone()))
            }
            _ => None,
        };
        let download = matches!(&inner, ContentMessage::Download);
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
        if detail_settled {
            self.world_map.close();
        }

        if download {
            return self.start_content_download(cx);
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
            .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));

        if open_detail && self.content.save_detail.is_none() {
            self.world_map.close();
        }

        if opened {
            return Task::batch([task, self.open_save_map(cx)]);
        }

        if let Some(gesture) = gesture {
            let task = self.world_map.gesture(gesture);

            return Task::batch([
                task.map(|inner| Message::Overlays(OverlayMessage::WorldMap(inner)))
            ]);
        }

        task
    }

    /// Queues the open project for download through the task centre.
    fn start_content_download(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        let Some((detail, instance)) = self.content.open_detail_info() else {
            return Task::none();
        };
        if self.content.detail_operating() {
            return Task::none();
        }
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
                kind: detail.kind.key().into(),
                platform: detail.platform.key().into(),
                project_id: detail.id.clone(),
            },
        };
        let centre = std::sync::Arc::clone(&cx.services.centre);
        let runner = std::sync::Arc::clone(&cx.services.centre);
        let work: crate::usecases::tasks::TaskWork = Box::new(move |task| {
            let completion = task.clone();
            let id = task.id();
            let instance = instance.clone();
            let detail = detail.clone();
            let handle = crate::support::runtime::spawn(async move {
                let outcome =
                    crate::usecases::content_install::install(&instance, &detail, task).await;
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

    /// Removes the open project's installed files and re-reads its list.
    fn remove_content(&mut self, _cx: &mut OverlayContext<'_>) -> Task<Message> {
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
                    .map(|inner| Message::Overlays(OverlayMessage::Content(inner)));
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
        kind: crate::usecases::content::RemoteKind,
    ) -> Task<Message> {
        use crate::overlays::content::controller::Grid;
        use crate::usecases::content::RemoteKind;

        let grid = match kind {
            RemoteKind::Mods => Grid::LocalMods,
            RemoteKind::ResourcePacks => Grid::LocalResourcePacks,
            RemoteKind::Packs => return Task::none(),
        };
        let mut content = std::mem::take(&mut self.content);
        let task = content.refresh(instance, grid);
        self.content = content;

        task.map(|inner| Message::Overlays(OverlayMessage::Content(inner)))
    }

    /// Projects the active content download into the open detail panel.
    pub(crate) fn sync_content_detail_task(&mut self, cx: &mut OverlayContext<'_>) {
        let Some((detail, instance)) = self.content.open_detail_info() else {
            return;
        };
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
    ) -> Task<Message> {
        let task = self.world_map.update(inner);

        task.map(|inner| Message::Overlays(OverlayMessage::WorldMap(inner)))
    }

    /// The save whose details just opened, and its map with it.
    pub(crate) fn open_save_map(&mut self, cx: &mut OverlayContext<'_>) -> Task<Message> {
        let Some(detail) = self.content.save_detail.as_ref() else {
            return Task::none();
        };
        if !detail.map_supported {
            self.world_map.close();

            return Task::none();
        }

        let spawn = detail.has_spawn.then_some((detail.spawn_x, detail.spawn_z));
        let size = crate::overlays::content::save_details_panel::map_size(cx.shared.window_size);

        self.world_map
            .open(&detail.instance_id, &detail.folder, spawn, size)
            .map(|inner| Message::Overlays(OverlayMessage::WorldMap(inner)))
    }
}
