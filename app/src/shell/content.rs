use super::*;
use iced::Task;
impl App {
    pub(super) fn content_ignored(&mut self) -> Task<Message> {
        log::debug!(target: "app", "a content panel press has no binding counterpart");

        Task::none()
    }

    /// The content manager's own messages, plus the world map they drive.
    pub(super) fn content_message(
        &mut self,
        inner: crate::overlays::content::controller::Message,
    ) -> Task<Message> {
        let inner = inner.clone();
        let closing = matches!(
            inner,
            crate::overlays::content::controller::Message::Close
                | crate::overlays::content::controller::Message::CloseDetail
        );
        let opened = matches!(
            inner,
            crate::overlays::content::controller::Message::OpenSave(_)
        );
        let detail_settled = matches!(
            inner,
            crate::overlays::content::controller::Message::DetailSettled(_)
        );

        if closing {
            self.content_open = matches!(
                inner,
                crate::overlays::content::controller::Message::CloseDetail
            );
        }
        if matches!(inner, crate::overlays::content::controller::Message::Close) || detail_settled {
            self.shared.world_map.close();
        }

        let gesture = match &inner {
            crate::overlays::content::controller::Message::Map(gesture) => Some(*gesture),
            _ => None,
        };
        let task = self
            .content
            .update(&mut self.shared, inner)
            .map(Message::Content);

        if opened {
            return Task::batch([task, self.open_save_map()]);
        }

        if let Some(gesture) = gesture {
            let mut map = std::mem::take(&mut self.shared.world_map);
            let task = map.gesture(gesture);
            self.shared.world_map = map;

            return task.map(Message::WorldMap);
        }

        task
    }

    pub(super) fn world_map_message(
        &mut self,
        inner: crate::overlays::content::world_map_data::Message,
    ) -> Task<Message> {
        let mut map = std::mem::take(&mut self.shared.world_map);
        let task = map.update(inner);
        self.shared.world_map = map;

        task.map(Message::WorldMap)
    }

    /// The save whose details just opened, and its map with it.
    pub(super) fn open_save_map(&mut self) -> Task<Message> {
        let Some(detail) = self.content.save_detail.as_ref() else {
            return Task::none();
        };
        if !detail.map_supported {
            return Task::none();
        }

        let spawn = detail.has_spawn.then_some((detail.spawn_x, detail.spawn_z));
        let size = (
            (self.shared.window_size.width - 300.0).max(0.0),
            crate::overlays::content::save_details_panel::MAP_HEIGHT,
        );

        self.shared
            .world_map
            .open(&detail.instance_id, &detail.folder, spawn, size)
            .map(Message::WorldMap)
    }
}
