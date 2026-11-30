// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The quick-join panel's adapter: it reads the current instance's targets on the
//! runtime and projects them into `GameState`.
//!
//! The view is cached per instance for [`CACHE_TTL`] so a keystroke in the search
//! field does not re-read `saves/` and `servers.dat`; the decoded icons are kept
//! beside it because `fetch_icon` reads the file or decodes the data URL.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::slint_backend::{App, GameState, QuickJoinItem};
use crate::ui::overlays::content::{PendingImage, fetch_icon, resolve_icon};
use crate::usecases::quick_join::{self as usecase, QuickJoinView};
use version::QuickJoinSupport;

use super::relative_time;

/// A floor on how often the panel re-reads the instance's files. A launch's
/// return goes through [`forget_all`], so the game's own writes do not wait it out.
const CACHE_TTL: Duration = Duration::from_secs(60);

struct Cached {
    view: Arc<QuickJoinView>,
    world_icons: Arc<Vec<Option<PendingImage>>>,
    server_icons: Arc<Vec<Option<PendingImage>>>,
    at: Instant,
}

impl Clone for Cached {
    fn clone(&self) -> Self {
        Self {
            view: Arc::clone(&self.view),
            world_icons: Arc::clone(&self.world_icons),
            server_icons: Arc::clone(&self.server_icons),
            at: self.at,
        }
    }
}

thread_local! {
    /// The last view of each instance, and its decoded icons.
    static CACHE: RefCell<HashMap<String, Cached>> = RefCell::new(HashMap::new());
    /// The instances whose read is in flight, so an apply cannot start a second.
    static INFLIGHT: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// The instance whose view `GameState` currently holds. `apply` runs on every
    /// list change, and re-setting the models there would rebuild the rows.
    static APPLIED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Loads the current instance's targets, from the cache when it is fresh.
pub(crate) fn ensure(ui: &App, instance_id: &str) {
    let cached = CACHE.with(|cache| {
        cache
            .borrow()
            .get(instance_id)
            .filter(|cached| cached.at.elapsed() < CACHE_TTL)
            .cloned()
    });
    if let Some(cached) = cached {
        if APPLIED.with(|applied| applied.borrow().as_deref() == Some(instance_id)) {
            return;
        }
        apply(ui, instance_id, &cached);
        return;
    }
    if INFLIGHT.with(|inflight| inflight.borrow().contains(instance_id)) {
        return;
    }
    INFLIGHT.with(|inflight| {
        inflight.borrow_mut().insert(instance_id.to_string());
    });
    ui.global::<GameState>().set_quick_join_loading(true);

    let weak = ui.as_weak();
    let instance_id = instance_id.to_string();
    crate::support::runtime::spawn(async move {
        let Some(instance) = instance::get_instance_by_id(&instance_id).await else {
            crate::ui::services::report::report(&weak, move |ui| {
                INFLIGHT.with(|inflight| {
                    inflight.borrow_mut().remove(&instance_id);
                });
                clear(&ui);
            });
            return;
        };
        let view = usecase::load(&instance).await;
        let world_icons: Vec<Option<PendingImage>> = view
            .worlds
            .iter()
            .map(|world| world.icon.as_deref().and_then(fetch_icon))
            .collect();
        let server_icons: Vec<Option<PendingImage>> = view
            .servers
            .iter()
            .map(|server| server.icon.as_deref().and_then(fetch_icon))
            .collect();
        let view = Arc::new(view);
        let cached = Cached {
            view,
            world_icons: Arc::new(world_icons),
            server_icons: Arc::new(server_icons),
            at: Instant::now(),
        };
        crate::ui::services::report::report(&weak, move |ui| {
            INFLIGHT.with(|inflight| {
                inflight.borrow_mut().remove(&instance_id);
            });
            if ui.global::<GameState>().get_current_id() != instance_id {
                return;
            }
            CACHE.with(|cache| {
                cache
                    .borrow_mut()
                    .insert(instance_id.clone(), cached.clone());
            });
            apply(&ui, &instance_id, &cached);
        });
    });
}

/// Drops the cached view of one instance, so the next apply re-reads it.
pub(crate) fn invalidate(instance_id: &str) {
    CACHE.with(|cache| {
        cache.borrow_mut().remove(instance_id);
    });
    APPLIED.with(|applied| {
        if applied.borrow().as_deref() == Some(instance_id) {
            *applied.borrow_mut() = None;
        }
    });
}

/// Drops every cached view. The instance list was re-read, which is the moment
/// the disk may have moved underneath all of them.
pub(crate) fn forget_all() {
    CACHE.with(|cache| cache.borrow_mut().clear());
    APPLIED.with(|applied| *applied.borrow_mut() = None);
}

/// Clears the panel for "no current instance".
pub(crate) fn clear(ui: &App) {
    APPLIED.with(|applied| *applied.borrow_mut() = None);
    let state = ui.global::<GameState>();
    state.set_quick_join_support("unsupported".into());
    state.set_quick_join_mode("worlds".into());
    state.set_quick_join_worlds(ModelRc::new(VecModel::default()));
    state.set_quick_join_servers(ModelRc::new(VecModel::default()));
    state.set_quick_join_loading(false);
}

fn apply(ui: &App, instance_id: &str, cached: &Cached) {
    let state = ui.global::<GameState>();
    state.set_quick_join_support(support_key(cached.view.support).into());
    state.set_quick_join_worlds(ModelRc::new(VecModel::from(world_items(cached))));
    state.set_quick_join_servers(ModelRc::new(VecModel::from(server_items(cached))));
    // A server-only version has nothing to toggle to; an unsupported one never
    // shows the toggle, but the list binding still reads a valid mode. A new
    // instance starts on worlds, while a toggle the player just made survives an
    // apply of the same instance.
    let instance_changed = APPLIED.with(|applied| applied.borrow().as_deref() != Some(instance_id));
    match cached.view.support {
        QuickJoinSupport::ServersOnly => state.set_quick_join_mode("servers".into()),
        QuickJoinSupport::Unsupported => state.set_quick_join_mode("worlds".into()),
        QuickJoinSupport::WorldsAndServers => {
            if instance_changed || state.get_quick_join_mode() != "servers" {
                state.set_quick_join_mode("worlds".into());
            }
        }
    }
    state.set_quick_join_loading(false);
    APPLIED.with(|applied| *applied.borrow_mut() = Some(instance_id.to_string()));
}

fn support_key(support: QuickJoinSupport) -> &'static str {
    match support {
        QuickJoinSupport::Unsupported => "unsupported",
        QuickJoinSupport::ServersOnly => "servers",
        QuickJoinSupport::WorldsAndServers => "both",
    }
}

fn world_items(cached: &Cached) -> Vec<QuickJoinItem> {
    cached
        .view
        .worlds
        .iter()
        .enumerate()
        .map(|(index, world)| {
            let icon = cached
                .world_icons
                .get(index)
                .cloned()
                .flatten()
                .and_then(resolve_icon);
            let relative = relative_time(world.last_played);
            QuickJoinItem {
                kind: "world".into(),
                id: world.folder.clone().into(),
                name: world.name.clone().into(),
                description: world.version.clone().unwrap_or_default().into(),
                has_icon: icon.is_some(),
                icon: icon.unwrap_or_default(),
                last_played_kind: relative.kind.into(),
                last_played_hours: relative.hours,
                last_played_month: relative.month,
                last_played_day: relative.day,
                last_played_year: relative.year,
            }
        })
        .collect()
}

fn server_items(cached: &Cached) -> Vec<QuickJoinItem> {
    cached
        .view
        .servers
        .iter()
        .enumerate()
        .map(|(index, server)| {
            let icon = cached
                .server_icons
                .get(index)
                .cloned()
                .flatten()
                .and_then(resolve_icon);
            QuickJoinItem {
                kind: "server".into(),
                id: server.raw_address.clone().into(),
                name: server.name.clone().into(),
                description: server.raw_address.clone().into(),
                has_icon: icon.is_some(),
                icon: icon.unwrap_or_default(),
                last_played_kind: "never".into(),
                last_played_hours: 0,
                last_played_month: 0,
                last_played_day: 0,
                last_played_year: 0,
            }
        })
        .collect()
}
